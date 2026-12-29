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

//! The registers of a circuit, read one by one.

use std::ffi::{CString, c_char};

use qrace_sdk::{Register, Result};

use crate::circuit::QraceQuantumCircuit;
use crate::error::{QraceStatus, get_invalid, run};
use crate::handles::{get, set};

/// Qubits or bits declared under one name.
#[repr(C)]
#[derive(Debug)]
pub struct QraceRegister {
    /// Zero-terminated text the circuit owns, valid until the circuit is freed.
    pub name: *const c_char,
    pub size: usize,
    /// Whether it is declared with a size, as `qubit[2] q;`, so that its members are `q[0]` and
    /// `q[1]`. One declared without, as `qubit q;`, is `q`.
    pub is_indexed: bool,
}

/// Writes to `*count` how many quantum registers the circuit has.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit, and `count` must point to memory a `size_t` can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_quantum_circuit_get_qreg_count(
    circuit: *const QraceQuantumCircuit,
    count: *mut usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(circuit, "circuit") }?;
        // SAFETY: as the caller guarantees.
        unsafe { set(count, "count", handle.circuit.qregs().len()) }
    })
}

/// Writes to `*qreg` the quantum register at `index`, from 0. The registers are in the order
/// of their qubits: those of a program that names hardware qubits come first, `$0` and up.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit, and `qreg` must point to memory an `QraceRegister`
/// can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_quantum_circuit_get_qreg(
    circuit: *const QraceQuantumCircuit,
    index: usize,
    qreg: *mut QraceRegister,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(circuit, "circuit") }?;
        let register = get_register(handle.circuit.qregs(), &handle.qreg_names, index)?;
        // SAFETY: as the caller guarantees.
        unsafe { set(qreg, "qreg", register) }
    })
}

/// Writes to `*count` how many classical registers the circuit has.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit, and `count` must point to memory a `size_t` can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_quantum_circuit_get_creg_count(
    circuit: *const QraceQuantumCircuit,
    count: *mut usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(circuit, "circuit") }?;
        // SAFETY: as the caller guarantees.
        unsafe { set(count, "count", handle.circuit.cregs().len()) }
    })
}

/// Writes to `*creg` the classical register at `index`, from 0. The registers are in the order
/// of their bits.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit, and `creg` must point to memory an `QraceRegister`
/// can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_quantum_circuit_get_creg(
    circuit: *const QraceQuantumCircuit,
    index: usize,
    creg: *mut QraceRegister,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(circuit, "circuit") }?;
        let register = get_register(handle.circuit.cregs(), &handle.creg_names, index)?;
        // SAFETY: as the caller guarantees.
        unsafe { set(creg, "creg", register) }
    })
}

/// The register at an index, with its name as the circuit's handle keeps it for C.
fn get_register(registers: &[Register], names: &[CString], index: usize) -> Result<QraceRegister> {
    let (Some(register), Some(name)) = (registers.get(index), names.get(index)) else {
        let count = registers.len();
        let message = format!("there is no register {index}: the circuit has {count}");
        return Err(get_invalid(message));
    };
    Ok(QraceRegister {
        name: name.as_ptr(),
        size: register.size,
        is_indexed: register.is_indexed,
    })
}
