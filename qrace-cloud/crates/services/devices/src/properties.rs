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

//! What a backend tells of its device.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use utoipa::ToSchema;

/// What a device is, as its backend tells. What this version of the cloud does not know is passed on as it came.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct Properties {
    pub name: String,
    pub version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub number_of_qubits: u32,
    /// Whether it simulates a chip.
    pub is_simulator: bool,
    /// The names of its gates.
    pub basis_gates: Vec<String>,
    /// The pairs of qubits that have a gate, by their indices.
    pub coupling_map: Vec<(u32, u32)>,
    /// Where each qubit is on the chip.
    pub coordinates: Vec<(i64, i64)>,
    /// Whether its jobs may have pulses of their own.
    pub open_pulse: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pulse_limits: Option<PulseLimits>,
    #[serde(flatten)]
    pub others: Map<String, Value>,
}

/// What the pulses of a job may be. A kind of frame that is left out of a limit by kind may not be played on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct PulseLimits {
    /// The largest amplitude by kind of frame, as a fraction of full scale.
    pub max_amplitude: BTreeMap<String, f64>,
    /// How far a frame may move from its calibrated frequency, in hertz.
    pub max_frequency_offset: f64,
    /// The energy on one frame in one shot, by kind of frame, in seconds at full scale squared.
    pub max_energy_per_shot: BTreeMap<String, f64>,
    /// The energy on one frame in the whole job, by kind of frame, in seconds at full scale squared.
    pub max_energy_per_job: BTreeMap<String, f64>,
    /// The seconds of a circuit's pulses in one shot.
    pub max_pulse_duration: f64,
    pub max_samples_per_waveform: u64,
    /// The seconds of one capture.
    pub max_capture_duration: f64,
}

/// What the last calibration of a device found. Each value is an object with `value`, `unit` and `date`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct Calibration {
    /// The name of the device.
    pub name: String,
    pub version: String,
    /// When it was calibrated, in ISO 8601.
    pub last_calibrated: String,
    /// The values of each qubit, in no promised order: `name` says which it is. There may be more than the device has in
    /// `qubit_ids`.
    #[schema(value_type = Vec<Object>)]
    pub qubits: Vec<Map<String, Value>>,
    /// The values of each readout resonator, in no promised order: `name` says which it is.
    #[serde(default)]
    #[schema(value_type = Option<Vec<Object>>)]
    pub resonators: Option<Vec<Map<String, Value>>>,
    /// The values of each coupler, in no promised order: `short_name` says which it is.
    #[serde(default)]
    #[schema(value_type = Option<Vec<Object>>)]
    pub couplers: Option<Vec<Map<String, Value>>>,
    #[serde(flatten)]
    pub others: Map<String, Value>,
}
