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

module Qrace::Control
  # The operations of a schedule: gates, pulse-level operations and control flow, which a ScheduleBuilder places.
  #
  # Each is checked as it is made. Durations are in seconds, angles and phases in degrees, frequencies in hertz, and
  # amplitudes fractions of the output's full scale. A `clock` left out is that of the operation. `device_overrides`
  # replace values of the device configuration for one gate, as `{ amp180: 0.2 }`.
  #
  # Where an operation takes a `body`, it is another operation or a Schedule.
  module Operations
    class << self
      def x(qubit:, device_overrides: {}) = gate(:x, [qubit], device_overrides)
      def y(qubit:, device_overrides: {}) = gate(:y, [qubit], device_overrides)
      def x90(qubit:, device_overrides: {}) = gate(:x90, [qubit], device_overrides)
      def y90(qubit:, device_overrides: {}) = gate(:y90, [qubit], device_overrides)
      def z(qubit:, device_overrides: {}) = gate(:z, [qubit], device_overrides)
      def z90(qubit:, device_overrides: {}) = gate(:z90, [qubit], device_overrides)
      def s(qubit:, device_overrides: {}) = gate(:s, [qubit], device_overrides)
      def s_dagger(qubit:, device_overrides: {}) = gate(:s_dagger, [qubit], device_overrides)
      def t(qubit:, device_overrides: {}) = gate(:t, [qubit], device_overrides)
      def t_dagger(qubit:, device_overrides: {}) = gate(:t_dagger, [qubit], device_overrides)
      def h(qubits:, device_overrides: {}) = gate(:h, qubits, device_overrides)
      def reset(qubits:, device_overrides: {}) = gate(:reset, qubits, device_overrides)
      def cz(control:, target:, device_overrides: {}) = gate(:cz, [control, target], device_overrides)
      def cnot(control:, target:, device_overrides: {}) = gate(:cnot, [control, target], device_overrides)

      def rxy(theta:, phi:, qubit:, device_overrides: {})
        QraceControlLayer.operation_rxy(theta, phi, qubit, make_overrides(device_overrides))
      end

      def rz(theta:, qubit:, device_overrides: {})
        QraceControlLayer.operation_rz(theta, qubit, make_overrides(device_overrides))
      end

      def measure(qubits:, acq_label: nil, acq_protocol: nil, average_segment_repetitions: true,
                  feedback_trigger_label: nil, device_overrides: {})
        QraceControlLayer.operation_measure(
          qubits, acq_label, acq_protocol, average_segment_repetitions, feedback_trigger_label,
          make_overrides(device_overrides)
        )
      end

      def conditional_reset(qubit:, acq_label: nil, average_segment_repetitions: true)
        QraceControlLayer.operation_conditional_reset(qubit, acq_label, average_segment_repetitions)
      end

      def idle_pulse(duration:) = QraceControlLayer.operation_idle_pulse(duration)

      def square_pulse(amplitude:, duration:, port:, clock: nil, phase: 0)
        QraceControlLayer.operation_square_pulse(make_complex(amplitude), duration, port, clock, phase)
      end

      def drag_pulse(amplitude:, beta:, duration:, port:, clock:, sigma: nil, phase: 0)
        QraceControlLayer.operation_drag_pulse(amplitude, beta, duration, port, clock, sigma, phase)
      end

      def gauss_pulse(amplitude:, duration:, port:, clock: nil, sigma: nil, phase: 0)
        QraceControlLayer.operation_gauss_pulse(amplitude, duration, port, clock, sigma, phase)
      end

      def ramp_pulse(amplitude:, duration:, port:, clock: nil, phase: 0)
        QraceControlLayer.operation_ramp_pulse(amplitude, duration, port, clock, phase)
      end

      def soft_square_pulse(amplitude:, duration:, port:, clock: nil, phase: 0)
        QraceControlLayer.operation_soft_square_pulse(amplitude, duration, port, clock, phase)
      end

      def numerical_pulse(samples:, t_samples:, port:, clock: nil, amplitude: 1, interpolation: :linear, phase: 0)
        QraceControlLayer.operation_numerical_pulse(
          samples.map { |sample| make_complex(sample) }, t_samples, port, clock, make_complex(amplitude),
          get_number(:INTERPOLATION, interpolation, 'interpolation'), phase
        )
      end

      def voltage_offset(offset_path_i:, offset_path_q:, port:, clock: nil)
        QraceControlLayer.operation_voltage_offset(offset_path_i, offset_path_q, port, clock)
      end

      def shift_clock_phase(phase_shift:, clock:) = QraceControlLayer.operation_shift_clock_phase(phase_shift, clock)

      def set_clock_phase(phase:, clock:) = QraceControlLayer.operation_set_clock_phase(phase, clock)

      def reset_clock_phase(clock:) = QraceControlLayer.operation_reset_clock_phase(clock)

      def set_clock_frequency(clock:, frequency: nil) = QraceControlLayer.operation_set_clock_frequency(clock, frequency)

      def read_clock_phase(clock:, reading:) = QraceControlLayer.operation_read_clock_phase(clock, reading)

      def shift_clock_phase_by_readings(clock:, phase_shift:, readings:)
        QraceControlLayer.operation_shift_clock_phase_by_readings(
          phase_shift, clock, make_names(readings), readings.values
        )
      end

      def set_clock_phase_by_readings(clock:, phase:, readings:)
        QraceControlLayer.operation_set_clock_phase_by_readings(phase, clock, make_names(readings), readings.values)
      end

      def stretch_delay(duration:, stretches:)
        QraceControlLayer.operation_stretch_delay(duration, make_names(stretches), stretches.values)
      end

      def synchronize = QraceControlLayer.operation_synchronize

      def iq_integration(port:, clock:, acq_label:, duration: nil, weights_a: nil, weights_b: nil,
                         average_segment_repetitions: true)
        QraceControlLayer.operation_iq_integration(
          port, clock, duration, acq_label, weights_a || [], weights_b || [], average_segment_repetitions
        )
      end

      def thresholded_iq_integration(port:, clock:, duration:, acq_label:, acq_rotation: 0, acq_threshold: 0,
                                     average_segment_repetitions: true, feedback_trigger_label: nil)
        QraceControlLayer.operation_thresholded_iq_integration(
          port, clock, duration, acq_label, acq_rotation, acq_threshold, average_segment_repetitions,
          feedback_trigger_label
        )
      end

      def trace(duration:, port:, clock:, acq_label:) = QraceControlLayer.operation_trace(duration, port, clock, acq_label)

      def trigger_count(port:, clock:, duration:, acq_label:, average_segment_repetitions: true, fine_start_delay: 0,
                        fine_end_delay: 0)
        QraceControlLayer.operation_trigger_count(
          port, clock, duration, acq_label, average_segment_repetitions, fine_start_delay, fine_end_delay
        )
      end

      def trigger_count_distribution(port:, clock:, duration:, acq_label:, fine_start_delay: 0, fine_end_delay: 0)
        QraceControlLayer.operation_trigger_count_distribution(
          port, clock, duration, acq_label, fine_start_delay, fine_end_delay
        )
      end

      def thresholded_trigger_count(port:, clock:, duration:, threshold:, acq_label:,
                                    feedback_trigger_condition: :greater_than_equal_to,
                                    average_segment_repetitions: true, feedback_trigger_label: nil)
        QraceControlLayer.operation_thresholded_trigger_count(
          port, clock, duration, threshold,
          get_number(:TRIGGER_CONDITION, feedback_trigger_condition, 'feedback_trigger_condition'), acq_label,
          average_segment_repetitions, feedback_trigger_label
        )
      end

      def timetag(duration:, port:, acq_label:, clock: nil, average_segment_repetitions: true, time_source: :first,
                  time_ref: :start, time_ref_port: nil, fine_start_delay: 0, fine_end_delay: 0)
        QraceControlLayer.operation_timetag(
          duration, port, clock, acq_label, average_segment_repetitions,
          get_number(:TIME_SOURCE, time_source, 'time_source'), get_number(:TIME_REF, time_ref, 'time_ref'),
          time_ref_port, fine_start_delay, fine_end_delay
        )
      end

      def timetag_trace(duration:, port:, acq_label:, clock: nil, time_ref: :start, time_ref_port: nil,
                        fine_start_delay: 0, fine_end_delay: 0)
        QraceControlLayer.operation_timetag_trace(
          duration, port, clock, acq_label, get_number(:TIME_REF, time_ref, 'time_ref'), time_ref_port,
          fine_start_delay, fine_end_delay
        )
      end

      def marker_pulse(duration:, port:, clock: nil, fine_start_delay: 0, fine_end_delay: 0)
        QraceControlLayer.operation_marker_pulse(duration, port, clock, fine_start_delay, fine_end_delay)
      end

      def timestamp(port:, clock: nil) = QraceControlLayer.operation_timestamp(port, clock)

      def loop_operation(body:, repetitions:, strategy: nil)
        strategy = strategy ? get_number(:LOOP_STRATEGY, strategy, 'strategy') : 0
        QraceControlLayer.operation_loop(make_operation(body), repetitions, strategy)
      end

      def stepped_operation(operation:, step:) = QraceControlLayer.operation_stepped(operation, step)

      def conditional_operation(body:, feedback_trigger_label:, other_feedback_trigger_labels: [],
                                feedback_trigger_operator: :or)
        labels = [feedback_trigger_label, *other_feedback_trigger_labels]
        operator = get_number(:TRIGGER_OPERATOR, feedback_trigger_operator, 'feedback_trigger_operator')
        QraceControlLayer.operation_conditional(make_operation(body), labels, operator)
      end

      # Gives what a ScheduleBuilder or another operation takes: a Schedule is done as one operation.
      def make_operation(body) # :nodoc:
        body.is_a?(Schedule) ? QraceControlLayer.operation_schedule(body.handle) : body
      end

      private

      def gate(name, qubits, device_overrides)
        QraceControlLayer.operation_gate(name, qubits, make_overrides(device_overrides))
      end

      # The number C has for a choice of an enum that the layer takes as a number.
      def get_number(choices, choice, name)
        QraceControlLayer.get_number(QraceControlLayer.const_get(choices), choice, name)
      end

      def make_names(values) = values.keys.map(&:to_s)

      def make_complex(number)
        real, imaginary = Complex(number).rectangular
        QraceControlLayer::Complex.new(re: real, im: imaginary)
      end

      def make_overrides(device_overrides)
        device_overrides.map do |name, value|
          case value
          when true, false then QraceControlLayer::DeviceOverride.new(name: name.to_s, kind: kind(:flag), flag: value)
          when String then QraceControlLayer::DeviceOverride.new(name: name.to_s, kind: kind(:text), text: value)
          else QraceControlLayer::DeviceOverride.new(name: name.to_s, kind: kind(:number), number: value)
          end
        end
      end

      def kind(name) = QraceControlLayer::OVERRIDE_KIND.fetch(name)
    end
  end
end
