// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

// A minimal quantum backend: calibrates a chip, and runs OpenQASM 3 programs sent to it over HTTP.
//
//     node backend.mjs CHIP_FOLDER [PORT] [CLUSTER_ADDRESS SPI_PORT]
//
// Without the address of a cluster and the port of the SPI rack that biases the coupler, it starts a twin of the chip.

import { createServer } from 'node:http';
import { join } from 'node:path';
import { text } from 'node:stream/consumers';

import * as control from '@qrace/control';
import { Chip, Twin, Wiring } from '@qrace/control/twin';
import { DeviceConfig, HardwareConfig, NodeConfig, Session, SpiConfig } from '@qrace/tuner';

const QUBITS = ['q06', 'q07'];
const COUPLERS = ['q06_q07'];
const CLUSTER = 'cluster0';
const LAST_NODE = 'cz_local_phases';
const READOUT_SHOTS = 200;
const UNMEASURED = 'a program must measure each bit of c';
const EMPTY_DEVICE = '{"name": "chip", "elements": {}, "edges": {}}';
const HEADER = 'OPENQASM 3;\ndefcalgrammar "openpulse";\ninclude "device.inc";\n';
const READ_ZEROS = 'bit[2] c; reset $0; reset $1; c[0] = measure $0; c[1] = measure $1;';
const READ_ONES = 'bit[2] c; reset $0; reset $1; x $0; x $1; c[0] = measure $0; c[1] = measure $1;';

/** The chip: its calibrations, as OpenPulse, and the cluster that plays them. */
class Device {
  properties = '{}';
  calibrations = '';

  /** Reads what is known of the chip before it is calibrated. */
  constructor(folder, address, spiPort) {
    this.address = address;
    this.spiPort = spiPort;
    this.deviceConfig = DeviceConfig.fromFile(join(folder, 'device_config.toml'));
    this.nodeConfig = NodeConfig.fromFile(join(folder, 'node_config.toml'));
    this.spiConfig = SpiConfig.fromFile(join(folder, 'spi_config.toml'));
    this.tunerHardware = HardwareConfig.fromFile(join(folder, 'hardware.json'));
    this.hardware = control.HardwareConfig.fromFile(join(folder, 'hardware.json'));
  }

  /** Tunes the qubits and their CZ, then the readout that tells a 0 from a 1. */
  async calibrate() {
    const session = await Session.open({
      qubits: QUBITS,
      couplers: COUPLERS,
      deviceConfig: this.deviceConfig,
      nodeConfig: this.nodeConfig,
      spiConfig: this.spiConfig,
      spiPort: this.spiPort,
      hardwareConfig: this.tunerHardware,
      clusters: { [CLUSTER]: this.address },
    });
    try {
      await session.tune(LAST_NODE);
      this.properties = (await session.getDeviceState()).toJson();
      this.calibrations = await session.getDeviceFile();
    } finally {
      session.close();
    }
    await this.calibrateReadout();
  }

  /** Has each `measure` give a bit, by the line halfway between the points of 0 and of 1. */
  async calibrateReadout() {
    const zeros = await this.run(HEADER + READ_ZEROS, READOUT_SHOTS);
    const ones = await this.run(HEADER + READ_ONES, READOUT_SHOTS);
    for (const index of QUBITS.keys()) {
      const zero = getMean(zeros[index]);
      const one = getMean(ones[index]);
      const rotation = -Math.atan2(one.im - zero.im, one.re - zero.re);
      const middle = { re: (zero.re + one.re) / 2, im: (zero.im + one.im) / 2 };
      const threshold = middle.re * Math.cos(rotation) - middle.im * Math.sin(rotation);
      this.calibrations = setThreshold(this.calibrations, index, rotation, threshold);
    }
  }

  /** Runs a program, and gives what it measured into each bit of its register `c`. */
  async run(program, shots) {
    const device = control.DeviceConfig.fromJson(EMPTY_DEVICE);
    const options = { repetitions: shots, includes: { 'device.inc': this.calibrations } };
    const compiled = await control.compile(program, device, this.hardware, options);
    const cluster = await control.Cluster.connect(this.address);
    try {
      const results = await cluster.run(compiled.clusters.get(CLUSTER));
      const bits = Array.from({ length: results.size }, (_, index) => results.get(`c[${index}]`));
      if (bits.length === 0 || bits.includes(undefined)) {
        throw new Error(UNMEASURED);
      }
      return bits.map((bit) => bit.values);
    } finally {
      cluster.close();
    }
  }
}

/** The jobs, which are done in turn, as the chip does one thing at a time. */
class Backend {
  jobs = [];

  /** Calibrates the device before any job. */
  constructor(device) {
    this.device = device;
    this.lastTask = Promise.resolve();
    this.addTask(() => device.calibrate());
  }

  /** Does a task once those before it are done. */
  addTask(task) {
    this.lastTask = this.lastTask
      .then(task)
      .catch((error) => console.error(`a calibration failed: ${error.message}`));
  }

  /** Puts a program in the queue. */
  addJob(program, shots) {
    const job = { job_id: this.jobs.length, status: 'pending' };
    this.jobs.push(job);
    this.addTask(() => this.runJob(job, program, shots));
    return job;
  }

  /** Runs a job's program, and keeps its counts, or why it has none. */
  async runJob(job, program, shots) {
    job.status = 'executing';
    try {
      job.counts = countBits(await this.device.run(program, shots));
      job.status = 'successful';
    } catch (error) {
      job.error = error.message;
      job.status = 'failed';
    }
  }
}

/** Serves the chip that the command line names. */
async function main() {
  const [folder, port = '8000', address, spiPort] = process.argv.slice(2);
  if (address) {
    serve(new Device(folder, address, spiPort), Number(port));
    return;
  }
  const chip = Chip.fromFile(join(folder, 'chip.toml'));
  const wiring = Wiring.fromFile(join(folder, 'wiring.toml'));
  const twin = await Twin.start(chip, wiring, { cluster: CLUSTER });
  const device = new Device(folder, twin.clusterAddress, twin.rackAddresses.get('spi'));
  serve(device, Number(port)).on('close', () => twin.stop());
}

/** Answers requests until the program is stopped. */
function serve(device, port) {
  const backend = new Backend(device);
  const server = createServer((request, response) => {
    handle(backend, request, response).catch((error) => {
      console.error(`a request failed: ${error.message}`);
      response.destroy();
    });
  });
  return server.listen(port, '127.0.0.1', () => {
    console.log(`listening on http://localhost:${port}`);
  });
}

/** Reads a request, and sends the answer to it, as JSON. */
async function handle(backend, request, response) {
  const body = await text(request);
  const [status, value] = answer(backend, request.method, request.url, body);
  response.writeHead(status, { 'Content-Type': 'application/json' });
  response.end(typeof value === 'string' ? value : JSON.stringify(value));
}

/** Gives the status of the answer to a request, and its value, or that as JSON. */
function answer(backend, method, url, body) {
  const { pathname, searchParams } = new URL(url, 'http://localhost');
  const job = backend.jobs[pathname.match(/^\/jobs\/(\d+)$/)?.[1]];
  if (method === 'POST' && pathname === '/jobs') {
    const shots = searchParams.get('shots') ?? '1000';
    return /^\d+$/.test(shots)
      ? [201, backend.addJob(body, Number(shots))]
      : [400, { error: `shots is no number: ${shots}` }];
  }
  if (method === 'POST' && pathname === '/recalibration/init') {
    backend.addTask(() => backend.device.calibrate());
    return [202, { status: 'pending' }];
  }
  if (method === 'GET' && pathname === '/health') {
    return [200, { status: 'ok' }];
  }
  if (method === 'GET' && pathname === '/dynamic-properties') {
    return [200, backend.device.properties];
  }
  if (method === 'GET' && job) {
    return [200, job];
  }
  return [404, { error: `there is no ${pathname}` }];
}

/** Has a qubit's readout turned, and compared with a threshold, by the cluster itself. */
function setThreshold(calibrations, qubit, rotation, threshold) {
  const capture = new RegExp(`capture_v1\\((q${qubit}_acquire, \\w+)\\)`);
  return calibrations.replace(capture, `capture_v2($1, ${rotation}, ${threshold})`);
}

/** Gives the middle of the points of all shots. */
function getMean(points) {
  const sum = points.reduce((sum, { re, im }) => ({ re: sum.re + re, im: sum.im + im }));
  return { re: sum.re / points.length, im: sum.im / points.length };
}

/** Counts the shots of each outcome. Bit 0 is the last character, as in Qiskit. */
function countBits(bits) {
  const counts = {};
  for (const shot of bits[0].keys()) {
    const outcome = bits.map((values) => values[shot]).reverse().join('');
    counts[outcome] = (counts[outcome] ?? 0) + 1;
  }
  return counts;
}

await main();
