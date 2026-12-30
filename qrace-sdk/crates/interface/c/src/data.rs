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

//! The C ABI's file of all that a job measured.

use std::ffi::{CString, c_char};

use qrace_sdk::{JobData, Measurement, Result};

use crate::arrays::set_array;
use crate::error::{QraceStatus, get_invalid, run};
use crate::handles::{free, get, put, set};
use crate::job::QraceJob;
use crate::measurement::{QraceMeasLevel, QraceMeasReturnType};
use crate::statevector::QraceComplex;
use crate::text::{get_c_string, get_text};

/// All that a job measured, whatever its level: a point in the IQ plane of each shot, or the
/// signal itself.
pub struct QraceJobData {
    data: JobData,
    // C reads text that ends in a zero byte, which Rust's own has not.
    job_id: CString,
}

/// How a job was measured.
#[repr(C)]
#[derive(Debug)]
pub struct QraceJobDataInfo {
    /// Zero-terminated text the data own, valid until they are freed.
    pub job_id: *const c_char,
    pub meas_level: QraceMeasLevel,
    pub meas_return: QraceMeasReturnType,
    /// How many times each circuit was run.
    pub shots: u64,
    pub measurement_count: usize,
}

/// One measurement of a circuit.
#[repr(C)]
#[derive(Debug)]
pub struct QraceMeasurement {
    /// The place of the circuit in the job, from 0.
    pub circuit: usize,
    /// The number that the backend's owners know the qubit by, as 12 of `q12`.
    pub qubit: i64,
    /// The bit of the circuit that it was measured into.
    pub clbit: usize,
    /// At `QRACE_MEAS_RAW`, the frequency that the signal is still at, in Hz; 0 at the others.
    pub frequency: f64,
    /// At `QRACE_MEAS_RAW`, the seconds from where the phase of that frequency is zero to the
    /// first point; 0 at the others.
    pub start: f64,
}

/// Waits until the job has ended, and gets all that it measured: also at `QRACE_MEAS_CLASSIFIED`,
/// the points that the bits were worked out from. A job that a frontend knows gives it only to the
/// program that sent it.
///
/// On success `*data` is a handle to free with `qrace_job_data_free`; on failure it is null.
///
/// # Safety
///
/// `job` must be a handle of a job, and `data` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_job_get_data(
    job: *const QraceJob,
    data: *mut *mut QraceJobData,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(data, "data", || {
            QraceJobData::new(get(job, "job")?.job.data()?)
        })
    }
}

/// Waits until the job has ended, and saves the file of all that it measured, over any file at
/// `path`. It is a `.npz` file, which `qrace_job_data_read` reads, and so does numpy.
///
/// # Safety
///
/// `job` must be a handle of a job, and `path` zero-terminated text.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_job_save_data(
    job: *const QraceJob,
    path: *const c_char,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(job, "job") }?;
        // SAFETY: as the caller guarantees.
        let path = unsafe { get_text(path, "path") }?;
        handle.job.save_data(path)
    })
}

/// Reads a file that `qrace_job_save_data` wrote.
///
/// On success `*data` is a handle to free with `qrace_job_data_free`; on failure it is null.
///
/// # Safety
///
/// `path` must be zero-terminated text, and `data` must point to memory a pointer can be written
/// to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_job_data_read(
    path: *const c_char,
    data: *mut *mut QraceJobData,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(data, "data", || {
            QraceJobData::new(JobData::read(get_text(path, "path")?)?)
        })
    }
}

/// Writes to `*info` how the job was measured.
///
/// # Safety
///
/// `data` must be a handle of the data of a job, and `info` must point to memory a
/// `QraceJobDataInfo` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_job_data_get_info(
    data: *const QraceJobData,
    info: *mut QraceJobDataInfo,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(data, "data") }?;
        let found = QraceJobDataInfo {
            job_id: handle.job_id.as_ptr(),
            meas_level: handle.data.meas_level.into(),
            meas_return: handle.data.meas_return.into(),
            shots: handle.data.shots,
            measurement_count: handle.data.measurements.len(),
        };
        // SAFETY: as the caller guarantees.
        unsafe { set(info, "info", found) }
    })
}

/// Writes to `*measurement` what the measurement at `index`, from 0, was of. Those of the first
/// circuit come first, in the order they were made.
///
/// # Safety
///
/// `data` must be a handle of the data of a job, and `measurement` must point to memory a
/// `QraceMeasurement` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_job_data_get_measurement(
    data: *const QraceJobData,
    index: usize,
    measurement: *mut QraceMeasurement,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let found = unsafe { get(data, "data") }?.get_measurement(index)?;
        let found = QraceMeasurement {
            circuit: found.circuit,
            qubit: found.qubit,
            clbit: found.clbit,
            frequency: found.frequency.unwrap_or_default(),
            start: found.start.unwrap_or_default(),
        };
        // SAFETY: as the caller guarantees.
        unsafe { set(measurement, "measurement", found) }
    })
}

/// Gives the points of the measurement at `index`, from 0: one for each shot, or only their mean;
/// at `QRACE_MEAS_RAW`, the signal at each nanosecond.
///
/// `*points` is an array of the data's, of `*point_count` points: do not free it. It is valid until
/// the data are freed.
///
/// # Safety
///
/// `data` must be a handle of the data of a job, and `points` and `point_count` must point to
/// memory a pointer and a `size_t` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_job_data_get_points(
    data: *const QraceJobData,
    index: usize,
    points: *mut *const QraceComplex,
    point_count: *mut usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let found = &unsafe { get(data, "data") }?.get_measurement(index)?.points;
        // A `Complex64` is laid out as a `QraceComplex` is.
        let first = found.as_ptr().cast::<QraceComplex>();
        let names = ["points", "point_count"];
        // SAFETY: as the caller guarantees.
        unsafe { set_array(points, point_count, names, first, found.len()) }
    })
}

/// Frees the data of a job. Passing null does nothing.
///
/// # Safety
///
/// `data` must be null or a handle of the data of a job that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_job_data_free(data: *mut QraceJobData) {
    // SAFETY: as the caller guarantees.
    unsafe { free(data) }
}

impl QraceJobData {
    fn new(data: JobData) -> Result<Self> {
        let job_id = get_c_string(&data.job_id)?;
        Ok(Self { data, job_id })
    }

    fn get_measurement(&self, index: usize) -> Result<&Measurement> {
        let measurements = &self.data.measurements;
        measurements.get(index).ok_or_else(|| {
            let count = measurements.len();
            get_invalid(format!(
                "there is no measurement {index}: the job made {count}"
            ))
        })
    }
}
