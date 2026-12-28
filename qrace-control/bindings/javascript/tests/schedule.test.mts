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

/** Schedules built in code, mirroring `test_operations.py` and `test_schedule.py` of the Python package. */

import assert from 'node:assert/strict';
import { test } from 'node:test';

import {
  Cluster,
  compile,
  compileTimedSchedule,
  compileToDevice,
  convertToSchedule,
  DeviceConfig,
  HardwareConfig,
  type Operation,
  RfqontrolError,
  Schedule,
  ScheduleBuilder,
  TimedSchedule,
} from '@placeholder/rfqontrol';
import * as operations from '@placeholder/rfqontrol/operations';
import { getDataPath, startCluster } from './utils/emulator.mts';

const DEVICE = DeviceConfig.fromFile(getDataPath('device_config.yaml'));
const HARDWARE = HardwareConfig.fromFile(getDataPath('hardware_config.json'));

function makePulse(): Operation {
  return operations.squarePulse({ amplitude: 0.5, duration: 20e-9, port: 'q0:mw', clock: 'q0.01' });
}

/** One of each operation, by the name it has in the JSON of a schedule. */
function makeEveryOperation(): Record<string, Operation | Schedule> {
  const port = { port: 'q0:res', clock: 'q0.ro' };
  const digital = { port: 'q0:switch' };
  const pulse = makePulse();
  const stepped = operations.steppedOperation({ operation: pulse, step: 0.05 });
  return {
    X: operations.x({ qubit: 'q0' }),
    Y: operations.y({ qubit: 'q0' }),
    X90: operations.x90({ qubit: 'q0' }),
    Y90: operations.y90({ qubit: 'q0' }),
    Z: operations.z({ qubit: 'q0' }),
    Z90: operations.z90({ qubit: 'q0' }),
    S: operations.s({ qubit: 'q0' }),
    SDagger: operations.sDagger({ qubit: 'q0' }),
    T: operations.t({ qubit: 'q0' }),
    TDagger: operations.tDagger({ qubit: 'q0' }),
    H: operations.h({ qubits: ['q0'] }),
    Reset: operations.reset({ qubits: ['q0'] }),
    CZ: operations.cz({ control: 'q0', target: 'q1' }),
    CNOT: operations.cnot({ control: 'q0', target: 'q1' }),
    Rxy: operations.rxy({ theta: 90, phi: 0, qubit: 'q0', deviceOverrides: { amp180: 0.4 } }),
    Rz: operations.rz({ theta: 90, qubit: 'q0' }),
    Measure: operations.measure({ qubits: ['q0'] }),
    ConditionalReset: operations.conditionalReset({ qubit: 'q0' }),
    IdlePulse: operations.idlePulse({ duration: 1e-9 }),
    SquarePulse: operations.squarePulse({ amplitude: { re: 0.1, im: 0.2 }, duration: 2e-8, ...port }),
    DRAGPulse: operations.dragPulse({ amplitude: 0.5, beta: 0.1, duration: 2e-8, sigma: 4e-9, ...port }),
    GaussPulse: operations.gaussPulse({ amplitude: 0.5, duration: 2e-8, ...port }),
    RampPulse: operations.rampPulse({ amplitude: 0.5, duration: 2e-8, ...port }),
    SoftSquarePulse: operations.softSquarePulse({ amplitude: 0.5, duration: 2e-8, ...port }),
    NumericalPulse: operations.numericalPulse({ samples: [0, { re: 0, im: 1 }], tSamples: [0, 1e-9], ...port }),
    VoltageOffset: operations.voltageOffset({ offsetPathI: 0.1, offsetPathQ: 0, ...port }),
    ShiftClockPhase: operations.shiftClockPhase({ phaseShift: 90, clock: 'q0.ro' }),
    SetClockPhase: operations.setClockPhase({ phase: 90, clock: 'q0.ro' }),
    ResetClockPhase: operations.resetClockPhase({ clock: 'q0.ro' }),
    SetClockFrequency: operations.setClockFrequency({ clock: 'q0.ro', frequency: 7e9 }),
    ReadClockPhase: operations.readClockPhase({ clock: 'q0.ro', reading: 'a' }),
    ShiftClockPhaseByReadings: operations.shiftClockPhaseByReadings({ clock: 'q0.ro', phaseShift: 1, readings: { a: 2 } }),
    SetClockPhaseByReadings: operations.setClockPhaseByReadings({ clock: 'q0.ro', phase: 1, readings: { a: 2 } }),
    StretchDelay: operations.stretchDelay({ duration: 1e-9, stretches: { a: 1 } }),
    Synchronize: operations.synchronize(),
    IQIntegration: operations.iqIntegration({ duration: 1e-6, acqLabel: 'iq', ...port }),
    ThresholdedIQIntegration: operations.thresholdedIqIntegration({ duration: 1e-6, acqLabel: 'th', ...port }),
    Trace: operations.trace({ duration: 1e-6, acqLabel: 'trace', ...port }),
    TriggerCount: operations.triggerCount({ duration: 1e-6, acqLabel: 'count', ...port }),
    TriggerCountDistribution: operations.triggerCountDistribution({ duration: 1e-6, acqLabel: 'dist', ...port }),
    ThresholdedTriggerCount: operations.thresholdedTriggerCount({ duration: 1e-6, threshold: 2, acqLabel: 'many', ...port }),
    Timetag: operations.timetag({ duration: 1e-6, acqLabel: 'tag', ...digital }),
    TimetagTrace: operations.timetagTrace({ duration: 1e-6, acqLabel: 'tags', ...digital }),
    MarkerPulse: operations.markerPulse({ duration: 1e-6, ...digital }),
    Timestamp: operations.timestamp(digital),
    LoopOperation: operations.loopOperation({ body: pulse, repetitions: 3, strategy: 'realtime' }),
    SteppedOperation: operations.loopOperation({ body: stepped, repetitions: 2 }),
    ConditionalOperation: operations.conditionalOperation({
      body: pulse,
      feedbackTriggerLabel: 'm0',
      otherFeedbackTriggerLabels: ['m1'],
      feedbackTriggerOperator: 'and',
    }),
    Schedule: new ScheduleBuilder({ name: 'inner' }).add(pulse).build(),
  };
}

/** Checks that a call is refused as invalid input, with a message that has a text in it. */
function assertInvalid(call: () => unknown, text: string) {
  assert.throws(call, (error) => {
    assert.ok(error instanceof RfqontrolError, String(error));
    assert.equal(error.kind, 'invalid input');
    assert.ok(error.message.includes(text), `${error.message} has no ${text}`);
    return true;
  });
}

test('a schedule built in code is the one read from JSON', () => {
  const fields = JSON.parse(Schedule.fromFile(getDataPath('gates.json')).toJson());

  const built = new ScheduleBuilder({ name: fields.name, repetitions: fields.repetitions });
  built.add(operations.reset({ qubits: ['q0'] }));
  built.add(operations.h({ qubits: ['q0'] }));
  built.add(operations.rz({ theta: 90, qubit: 'q0' }));
  built.add(operations.x90({ qubit: 'q0' }));
  built.add(operations.measure({ qubits: ['q0'], acqLabel: 'q0' }));

  assert.deepEqual(JSON.parse(built.build().toJson()), fields);
  assert.equal(built.length, 5);
});

test('operations are placed against each other', async () => {
  const builder = new ScheduleBuilder({ name: 'placed', repetitions: 2, clocks: { 'q0.01': 5.1e9 } });
  builder.add(makePulse(), { label: 'first' });
  builder.add(makePulse(), { refOp: 'first', refPt: 'start', refPtNew: 'center', relTime: 100e-9 });
  builder.add(makePulse(), { timingConstraints: [{ refSchedulable: 'first', relTime: 1e-6 }] });

  const timed = JSON.parse((await compileToDevice(builder.build(), DEVICE)).toJson());

  const times = timed.operations.map((operation: { time: number }) => Math.round(operation.time * 1e9));
  assert.deepEqual(times, [0, 90, 1020]);
  assert.equal(timed.repetitions, 2);
});

test('every operation is one a builder takes', () => {
  const every = makeEveryOperation();
  const builder = new ScheduleBuilder({ duration: 1e-3 });

  for (const operation of Object.values(every)) {
    builder.add(operation);
  }

  const written = JSON.parse(builder.build().toJson()).operations;
  const names = written.map((operation: { name: string }) => operation.name);
  // A stepped operation steps in a loop, which is what holds it here.
  const expected = Object.keys(every).map((name) => (name === 'SteppedOperation' ? 'LoopOperation' : name));
  assert.deepEqual(names, expected);
});

test('a schedule runs on a cluster', async () => {
  const builder = new ScheduleBuilder({ name: 'run', repetitions: 4 });
  builder.add(operations.reset({ qubits: ['q0'] }));
  builder.add(operations.x({ qubit: 'q0' }));
  builder.add(operations.measure({ qubits: ['q0'], averageSegmentRepetitions: false }));
  const timed = await compileToDevice(builder.build(), DEVICE);
  const compiled = await compileTimedSchedule(timed, HARDWARE);
  using emulator = await startCluster();
  using cluster = await Cluster.connect(emulator.address);

  const results = await cluster.run(compiled.clusters.get('cluster0')!);

  assert.deepEqual([...results.keys()], ['0']);
  assert.equal(results.get('0')!.repetitions, 4);
  assert.equal(TimedSchedule.fromJson(timed.toJson()).toJson(), timed.toJson());
});

test('a program converted to a schedule compiles as the program does', async () => {
  const program = 'qubit q; bit c; reset q; x q; c = measure q;';

  const schedule = await convertToSchedule(program);
  const compiled = await compileTimedSchedule(await compileToDevice(schedule, DEVICE), HARDWARE);

  const direct = await compile(program, DEVICE, HARDWARE);
  assert.equal(compiled.clusters.get('cluster0')!.toJson(), direct.clusters.get('cluster0')!.toJson());
  assert.equal(Schedule.fromJson(schedule.toJson()).toJson(), schedule.toJson());
});

test('a program is converted with its inputs, its time step and its device', async () => {
  const stepped = 'input angle theta; qubit q; delay[25dt] q; rx(theta) q;';
  const timed = 'qubit q; delay[durationof({ x q; })] q;';

  const schedule = await convertToSchedule(stepped, { inputs: { theta: 0.5 }, timeStep: 4e-9 });

  assert.equal(schedule.toJson(), (await convertToSchedule('qubit q; delay[100ns] q; rx(0.5) q;')).toJson());
  assert.ok((await convertToSchedule(timed, { device: DEVICE })) instanceof Schedule);
  await assert.rejects(convertToSchedule(timed), /without the device/);
  await assert.rejects(convertToSchedule(stepped, { repeats: 2 } as never), /options has no 'repeats'/);
  await assert.rejects(convertToSchedule(stepped, { device: HARDWARE } as never), /device must be a DeviceConfig/);
});

test('a sweep is a loop unless loops are written out', async () => {
  const program = 'qubit q; for int i in [0:3] { delay[i * 20ns + 40ns] q; x q; }';

  const looped = await convertToSchedule(program);
  const written = await convertToSchedule(program, { loopStrategy: 'unrolled' });

  const names = JSON.parse(looped.toJson()).operations.map((operation: { name: string }) => operation.name);
  assert.deepEqual(names, ['LoopOperation']);
  assert.equal(JSON.parse(written.toJson()).operations.length, 8);
  assert.equal((await convertToSchedule(program, { loopStrategy: 'realtime' })).toJson(), looped.toJson());
  const stepped = await compile(program, DEVICE, HARDWARE);
  const unrolled = await compile(program, DEVICE, HARDWARE, { loopStrategy: 'unrolled' });
  assert.notEqual(unrolled.clusters.get('cluster0')!.toJson(), stepped.clusters.get('cluster0')!.toJson());
  await assert.rejects(
    convertToSchedule(program, { loopStrategy: 'rolled' } as never),
    /a loop strategy is one of realtime, unrolled, and not "rolled"/,
  );
});

test('a schedule is given its repetitions without changing it', async () => {
  const program = 'qubit q; x q;';
  const schedule = await convertToSchedule(program, { repetitions: 5 });

  const timed = await compileToDevice(schedule.withRepetitions(7), DEVICE);

  assert.equal(JSON.parse(schedule.toJson()).repetitions, 5);
  assert.equal(JSON.parse(timed.toJson()).repetitions, 7);
  assert.equal(JSON.parse((await convertToSchedule(program)).toJson()).repetitions, 1);
  assertInvalid(() => schedule.withRepetitions(0), 'repetitions');
  assertInvalid(() => schedule.withRepetitions(2.5), 'repetitions must be a whole number');
  await assert.rejects(convertToSchedule(program, { repetitions: 0 }), /repetitions/);
  await assert.rejects(convertToSchedule(program, { repetitions: '2' } as never), /a whole number/);
});

test('what the library refuses is invalid input', () => {
  const builder = new ScheduleBuilder();

  assertInvalid(() => operations.idlePulse({ duration: -1e-9 }), 'zero or more');
  assertInvalid(() => operations.cz({ control: 'q0', target: 'q0' }), "'q0' twice");
  assertInvalid(() => operations.measure({ qubits: [] }), 'no qubits');
  assertInvalid(() => operations.loopOperation({ body: makePulse(), repetitions: 0 }), 'at least once');
  assertInvalid(() => new ScheduleBuilder({ repetitions: 0 }), 'at least once');
  assertInvalid(() => builder.add(makePulse(), { refOp: 'later' }).build(), "'later'");
  assertInvalid(() => Schedule.fromJson('{"name": "test", "operations": [{"name": "X", "qubit": ""}]}'), 'empty name');
});

test('a wrong type, an unknown name and a choice that is none are invalid input', () => {
  const builder = new ScheduleBuilder();
  const loose = operations as unknown as Record<string, (options?: unknown) => Operation>;

  assertInvalid(() => loose['idlePulse']!({ duration: 'long' }), 'f64');
  assertInvalid(() => loose['x']!({ qubits: ['q0'] }), "no 'qubits'");
  assertInvalid(() => loose['x']!(), 'a plain object');
  assertInvalid(() => loose['timetag']!({ duration: 1e-6, port: 'p', acqLabel: 't', timeRef: 'begin' }), 'a time reference');
  assertInvalid(() => loose['loopOperation']!({ body: 'X q0', repetitions: 2 }), 'body must be a Operation');
  assertInvalid(() => loose['rxy']!({ theta: 90, phi: 0, qubit: 'q0', deviceOverrides: { amp180: [1] } }), "the override 'amp180'");
  assertInvalid(() => builder.add(makePulse(), { refPt: 'middle' as 'end' }), 'a reference point');
  assertInvalid(() => builder.add({ name: 'X', qubit: 'q0' } as unknown as Operation), 'operation must be a Operation');
  assert.equal(builder.length, 0);
});
