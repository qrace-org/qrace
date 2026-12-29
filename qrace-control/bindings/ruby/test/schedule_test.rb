# This code is part of qrace.
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.


require 'json'
require 'utils/two_qubits'

# Schedules built in code, mirroring tests/test_operations.py and test_schedule.py of the Python package.
class ScheduleTest < Minitest::Test
  Operations = Qrace::Control::Operations
  FIXTURES = File.expand_path('../../fixtures', __dir__)
  OVERRIDES = { amp180: 0.4 }.freeze
  DATA = File.expand_path('../../../crates/interface/rust/examples/data', __dir__)
  DEVICE = Qrace::Control::DeviceConfig.from_file("#{DATA}/device_config.yaml")
  HARDWARE = Qrace::Control::HardwareConfig.from_file("#{DATA}/hardware_config.json")

  def test_a_schedule_built_in_code_is_the_one_read_from_json
    read = Qrace::Control::Schedule.from_file("#{DATA}/gates.json")
    fields = JSON.parse(read.to_json)

    built = Qrace::Control::ScheduleBuilder.new(name: fields['name'], repetitions: fields['repetitions'])
    built.add(Operations.reset(qubits: ['q0']))
    built.add(Operations.h(qubits: ['q0']))
    built.add(Operations.rz(theta: 90, qubit: 'q0'))
    built.add(Operations.x90(qubit: 'q0'))
    built.add(Operations.measure(qubits: ['q0'], acq_label: 'q0'))

    assert_equal fields, JSON.parse(built.build.to_json)
  end

  def test_operations_are_placed_against_each_other
    builder = Qrace::Control::ScheduleBuilder.new(name: 'placed', repetitions: 2, clocks: { 'q0.01' => 5.1e9 })
    builder.add(pulse, label: 'first')
    builder.add(pulse, ref_op: 'first', ref_pt: :start, ref_pt_new: :center, rel_time: 100e-9)
    builder.add(pulse, timing_constraints: [Qrace::Control::TimingConstraint.new(ref_schedulable: 'first', rel_time: 1e-6)])

    timed = JSON.parse(Qrace::Control.compile_to_device(builder.build, DEVICE).to_json)

    assert_equal [0, 90, 1020], timed['operations'].map { |operation| (operation['time'] * 1e9).round }
  end

  def test_every_operation_has_the_arguments_of_the_python_wrapper
    { 'required' => build_required, 'full' => build_full }.each do |name, schedule|
      expected = Qrace::Control::Schedule.from_file("#{FIXTURES}/operations_#{name}.json")

      assert_equal expected.to_json, schedule.to_json, name
    end
  end

  def test_a_schedule_runs_on_a_cluster
    builder = Qrace::Control::ScheduleBuilder.new(name: 'run', repetitions: 4)
    builder.add(Operations.reset(qubits: ['q0']))
    builder.add(Operations.x(qubit: 'q0'))
    builder.add(Operations.measure(qubits: ['q0'], average_segment_repetitions: false))
    timed = Qrace::Control.compile_to_device(builder.build, DEVICE)
    instructions = Qrace::Control.compile_timed_schedule(timed, hardware: HARDWARE).clusters.fetch('cluster0')

    results = Emulator.start('qblox', '--port', '0', '--module', '2=qcm-rf', '--module', '4=qrm-rf') do |address|
      Qrace::Control::Cluster.connect(address) { |cluster| cluster.run(instructions) }
    end

    assert_equal 4, results.values.first.repetitions
    assert_equal timed.to_json, Qrace::Control::TimedSchedule.from_json(timed.to_json).to_json
  end

  def test_what_the_library_refuses_is_an_error
    builder = Qrace::Control::ScheduleBuilder.new
    refused = [
      -> { Operations.idle_pulse(duration: -1e-9) },
      -> { Operations.cz(control: 'q0', target: 'q0') },
      -> { Operations.measure(qubits: []) },
      -> { Operations.loop_operation(body: Operations.x(qubit: 'q0'), repetitions: 0) },
      -> { Qrace::Control::ScheduleBuilder.new(repetitions: 0) },
      -> { builder.add(pulse, ref_op: 'later').build },
    ]

    refused.each { |call| assert_equal :invalid_input, assert_raises(Qrace::Control::Error, &call).kind }
    assert_raises(ArgumentError) { builder.add(pulse, ref_pt: :middle) }
    assert_raises(ArgumentError) { Operations.x }
  end

  private

  def pulse = Operations.square_pulse(amplitude: 0.5, duration: 20e-9, port: 'q0:mw', clock: 'q0.01')

  # As build_required of bindings/python/tests/test_golden_schedules.py.
  def build_required
    builder = Qrace::Control::ScheduleBuilder.new
    bare = pulse_of(port: 'q0:mw')
    make_required(bare).each { |operation| builder.add(operation) }
    builder.add(Qrace::Control::ScheduleBuilder.new.add(bare).build)
    builder.build
  end

  def pulse_of(**) = Operations.square_pulse(amplitude: 0.5, duration: 2e-8, **)

  def make_required(bare)
    port = { port: 'q0:res', clock: 'q0.ro' }
    digital = { port: 'q0:switch' }
    mw = { port: 'q0:mw' }
    gates = %i[x y x90 y90 z z90 s s_dagger t t_dagger].map { |gate| Operations.public_send(gate, qubit: 'q0') }
    gates + [
      Operations.h(qubits: ['q0']),
      Operations.reset(qubits: %w[q0 q1]),
      Operations.cz(control: 'q0', target: 'q1'),
      Operations.cnot(control: 'q0', target: 'q1'),
      Operations.rxy(theta: 90, phi: 30, qubit: 'q0'),
      Operations.rz(theta: 90, qubit: 'q0'),
      Operations.measure(qubits: ['q0']),
      Operations.conditional_reset(qubit: 'q0'),
      Operations.idle_pulse(duration: 1e-9),
      bare,
      Operations.drag_pulse(amplitude: 0.5, beta: 0.1, duration: 2e-8, **port),
      Operations.gauss_pulse(amplitude: 0.5, duration: 2e-8, **mw),
      Operations.ramp_pulse(amplitude: 0.5, duration: 2e-8, **mw),
      Operations.soft_square_pulse(amplitude: 0.5, duration: 2e-8, **mw),
      Operations.numerical_pulse(samples: [0, 1i], t_samples: [0, 1e-9], **mw),
      Operations.voltage_offset(offset_path_i: 0.1, offset_path_q: 0.2, **mw),
      Operations.shift_clock_phase(phase_shift: 90, clock: 'q0.ro'),
      Operations.set_clock_phase(phase: 90, clock: 'q0.ro'),
      Operations.reset_clock_phase(clock: 'q0.ro'),
      Operations.set_clock_frequency(clock: 'q0.ro'),
      Operations.read_clock_phase(clock: 'q0.ro', reading: 'a'),
      Operations.shift_clock_phase_by_readings(clock: 'q0.ro', phase_shift: 1, readings: { a: 2 }),
      Operations.set_clock_phase_by_readings(clock: 'q0.ro', phase: 1, readings: { a: 2 }),
      Operations.stretch_delay(duration: 1e-9, stretches: { a: 2 }),
      Operations.synchronize,
      Operations.iq_integration(acq_label: 'iq', **port),
      Operations.thresholded_iq_integration(duration: 1e-6, acq_label: 'thresholded', **port),
      Operations.trace(duration: 1e-6, acq_label: 'trace', **port),
      Operations.trigger_count(duration: 1e-6, acq_label: 'count', **port),
      Operations.trigger_count_distribution(duration: 1e-6, acq_label: 'distribution', **port),
      Operations.thresholded_trigger_count(duration: 1e-6, threshold: 2, acq_label: 'many', **port),
      Operations.timetag(duration: 1e-6, acq_label: 'tag', **digital),
      Operations.timetag_trace(duration: 1e-6, acq_label: 'tags', **digital),
      Operations.marker_pulse(duration: 1e-6, **digital),
      Operations.timestamp(**digital),
      Operations.loop_operation(body: bare, repetitions: 3),
      Operations.loop_operation(body: Operations.stepped_operation(operation: bare, step: 0.05), repetitions: 2),
      Operations.conditional_operation(body: bare, feedback_trigger_label: 'm0'),
    ]
  end

  # As build_full of bindings/python/tests/test_golden_schedules.py.
  def build_full
    drive = { port: 'q0:mw', clock: 'q0.01', phase: 45 }
    both = Operations.square_pulse(amplitude: Complex(0.1, 0.2), duration: 2e-8, **drive)
    # Only the amplitude of a real pulse steps.
    real = Operations.square_pulse(amplitude: 0.1, duration: 2e-8, **drive)
    builder = Qrace::Control::ScheduleBuilder.new(name: 'every operation', repetitions: 2,
                                             clocks: { 'q0.01' => 5.1e9, 'q0.ro' => 7e9 }, duration: 1e-3)
    place(builder, both)
    make_full(both, real, drive).each { |operation| builder.add(operation) }
    builder.add(Qrace::Control::ScheduleBuilder.new(name: 'inner', repetitions: 2).add(both).build)
    builder.build
  end

  # Adds a pulse three times, with every argument that places one.
  def place(builder, operation)
    builder.add(operation, label: 'first')
    builder.add(operation, label: 'second', rel_time: 1e-7, ref_op: 'first', ref_pt: :start, ref_pt_new: :center)
    builder.add(operation, timing_constraints: [
                  Qrace::Control::TimingConstraint.new(rel_time: 2e-7, ref_schedulable: 'first', ref_pt: :center,
                                                  ref_pt_new: :end),
                ])
  end

  def make_full(both, real, drive)
    port = { port: 'q0:res', clock: 'q0.ro' }
    digital = { port: 'q0:switch', clock: 'q0.digital' }
    delays = { fine_start_delay: 1e-9, fine_end_delay: 2e-9 }
    analog = { amplitude: 0.7, duration: 4e-8, **drive }
    gates = %i[x y x90 y90 z z90 s s_dagger t t_dagger].map do |gate|
      Operations.public_send(gate, qubit: 'q0', device_overrides: OVERRIDES)
    end
    gates + [
      Operations.h(qubits: ['q0'], device_overrides: OVERRIDES),
      Operations.reset(qubits: %w[q0 q1], device_overrides: OVERRIDES),
      Operations.cz(control: 'q0', target: 'q1', device_overrides: OVERRIDES),
      Operations.cnot(control: 'q0', target: 'q1', device_overrides: OVERRIDES),
      Operations.rxy(theta: 90, phi: 30, qubit: 'q0', device_overrides: OVERRIDES),
      Operations.rz(theta: 90, qubit: 'q0', device_overrides: OVERRIDES),
      Operations.measure(qubits: %w[q0 q1], acq_label: 'measured', acq_protocol: 'ThresholdedIQIntegration',
                         average_segment_repetitions: false, feedback_trigger_label: 'm0',
                         device_overrides: { reset_clock_phase: false, acq_weight_type: 'SSB' }),
      Operations.conditional_reset(qubit: 'q0', acq_label: 'reset', average_segment_repetitions: false),
      Operations.idle_pulse(duration: 1e-9),
      both,
      Operations.drag_pulse(beta: 0.1, sigma: 4e-9, **analog),
      Operations.gauss_pulse(sigma: 4e-9, **analog),
      Operations.ramp_pulse(**analog),
      Operations.soft_square_pulse(**analog),
      Operations.numerical_pulse(samples: [0, 1i], t_samples: [0, 1e-9], amplitude: 0.7, interpolation: :cubic,
                                 **drive),
      Operations.voltage_offset(offset_path_i: 0.1, offset_path_q: 0.2, port: 'q0:mw', clock: 'q0.01'),
      Operations.shift_clock_phase(phase_shift: 90, clock: 'q0.ro'),
      Operations.set_clock_phase(phase: 90, clock: 'q0.ro'),
      Operations.reset_clock_phase(clock: 'q0.ro'),
      Operations.set_clock_frequency(clock: 'q0.ro', frequency: 7e9),
      Operations.read_clock_phase(clock: 'q0.ro', reading: 'a'),
      Operations.shift_clock_phase_by_readings(clock: 'q0.ro', phase_shift: 1, readings: { a: 2, b: 3 }),
      Operations.set_clock_phase_by_readings(clock: 'q0.ro', phase: 1, readings: { a: 2, b: 3 }),
      Operations.stretch_delay(duration: 1e-9, stretches: { a: 2, b: 3 }),
      Operations.synchronize,
      Operations.iq_integration(duration: 1e-6, acq_label: 'iq', weights_a: [0.5, 1.0], weights_b: [0.25, 0.75],
                                average_segment_repetitions: false, **port),
      Operations.thresholded_iq_integration(duration: 1e-6, acq_label: 'thresholded', acq_rotation: 30,
                                            acq_threshold: 0.5, average_segment_repetitions: false,
                                            feedback_trigger_label: 'm1', **port),
      Operations.trace(duration: 1e-6, acq_label: 'trace', **port),
      Operations.trigger_count(duration: 1e-6, acq_label: 'count', average_segment_repetitions: false, **port,
                               **delays),
      Operations.trigger_count_distribution(duration: 1e-6, acq_label: 'distribution', **port, **delays),
      Operations.thresholded_trigger_count(duration: 1e-6, threshold: 2, feedback_trigger_condition: :less_than,
                                           acq_label: 'many', average_segment_repetitions: false,
                                           feedback_trigger_label: 'm2', **port),
      Operations.timetag(duration: 1e-6, acq_label: 'tag', average_segment_repetitions: false, time_source: :last,
                         time_ref: :port, time_ref_port: 'q1:switch', **digital, **delays),
      Operations.timetag_trace(duration: 1e-6, acq_label: 'tags', time_ref: :port, time_ref_port: 'q1:switch',
                               **digital, **delays),
      Operations.marker_pulse(duration: 1e-6, **digital, **delays),
      Operations.timestamp(**digital),
      Operations.loop_operation(body: both, repetitions: 3, strategy: :unrolled),
      Operations.loop_operation(body: Operations.stepped_operation(operation: real, step: 0.05), repetitions: 2),
      Operations.conditional_operation(body: both, feedback_trigger_label: 'm0',
                                       other_feedback_trigger_labels: ['m1'], feedback_trigger_operator: :and),
    ]
  end

  def test_a_program_is_converted_to_a_schedule_that_runs_as_often_as_said
    program = "OPENQASM 3.0;\ninclude \"stdgates.inc\";\nqubit q;\nfor int i in [0:3] { delay[i * 20ns + 40ns] q; x q; }"

    converted = Qrace::Control.convert_to_schedule(program, repetitions: 7)
    unrolled = Qrace::Control.convert_to_schedule(program, repetitions: 7, loop_strategy: :unrolled)

    assert_equal 7, JSON.parse(converted.to_json)['repetitions']
    refute_equal converted.to_json, unrolled.to_json
    assert_equal 3, JSON.parse(converted.with_repetitions(3).to_json)['repetitions']
  end

  def test_a_program_is_inspected_without_converting_it
    summary = Qrace::Control.inspect_program("qubit[100] q;\ninclude \"mine.inc\";\ndefcal measure $3 -> bit { }",
                                        includes: { 'mine.inc' => 'creg e[4]; x $9;' })

    assert_equal [100], summary.qubit_registers.map(&:size)
    assert_equal ['e'], summary.bit_registers.map(&:name)
    assert_equal 9, summary.highest_hardware_qubit
    assert_equal [['$3']], summary.calibrations.map(&:qubits)
    assert_nil Qrace::Control.inspect_program('qubit q;').highest_hardware_qubit
  end
end
