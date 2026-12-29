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

//! The C ABI's jobs: circuits that were sent to a quantum computer.

use std::ffi::{CString, c_char};
use std::time::Duration;

use qrace_sdk::{Job, JobResult, JobStatus, Result};

use crate::counts::QraceCounts;
use crate::error::{QraceStatus, get_invalid, run};
use crate::handles::{free, get, put, set};
use crate::text::get_c_string;

/// Circuits that were sent to a quantum computer.
pub struct QraceJob {
    job: Job,
    // C reads text that ends in a zero byte, which Rust's own has not.
    job_id: CString,
}

/// What the circuits of a job measured.
pub struct QraceJobResult(JobResult);

/// How far a job is.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum QraceJobStatus {
    /// It waits for its turn.
    QRACE_JOB_QUEUED = 0,
    QRACE_JOB_RUNNING = 1,
    /// It ran, and what it measured can be read.
    QRACE_JOB_DONE = 2,
    QRACE_JOB_CANCELLED = 3,
    QRACE_JOB_FAILED = 4,
}

impl QraceJob {
    pub(crate) fn new(job: Job) -> Result<Self> {
        let job_id = get_c_string(job.job_id())?;
        Ok(Self { job, job_id })
    }
}

/// Writes to `*job_id` the id that the server knows the job by, for `qrace_provider_get_job`.
///
/// It is zero-terminated text the job owns: do not free it. It is valid until the job is freed.
///
/// # Safety
///
/// `job` must be a handle of a job, and `job_id` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_job_get_id(
    job: *const QraceJob,
    job_id: *mut *const c_char,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(job, "job") }?;
        // SAFETY: as the caller guarantees.
        unsafe { set(job_id, "job_id", handle.job_id.as_ptr()) }
    })
}

/// Asks the server how far the job is, and writes it to `*job_status`.
///
/// # Safety
///
/// `job` must be a handle of a job, and `job_status` must point to memory an `QraceJobStatus` can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_job_get_status(
    job: *const QraceJob,
    job_status: *mut QraceJobStatus,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(job, "job") }?;
        let found = get_job_status(handle.job.status()?);
        // SAFETY: as the caller guarantees.
        unsafe { set(job_status, "job_status", found) }
    })
}

/// Waits until the job has ended, or for `timeout` seconds, and writes to `*job_status` how far it
/// is then. A job that has not ended is no failure: it may be waited for again.
///
/// # Safety
///
/// `job` must be a handle of a job, and `job_status` must point to memory an `QraceJobStatus` can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_job_wait(
    job: *const QraceJob,
    timeout: f64,
    job_status: *mut QraceJobStatus,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(job, "job") }?;
        let Ok(timeout) = Duration::try_from_secs_f64(timeout) else {
            let message = format!("a timeout is 0 seconds or more, and not {timeout}");
            return Err(get_invalid(message));
        };
        let found = get_job_status(handle.job.wait(Some(timeout))?);
        // SAFETY: as the caller guarantees.
        unsafe { set(job_status, "job_status", found) }
    })
}

/// Waits until the job has ended, and gives what its circuits measured. A job that failed or was
/// cancelled is refused with the reason.
///
/// On success `*result` is a handle to free with `qrace_job_result_free`; on failure it is null.
///
/// # Safety
///
/// `job` must be a handle of a job, and `result` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_job_get_result(
    job: *const QraceJob,
    result: *mut *mut QraceJobResult,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(result, "result", || {
            let handle = get(job, "job")?;
            Ok(QraceJobResult(handle.job.result()?))
        })
    }
}

/// Asks the backend to cancel the job. At a frontend, only the program that sent a job can.
///
/// # Safety
///
/// `job` must be a handle of a job.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_job_cancel(job: *const QraceJob) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(job, "job") }?;
        handle.job.cancel()
    })
}

/// Writes to `*count` how many circuits the job had.
///
/// # Safety
///
/// `result` must be a handle of the result of a job, and `count` must point to memory a `size_t`
/// can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_job_result_get_circuit_count(
    result: *const QraceJobResult,
    count: *mut usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let result = unsafe { get(result, "result") }?;
        // SAFETY: as the caller guarantees.
        unsafe { set(count, "count", result.0.counts.len()) }
    })
}

/// Gives how many shots gave each value of the bits of the circuit at `index`, from 0.
///
/// On success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null.
///
/// # Safety
///
/// `result` must be a handle of the result of a job, and `counts` must point to memory a pointer
/// can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_job_result_get_counts(
    result: *const QraceJobResult,
    index: usize,
    counts: *mut *mut QraceCounts,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(counts, "counts", || {
            let result = get(result, "result")?;
            let Some(found) = result.0.counts.get(index) else {
                let count = result.0.counts.len();
                let message = format!("there is no circuit {index}: the job had {count}");
                return Err(get_invalid(message));
            };
            QraceCounts::new(found.clone())
        })
    }
}

/// Writes to `*shots` how many times each circuit was run.
///
/// # Safety
///
/// `result` must be a handle of the result of a job, and `shots` must point to memory a `uint64_t`
/// can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_job_result_get_shots(
    result: *const QraceJobResult,
    shots: *mut u64,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let result = unsafe { get(result, "result") }?;
        // SAFETY: as the caller guarantees.
        unsafe { set(shots, "shots", result.0.shots) }
    })
}

/// Frees a job, which goes on running. Passing null does nothing.
///
/// # Safety
///
/// `job` must be null or a handle of a job that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_job_free(job: *mut QraceJob) {
    // SAFETY: as the caller guarantees.
    unsafe { free(job) }
}

/// Frees the result of a job. Passing null does nothing.
///
/// # Safety
///
/// `result` must be null or a handle of the result of a job that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_job_result_free(result: *mut QraceJobResult) {
    // SAFETY: as the caller guarantees.
    unsafe { free(result) }
}

fn get_job_status(status: JobStatus) -> QraceJobStatus {
    match status {
        JobStatus::Queued => QraceJobStatus::QRACE_JOB_QUEUED,
        JobStatus::Running => QraceJobStatus::QRACE_JOB_RUNNING,
        JobStatus::Done => QraceJobStatus::QRACE_JOB_DONE,
        JobStatus::Cancelled => QraceJobStatus::QRACE_JOB_CANCELLED,
        JobStatus::Failed => QraceJobStatus::QRACE_JOB_FAILED,
    }
}
