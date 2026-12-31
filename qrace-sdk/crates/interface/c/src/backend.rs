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

//! The C ABI's quantum computers, which run circuits as jobs.

use std::ffi::{CString, c_char};

use qrace::{Backend, QuantumCircuit, Result, RunOptions};

use crate::circuit::QraceQuantumCircuit;
use crate::error::{QraceStatus, run};
use crate::handles::{free, get, get_mut, put, set};
use crate::job::QraceJob;
use crate::measurement::{QraceMeasLevel, QraceMeasReturnType};
use crate::target::QraceTarget;
use crate::text::{get_c_string, get_text};

/// A quantum computer that a server knows.
pub struct QraceBackend {
    pub(crate) backend: Backend,
    // C reads text that ends in a zero byte, which Rust's own has not.
    name: CString,
    version: CString,
    description: CString,
}

/// What a server says of a quantum computer.
#[repr(C)]
#[derive(Debug)]
pub struct QraceBackendInfo {
    /// Zero-terminated text the backend owns, valid until it is freed, as are the two below.
    pub name: *const c_char,
    pub version: *const c_char,
    /// What its owners say of it, or empty text.
    pub description: *const c_char,
    pub num_qubits: usize,
    pub is_online: bool,
    pub is_simulator: bool,
}

/// Circuits to be sent as one job.
pub struct QraceCircuits(Vec<QuantumCircuit>);

/// How the circuits of a job are run.
pub struct QraceRunOptions(RunOptions);

impl QraceBackend {
    pub(crate) fn new(backend: Backend) -> Result<Self> {
        Ok(Self {
            name: get_c_string(&backend.name)?,
            version: get_c_string(&backend.version)?,
            description: get_c_string(&backend.description)?,
            backend,
        })
    }
}

/// Writes to `*info` what the server said of the backend when it was asked for it.
///
/// # Safety
///
/// `backend` must be a handle of a backend, and `info` must point to memory a `QraceBackendInfo` can
/// be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_backend_get_info(
    backend: *const QraceBackend,
    info: *mut QraceBackendInfo,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(backend, "backend") }?;
        let found = QraceBackendInfo {
            name: handle.name.as_ptr(),
            version: handle.version.as_ptr(),
            description: handle.description.as_ptr(),
            num_qubits: handle.backend.num_qubits,
            is_online: handle.backend.is_online,
            is_simulator: handle.backend.is_simulator,
        };
        // SAFETY: as the caller guarantees.
        unsafe { set(info, "info", found) }
    })
}

/// Asks the server for the gates of the backend and the qubits it couples, as its latest
/// calibration has them: what to transpile a circuit to before it is run.
///
/// On success `*target` is a handle to free with `qrace_target_free`; on failure it is null.
///
/// # Safety
///
/// `backend` must be a handle of a backend, and `target` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_backend_get_target(
    backend: *const QraceBackend,
    target: *mut *mut QraceTarget,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(target, "target", || {
            let handle = get(backend, "backend")?;
            Ok(QraceTarget(handle.backend.target()?))
        })
    }
}

/// Makes a list of circuits, empty, to be sent as one job.
///
/// On success `*circuits` is a handle to free with `qrace_circuits_free`; on failure it is null.
///
/// # Safety
///
/// `circuits` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_circuits_new(circuits: *mut *mut QraceCircuits) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe { put(circuits, "circuits", || Ok(QraceCircuits(Vec::new()))) }
}

/// Adds a copy of a circuit to the end of the list.
///
/// # Safety
///
/// `circuits` must be a handle of a list of circuits that nothing else uses meanwhile, and
/// `circuit` a handle of a circuit.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_circuits_add(
    circuits: *mut QraceCircuits,
    circuit: *const QraceQuantumCircuit,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let circuits = unsafe { get_mut(circuits, "circuits") }?;
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(circuit, "circuit") }?;
        circuits.0.push(handle.circuit.clone());
        Ok(())
    })
}

/// Makes the options of a job: 1024 shots, of which the bits are sent.
///
/// On success `*options` is a handle to free with `qrace_run_options_free`; on failure it is null.
///
/// # Safety
///
/// `options` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_run_options_new(options: *mut *mut QraceRunOptions) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(options, "options", || {
            Ok(QraceRunOptions(RunOptions::default()))
        })
    }
}

/// Sets how many times each circuit is run.
///
/// # Safety
///
/// `options` must be a handle of options that nothing else uses meanwhile.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_run_options_set_shots(
    options: *mut QraceRunOptions,
    shots: u64,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let options = unsafe { get_mut(options, "options") }?;
        options.0.shots = shots;
        Ok(())
    })
}

/// Sets how far the backend works out what it measures: `QRACE_MEAS_CLASSIFIED` unless this is
/// called.
///
/// # Safety
///
/// `options` must be a handle of options that nothing else uses meanwhile.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_run_options_set_meas_level(
    options: *mut QraceRunOptions,
    meas_level: QraceMeasLevel,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let options = unsafe { get_mut(options, "options") }?;
        options.0.meas_level = meas_level.into();
        Ok(())
    })
}

/// Sets whether the backend sends the points of each shot, as it does at
/// `QRACE_MEAS_KERNELED` unless this is called, or only their mean, which is all there is at
/// `QRACE_MEAS_RAW`. Bits always come shot by shot.
///
/// # Safety
///
/// `options` must be a handle of options that nothing else uses meanwhile.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_run_options_set_meas_return(
    options: *mut QraceRunOptions,
    meas_return: QraceMeasReturnType,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let options = unsafe { get_mut(options, "options") }?;
        options.0.meas_return = Some(meas_return.into());
        Ok(())
    })
}

/// Sets the project whose time the job takes, by its id. A token that is for a project says it already,
/// and a runner has no projects.
///
/// # Safety
///
/// `options` must be a handle of options that nothing else uses meanwhile, and `project_id`
/// zero-terminated text.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_run_options_set_project_id(
    options: *mut QraceRunOptions,
    project_id: *const c_char,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let options = unsafe { get_mut(options, "options") }?;
        // SAFETY: as the caller guarantees.
        let project_id = unsafe { get_text(project_id, "project_id") }?;
        options.0.project_id = Some(project_id.to_owned());
        Ok(())
    })
}

/// Sends circuits to be run, as one job, without waiting for it. `options` may be null for the
/// default ones.
///
/// Qubit 0 of a circuit is qubit 0 of the backend, which refuses a gate on two qubits that it does
/// not couple: a circuit of several qubits is best transpiled to `qrace_backend_get_target` first.
///
/// On success `*job` is a handle to free with `qrace_job_free`; on failure it is null.
///
/// # Safety
///
/// `backend` must be a handle of a backend, `circuits` one of a list of circuits, `options` null or
/// a handle of options, and `job` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_backend_run(
    backend: *const QraceBackend,
    circuits: *const QraceCircuits,
    options: *const QraceRunOptions,
    job: *mut *mut QraceJob,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(job, "job", || {
            let handle = get(backend, "backend")?;
            let circuits = get(circuits, "circuits")?;
            let options = match options.as_ref() {
                Some(options) => options.0.clone(),
                None => RunOptions::default(),
            };
            QraceJob::new(handle.backend.run(&circuits.0, &options)?)
        })
    }
}

/// Frees a backend. Passing null does nothing.
///
/// # Safety
///
/// `backend` must be null or a handle of a backend that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_backend_free(backend: *mut QraceBackend) {
    // SAFETY: as the caller guarantees.
    unsafe { free(backend) }
}

/// Frees a list of circuits, and not the circuits it was given. Passing null does nothing.
///
/// # Safety
///
/// `circuits` must be null or a handle of a list of circuits that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_circuits_free(circuits: *mut QraceCircuits) {
    // SAFETY: as the caller guarantees.
    unsafe { free(circuits) }
}

/// Frees the options of a job. Passing null does nothing.
///
/// # Safety
///
/// `options` must be null or a handle of options that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_run_options_free(options: *mut QraceRunOptions) {
    // SAFETY: as the caller guarantees.
    unsafe { free(options) }
}
