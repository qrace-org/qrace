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

//! Circuits made of others: one after another, undone, controlled and repeated.

use crate::arrays::get_array;
use crate::circuit::QraceQuantumCircuit;
use crate::error::QraceStatus;
use crate::handles::{get, put};

/// Makes a circuit with another after it: qubit `n` of `other` is `qubits[n]` of `circuit`, and
/// bit `n` is `clbits[n]`. With no qubits given they are the first of `circuit`, and so with the
/// bits.
///
/// `circuit` keeps its program and its parameters. `other` is written as the instructions it
/// comes to, so its parameters need values. On success `*composed` is a handle to free with
/// `qrace_quantum_circuit_free`; on failure it is null. A `circuit` that defines a gate of
/// `stdgates.inc` itself is `QRACE_UNSUPPORTED`, and one with an `end` is `QRACE_INVALID_INPUT`.
///
/// # Safety
///
/// `circuit` and `other` must be handles of circuits, `qubits` must point to `qubit_count` numbers
/// and `clbits` to `clbit_count`, and `composed` to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_quantum_circuit_compose(
    circuit: *const QraceQuantumCircuit,
    other: *const QraceQuantumCircuit,
    qubits: *const usize,
    qubit_count: usize,
    clbits: *const usize,
    clbit_count: usize,
    composed: *mut *mut QraceQuantumCircuit,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(composed, "composed", || {
            let handle = get(circuit, "circuit")?;
            let other = get(other, "other")?;
            let qubits = get_array(qubits, qubit_count, "qubits")?;
            let clbits = get_array(clbits, clbit_count, "clbits")?;
            QraceQuantumCircuit::new(handle.circuit.compose(&other.circuit, qubits, clbits)?)
        })
    }
}

/// Makes the circuit that undoes another: the inverse of each gate, the last first. A circuit that
/// measures, resets, sets a bit or has an `if` or a `switch` on a bit is `QRACE_INVALID_INPUT`.
///
/// On success `*inverse` is a handle to free with `qrace_quantum_circuit_free`; on failure it
/// is null.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit, and `inverse` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_quantum_circuit_inverse(
    circuit: *const QraceQuantumCircuit,
    inverse: *mut *mut QraceQuantumCircuit,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(inverse, "inverse", || {
            let handle = get(circuit, "circuit")?;
            QraceQuantumCircuit::new(handle.circuit.inverse()?)
        })
    }
}

/// Makes the circuit that does what another does where `num_ctrl_qubits` more qubits are all 1.
/// They are its first qubits, in a register `control`. A circuit that measures, resets, sets a
/// bit or has an `if` or a `switch` on a bit is `QRACE_INVALID_INPUT`.
///
/// On success `*controlled` is a handle to free with `qrace_quantum_circuit_free`; on failure it
/// is null.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit, and `controlled` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_quantum_circuit_control(
    circuit: *const QraceQuantumCircuit,
    num_ctrl_qubits: usize,
    controlled: *mut *mut QraceQuantumCircuit,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(controlled, "controlled", || {
            let handle = get(circuit, "circuit")?;
            QraceQuantumCircuit::new(handle.circuit.control(num_ctrl_qubits)?)
        })
    }
}

/// Makes the circuit that does another `exponent` times, or its inverse if that is below 0. One of
/// more than 1,000,000 instructions is `QRACE_UNSUPPORTED`.
///
/// On success `*power` is a handle to free with `qrace_quantum_circuit_free`; on failure it
/// is null.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit, and `power` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_quantum_circuit_power(
    circuit: *const QraceQuantumCircuit,
    exponent: i32,
    power: *mut *mut QraceQuantumCircuit,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(power, "power", || {
            let handle = get(circuit, "circuit")?;
            QraceQuantumCircuit::new(handle.circuit.power(exponent)?)
        })
    }
}
