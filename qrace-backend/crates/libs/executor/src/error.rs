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

//! Why the executor could not do what it was asked, and what a job says of it

use std::path::PathBuf;

use bcc_calibrator::CalibratorError;
use bcc_circuits::{CircuitError, DeviceError, SetupError};
use bcc_config::ConfigError;
use bcc_results::ResultsError;

/// What a failed job says of an error that is not of its own making
pub const UNEXPECTED_ERROR: &str = "unexpected error during execution";

#[derive(Debug, thiserror::Error)]
pub enum ExecutorError {
    /// A circuit the device does not take, or one that could not be worked on
    #[error(transparent)]
    Circuit(#[from] CircuitError),
    #[error(transparent)]
    Setup(#[from] SetupError),
    #[error(transparent)]
    Config(#[from] ConfigError),
    #[error(transparent)]
    Device(#[from] DeviceError),
    #[error(transparent)]
    Results(#[from] ResultsError),
    #[error(transparent)]
    Calibrator(#[from] CalibratorError),
    #[error(transparent)]
    Rfqontrol(#[from] rfqontrol::Error),
    /// Instruments and a backend config that do not go together
    #[error("{0}")]
    Refused(String),
    #[error("{}: {error}", file.display())]
    Io {
        file: PathBuf,
        error: std::io::Error,
    },
}

impl ExecutorError {
    pub(crate) fn io(file: impl Into<PathBuf>, error: std::io::Error) -> Self {
        Self::Io {
            file: file.into(),
            error,
        }
    }

    /// The reason a job that failed of this gives: its own message where the job is at
    /// fault, as the Python backend's _fail_on_error
    pub fn failure_reason(&self) -> String {
        match self {
            Self::Circuit(error @ CircuitError::Unsupported(_)) => error.to_string(),
            Self::Config(error @ ConfigError::Invalid(_)) => error.to_string(),
            _ => UNEXPECTED_ERROR.to_owned(),
        }
    }
}
