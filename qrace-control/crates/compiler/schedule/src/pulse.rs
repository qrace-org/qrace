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

//! Pulse-level operations: pulses, phase and frequency changes, and acquisitions.

use std::fmt;

use num_complex::Complex64;
use serde::{Deserialize, Serialize};

use crate::complex;
use crate::stepped::{get_loop_duration, get_stretch};
use crate::timed::TimedOperation;

/// The clock of a signal with no carrier.
pub const BASEBAND_CLOCK: &str = "cl0.baseband";
/// The clock of what is not modulated and not analog: the triggers on a digital input.
pub const DIGITAL_CLOCK: &str = "digital";
/// Seconds at the end of a `ConditionalOperation` in which nothing of it plays: the hardware
/// needs them to end the condition. qblox-scheduler's default `hardware_buffer_time`.
pub const HARDWARE_BUFFER_TIME: f64 = 4e-9;
/// Seconds from the end of an acquisition until every module of a cluster has its result: a
/// `ConditionalOperation` on it starts no sooner. qblox-scheduler's `TRIGGER_DELAY`.
pub const TRIGGER_DELAY: f64 = 364e-9;

/// One pulse-level operation, with the fields of qblox-scheduler's operation of the same name.
///
/// Durations are seconds, phases degrees, frequencies hertz, and amplitudes fractions of the
/// output's full scale.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "name", deny_unknown_fields)]
pub enum PulseOperation {
    /// Nothing, for a while.
    IdlePulse {
        duration: f64,
    },
    SquarePulse {
        #[serde(with = "complex")]
        amplitude: Complex64,
        duration: f64,
        port: String,
        #[serde(default = "get_baseband_clock")]
        clock: String,
        #[serde(default)]
        phase: f64,
    },
    /// A Gaussian with a derivative on the other quadrature.
    #[serde(rename = "DRAGPulse")]
    DragPulse {
        amplitude: f64,
        beta: f64,
        duration: f64,
        port: String,
        clock: String,
        /// Width of the Gaussian; an eighth of the duration if left out.
        #[serde(default)]
        sigma: Option<f64>,
        #[serde(default)]
        phase: f64,
    },
    GaussPulse {
        amplitude: f64,
        duration: f64,
        port: String,
        #[serde(default = "get_baseband_clock")]
        clock: String,
        #[serde(default)]
        sigma: Option<f64>,
        #[serde(default)]
        phase: f64,
    },
    /// A line from zero to the amplitude.
    RampPulse {
        amplitude: f64,
        duration: f64,
        port: String,
        #[serde(default = "get_baseband_clock")]
        clock: String,
        #[serde(default)]
        phase: f64,
    },
    /// A square with Hann-shaped edges.
    SoftSquarePulse {
        amplitude: f64,
        duration: f64,
        port: String,
        #[serde(default = "get_baseband_clock")]
        clock: String,
        #[serde(default)]
        phase: f64,
    },
    /// Samples given by the caller, interpolated onto the instrument's time grid.
    NumericalPulse {
        #[serde(with = "complex::list")]
        samples: Vec<Complex64>,
        /// The time of each sample, from the start of the pulse.
        t_samples: Vec<f64>,
        port: String,
        #[serde(default = "get_baseband_clock")]
        clock: String,
        #[serde(default = "get_unit_amplitude", with = "complex")]
        amplitude: Complex64,
        #[serde(default)]
        interpolation: Interpolation,
        #[serde(default)]
        phase: f64,
    },
    /// Sets a constant output level, which holds until it is set again.
    VoltageOffset {
        #[serde(rename = "offset_path_I")]
        offset_path_i: f64,
        #[serde(rename = "offset_path_Q")]
        offset_path_q: f64,
        port: String,
        #[serde(default = "get_baseband_clock")]
        clock: String,
    },
    ShiftClockPhase {
        phase_shift: f64,
        clock: String,
    },
    /// Sets the phase of a clock, in degrees, whatever it was shifted by before. The carrier
    /// runs on. Compiling for a device makes it the `ShiftClockPhase` that does so;
    /// qblox-scheduler has no such operation.
    SetClockPhase {
        phase: f64,
        clock: String,
    },
    ResetClockPhase {
        clock: String,
    },
    /// A frequency of `None` returns the clock to its own frequency.
    SetClockFrequency {
        clock: String,
        frequency: Option<f64>,
    },
    /// Integrates the input against weights, a square window unless given.
    #[serde(rename = "IQIntegration")]
    IqIntegration {
        port: String,
        clock: String,
        #[serde(default)]
        duration: Option<f64>,
        acq_label: String,
        /// Real weights for each path, between -1 and 1, spread evenly over the duration:
        /// one per nanosecond if no duration is given.
        #[serde(default)]
        weights_a: Option<Vec<f64>>,
        #[serde(default)]
        weights_b: Option<Vec<f64>>,
        #[serde(default = "get_true")]
        average_segment_repetitions: bool,
    },
    /// Integrates the input and compares the rotated result with a threshold.
    #[serde(rename = "ThresholdedIQIntegration")]
    ThresholdedIqIntegration {
        port: String,
        clock: String,
        duration: f64,
        acq_label: String,
        #[serde(default)]
        acq_rotation: f64,
        #[serde(default)]
        acq_threshold: f64,
        #[serde(default = "get_true")]
        average_segment_repetitions: bool,
        /// The name the result is sent under to the `ConditionalOperation` that follows.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        feedback_trigger_label: Option<String>,
    },
    /// Records the raw input.
    Trace {
        duration: f64,
        port: String,
        clock: String,
        acq_label: String,
    },
    /// Counts the triggers on an input.
    TriggerCount {
        port: String,
        clock: String,
        duration: f64,
        acq_label: String,
        #[serde(default = "get_true")]
        average_segment_repetitions: bool,
        /// Seconds the window opens later than the operation starts, finer than a nanosecond.
        #[serde(default, skip_serializing_if = "is_zero")]
        fine_start_delay: f64,
        #[serde(default, skip_serializing_if = "is_zero")]
        fine_end_delay: f64,
    },
    /// Counts the triggers on an input, and keeps how many repetitions had each count.
    TriggerCountDistribution {
        port: String,
        clock: String,
        duration: f64,
        acq_label: String,
        #[serde(default, skip_serializing_if = "is_zero")]
        fine_start_delay: f64,
        #[serde(default, skip_serializing_if = "is_zero")]
        fine_end_delay: f64,
    },
    /// Counts the triggers on an input and compares the count with a threshold.
    ThresholdedTriggerCount {
        port: String,
        clock: String,
        duration: f64,
        threshold: u32,
        /// What count is a 1.
        #[serde(default)]
        feedback_trigger_condition: TriggerCondition,
        acq_label: String,
        #[serde(default = "get_true")]
        average_segment_repetitions: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        feedback_trigger_label: Option<String>,
    },
    /// Operations that are played only if the last acquisition with the same
    /// `feedback_trigger_label` came to 1. If it came to 0, nothing is played for as long.
    /// This is the operation of a timed schedule: in a schedule it is a
    /// [`ConditionalOperation`](crate::ConditionalOperation), which has a body.
    ConditionalOperation {
        feedback_trigger_label: String,
        /// The labels of more results that it is played on, with the first.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        other_feedback_trigger_labels: Vec<String>,
        /// Which of the results came to 1 for it to be played.
        #[serde(default, skip_serializing_if = "TriggerOperator::is_or")]
        feedback_trigger_operator: TriggerOperator,
        /// Seconds, the [`HARDWARE_BUFFER_TIME`] at its end included.
        duration: f64,
        /// What is played, at times from the start of the schedule.
        operations: Vec<TimedOperation>,
    },
    /// Operations that the instrument does `repetitions` times, one pass after the other.
    /// This is the operation of a timed schedule: in a schedule it is a
    /// [`LoopOperation`](crate::LoopOperation), which has a body.
    LoopOperation {
        repetitions: u32,
        /// Seconds one pass lasts.
        pass_duration: f64,
        /// What the first pass does, at times from the start of the schedule.
        operations: Vec<TimedOperation>,
    },
    /// An operation of which a parameter steps from one pass of the loop it is in to the
    /// next: in pass `n`, counted from 0, it is the operation's own value plus `n` times
    /// `step`. The parameter is the amplitude of a pulse, the frequency of a
    /// `SetClockFrequency`, the `phase_shift` of a `ShiftClockPhase` or the duration of an
    /// `IdlePulse`; a delay that steps moves what is after it in the pass, and the pass lasts
    /// that much longer.
    SteppedOperation {
        step: f64,
        operation: Box<PulseOperation>,
    },
    /// Records the time of one trigger on an input.
    Timetag {
        duration: f64,
        port: String,
        #[serde(default = "get_digital_clock")]
        clock: String,
        acq_label: String,
        #[serde(default = "get_true")]
        average_segment_repetitions: bool,
        /// Which trigger of the window.
        #[serde(default)]
        time_source: TimeSource,
        /// What its time is counted from.
        #[serde(default)]
        time_ref: TimeRef,
        /// The port whose first trigger the time is counted from, with `time_ref: port`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        time_ref_port: Option<String>,
        #[serde(default, skip_serializing_if = "is_zero")]
        fine_start_delay: f64,
        #[serde(default, skip_serializing_if = "is_zero")]
        fine_end_delay: f64,
    },
    /// Holds a digital output high for a while.
    MarkerPulse {
        duration: f64,
        port: String,
        #[serde(default = "get_digital_clock")]
        clock: String,
        #[serde(default, skip_serializing_if = "is_zero")]
        fine_start_delay: f64,
        #[serde(default, skip_serializing_if = "is_zero")]
        fine_end_delay: f64,
    },
    /// Marks the instant that time tags with the `time_ref` `timestamp` are counted from.
    Timestamp {
        port: String,
        #[serde(default = "get_digital_clock")]
        clock: String,
    },
    /// Records the times of all the triggers on an input.
    TimetagTrace {
        duration: f64,
        port: String,
        #[serde(default = "get_digital_clock")]
        clock: String,
        acq_label: String,
        #[serde(default)]
        time_ref: TimeRef,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        time_ref_port: Option<String>,
        #[serde(default, skip_serializing_if = "is_zero")]
        fine_start_delay: f64,
        #[serde(default, skip_serializing_if = "is_zero")]
        fine_end_delay: f64,
    },
}

/// Which of the results a `ConditionalOperation` is on came to 1 for it to be played, as the
/// `set_cond` of a cluster has them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TriggerOperator {
    /// Any of them.
    #[default]
    Or,
    /// None of them.
    Nor,
    /// All of them.
    And,
    /// Not all of them.
    Nand,
    /// One of two, and not the other.
    Xor,
    /// Both of two, or neither.
    Xnor,
}

impl TriggerOperator {
    /// The operator that holds when this one does not.
    pub fn get_complement(self) -> Self {
        match self {
            Self::Or => Self::Nor,
            Self::Nor => Self::Or,
            Self::And => Self::Nand,
            Self::Nand => Self::And,
            Self::Xor => Self::Xnor,
            Self::Xnor => Self::Xor,
        }
    }

    pub fn is_or(&self) -> bool {
        *self == Self::Or
    }
}

/// The count of triggers that a thresholded count is 1 for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TriggerCondition {
    LessThan,
    #[default]
    GreaterThanEqualTo,
}

/// The trigger of a window whose time a time tag is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TimeSource {
    #[default]
    First,
    Second,
    Last,
}

/// What the time of a time tag is counted from.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TimeRef {
    /// The start of the window.
    #[default]
    Start,
    /// The end of the window.
    End,
    /// The first trigger of the window.
    First,
    /// The last `Timestamp` operation on the port.
    Timestamp,
    /// The first trigger on `time_ref_port`.
    Port,
}

/// How a numerical pulse's samples become samples on the instrument's grid.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Interpolation {
    #[default]
    Linear,
    Nearest,
    Zero,
    Slinear,
    Quadratic,
    Cubic,
}

impl fmt::Display for Interpolation {
    /// The name in a schedule.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Linear => "linear",
            Self::Nearest => "nearest",
            Self::Zero => "zero",
            Self::Slinear => "slinear",
            Self::Quadratic => "quadratic",
            Self::Cubic => "cubic",
        })
    }
}

/// The name of a number of an operation that is infinite or not a number, if it has one.
pub(crate) fn get_number_not_finite(operation: &PulseOperation) -> Option<&'static str> {
    if let PulseOperation::SteppedOperation { step, operation } = operation {
        if let Some(field) = get_number_not_finite(operation) {
            return Some(field);
        }
        return (!step.is_finite()).then_some("step");
    }
    for (name, is_finite) in get_finite_numbers(operation) {
        if !is_finite {
            return Some(name);
        }
    }
    None
}

/// The pulse of a waveform that has a sample for each nanosecond.
pub(crate) fn get_numerical_pulse(
    mut samples: Vec<Complex64>,
    port: String,
    clock: String,
) -> PulseOperation {
    // A numerical pulse is a line through its points: one more point, with the last value
    // again, keeps the last sample for its whole nanosecond.
    samples.extend(samples.last().copied());
    // Divided, not multiplied by 1e-9: 3 ns is then the number written 3e-9.
    let times = (0..samples.len()).map(|index| index as f64 / 1e9);
    PulseOperation::NumericalPulse {
        t_samples: times.collect(),
        samples,
        port,
        clock,
        amplitude: Complex64::new(1.0, 0.0),
        interpolation: Interpolation::Linear,
        phase: 0.0,
    }
}

/// What is wrong with the window of an operation that counts triggers, records their times or
/// holds a marker high, if anything is.
pub(crate) fn get_window_fault(operation: &PulseOperation) -> Option<String> {
    // `?` gives back `None` here for an operation that has no window.
    let (start, end) = get_fine_delays(operation)?;
    for (name, delay) in [("fine_start_delay", start), ("fine_end_delay", end)] {
        if delay < 0.0 {
            return Some(format!("has a '{name}' of {delay} s; it is zero or more"));
        }
    }
    get_time_ref_fault(operation)
}

/// Seconds an operation lasts. Zero for those that happen at an instant.
pub fn get_duration(operation: &PulseOperation) -> f64 {
    match operation {
        PulseOperation::IdlePulse { duration }
        | PulseOperation::SquarePulse { duration, .. }
        | PulseOperation::DragPulse { duration, .. }
        | PulseOperation::GaussPulse { duration, .. }
        | PulseOperation::RampPulse { duration, .. }
        | PulseOperation::SoftSquarePulse { duration, .. }
        | PulseOperation::ThresholdedIqIntegration { duration, .. }
        | PulseOperation::Trace { duration, .. }
        | PulseOperation::TriggerCount { duration, .. }
        | PulseOperation::TriggerCountDistribution { duration, .. }
        | PulseOperation::ThresholdedTriggerCount { duration, .. }
        | PulseOperation::Timetag { duration, .. }
        | PulseOperation::TimetagTrace { duration, .. }
        | PulseOperation::MarkerPulse { duration, .. }
        | PulseOperation::ConditionalOperation { duration, .. } => *duration,
        PulseOperation::LoopOperation {
            repetitions,
            pass_duration,
            operations,
        } => get_loop_duration(*pass_duration, get_stretch(operations), *repetitions),
        PulseOperation::SteppedOperation { operation, .. } => get_duration(operation),
        PulseOperation::NumericalPulse { t_samples, .. } => {
            match (t_samples.first(), t_samples.last()) {
                (Some(first), Some(last)) => last - first,
                _ => 0.0,
            }
        }
        PulseOperation::IqIntegration {
            duration,
            weights_a,
            ..
        } => match (duration, weights_a) {
            (Some(duration), _) => *duration,
            // A weight for each nanosecond.
            (None, Some(weights)) => weights.len() as f64 * 1e-9,
            (None, None) => 0.0,
        },
        PulseOperation::VoltageOffset { .. }
        | PulseOperation::ShiftClockPhase { .. }
        | PulseOperation::SetClockPhase { .. }
        | PulseOperation::ResetClockPhase { .. }
        | PulseOperation::Timestamp { .. }
        | PulseOperation::SetClockFrequency { .. } => 0.0,
    }
}

/// The port an operation plays on or acquires from, if it has one.
pub fn get_port(operation: &PulseOperation) -> Option<&str> {
    match operation {
        PulseOperation::SteppedOperation { operation, .. } => get_port(operation),
        PulseOperation::SquarePulse { port, .. }
        | PulseOperation::DragPulse { port, .. }
        | PulseOperation::GaussPulse { port, .. }
        | PulseOperation::RampPulse { port, .. }
        | PulseOperation::SoftSquarePulse { port, .. }
        | PulseOperation::NumericalPulse { port, .. }
        | PulseOperation::VoltageOffset { port, .. }
        | PulseOperation::IqIntegration { port, .. }
        | PulseOperation::ThresholdedIqIntegration { port, .. }
        | PulseOperation::Trace { port, .. }
        | PulseOperation::TriggerCount { port, .. }
        | PulseOperation::TriggerCountDistribution { port, .. }
        | PulseOperation::ThresholdedTriggerCount { port, .. }
        | PulseOperation::Timetag { port, .. }
        | PulseOperation::TimetagTrace { port, .. }
        | PulseOperation::Timestamp { port, .. }
        | PulseOperation::MarkerPulse { port, .. } => Some(port),
        PulseOperation::IdlePulse { .. }
        | PulseOperation::ShiftClockPhase { .. }
        | PulseOperation::SetClockPhase { .. }
        | PulseOperation::ResetClockPhase { .. }
        | PulseOperation::SetClockFrequency { .. }
        | PulseOperation::ConditionalOperation { .. }
        | PulseOperation::LoopOperation { .. } => None,
    }
}

/// The clock an operation is on, if it has one.
pub fn get_clock(operation: &PulseOperation) -> Option<&str> {
    match operation {
        PulseOperation::SteppedOperation { operation, .. } => get_clock(operation),
        PulseOperation::SquarePulse { clock, .. }
        | PulseOperation::DragPulse { clock, .. }
        | PulseOperation::GaussPulse { clock, .. }
        | PulseOperation::RampPulse { clock, .. }
        | PulseOperation::SoftSquarePulse { clock, .. }
        | PulseOperation::NumericalPulse { clock, .. }
        | PulseOperation::VoltageOffset { clock, .. }
        | PulseOperation::ShiftClockPhase { clock, .. }
        | PulseOperation::SetClockPhase { clock, .. }
        | PulseOperation::ResetClockPhase { clock }
        | PulseOperation::SetClockFrequency { clock, .. }
        | PulseOperation::IqIntegration { clock, .. }
        | PulseOperation::ThresholdedIqIntegration { clock, .. }
        | PulseOperation::Trace { clock, .. }
        | PulseOperation::TriggerCount { clock, .. }
        | PulseOperation::TriggerCountDistribution { clock, .. }
        | PulseOperation::ThresholdedTriggerCount { clock, .. }
        | PulseOperation::Timetag { clock, .. }
        | PulseOperation::TimetagTrace { clock, .. }
        | PulseOperation::Timestamp { clock, .. }
        | PulseOperation::MarkerPulse { clock, .. } => Some(clock),
        PulseOperation::IdlePulse { .. }
        | PulseOperation::ConditionalOperation { .. }
        | PulseOperation::LoopOperation { .. } => None,
    }
}

/// The label results of an acquisition are returned under, if the operation is one.
pub fn get_acq_label(operation: &PulseOperation) -> Option<&str> {
    match operation {
        PulseOperation::IqIntegration { acq_label, .. }
        | PulseOperation::ThresholdedIqIntegration { acq_label, .. }
        | PulseOperation::Trace { acq_label, .. }
        | PulseOperation::TriggerCount { acq_label, .. }
        | PulseOperation::TriggerCountDistribution { acq_label, .. }
        | PulseOperation::ThresholdedTriggerCount { acq_label, .. }
        | PulseOperation::Timetag { acq_label, .. }
        | PulseOperation::TimetagTrace { acq_label, .. } => Some(acq_label),
        _ => None,
    }
}

pub fn is_acquisition(operation: &PulseOperation) -> bool {
    get_acq_label(operation).is_some()
}

/// The name an acquisition sends its result under to a `ConditionalOperation`, if it does.
pub fn get_feedback_trigger_label(operation: &PulseOperation) -> Option<&str> {
    match operation {
        PulseOperation::ThresholdedIqIntegration {
            feedback_trigger_label,
            ..
        }
        | PulseOperation::ThresholdedTriggerCount {
            feedback_trigger_label,
            ..
        } => feedback_trigger_label.as_deref(),
        _ => None,
    }
}

/// Each number of an operation, by name, and whether it is finite. Those of a
/// `SteppedOperation` are not among them.
fn get_finite_numbers(operation: &PulseOperation) -> Vec<(&'static str, bool)> {
    let is_complex = |value: &Complex64| value.re.is_finite() && value.im.is_finite();
    let is_real = |value: &f64| value.is_finite();
    let is_optional = |value: &Option<f64>| value.is_none_or(f64::is_finite);
    // `flatten` goes through the values that are there, none if there is no list.
    let are_real = |values: &Option<Vec<f64>>| values.iter().flatten().all(is_real);
    match operation {
        PulseOperation::IdlePulse { duration }
        | PulseOperation::Trace { duration, .. }
        | PulseOperation::ThresholdedTriggerCount { duration, .. }
        | PulseOperation::ConditionalOperation { duration, .. } => {
            vec![("duration", is_real(duration))]
        }
        PulseOperation::LoopOperation { pass_duration, .. } => {
            vec![("pass_duration", is_real(pass_duration))]
        }
        PulseOperation::TriggerCount {
            duration,
            fine_start_delay,
            fine_end_delay,
            ..
        }
        | PulseOperation::TriggerCountDistribution {
            duration,
            fine_start_delay,
            fine_end_delay,
            ..
        }
        | PulseOperation::Timetag {
            duration,
            fine_start_delay,
            fine_end_delay,
            ..
        }
        | PulseOperation::TimetagTrace {
            duration,
            fine_start_delay,
            fine_end_delay,
            ..
        }
        | PulseOperation::MarkerPulse {
            duration,
            fine_start_delay,
            fine_end_delay,
            ..
        } => vec![
            ("duration", is_real(duration)),
            ("fine_start_delay", is_real(fine_start_delay)),
            ("fine_end_delay", is_real(fine_end_delay)),
        ],
        PulseOperation::SquarePulse {
            amplitude,
            duration,
            phase,
            ..
        } => vec![
            ("amplitude", is_complex(amplitude)),
            ("duration", is_real(duration)),
            ("phase", is_real(phase)),
        ],
        PulseOperation::DragPulse {
            amplitude,
            beta,
            duration,
            sigma,
            phase,
            ..
        } => vec![
            ("amplitude", is_real(amplitude)),
            ("beta", is_real(beta)),
            ("duration", is_real(duration)),
            ("sigma", is_optional(sigma)),
            ("phase", is_real(phase)),
        ],
        PulseOperation::GaussPulse {
            amplitude,
            duration,
            sigma,
            phase,
            ..
        } => vec![
            ("amplitude", is_real(amplitude)),
            ("duration", is_real(duration)),
            ("sigma", is_optional(sigma)),
            ("phase", is_real(phase)),
        ],
        PulseOperation::RampPulse {
            amplitude,
            duration,
            phase,
            ..
        }
        | PulseOperation::SoftSquarePulse {
            amplitude,
            duration,
            phase,
            ..
        } => vec![
            ("amplitude", is_real(amplitude)),
            ("duration", is_real(duration)),
            ("phase", is_real(phase)),
        ],
        PulseOperation::NumericalPulse {
            samples,
            t_samples,
            amplitude,
            phase,
            ..
        } => vec![
            ("samples", samples.iter().all(is_complex)),
            ("t_samples", t_samples.iter().all(is_real)),
            ("amplitude", is_complex(amplitude)),
            ("phase", is_real(phase)),
        ],
        PulseOperation::VoltageOffset {
            offset_path_i,
            offset_path_q,
            ..
        } => vec![
            ("offset_path_I", is_real(offset_path_i)),
            ("offset_path_Q", is_real(offset_path_q)),
        ],
        PulseOperation::ShiftClockPhase { phase_shift, .. } => {
            vec![("phase_shift", is_real(phase_shift))]
        }
        PulseOperation::SetClockPhase { phase, .. } => vec![("phase", is_real(phase))],
        PulseOperation::ResetClockPhase { .. }
        | PulseOperation::Timestamp { .. }
        | PulseOperation::SteppedOperation { .. } => Vec::new(),
        PulseOperation::SetClockFrequency { frequency, .. } => {
            vec![("frequency", is_optional(frequency))]
        }
        PulseOperation::IqIntegration {
            duration,
            weights_a,
            weights_b,
            ..
        } => vec![
            ("duration", is_optional(duration)),
            ("weights_a", are_real(weights_a)),
            ("weights_b", are_real(weights_b)),
        ],
        PulseOperation::ThresholdedIqIntegration {
            duration,
            acq_rotation,
            acq_threshold,
            ..
        } => vec![
            ("duration", is_real(duration)),
            ("acq_rotation", is_real(acq_rotation)),
            ("acq_threshold", is_real(acq_threshold)),
        ],
    }
}

/// The delays by which the window of an operation opens and closes late, if it has a window.
fn get_fine_delays(operation: &PulseOperation) -> Option<(f64, f64)> {
    match operation {
        PulseOperation::TriggerCount {
            fine_start_delay,
            fine_end_delay,
            ..
        }
        | PulseOperation::TriggerCountDistribution {
            fine_start_delay,
            fine_end_delay,
            ..
        }
        | PulseOperation::Timetag {
            fine_start_delay,
            fine_end_delay,
            ..
        }
        | PulseOperation::TimetagTrace {
            fine_start_delay,
            fine_end_delay,
            ..
        }
        | PulseOperation::MarkerPulse {
            fine_start_delay,
            fine_end_delay,
            ..
        } => Some((*fine_start_delay, *fine_end_delay)),
        _ => None,
    }
}

/// What is wrong with what a time tag is counted from, if the operation records one.
fn get_time_ref_fault(operation: &PulseOperation) -> Option<String> {
    let (time_ref, time_ref_port) = match operation {
        PulseOperation::Timetag {
            time_ref,
            time_ref_port,
            ..
        }
        | PulseOperation::TimetagTrace {
            time_ref,
            time_ref_port,
            ..
        } => (*time_ref, time_ref_port),
        _ => return None,
    };
    match (time_ref, time_ref_port) {
        (TimeRef::Port, None) => Some(
            "has the 'time_ref' port and no 'time_ref_port' to count its times from".to_owned(),
        ),
        (TimeRef::Port, Some(_)) | (_, None) => None,
        (_, Some(port)) => Some(format!(
            "has the 'time_ref_port' '{port}', which is read only with the 'time_ref' port"
        )),
    }
}

fn get_baseband_clock() -> String {
    BASEBAND_CLOCK.to_owned()
}

fn get_unit_amplitude() -> Complex64 {
    Complex64::new(1.0, 0.0)
}

fn get_true() -> bool {
    true
}

fn get_digital_clock() -> String {
    DIGITAL_CLOCK.to_owned()
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde passes a reference"
)]
fn is_zero(value: &f64) -> bool {
    *value == 0.0
}

/// The name of an operation that counts triggers or records their times, if it is one: an
/// instrument that does not acquire by integrating is needed for it.
pub fn get_trigger_protocol(operation: &PulseOperation) -> Option<&'static str> {
    match operation {
        PulseOperation::TriggerCount { .. } => Some("TriggerCount"),
        PulseOperation::TriggerCountDistribution { .. } => Some("TriggerCountDistribution"),
        PulseOperation::ThresholdedTriggerCount { .. } => Some("ThresholdedTriggerCount"),
        PulseOperation::Timetag { .. } => Some("Timetag"),
        PulseOperation::TimetagTrace { .. } => Some("TimetagTrace"),
        _ => None,
    }
}
