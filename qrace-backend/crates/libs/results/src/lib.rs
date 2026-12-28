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

//! A gate-level job's measurements, as the Python backend keeps them: how its circuits are
//! measured, the HDF5 result file it is downloaded as, its shots' memory and the linear
//! discrimination of its IQ points.

mod file;
mod job;
mod lda;
mod meas;
mod memory;

pub use file::{read_job_from_hdf5, save_job_in_hdf5};
pub use job::{Acquisitions, Dataset, QuantumJob};
pub use lda::apply_linear_discriminator;
pub use meas::{BinMode, MeasLevel, MeasProtocol, MeasReturn, NativeConfig};
pub use memory::{
    JobResult, JobResultCircuit, Memory, discriminate_circuit_results, get_circuit_iq_memory,
    get_job_result,
};

/// Why results cannot be read, written or made into memory
#[derive(Debug, thiserror::Error)]
pub enum ResultsError {
    #[error(transparent)]
    Hdf5(#[from] hdf5::Error),
    /// what the Python backend raises as a `ValueError`, `KeyError` and the like
    #[error("{0}")]
    Invalid(String),
}

/// The error of results that are not what they should be, saying `message`
pub(crate) fn invalid(message: impl Into<String>) -> ResultsError {
    ResultsError::Invalid(message.into())
}
