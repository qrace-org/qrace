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

//! The rfqontrol executor: each circuit of a job, as it was written, compiled by rfqontrol for
//! the device's Qblox clusters and run on them, or on its twin of a simulated chip
//!
//! Its calls block. Those that compile circuits, [`RfqontrolExecutor::to_circuit_experiments`],
//! [`preprocess_circuits`] and [`run_job`], need the stack of a
//! [`CircuitPool`](bcc_circuits::CircuitPool) thread.

mod error;
mod executor;
mod folders;
mod jobs;
mod shared;
pub mod twin;

pub use bcc_calibrator::{CalibratorError, Cancellation, check_recipes};
pub use error::{ExecutorError, UNEXPECTED_ERROR};
pub use executor::{ExecutorOptions, RfqontrolExecutor, Timeouts};
pub use folders::{ExperimentLogger, create_exp_folder, generate_tuid, locate_experiment_folder};
pub use jobs::{
    ExperimentMetadata, create_experiment_folder, get_expt_metadata_file, preprocess_circuits,
    run_job,
};
pub use shared::{Executor, SharedExecutor, share};
