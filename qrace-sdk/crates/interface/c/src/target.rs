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

//! What a circuit is fitted to: the qubits, couplings and gates of a device.

use std::ffi::c_char;

use qrace_sdk::{Error, ErrorKind, MAX_TARGET_QUBITS, Target};

use crate::arrays::{get_array, set_array};
use crate::error::{QraceStatus, get_invalid, run};
use crate::handles::{free, get, put, set};
use crate::text::{get_text, get_texts};

/// A device, as the transpiler sees it.
pub struct QraceTarget(pub(crate) Target);

/// Two qubits of a device that a gate can be on, whichever is the first.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QraceCoupling {
    pub qubit1: usize,
    pub qubit2: usize,
}

/// Makes a device of `num_qubits` qubits, counted from 0, with these couplings and gates. A gate
/// has its name in `stdgates.inc`, or is `U`. More than 2048 qubits are `QRACE_UNSUPPORTED`.
///
/// On success `*target` is a handle to free with `qrace_target_free`; on failure it is null.
///
/// # Safety
///
/// `couplings` must point to `coupling_count` couplings, `basis_gates` to `basis_gate_count`
/// pointers to zero-terminated text, and `target` to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_target_new(
    num_qubits: usize,
    couplings: *const QraceCoupling,
    coupling_count: usize,
    basis_gates: *const *const c_char,
    basis_gate_count: usize,
    target: *mut *mut QraceTarget,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(target, "target", || {
            if num_qubits > MAX_TARGET_QUBITS {
                let message = format!(
                    "a target has {MAX_TARGET_QUBITS} qubits at most, and not {num_qubits}"
                );
                return Err(Error::new(ErrorKind::Unsupported, message));
            }
            let mut pairs = Vec::new();
            for coupling in get_array(couplings, coupling_count, "couplings")? {
                pairs.push((coupling.qubit1, coupling.qubit2));
            }
            let basis_gates = get_texts(basis_gates, basis_gate_count, "basis_gates")?;
            Ok(QraceTarget(Target::new(num_qubits, &pairs, &basis_gates)))
        })
    }
}

/// Makes the device a device configuration of qrace-control describes, from the text of its JSON or
/// YAML file. Qubits and couplings that are not calibrated are left out.
///
/// On success `*target` is a handle to free with `qrace_target_free`; on failure it
/// is null.
///
/// # Safety
///
/// `text` must be zero-terminated text, and `target` must point to memory a pointer can be written
/// to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_target_from_device_config(
    text: *const c_char,
    target: *mut *mut QraceTarget,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(target, "target", || {
            Ok(QraceTarget(Target::from_device_config(get_text(
                text, "text",
            )?)?))
        })
    }
}

/// Makes a device that is the same as another, and apart from it: a circuit may be fitted to one
/// on a thread while the other is used, or freed.
///
/// On success `*copy` is a handle to free with `qrace_target_free`; on failure it is null.
///
/// # Safety
///
/// `target` must be a handle of a target, and `copy` must point to memory a pointer can be written
/// to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_target_copy(
    target: *const QraceTarget,
    copy: *mut *mut QraceTarget,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(copy, "copy", || {
            let handle = get(target, "target")?;
            Ok(QraceTarget(handle.0.clone()))
        })
    }
}

/// Writes to `*qubits` the numbers of the device's qubits, and to `*qubit_count` how many there
/// are. The array is the target's, and valid until the target is freed. On a failure neither is
/// written.
///
/// # Safety
///
/// `target` must be a handle of a target, and `qubits` and `qubit_count` must point to memory a
/// pointer and a `size_t` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_target_get_qubits(
    target: *const QraceTarget,
    qubits: *mut *const usize,
    qubit_count: *mut usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(target, "target") }?;
        let values = &handle.0.qubits;
        let names = ["qubits", "qubit_count"];
        // SAFETY: as the caller guarantees.
        unsafe { set_array(qubits, qubit_count, names, values.as_ptr(), values.len()) }
    })
}

/// Writes to `*count` how many couplings the device has.
///
/// # Safety
///
/// `target` must be a handle of a target, and `count` must point to memory a `size_t` can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_target_get_coupling_count(
    target: *const QraceTarget,
    count: *mut usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(target, "target") }?;
        // SAFETY: as the caller guarantees.
        unsafe { set(count, "count", handle.0.coupling_map.len()) }
    })
}

/// Writes to `*coupling` the coupling at an index.
///
/// # Safety
///
/// `target` must be a handle of a target, and `coupling` must point to memory an `QraceCoupling` can
/// be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_target_get_coupling(
    target: *const QraceTarget,
    index: usize,
    coupling: *mut QraceCoupling,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(target, "target") }?;
        let couplings = &handle.0.coupling_map;
        let Some((qubit1, qubit2)) = couplings.get(index).copied() else {
            let message = format!(
                "there is no coupling {index}: the target has {}",
                couplings.len()
            );
            return Err(get_invalid(message));
        };
        // SAFETY: as the caller guarantees.
        unsafe { set(coupling, "coupling", QraceCoupling { qubit1, qubit2 }) }
    })
}

/// Frees a target. Passing null does nothing.
///
/// # Safety
///
/// `target` must be null or a handle of a target that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_target_free(target: *mut QraceTarget) {
    // SAFETY: as the caller guarantees.
    unsafe { free(target) }
}
