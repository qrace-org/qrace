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

/**
 * A schedule of every operation is the one Python builds, mirroring `test_golden_schedules.py` of
 * the Python package, which writes the fixtures.
 */

import assert from 'node:assert/strict';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

import { Schedule, ScheduleBuilder } from '@placeholder/rfqontrol';
import * as operations from '@placeholder/rfqontrol/operations';

const FIXTURES = fileURLToPath(new URL('../../fixtures/', import.meta.url));
const OVERRIDES = { amp180: 0.4 };
const ONE_QUBIT_GATES = ['x', 'y', 'x90', 'y90', 'z', 'z90', 's', 'sDagger', 't', 'tDagger'] as const;

/** Every operation, with only the arguments it requires. */
function buildRequired(): Schedule {
  const pulse = operations.squarePulse({ amplitude: 0.5, duration: 2e-8, port: 'q0:mw' });
  const port = { port: 'q0:res', clock: 'q0.ro' };
  const stepped = operations.steppedOperation({ operation: pulse, step: 0.05 });
  const all = [
    ...ONE_QUBIT_GATES.map((gate) => operations[gate]({ qubit: 'q0' })),
    operations.h({ qubits: ['q0'] }),
    operations.reset({ qubits: ['q0', 'q1'] }),
    operations.cz({ control: 'q0', target: 'q1' }),
    operations.cnot({ control: 'q0', target: 'q1' }),
    operations.rxy({ theta: 90, phi: 30, qubit: 'q0' }),
    operations.rz({ theta: 90, qubit: 'q0' }),
    operations.measure({ qubits: ['q0'] }),
    operations.conditionalReset({ qubit: 'q0' }),
    operations.idlePulse({ duration: 1e-9 }),
    pulse,
    operations.dragPulse({ amplitude: 0.5, beta: 0.1, duration: 2e-8, ...port }),
    operations.gaussPulse({ amplitude: 0.5, duration: 2e-8, port: 'q0:mw' }),
    operations.rampPulse({ amplitude: 0.5, duration: 2e-8, port: 'q0:mw' }),
    operations.softSquarePulse({ amplitude: 0.5, duration: 2e-8, port: 'q0:mw' }),
    operations.numericalPulse({ samples: [0, { re: 0, im: 1 }], tSamples: [0, 1e-9], port: 'q0:mw' }),
    operations.voltageOffset({ offsetPathI: 0.1, offsetPathQ: 0.2, port: 'q0:mw' }),
    operations.shiftClockPhase({ phaseShift: 90, clock: 'q0.ro' }),
    operations.setClockPhase({ phase: 90, clock: 'q0.ro' }),
    operations.resetClockPhase({ clock: 'q0.ro' }),
    operations.setClockFrequency({ clock: 'q0.ro' }),
    operations.readClockPhase({ clock: 'q0.ro', reading: 'a' }),
    operations.shiftClockPhaseByReadings({ clock: 'q0.ro', phaseShift: 1, readings: { a: 2 } }),
    operations.setClockPhaseByReadings({ clock: 'q0.ro', phase: 1, readings: { a: 2 } }),
    operations.stretchDelay({ duration: 1e-9, stretches: { a: 2 } }),
    operations.synchronize(),
    operations.iqIntegration({ acqLabel: 'iq', ...port }),
    operations.thresholdedIqIntegration({ duration: 1e-6, acqLabel: 'thresholded', ...port }),
    operations.trace({ duration: 1e-6, acqLabel: 'trace', ...port }),
    operations.triggerCount({ duration: 1e-6, acqLabel: 'count', ...port }),
    operations.triggerCountDistribution({ duration: 1e-6, acqLabel: 'distribution', ...port }),
    operations.thresholdedTriggerCount({ duration: 1e-6, threshold: 2, acqLabel: 'many', ...port }),
    operations.timetag({ duration: 1e-6, port: 'q0:switch', acqLabel: 'tag' }),
    operations.timetagTrace({ duration: 1e-6, port: 'q0:switch', acqLabel: 'tags' }),
    operations.markerPulse({ duration: 1e-6, port: 'q0:switch' }),
    operations.timestamp({ port: 'q0:switch' }),
    operations.loopOperation({ body: pulse, repetitions: 3 }),
    operations.loopOperation({ body: stepped, repetitions: 2 }),
    operations.conditionalOperation({ body: pulse, feedbackTriggerLabel: 'm0' }),
    new ScheduleBuilder().add(pulse).build(),
  ];
  const builder = new ScheduleBuilder();
  all.forEach((operation) => builder.add(operation));
  return builder.build();
}

/** Every operation, with every argument given, none its default. */
function buildFull(): Schedule {
  const complex = { re: 0.1, im: 0.2 };
  const pulse = operations.squarePulse({ amplitude: complex, duration: 2e-8, port: 'q0:mw', clock: 'q0.01', phase: 45 });
  // Only the amplitude of a real pulse steps.
  const real = operations.squarePulse({ amplitude: 0.1, duration: 2e-8, port: 'q0:mw', clock: 'q0.01', phase: 45 });
  const port = { port: 'q0:res', clock: 'q0.ro' };
  const digital = { port: 'q0:switch', clock: 'q0.digital' };
  const delays = { fineStartDelay: 1e-9, fineEndDelay: 2e-9 };
  const analog = { amplitude: 0.7, duration: 4e-8, port: 'q0:mw', clock: 'q0.01', phase: 45 };
  const all = [
    ...ONE_QUBIT_GATES.map((gate) => operations[gate]({ qubit: 'q0', deviceOverrides: OVERRIDES })),
    operations.h({ qubits: ['q0'], deviceOverrides: OVERRIDES }),
    operations.reset({ qubits: ['q0', 'q1'], deviceOverrides: OVERRIDES }),
    operations.cz({ control: 'q0', target: 'q1', deviceOverrides: OVERRIDES }),
    operations.cnot({ control: 'q0', target: 'q1', deviceOverrides: OVERRIDES }),
    operations.rxy({ theta: 90, phi: 30, qubit: 'q0', deviceOverrides: OVERRIDES }),
    operations.rz({ theta: 90, qubit: 'q0', deviceOverrides: OVERRIDES }),
    operations.measure({
      qubits: ['q0', 'q1'],
      acqLabel: 'measured',
      acqProtocol: 'ThresholdedIQIntegration',
      averageSegmentRepetitions: false,
      feedbackTriggerLabel: 'm0',
      deviceOverrides: { reset_clock_phase: false, acq_weight_type: 'SSB' },
    }),
    operations.conditionalReset({ qubit: 'q0', acqLabel: 'reset', averageSegmentRepetitions: false }),
    operations.idlePulse({ duration: 1e-9 }),
    pulse,
    operations.dragPulse({ beta: 0.1, sigma: 4e-9, ...analog }),
    operations.gaussPulse({ sigma: 4e-9, ...analog }),
    operations.rampPulse(analog),
    operations.softSquarePulse(analog),
    operations.numericalPulse({
      samples: [0, { re: 0, im: 1 }],
      tSamples: [0, 1e-9],
      port: 'q0:mw',
      clock: 'q0.01',
      amplitude: 0.7,
      interpolation: 'cubic',
      phase: 45,
    }),
    operations.voltageOffset({ offsetPathI: 0.1, offsetPathQ: 0.2, port: 'q0:mw', clock: 'q0.01' }),
    operations.shiftClockPhase({ phaseShift: 90, clock: 'q0.ro' }),
    operations.setClockPhase({ phase: 90, clock: 'q0.ro' }),
    operations.resetClockPhase({ clock: 'q0.ro' }),
    operations.setClockFrequency({ clock: 'q0.ro', frequency: 7e9 }),
    operations.readClockPhase({ clock: 'q0.ro', reading: 'a' }),
    operations.shiftClockPhaseByReadings({ clock: 'q0.ro', phaseShift: 1, readings: { a: 2, b: 3 } }),
    operations.setClockPhaseByReadings({ clock: 'q0.ro', phase: 1, readings: { a: 2, b: 3 } }),
    operations.stretchDelay({ duration: 1e-9, stretches: { a: 2, b: 3 } }),
    operations.synchronize(),
    operations.iqIntegration({
      duration: 1e-6,
      acqLabel: 'iq',
      weightsA: [0.5, 1.0],
      weightsB: [0.25, 0.75],
      averageSegmentRepetitions: false,
      ...port,
    }),
    operations.thresholdedIqIntegration({
      duration: 1e-6,
      acqLabel: 'thresholded',
      acqRotation: 30,
      acqThreshold: 0.5,
      averageSegmentRepetitions: false,
      feedbackTriggerLabel: 'm1',
      ...port,
    }),
    operations.trace({ duration: 1e-6, acqLabel: 'trace', ...port }),
    operations.triggerCount({
      duration: 1e-6,
      acqLabel: 'count',
      averageSegmentRepetitions: false,
      ...port,
      ...delays,
    }),
    operations.triggerCountDistribution({ duration: 1e-6, acqLabel: 'distribution', ...port, ...delays }),
    operations.thresholdedTriggerCount({
      duration: 1e-6,
      threshold: 2,
      feedbackTriggerCondition: 'less_than',
      acqLabel: 'many',
      averageSegmentRepetitions: false,
      feedbackTriggerLabel: 'm2',
      ...port,
    }),
    operations.timetag({
      duration: 1e-6,
      acqLabel: 'tag',
      averageSegmentRepetitions: false,
      timeSource: 'last',
      timeRef: 'port',
      timeRefPort: 'q1:switch',
      ...digital,
      ...delays,
    }),
    operations.timetagTrace({
      duration: 1e-6,
      acqLabel: 'tags',
      timeRef: 'port',
      timeRefPort: 'q1:switch',
      ...digital,
      ...delays,
    }),
    operations.markerPulse({ duration: 1e-6, ...digital, ...delays }),
    operations.timestamp(digital),
    operations.loopOperation({ body: pulse, repetitions: 3, strategy: 'unrolled' }),
    operations.loopOperation({
      body: operations.steppedOperation({ operation: real, step: 0.05 }),
      repetitions: 2,
    }),
    operations.conditionalOperation({
      body: pulse,
      feedbackTriggerLabel: 'm0',
      otherFeedbackTriggerLabels: ['m1'],
      feedbackTriggerOperator: 'and',
    }),
    new ScheduleBuilder({ name: 'inner', repetitions: 2 }).add(pulse).build(),
  ];
  const builder = new ScheduleBuilder({
    name: 'every operation',
    repetitions: 2,
    clocks: { 'q0.01': 5.1e9, 'q0.ro': 7e9 },
    duration: 1e-3,
  });
  builder.add(pulse, { label: 'first' });
  builder.add(pulse, { label: 'second', relTime: 1e-7, refOp: 'first', refPt: 'start', refPtNew: 'center' });
  builder.add(pulse, {
    timingConstraints: [{ relTime: 2e-7, refSchedulable: 'first', refPt: 'center', refPtNew: 'end' }],
  });
  all.forEach((operation) => builder.add(operation));
  return builder.build();
}

for (const [name, build] of [['operations_required', buildRequired], ['operations_full', buildFull]] as const) {
  test(`a schedule of every operation is the one in the fixture ${name}`, () => {
    const fixture = Schedule.fromFile(`${FIXTURES}${name}.json`);

    assert.equal(build().toJson(), fixture.toJson());
  });
}
