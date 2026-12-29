// This code is part of qrace
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE.txt file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! Jobs of made-up acquisitions that the tests share

#![allow(dead_code)]

use qrace_backend_circuits::{CircuitReadout, Measurement};
use qrace_backend_results::{Acquisitions, Dataset, MeasLevel, MeasReturn, QuantumJob};
use indexmap::IndexMap;
use num_complex::Complex64;
use serde_json::{Value, json};

/// A job's settings and each experiment's points, every shot's, of each of its channels
pub struct Case {
    pub meas_level: MeasLevel,
    pub meas_return: MeasReturn,
    pub shots: i64,
    pub readouts: Vec<CircuitReadout>,
    pub results: Vec<(String, Vec<Vec<Complex64>>)>,
}

impl Case {
    /// The case's job, as the backend makes it of its points
    pub fn job(&self) -> QuantumJob {
        let results: IndexMap<String, Dataset> = self
            .results
            .iter()
            .map(|(name, channels)| {
                let dataset = channels
                    .iter()
                    .zip(0..)
                    .map(|(values, channel)| {
                        let acquisitions = match self.meas_return {
                            MeasReturn::Averaged => Acquisitions::averaged(values),
                            MeasReturn::Appended => Acquisitions::per_shot(values.clone()),
                        };
                        (channel, acquisitions)
                    })
                    .collect();
                (name.clone(), dataset)
            })
            .collect();
        QuantumJob {
            tuid: "20261223-101112-123-abcdef".to_owned(),
            meas_return: self.meas_return,
            meas_level: self.meas_level,
            meas_return_cols: match self.meas_return {
                MeasReturn::Averaged => 1,
                MeasReturn::Appended => self.shots,
            },
            n_qubits: 3,
            readouts: self.readouts.clone(),
            job_id: Some("7f6a0c2e-0000-4000-8000-000000000001".to_owned()),
            memory_slot_size: 100,
            results,
            shots: Some(self.shots),
        }
    }

    /// As the Python script reads it, its floats written so that they are read back exactly
    pub fn to_json(&self) -> Value {
        let job = self.job();
        let results: Vec<Value> = self
            .results
            .iter()
            .map(|(name, channels)| {
                let channels: Vec<Vec<[String; 2]>> = channels
                    .iter()
                    .map(|values| {
                        values
                            .iter()
                            .map(|value| [value.re.to_string(), value.im.to_string()])
                            .collect()
                    })
                    .collect();
                json!([name, channels])
            })
            .collect();
        json!({
            "tuid": job.tuid,
            "job_id": job.job_id,
            "meas_return": i64::from(job.meas_return),
            "meas_level": i64::from(job.meas_level),
            "meas_return_cols": job.meas_return_cols,
            "n_qubits": job.n_qubits,
            "shots": job.shots,
            "readouts": job.readouts,
            "results": results,
        })
    }
}

/// The LDA discriminators of three qubits, of made-up coefficients
pub fn discriminators() -> Value {
    json!({
        "q06": {"coef_0": 1.0, "coef_1": -0.5, "intercept": 0.001},
        "q12": {"coef_0": 250.0, "coef_1": 125.5, "intercept": -0.25},
        "q13": {"coef_0": -3, "coef_1": 2, "intercept": 0},
    })
}

/// Points that look like the twin's, of every size, a NaN and an infinity among them
pub fn points(seed: u64, count: usize) -> Vec<Complex64> {
    let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) as f64 / (1u64 << 53) as f64 - 0.5
    };
    (0..count)
        .map(|index| {
            let scale = [1.0, 1e-3, 1e-7, 30.0][index % 4];
            Complex64::new(next() * scale, next() * scale)
        })
        .collect()
}

/// A circuit's readout, its measurements each a qubit and a classical bit
fn readout(name: &str, num_clbits: u64, measurements: &[(i64, u64)]) -> CircuitReadout {
    CircuitReadout {
        name: name.to_owned(),
        num_clbits,
        measurements: measurements
            .iter()
            .map(|&(qubit_id, clbit)| Measurement { qubit_id, clbit })
            .collect(),
    }
}

/// Jobs of every meas_level, meas_return and shape the Python script is asked about
pub fn cases() -> Vec<Case> {
    let mut cases = Vec::new();
    for meas_level in [MeasLevel::Integrated, MeasLevel::Discriminated] {
        for (meas_return, shots) in [
            (MeasReturn::Appended, 7),
            (MeasReturn::Appended, 1),
            (MeasReturn::Averaged, 1),
            (MeasReturn::Averaged, 5),
            (MeasReturn::Averaged, 63),
            (MeasReturn::Averaged, 65),
            (MeasReturn::Averaged, 1024),
            (MeasReturn::Averaged, 4999),
        ] {
            if meas_level == MeasLevel::Discriminated && meas_return == MeasReturn::Averaged {
                continue;
            }
            let count = shots as usize;
            // more experiments than 9, whose names sort otherwise than their indices
            let experiments = if shots == 7 { 12 } else { 2 };
            let mut readouts = Vec::new();
            let mut results = Vec::new();
            for index in 1..=experiments {
                let name = ["bell ä", "my circ1", "Ω-(x)_2,."][index % 3];
                let measurements: &[(i64, u64)] = match index % 3 {
                    0 => &[(12, 1), (13, 0)],
                    1 => &[(6, 4), (12, 2), (12, 0)],
                    _ => &[(13, 0), (6, 0)],
                };
                readouts.push(readout(name, 5, measurements));
                let channels = (0..measurements.len())
                    .map(|channel| {
                        let mut values = points((index * 7 + channel) as u64 + shots as u64, count);
                        if shots == 7 && index == 2 {
                            values[1] = Complex64::new(f64::NAN, 1.0);
                            values[2] = Complex64::new(1.0, f64::INFINITY);
                            values[3] = Complex64::new(-0.0, 0.0);
                        }
                        values
                    })
                    .collect();
                results.push((format!("{name}~{index}"), channels));
            }
            cases.push(Case {
                meas_level,
                meas_return,
                shots,
                readouts,
                results,
            });
        }
    }
    cases
}
