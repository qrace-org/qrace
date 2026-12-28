// This code is part of rfqontrol.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

// Sets the flux bias of each qubit on an SPI rack, then runs an OpenQASM 3 program on a cluster
// and counts what each bit measured.
//
//   node examples/run_two_qubits.mjs ADDRESS PORT S4G PROGRAM DEVICE HARDWARE CURRENT...
//
// The arguments are the address of the cluster, the serial port of the rack, the address of its
// S4g module, the three files, such as the two_qubits ones of crates/interface/rust/examples/data,
// and a current in amperes for each DAC of the module from 0 up: the bias of the flux line of each
// qubit.

import { readFileSync } from 'node:fs';

import { Cluster, compile, DeviceConfig, HardwareConfig, SpiRack } from '@placeholder/rfqontrol';

const SHOTS = 1024;
// A flux bias goes to its value at 10 mA a second, in steps of 0.1 mA.
const RAMP = { rate: 10e-3, maxStep: 0.1e-3 };

/**
 * Ramps each DAC of an S4g to its current. If one cannot be set, those before it are ramped back
 * to what they were.
 */
async function setBiases(port, address, currents) {
  const rack = await SpiRack.connect(port);
  const previous = [];
  try {
    await rack.addSpiModule(address, 'S4g');
    for (const [dac, current] of currents.entries()) {
      await rack.setRamp(address, dac, RAMP);
      previous.push(await rack.getCurrent(address, dac));
      await rack.setCurrent(address, dac, current);
    }
    for (const dac of currents.keys()) {
      console.log(`flux bias ${dac}: ${await rack.getCurrent(address, dac)} A`);
    }
  } catch (error) {
    for (const [dac, current] of previous.entries()) {
      await rack.setCurrent(address, dac, current);
    }
    throw error;
  } finally {
    rack.close();
  }
}

const [address, port, addressText, programPath, devicePath, hardwarePath, ...currentTexts] =
  process.argv.slice(2);
if (currentTexts.length < 1 || currentTexts.length > 4) {
  console.error('usage: run_two_qubits.mjs ADDRESS PORT S4G PROGRAM DEVICE HARDWARE CURRENT...');
  process.exit(1);
}

// Compile first: a program that cannot run changes no bias.
const device = DeviceConfig.fromFile(devicePath);
const hardware = HardwareConfig.fromFile(hardwarePath);
const program = readFileSync(programPath, 'utf8');
const compiled = await compile(program, device, hardware, { repetitions: SHOTS });
if (compiled.clusters.size !== 1) {
  console.error('this example runs a program that uses exactly one cluster');
  process.exit(1);
}
const [[name, instructions]] = compiled.clusters;

// Reach the cluster next: one that is not there changes no bias either.
const cluster = await Cluster.connect(address);
await setBiases(port, Number(addressText), currentTexts.map(Number));
console.log(`${SHOTS} shots on ${name}`);
for (const [label, result] of await cluster.run(instructions)) {
  if (result.kind !== 'thresholded') {
    console.log(`${label}: not a bit`);
    continue;
  }
  const zeros = result.values.filter((value) => value === 0).length;
  const ones = result.values.filter((value) => value === 1).length;
  const others = result.values.length - zeros - ones;
  console.log(`${label}: ${zeros} zeros, ${ones} ones, ${others} not measured`);
}
cluster.close();
