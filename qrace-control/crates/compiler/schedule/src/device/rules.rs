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

//! How a device runs a program: what is converted to what, and the frames it publishes for
//! the calibrations of a program. An extension of qrace-control, which every field of has a
//! default that changes nothing.

use std::collections::BTreeMap;

use qrace_control_error::{Error, ErrorKind, Result};
use serde::{Deserialize, Serialize};

/// How a program is converted for a device.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ProgramRules {
    /// The element that qubit `i` of a program is, declared or written `$i`. With none, it
    /// is `q<i>`, and a program uses one way of writing its qubits.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub qubits: Vec<String>,
    /// Seconds that every qubit and frame waits at the start of each repetition, for the
    /// qubits to relax.
    pub shot_start_delay: f64,
    /// Seconds that every qubit and frame waits after the last statement of each
    /// repetition.
    pub shot_end_delay: f64,
    /// The grid, in seconds, that a `delay` on qubits is rounded to; one that rounds to
    /// zero is left out, and each of its qubits waits on its own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delay_grid: Option<f64>,
    pub gates: GateSet,
    pub measurements: MeasurementStart,
    pub acquisitions: AcquisitionNaming,
    pub waveforms: WaveformSampling,
    /// The frames a program's calibrations play on, by name. A device that has any is
    /// played on by these alone: a program declares no ports or frames of its own.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub frames: BTreeMap<String, DeviceFrame>,
    /// Seconds a frame is held for each change of its phase or frequency.
    pub frame_update_duration: f64,
    /// The grid, in seconds, that the duration of a capture on a frame is rounded up to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capture_grid: Option<f64>,
    /// The grid, in seconds, that what is done on a published frame ends on: a play is
    /// followed by a wait up to the next point of it, and a delay is rounded up to it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frame_grid: Option<f64>,
    /// Whether a capture on a published frame holds the frame until it ends: the next
    /// operation on it then waits for the capture, and the capture for what is on it.
    pub capture_holds_frame: bool,
    /// Whether a qubit or bit that is not in a register may be indexed as a register of one
    /// is: `q[0]` and `q[-1]` are then `q`.
    pub scalar_index: bool,
}

/// A frame the device publishes: a program's calibration plays on it without declaring it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeviceFrame {
    pub port: String,
    pub clock: String,
    /// Hertz: what the clock is at, and what it is set back to at the start of a
    /// repetition if a program changes it.
    pub frequency: f64,
    /// The elements the frame is of. A calibration that is on the frame holds them.
    #[serde(default)]
    pub elements: Vec<String>,
    /// Whether the phase a program gives `shift_phase` and `set_phase` is negated on the
    /// clock: for a carrier that a positive shift of the clock moves ahead.
    #[serde(default)]
    pub negates_phase: bool,
}

/// What the gates of a program are converted to.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GateSet {
    /// qrace-control's own: the gates of qblox-scheduler's library.
    #[default]
    BuiltIn,
    /// `Rxy`, `Rz` and `CZ` alone, each gate of `stdgates.inc` as `qelib1.inc` of OpenQASM 2
    /// defines it, with a Hadamard as `rz(pi); ry(pi/2)` and a CX as a CZ between two of
    /// those. A rotation by a whole number of turns is kept. The body of a definition is
    /// converted gate by gate.
    CzAndRotations,
}

/// Which measurements start together.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MeasurementStart {
    /// Those of one statement.
    #[default]
    PerStatement,
    /// Those of consecutive statements, up to one into a bit that one of them measures into,
    /// which follows it.
    Runs,
}

/// What the result of an acquisition is kept under.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AcquisitionNaming {
    /// The bit, discriminated in the instrument for a measurement.
    #[default]
    PerBit,
    /// Each acquisition on its own, integrated and not discriminated: `m[0]`, `m[1]` for
    /// the measurements and `p[0]`, `p[1]` for the captures of calibrations, in the order
    /// of the program. The schedule's `acquisitions` says which bit each is for. A program
    /// is converted with its loops written out.
    Numbered,
}

/// How the waveforms of a program that are written as functions are sampled.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WaveformSampling {
    /// As a cluster plays them: at the start of each nanosecond, and a gaussian and a drag
    /// moved so that their ends average zero.
    #[default]
    Cluster,
    /// As OpenPulse defines them: at the middle of each nanosecond, as they are.
    Openpulse,
}

impl ProgramRules {
    /// Refuses values that cannot be converted with.
    pub(super) fn check(&self) -> Result<()> {
        let is_length = |seconds: f64| seconds.is_finite() && seconds >= 0.0;
        let is_grid = |grid: Option<f64>| grid.is_none_or(|grid| grid.is_finite() && grid > 0.0);
        let invalid = |what: &str| {
            let message = format!("'program_rules.{what}' of the device configuration");
            Err(Error::new(ErrorKind::InvalidInput, message))
        };
        if !is_length(self.shot_start_delay) {
            return invalid("shot_start_delay' is not 0 s or more");
        }
        if !is_length(self.shot_end_delay) {
            return invalid("shot_end_delay' is not 0 s or more");
        }
        if !is_grid(self.frame_grid) {
            return invalid("frame_grid' is not above 0 s");
        }
        if !is_length(self.frame_update_duration) {
            return invalid("frame_update_duration' is not 0 s or more");
        }
        if !is_grid(self.delay_grid) {
            return invalid("delay_grid' is not above 0 s");
        }
        if !is_grid(self.capture_grid) {
            return invalid("capture_grid' is not above 0 s");
        }
        for (name, frame) in &self.frames {
            if !(frame.frequency.is_finite() && frame.frequency >= 0.0) {
                return invalid(&format!("frames.{name}.frequency' is not 0 Hz or more"));
            }
        }
        Ok(())
    }
}
