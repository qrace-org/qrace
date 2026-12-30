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

//! What is sent to a server and what it answers, as JSON. Only the fields that are used are here.

use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

/// The answer to `GET /devices/`.
#[derive(Debug, Deserialize)]
pub(crate) struct DeviceList {
    pub data: Vec<Device>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct Device {
    pub name: String,
    pub version: String,
    pub description: Option<String>,
    pub number_of_qubits: usize,
    pub is_online: bool,
    pub is_simulator: bool,
    #[serde(default)]
    pub characterized: bool,
    pub coupling_map: Vec<(usize, usize)>,
    /// The coupler between two qubits, each by its id.
    pub qubit_ids_coupler_map: Option<Vec<((i64, i64), i64)>>,
}

/// The answer to `GET /calibrations/{device}`.
#[derive(Debug, Deserialize)]
pub(crate) struct Calibration {
    pub last_calibrated: Option<String>,
    pub qubits: Vec<CalibratedElement>,
    pub couplers: Option<Vec<CalibratedElement>>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct CalibratedElement {
    pub id: Option<i64>,
}

/// What is sent to `POST /jobs/`, to be given a job's id.
#[derive(Debug, Serialize)]
pub(crate) struct NewJob<'a> {
    pub device: &'a str,
    pub calibration_date: Option<&'a str>,
}

/// The answer to `POST /jobs/`.
// Without `Debug`, so that its token is never printed.
#[derive(Deserialize)]
pub(crate) struct CreatedJob {
    pub job_id: String,
    pub upload_url: String,
    pub access_token: String,
}

/// The file that is uploaded to the backend itself.
#[derive(Debug, Serialize)]
pub(crate) struct JobFile<'a> {
    pub job_id: &'a str,
    pub params: JobParams,
}

#[derive(Debug, Serialize)]
pub(crate) struct JobParams {
    pub circuits: Vec<JobCircuit>,
    pub shots: u64,
    pub meas_level: u8,
    pub meas_return: &'static str,
}

#[derive(Debug, Serialize)]
pub(crate) struct JobCircuit {
    pub name: String,
    pub qasm: String,
    pub num_clbits: usize,
}

/// The answer to `GET /jobs/{job_id}`.
#[derive(Debug, Deserialize)]
pub(crate) struct JobState {
    pub status: String,
    pub failure_reason: Option<String>,
    pub cancellation_reason: Option<String>,
    pub source: Option<JobSource>,
    pub result: Option<JobMemory>,
    /// Where the backend keeps the file of what was measured, if a frontend was told.
    pub download_url: Option<String>,
}

/// The circuits of a job, as the server kept them.
#[derive(Debug, Deserialize)]
pub(crate) struct JobSource {
    pub circuits: Vec<SourceCircuit>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct SourceCircuit {
    pub qasm: String,
}

/// What a job measured.
#[derive(Debug, Deserialize)]
pub(crate) struct JobMemory {
    pub shots: Option<u64>,
    /// Of each circuit, the bits of each shot as a number in hexadecimal: `0x3`. Of one whose bits
    /// were not worked out, [`Points`].
    // As it was sent, to be read once: it may be long.
    pub memory: Option<Box<RawValue>>,
    pub meas_level: Option<u64>,
    pub circuits: Option<Vec<ResultCircuit>>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ResultCircuit {
    pub num_clbits: usize,
}

/// Of each circuit, at level 1, the points of each shot, one for each bit that was measured; at
/// level 0, the signal of each bit that was measured, a point for each nanosecond.
pub(crate) type Points = Vec<Vec<Vec<(f64, f64)>>>;

/// What a server answers a request it refuses.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub(crate) enum Refusal {
    /// A backend's, of a circuit.
    Nested {
        detail: Fault,
    },
    /// A cloud's, and most others.
    Flat(Fault),
    Other {
        detail: serde_json::Value,
    },
}

/// What is wrong, and where as far as that is known.
#[derive(Debug, Deserialize)]
pub(crate) struct Fault {
    #[serde(alias = "detail")]
    pub message: String,
    /// The place among the circuits of the job, from 0.
    pub circuit_index: Option<usize>,
    /// The line of the circuit's program, from 1.
    pub line: Option<u32>,
    /// The column of that line, from 0.
    pub column: Option<u32>,
}
