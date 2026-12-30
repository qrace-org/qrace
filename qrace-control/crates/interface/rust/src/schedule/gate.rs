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

//! Gates: operations on qubits that say nothing of ports, clocks or amplitudes.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::schedule::label;

/// Values that replace the device configuration's for one gate, by qblox-scheduler's names:
/// `amp180`, `beta`, `duration`, `port`, `clock`, `theta`, `phi` for a rotation, `duration` for a
/// `Reset`, `pulse_amp`, `pulse_duration`, `acq_delay`, `acq_duration`, `acq_rotation`,
/// `acq_threshold`, `reset_clock_phase`, `port`, `clock` for a `Measure`, and `square_amp`,
/// `square_duration`, `square_port`, `square_clock`, `virt_z_parent_qubit_phase`,
/// `virt_z_parent_qubit_clock`, `virt_z_child_qubit_phase`, `virt_z_child_qubit_clock` for a `CZ`
/// and a `CNOT`.
pub type DeviceOverrides = BTreeMap<String, serde_json::Value>;

/// The names of the gates, as they are written in a schedule.
pub const GATE_NAMES: &[&str] = &[
    "Rxy",
    "Rz",
    "X",
    "Y",
    "X90",
    "Y90",
    "Z",
    "Z90",
    "S",
    "SDagger",
    "T",
    "TDagger",
    "H",
    "CZ",
    "CNOT",
    "Reset",
    "Measure",
    "ConditionalReset",
];

/// A gate of qblox-scheduler's gate library. Angles are in degrees.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "name", deny_unknown_fields)]
pub enum GateOperation {
    /// A rotation by `theta` about the axis in the equator at the angle `phi` from x.
    Rxy {
        theta: f64,
        phi: f64,
        qubit: String,
        #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
        device_overrides: DeviceOverrides,
    },
    /// A rotation by `theta` about z, done by shifting the phase of the qubit's clock.
    Rz {
        theta: f64,
        qubit: String,
        #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
        device_overrides: DeviceOverrides,
    },
    X(QubitGate),
    Y(QubitGate),
    X90(QubitGate),
    Y90(QubitGate),
    Z(QubitGate),
    Z90(QubitGate),
    S(QubitGate),
    SDagger(QubitGate),
    T(QubitGate),
    TDagger(QubitGate),
    H(QubitsGate),
    /// A controlled Z on two qubits that an edge of the device joins. It is the same whichever
    /// of the two controls.
    #[serde(rename = "CZ")]
    Cz(TwoQubitGate),
    /// A controlled X: `qT` is flipped if `qC` is 1.
    #[serde(rename = "CNOT")]
    Cnot(TwoQubitGate),
    /// Waits for the qubits to relax.
    Reset(QubitsGate),
    Measure {
        qubits: Vec<String>,
        /// The label the result is returned under; the device's when there is none.
        #[serde(
            default,
            deserialize_with = "label::option::deserialize",
            skip_serializing_if = "Option::is_none"
        )]
        acq_label: Option<String>,
        /// `IQIntegration` when there is none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        acq_protocol: Option<String>,
        /// Whether the repetitions of the schedule are averaged; if not, each is kept.
        #[serde(default = "get_true")]
        average_segment_repetitions: bool,
        /// The name the result is sent under to the `ConditionalOperation` that follows. Only
        /// with the protocol `ThresholdedIQIntegration`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        feedback_trigger_label: Option<String>,
        #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
        device_overrides: DeviceOverrides,
    },
    /// Measures a qubit and, if it is found in 1, turns it to 0 with an `X`.
    ConditionalReset {
        qubit: String,
        /// The label the result is returned under; the device's when there is none.
        #[serde(
            default,
            deserialize_with = "label::option::deserialize",
            skip_serializing_if = "Option::is_none"
        )]
        acq_label: Option<String>,
        #[serde(default = "get_true")]
        average_segment_repetitions: bool,
    },
}

/// What a gate on one qubit has besides its name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QubitGate {
    pub qubit: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub device_overrides: DeviceOverrides,
}

/// What a gate that is done on several qubits at once has besides its name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QubitsGate {
    pub qubits: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub device_overrides: DeviceOverrides,
}

/// What a gate on a control and a target qubit has besides its name. The fields are written
/// `qC` and `qT`, as qblox-scheduler names them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TwoQubitGate {
    #[serde(rename = "qC")]
    pub control: String,
    #[serde(rename = "qT")]
    pub target: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub device_overrides: DeviceOverrides,
}

impl TwoQubitGate {
    pub fn new(control: &str, target: &str) -> Self {
        Self {
            control: control.to_owned(),
            target: target.to_owned(),
            device_overrides: DeviceOverrides::new(),
        }
    }
}

impl QubitGate {
    pub fn new(qubit: &str) -> Self {
        Self {
            qubit: qubit.to_owned(),
            device_overrides: DeviceOverrides::new(),
        }
    }
}

impl QubitsGate {
    pub fn new(qubits: &[&str]) -> Self {
        Self {
            qubits: qubits.iter().map(|&qubit| qubit.to_owned()).collect(),
            device_overrides: DeviceOverrides::new(),
        }
    }
}

impl GateOperation {
    /// The name of the gate, as it is written in a schedule.
    pub fn get_name(&self) -> &'static str {
        match self {
            Self::Rxy { .. } => "Rxy",
            Self::Rz { .. } => "Rz",
            Self::X(_) => "X",
            Self::Y(_) => "Y",
            Self::X90(_) => "X90",
            Self::Y90(_) => "Y90",
            Self::Z(_) => "Z",
            Self::Z90(_) => "Z90",
            Self::S(_) => "S",
            Self::SDagger(_) => "SDagger",
            Self::T(_) => "T",
            Self::TDagger(_) => "TDagger",
            Self::H(_) => "H",
            Self::Cz(_) => "CZ",
            Self::Cnot(_) => "CNOT",
            Self::Reset(_) => "Reset",
            Self::Measure { .. } => "Measure",
            Self::ConditionalReset { .. } => "ConditionalReset",
        }
    }
}

fn get_true() -> bool {
    true
}
