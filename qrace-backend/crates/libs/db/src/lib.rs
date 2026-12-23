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

//! The SQL database of the Backend Control Computer, SQLite or PostgreSQL, in the schema and
//! formats the Python backend keeps, so that either can run on it

mod bookings;
mod db;
mod devices;
mod dispatch;
mod error;
mod job;
mod jobs;
mod lock;
mod migrations;
mod mss;
mod recalibrations;
mod sql;
pub mod time;

pub use bookings::{Booking, BookingColumn, BookingQuery, User};
pub use db::{Db, ImmediateTransaction};
pub use devices::DeviceParameters;
pub use dispatch::{ClaimedJob, ExecutionClaim};
pub use error::DbError;
pub use job::{
    Job, JobResult, JobResultCircuit, JobStatus, Memory, Stage, TimestampPair, Timestamps,
};
pub use jobs::{JobError, JobsStore};
pub use lock::FileLock;
pub use migrations::{HEAD, current_revision, migrate, upgrade_to};
pub use mss::KeptEvent;
pub use recalibrations::Recalibration;
pub use sqlx::Error as SqlError;
