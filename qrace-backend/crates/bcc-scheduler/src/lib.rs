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

//! The workers that run the jobs: the dispatcher that claims them from the database, the
//! stages it runs them through, and the supervisor that `bcc start` runs them with
//!
//! It is services/scheduler and main.py of the Python backend.

mod deadline;
mod dispatcher;
mod executor;
mod joblog;
mod logs;
mod resources;
mod stages;
pub mod supervisor;
pub mod systemd;
mod tasks;
pub mod wakeups;

pub use deadline::WorkerDeadline;
pub use dispatcher::{
    Dispatcher, RunOutcome, SchedulerError, StopHandle, delete_expired_jobs,
    delete_expired_recalibrations, fail_jobs_queued_too_long, fail_overdue_jobs, next_change_at,
};
pub use executor::{Executor, SharedExecutor, share};
pub use joblog::JobLog;
pub use logs::{PythonFormat, repr_of};
pub use resources::{DeviceResources, ResultsReader, StartupError, load, save_all_device_params};
pub use stages::{
    log_job_error, mark_job_failed, update_job_in_mss, update_job_stage, verbose_name,
};
pub use tasks::TaskError;
