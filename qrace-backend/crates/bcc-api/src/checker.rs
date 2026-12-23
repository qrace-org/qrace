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

//! The check of an uploaded job's circuits, which refuses what the device cannot run

use bcc_config::device_parameters::BackendConfig;

use crate::jobfile::JobFile;

/// Why a job's circuits are refused
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CircuitRefusal {
    /// a circuit the device does not take, answered with 422
    InvalidCircuit {
        message: String,
        circuit_index: usize,
        line: Option<u64>,
        column: Option<u64>,
    },
    /// a pulse-level job its project may not send, answered with 403
    Unauthorized(String),
    /// a pulse-level block beyond the device's limits, answered with 400
    InvalidRequest(String),
    /// the check itself failed, answered with 500
    Internal(String),
}

/// Checks a job's circuits against the device as it is uploaded
///
/// It runs on a thread of the blocking pool, so it may take as long as reading the
/// circuits takes.
pub trait CircuitChecker: Send + Sync + 'static {
    fn check(
        &self,
        config: &BackendConfig,
        job: &JobFile,
        is_pulse_allowed: bool,
    ) -> Result<(), CircuitRefusal>;
}

/// Takes every circuit: what there is until the circuits are read in Rust
#[derive(Debug, Clone, Copy, Default)]
pub struct AcceptAll;

impl CircuitChecker for AcceptAll {
    fn check(&self, _: &BackendConfig, _: &JobFile, _: bool) -> Result<(), CircuitRefusal> {
        Ok(())
    }
}
