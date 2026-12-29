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

// The generated layers, called as the package's own code calls them.

import assert from 'node:assert/strict';
import { once } from 'node:events';
import { readFileSync } from 'node:fs';
import { readFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { test } from 'node:test';
import { Worker } from 'node:worker_threads';

import { ControlError } from '@qrace/control';

import type * as qraceControlTypes from '../generated/qrace_control/index.js';
import type * as twinTypes from '../generated/qrace_twin/index.js';
import { getCollector } from './utils/collector.mts';

const NATIVE = `../native/${process.platform}-${process.arch}`;
const require = createRequire(import.meta.url);
const control: typeof qraceControlTypes = require(`${NATIVE}/qrace_control.js`);
const twin: typeof twinTypes = require(`${NATIVE}/qrace_twin.js`);
const REPOSITORY = new URL('../../../', import.meta.url);
const ABI_PATH = new URL('crates/interface/c/abi.json', REPOSITORY);
const PROGRAM_PATH = new URL('crates/interface/rust/examples/data/program.qasm', REPOSITORY);
const TWO_QUBITS_PATH = new URL('crates/interface/rust/examples/data/two_qubits.qasm', REPOSITORY);
const DEVICE_PATH = new URL('crates/interface/rust/examples/data/two_qubits_device_config.json', REPOSITORY);
const HARDWARE_PATH = new URL('crates/interface/rust/examples/data/two_qubits_hardware_config.json', REPOSITORY);
const CHIP_PATH = new URL('crates/twin/twin/tests/data/pair_chip.toml', REPOSITORY);
const WIRING_PATH = new URL('crates/twin/twin/tests/data/pair_wiring.toml', REPOSITORY);

/** A program whose third line has a character no program has, at column 3. */
const BROKEN_PROGRAM = 'qubit q;\n\n  ¤';

/** The error of a call that must fail as the library's own. */
async function getError(call: Promise<unknown>): Promise<ControlError> {
  try {
    await call;
  } catch (error) {
    assert.ok(error instanceof ControlError, String(error));
    return error;
  }
  throw new assert.AssertionError({ message: 'the call did not fail' });
}

test('the version is that of the library\'s source', () => {
  const abi = JSON.parse(readFileSync(ABI_PATH, 'utf8')) as { version: string };

  assert.equal(control.version, abi.version);
});

test('the library that is loaded says the version of its source', () => {
  assert.equal(control.getVersion(), control.version);
  assert.equal(twin.getVersion(), twin.version);
});

test('a syntax error is an error with its line and column', async () => {
  const error = await getError(control.qasmParse(BROKEN_PROGRAM));

  assert.equal(error.kind, 'invalid input');
  assert.deepEqual([error.line, error.column], [3, 3]);
  assert.match(error.message, /line 3, column 3/);
  assert.equal(error.name, 'ControlError');
});

test('an error is read on the thread that failed', async () => {
  const calls: Promise<ControlError>[] = [];
  for (let round = 0; round < 200; round++) {
    calls.push(getError(control.qasmParse('¤')), getError(control.qasmParse(BROKEN_PROGRAM)));
  }

  const errors = await Promise.all(calls);

  for (let round = 0; round < 200; round++) {
    assert.equal(errors[2 * round]?.line, 1);
    assert.equal(errors[2 * round + 1]?.line, 3);
  }
});

test('a long call does not block the event loop', async () => {
  const program = 'qubit q;\n' + 'x q;\n'.repeat(50_000);
  let turns = 0;
  let isDone = false;
  const countTurn = () => {
    turns += 1;
    if (!isDone) {
      setImmediate(countTurn);
    }
  };
  setImmediate(countTurn);

  const parsed = control.qasmParse(program);
  assert.ok(parsed instanceof Promise);
  const json = await parsed;
  isDone = true;

  assert.ok(json?.startsWith('{'));
  assert.ok(turns > 0, 'the event loop did not turn while the program was parsed');
});

test('a handle is used, closed early, and refused after', async () => {
  const schedule = await control.convertToSchedule(readFileSync(PROGRAM_PATH, 'utf8'), null);
  assert.ok(schedule instanceof control.QraceControlSchedule);
  assert.ok(control.scheduleToJson(schedule)?.startsWith('{'));

  schedule.close();
  schedule[Symbol.dispose]();

  assert.equal(schedule.isClosed, true);
  assert.throws(() => control.scheduleToJson(schedule), /the QraceControlSchedule is closed/);
});

test('a call that waited for a handle closed meanwhile is refused', async () => {
  const program = 'qubit q;\n' + 'x q;\n'.repeat(400_000);
  const options = control.conversionOptionsNew();

  const calls = [control.qasmInspect(program, options), control.qasmInspect(program, options)];
  await new Promise((resolve) => setTimeout(resolve, 20));
  options.close();
  const outcomes = await Promise.allSettled(calls);

  // One call had the options when they were closed, and ends as it would have. The other
  // must not go on with none, which the library reads as the default ones.
  const refused = outcomes.filter((outcome) => outcome.status === 'rejected');
  assert.equal(refused.length, 1);
  assert.match(String(refused[0]?.reason), /the QraceControlConversionOptions is closed/);
  assert.equal(options.isClosed, true);
});

test('long calls that wait for a handle hold no thread of Node\'s pool', async () => {
  const program = 'qubit q;\n' + 'x q;\n'.repeat(200_000);
  const options = control.conversionOptionsNew();
  let returnedCount = 0;

  // More calls than the pool has threads: each has the options for itself while it runs.
  const calls = Array.from({ length: 8 }, () =>
    control.qasmInspect(program, options).then(() => {
      returnedCount += 1;
    }),
  );
  // Node reads a file on a thread of its pool.
  await readFile(PROGRAM_PATH);
  const returnedBeforeRead = returnedCount;
  await Promise.all(calls);

  assert.ok(returnedBeforeRead < 4, `the file was read after ${returnedBeforeRead} of 8 calls`);
  assert.equal(returnedCount, 8);
});

test('long calls on a handle run in the order they were made', async () => {
  const program = 'qubit q;\n' + 'x q;\n'.repeat(20_000);
  const options = control.conversionOptionsNew();
  const returned: number[] = [];

  const calls = Array.from({ length: 12 }, (_, index) =>
    control.qasmInspect(program, options).then(() => returned.push(index)),
  );
  await Promise.all(calls);

  assert.deepEqual(returned, Array.from({ length: 12 }, (_, index) => index));
});

test('a handle that several calls may read is not refused while one reads it', async () => {
  const device = control.deviceConfigRead(readFileSync(DEVICE_PATH, 'utf8'), control.QraceControlFormat.JSON);
  const hardware = control.hardwareConfigRead(readFileSync(HARDWARE_PATH, 'utf8'), control.QraceControlFormat.JSON);
  const program = readFileSync(TWO_QUBITS_PATH, 'utf8') + '// a comment\n'.repeat(4_000_000);
  let isCompiled = false;

  const compiling = control.compile(program, device, hardware, 1, null).then((compiled) => {
    isCompiled = true;
    return compiled;
  });
  await new Promise((resolve) => setTimeout(resolve, 20));
  const json = control.deviceConfigToJson(device);
  const wasCompiled = isCompiled;
  device.close();

  assert.ok(json?.startsWith('{'));
  assert.equal(wasCompiled, false);
  assert.ok(await compiling instanceof control.QraceControlCompiledInstructions);
  assert.throws(() => control.deviceConfigToJson(device), /the QraceControlDeviceConfig is closed/);
});

test('a worker that closes a handle and ends leaves the rest freeing off the event loop', async () => {
  const chip = readFileSync(CHIP_PATH, 'utf8');
  const layerPath = require.resolve(`${NATIVE}/qrace_twin.js`);
  const worker = new Worker(new URL('./utils/close-in-worker.cjs', import.meta.url), {
    workerData: { layerPath, chip },
  });
  assert.deepEqual(await once(worker, 'exit'), [0]);
  const otherClusters = Array.from({ length: 120 }, (_, index) => {
    return { name: `other${index}`, port: 0, modules: [] };
  });
  const chipHandle = twin.chipRead(chip, twin.QraceControlFormat.TOML);
  const wiring = twin.wiringRead(readFileSync(WIRING_PATH, 'utf8'), twin.QraceControlFormat.TOML);
  const options = { port: 0, modules: [], otherClusters };

  // A twin of so many clusters takes milliseconds to stop, which the event loop would wait for.
  const times = [];
  for (let round = 0; round < 5; round++) {
    const started = await twin.start(chipHandle, wiring, options);
    const start = performance.now();
    started.close();
    times.push(performance.now() - start);
  }

  const median = times.sort((first, second) => first - second)[2]!;
  const rounded = times.map((time) => time.toFixed(2)).join(', ');
  assert.ok(median < 1, `closing a twin took ${rounded} ms`);
});

test('a handle nobody holds is let go of, for the collector to free', async () => {
  const collect = getCollector();
  const handles: WeakRef<qraceControlTypes.QraceControlConversionOptions>[] = [];
  for (let round = 0; round < 1000; round++) {
    handles.push(new WeakRef(control.conversionOptionsNew()));
  }

  // What a WeakRef points to is kept until the turn of the event loop that made it ends.
  await new Promise((resolve) => setImmediate(resolve));
  collect();
  await new Promise((resolve) => setImmediate(resolve));

  const kept = handles.filter((handle) => handle.deref() !== undefined);
  assert.equal(kept.length, 0);
});

test('a handle of another type, or a value no enum has, is refused', () => {
  const options = control.conversionOptionsNew();

  assert.throws(() => control.scheduleToJson(options as never), /schedule is not a QraceControlSchedule/);
  assert.throws(() => control.scheduleRead('{}', 99 as never), /QraceControlFormat has no variant 99/);
  options.close();
});

test('a number that is no whole number in the range of its type is refused', () => {
  const refused = /repetitions is not a whole number from 0 to 4294967295/;

  for (const repetitions of [-1, 1.9, 2 ** 32, Number.NaN, Number.POSITIVE_INFINITY]) {
    assert.throws(() => control.scheduleBuilderNew('pulse', repetitions), refused, String(repetitions));
  }
  assert.throws(() => control.scheduleRead('{}', 0.5 as never), /QraceControlFormat has no variant 0.5/);
  control.scheduleBuilderNew('pulse', 2 ** 32 - 1).close();
});

test('structs cross both ways with their arrays', async () => {
  const program =
    'qubit q; bit c; c = measure q; output int[8] sign; sign = 1 - 2 * int(c); ' +
    'output array[bool, 2] flags; flags[0] = bool(c); flags[1] = true;';
  const result: qraceControlTypes.QraceControlAcquisitionResult = {
    label: 'c',
    protocol: control.QraceControlAcquisitionProtocol.THRESHOLDED_IQ_INTEGRATION,
    binMode: control.QraceControlBinMode.APPEND,
    repetitions: 2,
    kind: control.QraceControlValuesKind.THRESHOLDED,
    values: [1.0, 0.0],
    imaginary: [],
    counts: [],
    occurrences: [],
    traceEnds: [],
  };

  const outputs = await control.computeOutputs(program, null, [result], 2);
  assert.equal(control.outputsGetCount(outputs), 2);
  const flags = control.outputsGet(outputs, 0);
  const sign = control.outputsGet(outputs, 1);
  outputs.close();

  assert.equal(flags.name, 'flags');
  assert.equal(flags.outputType, control.QraceControlOutputType.BOOL);
  assert.deepEqual(flags.shape, [2]);
  assert.deepEqual(flags.bools, [true, true, false, true]);
  assert.equal(sign.name, 'sign');
  assert.equal(sign.outputType, control.QraceControlOutputType.INT);
  assert.equal(sign.width, 8);
  assert.deepEqual(sign.integers, [-1n, 1n]);
  assert.deepEqual(sign.bools, []);

  const numbers = await control.qbloxJoinBits([result], 'c');
  assert.deepEqual(control.numbersGet(numbers), [1n, 0n]);
  numbers.close();
});

test('arrays that share a length must be as long as each other', () => {
  const stretched = control.operationStretchDelay(1e-7, ['a', 'b'], [0.5, 2.0]);
  assert.ok(stretched instanceof control.QraceControlOperation);
  stretched.close();

  assert.throws(
    () => control.operationStretchDelay(1e-7, ['a', 'b'], [0.5]),
    /the arrays counted by count have 1 and 2 values/,
  );
});

test('a struct is passed by value', () => {
  const builder = control.scheduleBuilderNew('pulse', 1);
  const pulse = control.operationSquarePulse({ re: 0.4375, im: -0.15625 }, 2e-8, 'q0:mw', null, 0.0);
  control.scheduleBuilderAdd(builder, pulse, null, []);
  const schedule = control.scheduleBuilderBuild(builder);

  const json = control.scheduleToJson(schedule) ?? '';
  assert.ok(json.includes('0.4375') && json.includes('-0.15625'), json);
  for (const handle of [builder, pulse, schedule]) {
    handle.close();
  }
});

test('the twin\'s chip is made of values and read back', () => {
  const transmon: twinTypes.QraceTwinTransmon = {
    name: 'q0',
    frequency: 4.8e9,
    anharmonicity: -230e6,
    rabiFrequency: 25e6,
    t1: 60e-6,
    t2: 50e-6,
    phaseDirection: twin.QraceTwinPhaseDirection.AHEAD,
    residualPopulation: 0.02,
    frequencyDrift: 1e3,
  };
  const resonator: twinTypes.QraceTwinResonator = {
    name: 'q0',
    frequency: 6.5e9,
    dispersiveShift: -1e6,
    bareFrequency: 6.502e9,
    criticalAmplitude: 0.5,
    internalQuality: 1e6,
    couplingQuality: 2e4,
  };
  const values: twinTypes.QraceTwinChipValues = {
    transmons: [transmon],
    resonators: [resonator],
    couplers: [],
  };

  const chip = twin.chipNew(values);
  const read = twin.chipGetValues(chip);
  chip.close();

  assert.deepEqual(read.transmons, [transmon]);
  assert.deepEqual(read.resonators, [resonator]);
  assert.deepEqual(read.couplers, []);
  assert.equal(read.staticZz, true);
  assert.equal(read.noiseSeed, undefined);

  const slow = { ...values, transmons: [{ ...transmon, t2: 1.0 }] };
  assert.throws(
    () => twin.chipNew(slow),
    (error: unknown) =>
      error instanceof ControlError &&
      error.kind === 'invalid input' &&
      error.message.includes('longer than twice its t1'),
  );
});

test('arrays in place cross both ways, and take as many values as they have room for', () => {
  const chip = twin.chipRead(readFileSync(CHIP_PATH, 'utf8'), twin.QraceControlFormat.TOML);
  const values = twin.chipGetValues(chip);
  chip.close();
  const coupler = values.couplers[0];
  assert.ok(coupler);
  assert.deepEqual(coupler.transmons, ['q0', 'q1']);
  assert.deepEqual(coupler.couplings, [80e6, 80e6]);

  const copy = twin.chipNew(values);
  assert.deepEqual(twin.chipGetValues(copy).couplers, values.couplers);
  copy.close();

  const short = { ...values, couplers: [{ ...coupler, couplings: [80e6] }] };
  assert.throws(() => twin.chipNew(short), /couplings takes exactly 2 values, not 1/);
});

test('a twin is started, and its rack answers with several results', async () => {
  const chip = twin.chipRead(readFileSync(CHIP_PATH, 'utf8'), twin.QraceControlFormat.TOML);
  const wiring = twin.wiringRead(readFileSync(WIRING_PATH, 'utf8'), twin.QraceControlFormat.TOML);
  const running = await twin.start(chip, wiring, null);
  chip.close();
  wiring.close();

  const addresses = twin.getAddresses(running);
  assert.ok(addresses.cluster);
  assert.deepEqual(addresses.racks.map((rack) => rack.name), ['spi']);
  const rack = await control.spiRackConnect(addresses.racks[0]?.address ?? null, 5000);
  const voltages = await control.spiRackGetBatteryVoltages(rack);
  await control.spiRackAddSpiModule(rack, 1, control.QraceControlSpiModuleType.S4G);
  const modules = await control.spiRackGetModules(rack);
  rack.close();
  running.close();

  assert.deepEqual(Object.keys(voltages).sort(), ['negative', 'positive']);
  assert.ok(voltages.positive > 0 && voltages.negative < 0, JSON.stringify(voltages));
  assert.deepEqual(modules.modules, [{ address: 1, moduleType: control.QraceControlSpiModuleType.S4G }]);
});
