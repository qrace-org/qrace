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

//! The jobs: the files they are uploaded as, how they are kept, and their queue

pub mod file;
mod job;
pub mod queue;
mod store;
pub mod updates;

pub use file::JobFile;
pub use job::{
    Job, JobResult, JobResultCircuit, JobStatus, Memory, Stage, TimestampPair, Timestamps,
};
pub use queue::{ClaimedJob, ExecutionClaim};
pub use store::{JobError, JobsStore};
