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

import 'dart:convert';

import 'package:qrace_control/qrace_control.dart';

import 'utils/checks.dart';
import 'utils/emulator.dart';

const data = '../../crates/interface/rust/examples/data';
const fixtures = '../fixtures';
const overrides = {'amp180': 0.4};

final device = DeviceConfig.fromFile('$data/device_config.yaml');
final hardware = HardwareConfig.fromFile('$data/hardware_config.json');

Future<void> main() async {
  await test('A schedule built in code is the one read from JSON', () {
    final read = jsonDecode(Schedule.fromFile('$data/gates.json').toJson()) as Map<String, Object?>;

    final builder = ScheduleBuilder(name: read['name'] as String, repetitions: read['repetitions'] as int);
    builder.add(Operation.reset(qubits: ['q0']));
    builder.add(Operation.h(qubits: ['q0']));
    builder.add(Operation.rz(theta: 90, qubit: 'q0'));
    builder.add(Operation.x90(qubit: 'q0'));
    builder.add(Operation.measure(qubits: ['q0'], acqLabel: 'q0'));

    expect(jsonEncode(jsonDecode(builder.build().toJson())) == jsonEncode(read));
  });

  await test('Operations are placed against each other', () async {
    final builder = ScheduleBuilder(name: 'placed', repetitions: 2, clocks: {'q0.01': 5.1e9});
    builder.add(_makePulse(), label: 'first');
    builder.add(
      _makePulse(),
      refOp: 'first',
      refPt: ReferencePoint.start,
      refPtNew: ReferencePoint.center,
      relTime: 100e-9,
    );
    builder.add(
      _makePulse(),
      timingConstraints: [const TimingConstraint(refSchedulable: 'first', relTime: 1e-6)],
    );

    final timed = await compileToDevice(builder.build(), device);

    final starts = [
      for (final operation in _readOperations(timed.toJson())) ((operation['time'] as num) * 1e9).round(),
    ];
    expect(starts.join(' ') == '0 90 1020', starts);
  });

  await test('Every operation has the arguments of the Python wrapper', () {
    for (final (name, schedule) in [('required', _buildRequired()), ('full', _buildFull())]) {
      final expected = Schedule.fromFile('$fixtures/operations_$name.json');

      expect(schedule.toJson() == expected.toJson(), '$name: ${schedule.toJson()}');
    }
  });

  await test('A schedule runs on a cluster', () async {
    final builder = ScheduleBuilder(name: 'run', repetitions: 4);
    builder.add(Operation.reset(qubits: ['q0']));
    builder.add(Operation.x(qubit: 'q0'));
    builder.add(Operation.measure(qubits: ['q0'], averageSegmentRepetitions: false));
    final timed = await compileToDevice(builder.build(), device);
    final compiled = await compileTimedSchedule(timed, hardware: hardware);
    const arguments = ['qblox', '--port', '0', '--module', '2=qcm-rf', '--module', '4=qrm-rf'];

    await runWithEmulator(arguments, (address) async {
      final cluster = await Cluster.connect(address);
      final results = await cluster.run(compiled.clusters['cluster0']!);
      expect(results.values.first.repetitions == 4);
      await cluster.close();
    });

    expect(TimedSchedule.fromJson(timed.toJson()).toJson() == timed.toJson());
  });

  await test('What the library refuses is an exception', () async {
    final refused = <Object? Function()>[
      () => Operation.idlePulse(duration: -1e-9),
      () => Operation.cz(control: 'q0', target: 'q0'),
      () => Operation.measure(qubits: []),
      () => Operation.loop(body: Operation.x(qubit: 'q0'), repetitions: 0),
      () => ScheduleBuilder(repetitions: 0),
      () => (ScheduleBuilder()..add(_makePulse(), refOp: 'later')).build(),
    ];

    for (final call in refused) {
      final error = await getThrown<ControlException>(call);
      expect(error.kind == ErrorKind.invalidInput, error);
    }
  });

  await test('A program is converted to a schedule that runs as often as said', () async {
    const program =
        'OPENQASM 3.0;\ninclude "stdgates.inc";\nqubit q;\nfor int i in [0:3] { delay[i * 20ns + 40ns] q; x q; }';

    final converted = await convertToSchedule(program, repetitions: 7);
    final unrolled = await convertToSchedule(program, repetitions: 7, loopStrategy: LoopStrategy.unrolled);

    expect(converted.toJson().contains('"repetitions":7'));
    expect(converted.toJson() != unrolled.toJson());
    expect(converted.withRepetitions(3).toJson().contains('"repetitions":3'));
  });

  await test('A program is inspected without converting it', () async {
    final summary = await inspectProgram(
      'qubit[100] q;\ninclude "mine.inc";\ndefcal measure \$3 -> bit { }',
      includes: {'mine.inc': 'creg e[4]; x \$9;'},
    );

    expect(summary.qubitRegisters.single == (name: 'q', size: 100, isGlobal: true));
    expect(summary.bitRegisters.single == (name: 'e', size: 4, isGlobal: true));
    expect(summary.highestHardwareQubit == 9);
    final calibration = summary.calibrations.single;
    expect(calibration.name == 'measure' && calibration.hasResult && calibration.qubits.single == r'$3');
    expect((await inspectProgram('qubit q;')).highestHardwareQubit == null);
  });
}

Operation _makePulse() {
  return Operation.squarePulse(amplitude: 0.5, duration: 20e-9, port: 'q0:mw', clock: 'q0.01');
}

List<Map<String, Object?>> _readOperations(String json) {
  final fields = jsonDecode(json) as Map<String, Object?>;
  return (fields['operations'] as List<Object?>).cast();
}

/// As `build_required` of `bindings/python/tests/test_golden_schedules.py`.
Schedule _buildRequired() {
  final bare = Operation.squarePulse(amplitude: 0.5, duration: 2e-8, port: 'q0:mw');
  final inner = ScheduleBuilder()..add(bare);
  final builder = ScheduleBuilder();
  for (final operation in [..._makeRequired(bare), Operation.schedule(inner.build())]) {
    builder.add(operation);
  }
  return builder.build();
}

List<Operation> _makeRequired(Operation bare) {
  const port = 'q0:res';
  const clock = 'q0.ro';
  const mw = 'q0:mw';
  const digital = 'q0:switch';
  return [
    for (final gate in [Operation.x, Operation.y, Operation.x90, Operation.y90, Operation.z])
      gate(qubit: 'q0'),
    for (final gate in [Operation.z90, Operation.s, Operation.sDagger, Operation.t, Operation.tDagger])
      gate(qubit: 'q0'),
    Operation.h(qubits: ['q0']),
    Operation.reset(qubits: ['q0', 'q1']),
    Operation.cz(control: 'q0', target: 'q1'),
    Operation.cnot(control: 'q0', target: 'q1'),
    Operation.rxy(theta: 90, phi: 30, qubit: 'q0'),
    Operation.rz(theta: 90, qubit: 'q0'),
    Operation.measure(qubits: ['q0']),
    Operation.conditionalReset(qubit: 'q0'),
    Operation.idlePulse(duration: 1e-9),
    bare,
    Operation.dragPulse(amplitude: 0.5, beta: 0.1, duration: 2e-8, port: port, clock: clock),
    Operation.gaussPulse(amplitude: 0.5, duration: 2e-8, port: mw),
    Operation.rampPulse(amplitude: 0.5, duration: 2e-8, port: mw),
    Operation.softSquarePulse(amplitude: 0.5, duration: 2e-8, port: mw),
    Operation.numericalPulse(samples: [(i: 0, q: 0), (i: 0, q: 1)], tSamples: [0, 1e-9], port: mw),
    Operation.voltageOffset(offsetPathI: 0.1, offsetPathQ: 0.2, port: mw),
    Operation.shiftClockPhase(phaseShift: 90, clock: clock),
    Operation.setClockPhase(phase: 90, clock: clock),
    Operation.resetClockPhase(clock: clock),
    Operation.setClockFrequency(clock: clock),
    Operation.readClockPhase(clock: clock, reading: 'a'),
    Operation.shiftClockPhaseByReadings(clock: clock, phaseShift: 1, readings: {'a': 2}),
    Operation.setClockPhaseByReadings(clock: clock, phase: 1, readings: {'a': 2}),
    Operation.stretchDelay(duration: 1e-9, stretches: {'a': 2}),
    Operation.synchronize(),
    Operation.iqIntegration(port: port, clock: clock, acqLabel: 'iq'),
    Operation.thresholdedIqIntegration(port: port, clock: clock, duration: 1e-6, acqLabel: 'thresholded'),
    Operation.trace(duration: 1e-6, port: port, clock: clock, acqLabel: 'trace'),
    Operation.triggerCount(port: port, clock: clock, duration: 1e-6, acqLabel: 'count'),
    Operation.triggerCountDistribution(port: port, clock: clock, duration: 1e-6, acqLabel: 'distribution'),
    Operation.thresholdedTriggerCount(
      port: port,
      clock: clock,
      duration: 1e-6,
      threshold: 2,
      acqLabel: 'many',
    ),
    Operation.timetag(duration: 1e-6, port: digital, acqLabel: 'tag'),
    Operation.timetagTrace(duration: 1e-6, port: digital, acqLabel: 'tags'),
    Operation.markerPulse(duration: 1e-6, port: digital),
    Operation.timestamp(port: digital),
    Operation.loop(body: bare, repetitions: 3),
    Operation.loop(body: Operation.stepped(operation: bare, step: 0.05), repetitions: 2),
    Operation.conditional(body: bare, feedbackTriggerLabel: 'm0'),
  ];
}

/// As `build_full` of `bindings/python/tests/test_golden_schedules.py`.
Schedule _buildFull() {
  final both = _makeDrivePulse(0.1, 0.2);
  // Only the amplitude of a real pulse steps.
  final real = _makeDrivePulse(0.1, 0);
  final builder = ScheduleBuilder(
    name: 'every operation',
    repetitions: 2,
    clocks: {'q0.01': 5.1e9, 'q0.ro': 7e9},
    duration: 1e-3,
  );
  _placePulses(builder, both);
  final inner = ScheduleBuilder(name: 'inner', repetitions: 2)..add(both);
  for (final operation in [..._makeFull(both, real), Operation.schedule(inner.build())]) {
    builder.add(operation);
  }
  return builder.build();
}

Operation _makeDrivePulse(double amplitude, double amplitudeQ) => Operation.squarePulse(
  amplitude: amplitude,
  amplitudeQ: amplitudeQ,
  duration: 2e-8,
  port: 'q0:mw',
  clock: 'q0.01',
  phase: 45,
);

/// Adds a pulse three times, with every argument that places one.
void _placePulses(ScheduleBuilder builder, Operation operation) {
  builder.add(operation, label: 'first');
  builder.add(
    operation,
    label: 'second',
    relTime: 1e-7,
    refOp: 'first',
    refPt: ReferencePoint.start,
    refPtNew: ReferencePoint.center,
  );
  builder.add(
    operation,
    timingConstraints: [
      const TimingConstraint(
        relTime: 2e-7,
        refSchedulable: 'first',
        refPt: ReferencePoint.center,
        refPtNew: ReferencePoint.end,
      ),
    ],
  );
}

List<Operation> _makeFull(Operation both, Operation real) {
  const port = 'q0:res';
  const clock = 'q0.ro';
  const mw = 'q0:mw';
  const drive = 'q0.01';
  const digital = 'q0:switch';
  const marker = 'q0.digital';
  return [
    for (final gate in [Operation.x, Operation.y, Operation.x90, Operation.y90, Operation.z])
      gate(qubit: 'q0', deviceOverrides: overrides),
    for (final gate in [Operation.z90, Operation.s, Operation.sDagger, Operation.t, Operation.tDagger])
      gate(qubit: 'q0', deviceOverrides: overrides),
    Operation.h(qubits: ['q0'], deviceOverrides: overrides),
    Operation.reset(qubits: ['q0', 'q1'], deviceOverrides: overrides),
    Operation.cz(control: 'q0', target: 'q1', deviceOverrides: overrides),
    Operation.cnot(control: 'q0', target: 'q1', deviceOverrides: overrides),
    Operation.rxy(theta: 90, phi: 30, qubit: 'q0', deviceOverrides: overrides),
    Operation.rz(theta: 90, qubit: 'q0', deviceOverrides: overrides),
    Operation.measure(
      qubits: ['q0', 'q1'],
      acqLabel: 'measured',
      acqProtocol: 'ThresholdedIQIntegration',
      averageSegmentRepetitions: false,
      feedbackTriggerLabel: 'm0',
      deviceOverrides: {'reset_clock_phase': false, 'acq_weight_type': 'SSB'},
    ),
    Operation.conditionalReset(qubit: 'q0', acqLabel: 'reset', averageSegmentRepetitions: false),
    Operation.idlePulse(duration: 1e-9),
    both,
    Operation.dragPulse(
      amplitude: 0.7,
      beta: 0.1,
      duration: 4e-8,
      port: mw,
      clock: drive,
      sigma: 4e-9,
      phase: 45,
    ),
    Operation.gaussPulse(amplitude: 0.7, duration: 4e-8, port: mw, clock: drive, sigma: 4e-9, phase: 45),
    Operation.rampPulse(amplitude: 0.7, duration: 4e-8, port: mw, clock: drive, phase: 45),
    Operation.softSquarePulse(amplitude: 0.7, duration: 4e-8, port: mw, clock: drive, phase: 45),
    Operation.numericalPulse(
      samples: [(i: 0, q: 0), (i: 0, q: 1)],
      tSamples: [0, 1e-9],
      port: mw,
      clock: drive,
      amplitude: (i: 0.7, q: 0),
      interpolation: Interpolation.cubic,
      phase: 45,
    ),
    Operation.voltageOffset(offsetPathI: 0.1, offsetPathQ: 0.2, port: mw, clock: drive),
    Operation.shiftClockPhase(phaseShift: 90, clock: clock),
    Operation.setClockPhase(phase: 90, clock: clock),
    Operation.resetClockPhase(clock: clock),
    Operation.setClockFrequency(clock: clock, frequency: 7e9),
    Operation.readClockPhase(clock: clock, reading: 'a'),
    Operation.shiftClockPhaseByReadings(clock: clock, phaseShift: 1, readings: {'a': 2, 'b': 3}),
    Operation.setClockPhaseByReadings(clock: clock, phase: 1, readings: {'a': 2, 'b': 3}),
    Operation.stretchDelay(duration: 1e-9, stretches: {'a': 2, 'b': 3}),
    Operation.synchronize(),
    Operation.iqIntegration(
      port: port,
      clock: clock,
      duration: 1e-6,
      acqLabel: 'iq',
      weightsA: [0.5, 1],
      weightsB: [0.25, 0.75],
      averageSegmentRepetitions: false,
    ),
    Operation.thresholdedIqIntegration(
      port: port,
      clock: clock,
      duration: 1e-6,
      acqLabel: 'thresholded',
      acqRotation: 30,
      acqThreshold: 0.5,
      averageSegmentRepetitions: false,
      feedbackTriggerLabel: 'm1',
    ),
    Operation.trace(duration: 1e-6, port: port, clock: clock, acqLabel: 'trace'),
    Operation.triggerCount(
      port: port,
      clock: clock,
      duration: 1e-6,
      acqLabel: 'count',
      averageSegmentRepetitions: false,
      fineStartDelay: 1e-9,
      fineEndDelay: 2e-9,
    ),
    Operation.triggerCountDistribution(
      port: port,
      clock: clock,
      duration: 1e-6,
      acqLabel: 'distribution',
      fineStartDelay: 1e-9,
      fineEndDelay: 2e-9,
    ),
    Operation.thresholdedTriggerCount(
      port: port,
      clock: clock,
      duration: 1e-6,
      threshold: 2,
      feedbackTriggerCondition: TriggerCondition.lessThan,
      acqLabel: 'many',
      averageSegmentRepetitions: false,
      feedbackTriggerLabel: 'm2',
    ),
    Operation.timetag(
      duration: 1e-6,
      port: digital,
      clock: marker,
      acqLabel: 'tag',
      averageSegmentRepetitions: false,
      timeSource: TimeSource.last,
      timeRef: TimeRef.port,
      timeRefPort: 'q1:switch',
      fineStartDelay: 1e-9,
      fineEndDelay: 2e-9,
    ),
    Operation.timetagTrace(
      duration: 1e-6,
      port: digital,
      clock: marker,
      acqLabel: 'tags',
      timeRef: TimeRef.port,
      timeRefPort: 'q1:switch',
      fineStartDelay: 1e-9,
      fineEndDelay: 2e-9,
    ),
    Operation.markerPulse(
      duration: 1e-6,
      port: digital,
      clock: marker,
      fineStartDelay: 1e-9,
      fineEndDelay: 2e-9,
    ),
    Operation.timestamp(port: digital, clock: marker),
    Operation.loop(body: both, repetitions: 3, strategy: LoopStrategy.unrolled),
    Operation.loop(body: Operation.stepped(operation: real, step: 0.05), repetitions: 2),
    Operation.conditional(
      body: both,
      feedbackTriggerLabel: 'm0',
      otherFeedbackTriggerLabels: ['m1'],
      feedbackTriggerOperator: TriggerOperator.and,
    ),
  ];
}
