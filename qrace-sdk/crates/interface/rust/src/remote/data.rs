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

//! The file of all that a job measured, which its backend keeps.

use std::path::Path;

use num_complex::Complex64;
use qrace_control::dataset::{self as dataset, Dataset, Values, Variable};
use qrace_control::{Error, ErrorKind, Result};
use serde::Deserialize;

use crate::remote::measurement::{MeasLevel, MeasReturnType};

/// All that a job measured: a point in the IQ plane of each shot, whatever the job's level, or the
/// signal itself. It is kept in a `.npz` file, which numpy opens too.
#[derive(Debug, Clone, PartialEq)]
pub struct JobData {
    pub job_id: String,
    pub meas_level: MeasLevel,
    pub meas_return: MeasReturnType,
    /// How many times each circuit was run.
    pub shots: u64,
    /// Those of the first circuit in the order they were made, then those of the second.
    pub measurements: Vec<Measurement>,
}

/// What one measurement of a circuit gave.
#[derive(Debug, Clone, PartialEq)]
pub struct Measurement {
    /// The place of the circuit in the job, from 0.
    pub circuit: usize,
    /// The number that the backend's owners know the qubit by, as 12 of `q12`.
    pub qubit: i64,
    /// The bit of the circuit that it was measured into.
    pub clbit: usize,
    /// The point of each shot, or only their mean; at level 0, the signal at each nanosecond.
    pub points: Vec<Complex64>,
    /// At level 0, the frequency that the signal is still at, in Hz.
    pub frequency: Option<f64>,
    /// At level 0, the seconds from where the phase of that frequency is zero to the first point.
    pub start: Option<f64>,
}

/// What the file says of the job.
#[derive(Deserialize)]
struct Header {
    job_id: String,
    meas_level: u64,
    meas_return: String,
    shots: u64,
    circuits: Vec<Circuit>,
}

/// What the file says of a circuit.
#[derive(Deserialize)]
struct Circuit {
    /// The qubit and the bit of each measurement.
    measurements: Vec<(i64, usize)>,
}

impl JobData {
    /// Reads a file that [`Job::save_data`](crate::remote::Job::save_data) wrote.
    pub fn read(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let file = std::fs::read(path).map_err(|error| {
            let message = format!("{}: {error}", path.display());
            Error::new(ErrorKind::InvalidInput, message)
        })?;
        Self::from_bytes(&file)
    }

    /// Reads the content of such a file.
    pub(crate) fn from_bytes(file: &[u8]) -> Result<Self> {
        let mut dataset =
            dataset::from_npz(file).map_err(|error| get_unreadable(&error.message))?;
        let header = read_header(&dataset)?;
        let mut measurements = Vec::new();
        for (circuit, found) in header.circuits.iter().enumerate() {
            for (place, (qubit, clbit)) in found.measurements.iter().enumerate() {
                let name = format!("circuit{circuit}_measurement{place}");
                let variable = dataset.variables.remove(&name);
                let variable =
                    variable.ok_or_else(|| get_unreadable(&format!("{name} is missing")))?;
                measurements.push(Measurement {
                    circuit,
                    qubit: *qubit,
                    clbit: *clbit,
                    frequency: get_number(&variable, "frequency"),
                    start: get_number(&variable, "start"),
                    points: get_points(variable),
                });
            }
        }
        let meas_return = MeasReturnType::from_name(&header.meas_return);
        Ok(Self {
            job_id: header.job_id,
            meas_level: MeasLevel::from_number(header.meas_level)?,
            meas_return: meas_return.ok_or_else(|| get_unreadable("its meas_return is unknown"))?,
            shots: header.shots,
            measurements,
        })
    }
}

/// What the file says of the job.
fn read_header(dataset: &Dataset) -> Result<Header> {
    let header = serde_json::to_value(&dataset.attributes).and_then(serde_json::from_value);
    header.map_err(|error| get_unreadable(&error.to_string()))
}

/// The number that the file gives a measurement under a name.
fn get_number(variable: &Variable, name: &str) -> Option<f64> {
    variable.attributes.get(name)?.as_f64()
}

/// The points of a measurement.
fn get_points(variable: Variable) -> Vec<Complex64> {
    match variable.values {
        Values::Complex(points) => points,
        Values::Real(numbers) => numbers.into_iter().map(Complex64::from).collect(),
    }
}

/// The error of a file that is none of a job.
fn get_unreadable(reason: &str) -> Error {
    let message = format!("this is no file of what a job measured: {reason}");
    Error::new(ErrorKind::InvalidInput, message)
}
