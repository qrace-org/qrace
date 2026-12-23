// This code is part of Tergite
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

//! How a job's circuits are measured: its meas_level and meas_return

use serde::{Deserialize, Serialize};

use crate::{ResultsError, invalid};

/// How far measurements are processed: not at all, to IQ points or to states
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "i64", into = "i64")]
pub enum MeasLevel {
    Raw = 0,
    Integrated = 1,
    Discriminated = 2,
}

impl TryFrom<i64> for MeasLevel {
    type Error = String;

    fn try_from(value: i64) -> Result<Self, String> {
        match value {
            0 => Ok(Self::Raw),
            1 => Ok(Self::Integrated),
            2 => Ok(Self::Discriminated),
            _ => Err(format!("{value} is not a valid MeasLvl")),
        }
    }
}

impl From<MeasLevel> for i64 {
    fn from(value: MeasLevel) -> Self {
        value as i64
    }
}

/// Whether the measurements of all shots are averaged or returned shot by shot
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "i64", into = "i64")]
pub enum MeasReturn {
    Appended = 0,
    Averaged = 1,
}

impl TryFrom<i64> for MeasReturn {
    type Error = String;

    fn try_from(value: i64) -> Result<Self, String> {
        match value {
            0 => Ok(Self::Appended),
            1 => Ok(Self::Averaged),
            _ => Err(format!("{value} is not a valid MeasRet")),
        }
    }
}

impl From<MeasReturn> for i64 {
    fn from(value: MeasReturn) -> Self {
        value as i64
    }
}

/// How the acquisitions that write to one acquisition index are kept
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BinMode {
    Append,
    Average,
}

/// How each measurement is acquired: integrated to an IQ point or as a trace
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MeasProtocol {
    #[serde(rename = "SSBIntegrationComplex")]
    SsbIntegrationComplex,
    #[serde(rename = "trace")]
    Trace,
}

/// The measurement settings of a job's experiments
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeConfig {
    pub protocol: MeasProtocol,
    pub bin_mode: BinMode,
    pub meas_level: MeasLevel,
    pub meas_return: MeasReturn,
    pub meas_return_cols: u64,
    pub n_qubits: u64,
    pub shots: u64,
}

impl NativeConfig {
    /// The native config of a gate-level job, which returns every shot of its discriminated
    /// measurements, whatever its meas_return
    pub fn from_circuit_job_params(
        meas_level: i64,
        meas_return: &str,
        shots: u64,
        n_qubits: u64,
    ) -> Result<Self, ResultsError> {
        let meas_return = if meas_level == MeasLevel::Discriminated as i64 {
            "single"
        } else {
            meas_return
        };
        Self::from_measurement_settings(meas_level, meas_return, shots, n_qubits)
    }

    /// The native config of a job's meas_level, 0, 1 or 2, and meas_return, by name
    pub fn from_measurement_settings(
        meas_level: i64,
        meas_return: &str,
        shots: u64,
        n_qubits: u64,
    ) -> Result<Self, ResultsError> {
        let bin_mode = match meas_return.to_lowercase().as_str() {
            "avg" | "average" | "averaged" => BinMode::Average,
            "single" | "append" | "appended" => BinMode::Append,
            other => return Err(invalid(format!("'{other}'"))),
        };
        let meas_level = MeasLevel::try_from(meas_level).map_err(invalid)?;
        let protocol = if meas_level == MeasLevel::Raw {
            MeasProtocol::Trace
        } else {
            MeasProtocol::SsbIntegrationComplex
        };
        let (meas_return, meas_return_cols) = match (bin_mode, protocol) {
            (BinMode::Average, MeasProtocol::SsbIntegrationComplex) => (MeasReturn::Averaged, 1),
            // the length of a trace
            (BinMode::Average, MeasProtocol::Trace) => (MeasReturn::Averaged, 16384),
            (BinMode::Append, MeasProtocol::SsbIntegrationComplex) => (MeasReturn::Appended, shots),
            (BinMode::Append, MeasProtocol::Trace) => {
                return Err(invalid(
                    "Combination (<BinMode.APPEND: 'append'>, <MeasProtocol.TRACE: 'trace'>) is \
                     not supported.",
                ));
            }
        };
        Ok(Self {
            protocol,
            bin_mode,
            meas_level,
            meas_return,
            meas_return_cols,
            n_qubits,
            shots,
        })
    }
}
