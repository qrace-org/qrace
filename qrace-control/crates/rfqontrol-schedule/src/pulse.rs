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

/// The clock of a signal with no carrier.
pub const BASEBAND_CLOCK: &str = "cl0.baseband";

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
    },
    /// Records the raw input.
    Trace {
        duration: f64,
        port: String,
        clock: String,
        acq_label: String,
    },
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
    let is_complex = |value: &Complex64| value.re.is_finite() && value.im.is_finite();
    let is_real = |value: &f64| value.is_finite();
    let is_optional = |value: &Option<f64>| value.is_none_or(f64::is_finite);
    let are_real = |values: &Option<Vec<f64>>| values.iter().flatten().all(is_real);
    let numbers: Vec<(&'static str, bool)> = match operation {
        PulseOperation::IdlePulse { duration } | PulseOperation::Trace { duration, .. } => {
            vec![("duration", is_real(duration))]
        }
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
        PulseOperation::ResetClockPhase { .. } => Vec::new(),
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
    };
    let not_finite = numbers.iter().find(|(_, is_finite)| !is_finite)?;
    Some(not_finite.0)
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
        | PulseOperation::Trace { duration, .. } => *duration,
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
        } => duration
            .or_else(|| {
                weights_a
                    .as_ref()
                    .map(|weights| weights.len() as f64 * 1e-9)
            })
            .unwrap_or(0.0),
        PulseOperation::VoltageOffset { .. }
        | PulseOperation::ShiftClockPhase { .. }
        | PulseOperation::SetClockPhase { .. }
        | PulseOperation::ResetClockPhase { .. }
        | PulseOperation::SetClockFrequency { .. } => 0.0,
    }
}

/// The port an operation plays on or acquires from, if it has one.
pub fn get_port(operation: &PulseOperation) -> Option<&str> {
    match operation {
        PulseOperation::SquarePulse { port, .. }
        | PulseOperation::DragPulse { port, .. }
        | PulseOperation::GaussPulse { port, .. }
        | PulseOperation::RampPulse { port, .. }
        | PulseOperation::SoftSquarePulse { port, .. }
        | PulseOperation::NumericalPulse { port, .. }
        | PulseOperation::VoltageOffset { port, .. }
        | PulseOperation::IqIntegration { port, .. }
        | PulseOperation::ThresholdedIqIntegration { port, .. }
        | PulseOperation::Trace { port, .. } => Some(port),
        PulseOperation::IdlePulse { .. }
        | PulseOperation::ShiftClockPhase { .. }
        | PulseOperation::SetClockPhase { .. }
        | PulseOperation::ResetClockPhase { .. }
        | PulseOperation::SetClockFrequency { .. } => None,
    }
}

/// The clock an operation is on, if it has one.
pub fn get_clock(operation: &PulseOperation) -> Option<&str> {
    match operation {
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
        | PulseOperation::Trace { clock, .. } => Some(clock),
        PulseOperation::IdlePulse { .. } => None,
    }
}

/// The label results of an acquisition are returned under, if the operation is one.
pub fn get_acq_label(operation: &PulseOperation) -> Option<&str> {
    match operation {
        PulseOperation::IqIntegration { acq_label, .. }
        | PulseOperation::ThresholdedIqIntegration { acq_label, .. }
        | PulseOperation::Trace { acq_label, .. } => Some(acq_label),
        _ => None,
    }
}

pub fn is_acquisition(operation: &PulseOperation) -> bool {
    get_acq_label(operation).is_some()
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
