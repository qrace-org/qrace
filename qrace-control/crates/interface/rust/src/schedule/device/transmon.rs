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

//! The transmon qubit of qblox-scheduler's device files, `BasicTransmonElement`.
//!
//! A number that sets what is played has no default: a gate that needs one that is not set is
//! refused.

use num_complex::Complex64;
use serde::{Deserialize, Serialize};

use super::{array, number};
use crate::schedule::complex;
use crate::schedule::label;

/// A transmon with a microwave line, a flux line and a readout resonator.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BasicTransmonElement {
    /// The name the element is under in the device, when the file repeats it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default)]
    pub reset: IdlingReset,
    #[serde(default)]
    pub rxy: RxyDrag,
    #[serde(default)]
    pub measure: DispersiveMeasurement,
    #[serde(default)]
    pub ports: Ports,
    #[serde(default)]
    pub clock_freqs: ClocksFrequencies,
    /// How a rotation about z is done. An extension of qrace-control.
    #[serde(default, skip_serializing_if = "RzPhase::is_default")]
    pub rz: RzPhase,
}

/// A rotation about z: a shift of the phase of the drive's clock.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RzPhase {
    /// Which way a positive shift of the clock moves the carrier.
    pub phase_direction: PhaseDirection,
    /// Seconds the drive is held after the shift.
    pub duration: f64,
}

impl RzPhase {
    fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// Which way a positive phase shift of a clock moves the carrier it mixes into.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PhaseDirection {
    /// `rz(theta)` shifts the clock by `-theta`, as qblox-scheduler does.
    #[default]
    Ahead,
    /// `rz(theta)` shifts the clock by `theta`.
    Behind,
}

/// A reset by waiting.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IdlingReset {
    #[serde(default, skip_serializing)]
    name: Option<String>,
    /// Seconds to wait for the qubit to relax.
    #[serde(default, with = "number")]
    pub duration: Option<f64>,
}

/// A rotation about an axis in the equator, done with a DRAG pulse.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RxyDrag {
    #[serde(default, skip_serializing)]
    name: Option<String>,
    /// The amplitude of a rotation by 180 degrees.
    #[serde(default, with = "number")]
    pub amp180: Option<f64>,
    /// The DRAG coefficient.
    #[serde(default, with = "number")]
    pub beta: Option<f64>,
    /// Seconds.
    #[serde(default, with = "number")]
    pub duration: Option<f64>,
    /// The waveform of a rotation by 180 degrees, a sample for each nanosecond, played
    /// instead of the DRAG pulse: a rotation by `theta` about the axis at `phi` is these
    /// times `theta/180`, turned by `phi`. An extension of qrace-control.
    #[serde(default, with = "complex::list", skip_serializing_if = "Vec::is_empty")]
    pub samples: Vec<Complex64>,
}

/// A readout: a square pulse on the resonator and an acquisition of what comes back.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DispersiveMeasurement {
    #[serde(default, skip_serializing)]
    name: Option<String>,
    #[serde(default = "get_square_pulse")]
    pub pulse_type: String,
    #[serde(default, with = "number")]
    pub pulse_amp: Option<f64>,
    /// Seconds.
    #[serde(default, with = "number")]
    pub pulse_duration: Option<f64>,
    /// The label a result is returned under when the `Measure` has none.
    #[serde(default = "get_zero_label", deserialize_with = "label::deserialize")]
    pub acq_label: String,
    /// Seconds from the start of the pulse to the start of the acquisition.
    #[serde(default, with = "number")]
    pub acq_delay: Option<f64>,
    /// Seconds the acquisition lasts.
    #[serde(default, with = "number")]
    pub integration_time: Option<f64>,
    /// Whether the phase of the readout clock is reset before the pulse.
    #[serde(default = "get_true")]
    pub reset_clock_phase: bool,
    /// The weights of a weighted integration, a sample per nanosecond.
    #[serde(default, deserialize_with = "array::deserialize")]
    pub acq_weights_a: Vec<f64>,
    #[serde(default, deserialize_with = "array::deserialize")]
    pub acq_weights_b: Vec<f64>,
    #[serde(default = "get_single_sideband")]
    pub acq_weight_type: String,
    /// Degrees; zero when not set.
    #[serde(default, with = "number")]
    pub acq_rotation: Option<f64>,
    /// Zero when not set.
    #[serde(default, with = "number")]
    pub acq_threshold: Option<f64>,
}

/// Where the lines of the qubit are; `<element>:mw`, `<element>:fl` and `<element>:res` when
/// not set.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ports {
    #[serde(default, skip_serializing)]
    name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub microwave: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flux: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub readout: Option<String>,
}

/// The frequencies, in hertz, of the clocks `<element>.01`, `<element>.12` and `<element>.ro`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClocksFrequencies {
    #[serde(default, skip_serializing)]
    name: Option<String>,
    #[serde(default, with = "number")]
    pub f01: Option<f64>,
    #[serde(default, with = "number")]
    pub f12: Option<f64>,
    #[serde(default, with = "number")]
    pub readout: Option<f64>,
}

impl Default for DispersiveMeasurement {
    fn default() -> Self {
        Self {
            name: None,
            pulse_type: get_square_pulse(),
            pulse_amp: None,
            pulse_duration: None,
            acq_label: get_zero_label(),
            acq_delay: None,
            integration_time: None,
            reset_clock_phase: true,
            acq_weights_a: Vec::new(),
            acq_weights_b: Vec::new(),
            acq_weight_type: get_single_sideband(),
            acq_rotation: None,
            acq_threshold: None,
        }
    }
}

fn get_square_pulse() -> String {
    "SquarePulse".to_owned()
}

fn get_zero_label() -> String {
    "0".to_owned()
}

fn get_single_sideband() -> String {
    "SSB".to_owned()
}

fn get_true() -> bool {
    true
}
