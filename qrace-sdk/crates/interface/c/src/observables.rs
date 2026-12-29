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

//! Observables: sums of Pauli strings, and what a state or counts are expected to measure of
//! one.

use std::ffi::{CString, c_char};

use qrace_sdk::{Result, SparsePauliOp};

use crate::arrays::{get_array, pair};
use crate::circuit::QraceQuantumCircuit;
use crate::counts::QraceCounts;
use crate::error::{QraceStatus, get_invalid, run};
use crate::handles::{free, get, put, set};
use crate::simulate::{QraceSimulationOptions, get_options};
use crate::statevector::QraceStatevector;
use crate::text::{get_c_string, get_texts};

/// A sum of Pauli strings, each with a number: `ZZ + 0.5 * XI`.
///
/// A string has a letter a qubit, `I`, `X`, `Y` or `Z`, with qubit 0 last, as the bits of a
/// count's key are and as Qiskit writes one.
pub struct QraceSparsePauliOp {
    pub(crate) operator: SparsePauliOp,
    /// Each string as C reads text, which an `QracePauliTerm` points to, and its number.
    terms: Vec<(CString, f64)>,
}

/// One Pauli string of an observable, and the number it is multiplied by.
#[repr(C)]
#[derive(Debug)]
pub struct QracePauliTerm {
    /// Zero-terminated text the observable owns, valid until the observable is freed.
    pub label: *const c_char,
    pub coefficient: f64,
}

/// Makes the sum of some Pauli strings: `labels[i]` is multiplied by `coefficients[i]`.
///
/// The strings are as long as one another, of 1 to 10,000 letters. On success `*observable` is a
/// handle to free with `qrace_sparse_pauli_op_free`; on failure it is null.
///
/// # Safety
///
/// `labels` must point to `label_count` pointers to zero-terminated text, `coefficients` to
/// `coefficient_count` doubles, and `observable` to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_sparse_pauli_op_from_list(
    labels: *const *const c_char,
    label_count: usize,
    coefficients: *const f64,
    coefficient_count: usize,
    observable: *mut *mut QraceSparsePauliOp,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(observable, "observable", || {
            let labels = get_texts(labels, label_count, "labels")?;
            let coefficients = get_array(coefficients, coefficient_count, "coefficients")?;
            let list = pair(&labels, coefficients, ["labels", "coefficients"])?;
            QraceSparsePauliOp::new(SparsePauliOp::from_list(&list)?)
        })
    }
}

/// Makes an observable that is the same as another, and apart from it: a gradient or an
/// expectation value may be worked out with one on a thread while the other is used, or freed.
///
/// On success `*copy` is a handle to free with `qrace_sparse_pauli_op_free`; on failure it is null.
///
/// # Safety
///
/// `observable` must be a handle of an observable, and `copy` must point to memory a pointer can
/// be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_sparse_pauli_op_copy(
    observable: *const QraceSparsePauliOp,
    copy: *mut *mut QraceSparsePauliOp,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(copy, "copy", || {
            let handle = get(observable, "observable")?;
            QraceSparsePauliOp::new(handle.operator.clone())
        })
    }
}

/// Writes to `*num_qubits` how many qubits the observable is on: how many letters each of its
/// strings has.
///
/// # Safety
///
/// `observable` must be a handle of an observable, and `num_qubits` must point to memory a
/// `size_t` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_sparse_pauli_op_num_qubits(
    observable: *const QraceSparsePauliOp,
    num_qubits: *mut usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(observable, "observable") }?;
        // SAFETY: as the caller guarantees.
        unsafe { set(num_qubits, "num_qubits", handle.operator.num_qubits()) }
    })
}

/// Writes to `*count` how many Pauli strings the observable is the sum of.
///
/// # Safety
///
/// `observable` must be a handle of an observable, and `count` must point to memory a `size_t`
/// can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_sparse_pauli_op_get_term_count(
    observable: *const QraceSparsePauliOp,
    count: *mut usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(observable, "observable") }?;
        // SAFETY: as the caller guarantees.
        unsafe { set(count, "count", handle.terms.len()) }
    })
}

/// Writes to `*term` the Pauli string at `index`, from 0, and its number. They are in the order
/// they were given in.
///
/// # Safety
///
/// `observable` must be a handle of an observable, and `term` must point to memory an
/// `QracePauliTerm` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_sparse_pauli_op_get_term(
    observable: *const QraceSparsePauliOp,
    index: usize,
    term: *mut QracePauliTerm,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(observable, "observable") }?;
        let Some((label, coefficient)) = handle.terms.get(index) else {
            let count = handle.terms.len();
            let message = format!("there is no term {index}: the observable has {count}");
            return Err(get_invalid(message));
        };
        let found = QracePauliTerm {
            label: label.as_ptr(),
            coefficient: *coefficient,
        };
        // SAFETY: as the caller guarantees.
        unsafe { set(term, "term", found) }
    })
}

/// Frees an observable. Passing null does nothing.
///
/// # Safety
///
/// `observable` must be null or a handle of an observable that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_sparse_pauli_op_free(observable: *mut QraceSparsePauliOp) {
    // SAFETY: as the caller guarantees.
    unsafe { free(observable) }
}

/// Writes to `*value` what a state is expected to measure of an observable: its mean over many
/// shots. An observable that is not on as many qubits as the state is `QRACE_INVALID_INPUT`.
///
/// # Safety
///
/// `statevector` must be a handle of a state, `observable` a handle of an observable, and
/// `value` must point to memory a double can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_statevector_expectation_value(
    statevector: *const QraceStatevector,
    observable: *const QraceSparsePauliOp,
    value: *mut f64,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let state = unsafe { get(statevector, "statevector") }?;
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(observable, "observable") }?;
        let mean = state.statevector.expectation_value(&handle.operator)?;
        // SAFETY: as the caller guarantees.
        unsafe { set(value, "value", mean) }
    })
}

/// Writes to `*value` what an observable is expected to measure of the state a circuit leaves: its
/// mean over many shots, exactly.
///
/// The circuit is one that `qrace_get_statevector` takes, or one of Clifford gates alone, as `h`, `s`
/// and `cx` are, on up to 10,000 qubits. The observable is on every qubit of the circuit.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit, `observable` a handle of an observable, and `value`
/// must point to memory a double can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_get_expectation_value(
    circuit: *const QraceQuantumCircuit,
    observable: *const QraceSparsePauliOp,
    value: *mut f64,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let circuit = unsafe { get(circuit, "circuit") }?;
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(observable, "observable") }?;
        let mean = qrace_sdk::get_expectation_value(&circuit.circuit, &handle.operator)?;
        // SAFETY: as the caller guarantees.
        unsafe { set(value, "value", mean) }
    })
}

/// Writes to `*value` what an observable is expected to measure of the state a circuit leaves on the
/// noisy qubits of the options: the mean of what each of their shots leaves, which is as close as
/// they are many.
///
/// `options` is null, or what is asked of the run. The circuit may measure and reset as it goes, and
/// what it leaves is then the state after that. The observable is on every qubit of the circuit.
///
/// # Safety
///
/// `circuit` must be a handle of a circuit, `observable` a handle of an observable, `options` null
/// or a handle of simulation options, and `value` must point to memory a double can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_estimate_expectation_value(
    circuit: *const QraceQuantumCircuit,
    observable: *const QraceSparsePauliOp,
    options: *const QraceSimulationOptions,
    value: *mut f64,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let circuit = unsafe { get(circuit, "circuit") }?;
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(observable, "observable") }?;
        // SAFETY: as the caller guarantees.
        let options = unsafe { get_options(options) };
        let mean =
            qrace_sdk::estimate_expectation_value(&circuit.circuit, &handle.operator, &options)?;
        // SAFETY: as the caller guarantees.
        unsafe { set(value, "value", mean) }
    })
}

/// Writes to `*value` the mean of an observable over the shots that were counted.
///
/// The observable is of `I` and `Z` only, since a count says what each qubit was and nothing of
/// its phase: one with an `X` or a `Y` is `QRACE_INVALID_INPUT`. The last character of a key is
/// the bit of qubit 0, so qubit `i` is to be measured into bit `i`.
///
/// # Safety
///
/// `counts` must be a handle of counts, `observable` a handle of an observable, and `value`
/// must point to memory a double can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_get_expectation_value_of_counts(
    counts: *const QraceCounts,
    observable: *const QraceSparsePauliOp,
    value: *mut f64,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let counts = unsafe { get(counts, "counts") }?;
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(observable, "observable") }?;
        let mean = qrace_sdk::get_expectation_value_of_counts(&counts.counts, &handle.operator)?;
        // SAFETY: as the caller guarantees.
        unsafe { set(value, "value", mean) }
    })
}

impl QraceSparsePauliOp {
    /// An operator with the labels C borrows from its handle.
    fn new(operator: SparsePauliOp) -> Result<Self> {
        let mut terms = Vec::new();
        for (label, coefficient) in operator.to_list() {
            terms.push((get_c_string(&label)?, coefficient));
        }
        Ok(Self { operator, terms })
    }
}
