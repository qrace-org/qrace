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

use qrace_sdk::{Complex64, Job, JobResult, JobStatus, MeasLevel, Result};

use crate::arrays::set_array;
use crate::counts::QraceCounts;
use crate::error::{QraceStatus, get_invalid, run};
use crate::handles::{free, get, put, set};
use crate::measurement::QraceMeasLevel;
use crate::statevector::QraceComplex;
use crate::text::{get_c_string, put_text};

/// Circuits that were sent to a quantum computer.
pub struct QraceJob {
    pub(crate) job: Job,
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
/// `job` must be a handle of a job, and `job_status` must point to memory a `QraceJobStatus` can be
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
/// `job` must be a handle of a job, and `job_status` must point to memory a `QraceJobStatus` can be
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
        unsafe { set(count, "count", result.get_circuit_count()) }
    })
}

/// Gives how many shots gave each value of the bits of the circuit at `index`, from 0. There are
/// counts at `QRACE_MEAS_CLASSIFIED` only.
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
            result.check_bits()?;
            QraceCounts::new(result.get_of_circuit(&result.0.counts, index)?.clone())
        })
    }
}

/// Gives the value of the bits of each shot of the circuit at `index`, from 0, as a line of text
/// for each, in the order the shots were run. They are at `QRACE_MEAS_CLASSIFIED` only.
///
/// On success `*memory` is text to free with `qrace_free_string`; on failure it is null.
///
/// # Safety
///
/// `result` must be a handle of the result of a job, and `memory` must point to memory a pointer
/// can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_job_result_get_memory(
    result: *const QraceJobResult,
    index: usize,
    memory: *mut *mut c_char,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put_text(memory, "memory", || {
            let result = get(result, "result")?;
            result.check_bits()?;
            Ok(result.get_of_circuit(&result.0.memory, index)?.join("\n"))
        })
    }
}

/// Writes to `*count` how many bits of the circuit at `index`, from 0, have points: those that it
/// measured. There are points at `QRACE_MEAS_KERNELED` and at `QRACE_MEAS_RAW` only.
///
/// # Safety
///
/// `result` must be a handle of the result of a job, and `count` must point to memory a `size_t`
/// can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_job_result_get_measured_bit_count(
    result: *const QraceJobResult,
    index: usize,
    count: *mut usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let bits = unsafe { get(result, "result") }?.get_points(index)?;
        // SAFETY: as the caller guarantees.
        unsafe { set(count, "count", bits.len()) }
    })
}

/// Gives the points of a measured bit of the circuit at `index`, both from 0, the lowest bit first:
/// at `QRACE_MEAS_KERNELED` a point for each shot, or only their mean; at `QRACE_MEAS_RAW` the
/// signal at each nanosecond.
///
/// `*points` is an array of the result's, of `*point_count` points: do not free it. It is valid
/// until the result is freed.
///
/// # Safety
///
/// `result` must be a handle of the result of a job, and `points` and `point_count` must point to
/// memory a pointer and a `size_t` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_job_result_get_points(
    result: *const QraceJobResult,
    index: usize,
    measured_bit: usize,
    points: *mut *const QraceComplex,
    point_count: *mut usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let bits = unsafe { get(result, "result") }?.get_points(index)?;
        let Some(found) = bits.get(measured_bit) else {
            let count = bits.len();
            let message =
                format!("there is no measured bit {measured_bit}: the circuit has {count}");
            return Err(get_invalid(message));
        };
        // A `Complex64` is laid out as a `QraceComplex` is.
        let first = found.as_ptr().cast::<QraceComplex>();
        let names = ["points", "point_count"];
        // SAFETY: as the caller guarantees.
        unsafe { set_array(points, point_count, names, first, found.len()) }
    })
}

/// Writes to `*meas_level` how far the backend worked out what it measured.
///
/// # Safety
///
/// `result` must be a handle of the result of a job, and `meas_level` must point to memory a
/// `QraceMeasLevel` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_job_result_get_meas_level(
    result: *const QraceJobResult,
    meas_level: *mut QraceMeasLevel,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let result = unsafe { get(result, "result") }?;
        // SAFETY: as the caller guarantees.
        unsafe { set(meas_level, "meas_level", result.0.meas_level.into()) }
    })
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

impl QraceJobResult {
    fn get_circuit_count(&self) -> usize {
        // Bits have counts and points have none, circuit by circuit.
        self.0.counts.len().max(self.0.points.len())
    }

    fn get_of_circuit<'a, T>(&self, values: &'a [T], index: usize) -> Result<&'a T> {
        values.get(index).ok_or_else(|| {
            let count = self.get_circuit_count();
            get_invalid(format!("there is no circuit {index}: the job had {count}"))
        })
    }

    fn check_bits(&self) -> Result<()> {
        match self.0.meas_level {
            MeasLevel::Classified => Ok(()),
            _ => {
                let message =
                    "the bits are worked out at measurement level 2 only: read the points";
                Err(get_invalid(message.to_owned()))
            }
        }
    }

    /// The points of each measured bit of a circuit.
    fn get_points(&self, index: usize) -> Result<&Vec<Vec<Complex64>>> {
        if self.0.meas_level == MeasLevel::Classified {
            let message = "a result has points at measurement levels 0 and 1 only: at level 2 they \
                           are in the data of the job";
            return Err(get_invalid(message.to_owned()));
        }
        self.get_of_circuit(&self.0.points, index)
    }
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
