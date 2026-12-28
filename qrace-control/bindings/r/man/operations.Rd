% This code is part of rfqontrol.
%
% (C) Copyright Chalmers Next Labs 2026
%
% This code is licensed under the Apache License, Version 2.0. You may
% obtain a copy of this license in the LICENSE file in the root directory
% of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
%
% Any modifications or derivative works of this code must retain this
% copyright notice, and modified files need to carry a notice indicating
% that they have been altered from the originals.

\name{operations}
\alias{operations}
\alias{operation_x}
\alias{operation_y}
\alias{operation_x90}
\alias{operation_y90}
\alias{operation_z}
\alias{operation_z90}
\alias{operation_s}
\alias{operation_s_dagger}
\alias{operation_t}
\alias{operation_t_dagger}
\alias{operation_h}
\alias{operation_reset}
\alias{operation_cz}
\alias{operation_cnot}
\alias{operation_rxy}
\alias{operation_rz}
\alias{operation_measure}
\alias{operation_conditional_reset}
\alias{operation_idle_pulse}
\alias{operation_square_pulse}
\alias{operation_drag_pulse}
\alias{operation_gauss_pulse}
\alias{operation_ramp_pulse}
\alias{operation_soft_square_pulse}
\alias{operation_numerical_pulse}
\alias{operation_voltage_offset}
\alias{operation_shift_clock_phase}
\alias{operation_set_clock_phase}
\alias{operation_reset_clock_phase}
\alias{operation_set_clock_frequency}
\alias{operation_read_clock_phase}
\alias{operation_shift_clock_phase_by_readings}
\alias{operation_set_clock_phase_by_readings}
\alias{operation_stretch_delay}
\alias{operation_synchronize}
\alias{operation_iq_integration}
\alias{operation_thresholded_iq_integration}
\alias{operation_trace}
\alias{operation_trigger_count}
\alias{operation_trigger_count_distribution}
\alias{operation_thresholded_trigger_count}
\alias{operation_timetag}
\alias{operation_timetag_trace}
\alias{operation_marker_pulse}
\alias{operation_timestamp}
\alias{operation_loop}
\alias{operation_stepped}
\alias{operation_conditional}
\title{The operations of a schedule}
\description{
  Makes a gate, a pulse-level operation or a control flow for \code{\link{schedule_add}}. They are those of
  qblox-scheduler, with its names and units.
}
\usage{
operation_x(qubit, device_overrides = list())
operation_y(qubit, device_overrides = list())
operation_x90(qubit, device_overrides = list())
operation_y90(qubit, device_overrides = list())
operation_z(qubit, device_overrides = list())
operation_z90(qubit, device_overrides = list())
operation_s(qubit, device_overrides = list())
operation_s_dagger(qubit, device_overrides = list())
operation_t(qubit, device_overrides = list())
operation_t_dagger(qubit, device_overrides = list())
operation_h(qubits, device_overrides = list())
operation_reset(qubits, device_overrides = list())
operation_cz(control, target, device_overrides = list())
operation_cnot(control, target, device_overrides = list())
operation_rxy(theta, phi, qubit, device_overrides = list())
operation_rz(theta, qubit, device_overrides = list())
operation_measure(
  qubits,
  acq_label = NULL,
  acq_protocol = NULL,
  average_segment_repetitions = TRUE,
  feedback_trigger_label = NULL,
  device_overrides = list()
)
operation_conditional_reset(qubit, acq_label = NULL, average_segment_repetitions = TRUE)
operation_idle_pulse(duration)
operation_square_pulse(amplitude, duration, port, clock = NULL, phase = 0)
operation_drag_pulse(amplitude, beta, duration, port, clock, sigma = NULL, phase = 0)
operation_gauss_pulse(amplitude, duration, port, clock = NULL, sigma = NULL, phase = 0)
operation_ramp_pulse(amplitude, duration, port, clock = NULL, phase = 0)
operation_soft_square_pulse(amplitude, duration, port, clock = NULL, phase = 0)
operation_numerical_pulse(
  samples,
  t_samples,
  port,
  clock = NULL,
  amplitude = 1,
  interpolation = "linear",
  phase = 0
)
operation_voltage_offset(offset_path_i, offset_path_q, port, clock = NULL)
operation_shift_clock_phase(phase_shift, clock)
operation_set_clock_phase(phase, clock)
operation_reset_clock_phase(clock)
operation_set_clock_frequency(clock, frequency = NULL)
operation_read_clock_phase(clock, reading)
operation_shift_clock_phase_by_readings(clock, phase_shift, readings)
operation_set_clock_phase_by_readings(clock, phase, readings)
operation_stretch_delay(duration, stretches)
operation_synchronize()
operation_iq_integration(
  port,
  clock,
  acq_label,
  duration = NULL,
  weights_a = numeric(),
  weights_b = numeric(),
  average_segment_repetitions = TRUE
)
operation_thresholded_iq_integration(
  port,
  clock,
  duration,
  acq_label,
  acq_rotation = 0,
  acq_threshold = 0,
  average_segment_repetitions = TRUE,
  feedback_trigger_label = NULL
)
operation_trace(port, clock, duration, acq_label)
operation_trigger_count(
  port,
  clock,
  duration,
  acq_label,
  average_segment_repetitions = TRUE,
  fine_start_delay = 0,
  fine_end_delay = 0
)
operation_trigger_count_distribution(
  port,
  clock,
  duration,
  acq_label,
  fine_start_delay = 0,
  fine_end_delay = 0
)
operation_thresholded_trigger_count(
  port,
  clock,
  duration,
  threshold,
  acq_label,
  feedback_trigger_condition = "greater_than_equal_to",
  average_segment_repetitions = TRUE,
  feedback_trigger_label = NULL
)
operation_timetag(
  duration,
  port,
  acq_label,
  clock = NULL,
  average_segment_repetitions = TRUE,
  time_source = "first",
  time_ref = "start",
  time_ref_port = NULL,
  fine_start_delay = 0,
  fine_end_delay = 0
)
operation_timetag_trace(
  duration,
  port,
  acq_label,
  clock = NULL,
  time_ref = "start",
  time_ref_port = NULL,
  fine_start_delay = 0,
  fine_end_delay = 0
)
operation_marker_pulse(
  duration,
  port,
  clock = NULL,
  fine_start_delay = 0,
  fine_end_delay = 0
)
operation_timestamp(port, clock = NULL)
operation_loop(body, repetitions, strategy = NULL)
operation_stepped(operation, step)
operation_conditional(
  body,
  feedback_trigger_label,
  other_feedback_trigger_labels = character(),
  feedback_trigger_operator = "or"
)
}
\arguments{
  \item{qubit}{The name of a qubit, as \code{"q0"}.}
  \item{qubits}{The names of the qubits.}
  \item{control}{The name of the control qubit.}
  \item{target}{The name of the target qubit.}
  \item{device_overrides}{A list by name of the values that replace those of the device configuration for this one
    gate, as \code{list(amp180 = 0.4)}.}
  \item{theta}{The angle of the rotation, in degrees.}
  \item{phi}{The angle of the axis of the rotation, in degrees.}
  \item{acq_label}{The name its results come back by.}
  \item{acq_protocol}{How it is acquired, as the device configuration has it if left out.}
  \item{average_segment_repetitions}{Whether the repetitions are averaged.}
  \item{feedback_trigger_label}{The label by which what it measures can decide on later operations.}
  \item{duration}{In seconds.}
  \item{amplitude}{The amplitude, which may be complex for a square pulse or a numerical one.}
  \item{port}{The port it plays on or acquires from, as \code{"q0:mw"}.}
  \item{clock}{The clock it is played against, as \code{"q0.01"}.}
  \item{phase}{In degrees.}
  \item{beta}{How much of the derivative is added.}
  \item{sigma}{The width of the Gaussian, in seconds: an eighth of the duration if left out.}
  \item{samples}{The samples of the waveform, which may be complex.}
  \item{t_samples}{The time of each sample, in seconds.}
  \item{interpolation}{How it goes between the samples: \code{"linear"}, \code{"nearest"}, \code{"zero"},
    \code{"slinear"}, \code{"quadratic"} or \code{"cubic"}.}
  \item{offset_path_i}{The offset of path I.}
  \item{offset_path_q}{The offset of path Q.}
  \item{phase_shift}{In degrees.}
  \item{frequency}{In hertz.}
  \item{reading}{The name the phase is read into.}
  \item{readings}{A list by the name of a reading of the number it is multiplied by.}
  \item{stretches}{A list by the name of a stretch of the number it is multiplied by.}
  \item{weights_a}{The weights of the first path.}
  \item{weights_b}{The weights of the second path.}
  \item{acq_rotation}{The rotation before the threshold, in degrees.}
  \item{acq_threshold}{The threshold.}
  \item{fine_start_delay}{In seconds.}
  \item{fine_end_delay}{In seconds.}
  \item{threshold}{The number of triggers it compares with.}
  \item{feedback_trigger_condition}{\code{"less_than"} or \code{"greater_than_equal_to"}.}
  \item{time_source}{Which of the triggers is timed: \code{"first"}, \code{"second"} or \code{"last"}.}
  \item{time_ref}{What the time is counted from: \code{"start"}, \code{"end"}, \code{"first"}, \code{"timestamp"} or
    \code{"port"}.}
  \item{time_ref_port}{The port the time is counted from with \code{"port"}.}
  \item{body}{The operation, or the schedule, that is done.}
  \item{repetitions}{How many times.}
  \item{strategy}{\code{"realtime"} or \code{"unrolled"}: as the compiler chooses if left out.}
  \item{operation}{The operation that is stepped.}
  \item{step}{What is added to its value in each pass.}
  \item{other_feedback_trigger_labels}{More labels that the condition takes.}
  \item{feedback_trigger_operator}{How the labels are joined: \code{"or"}, \code{"nor"}, \code{"and"},
    \code{"nand"}, \code{"xor"} or \code{"xnor"}.}
}
\value{
  An operation.
}
