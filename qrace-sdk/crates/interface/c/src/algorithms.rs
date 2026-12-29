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

//! Ready-made circuits: the parts that quantum algorithms are put together from.

use std::ffi::c_char;

use qrace_sdk::{Complex64, Entanglement};

use crate::arrays::get_array;
use crate::circuit::QraceQuantumCircuit;
use crate::error::{QraceStatus, run};
use crate::handles::{get, put, set};
use crate::observables::QraceSparsePauliOp;
use crate::statevector::QraceComplex;
use crate::text::get_texts;

/// Which qubits a layer of an ansatz ties together, each pair with a `cx`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum QraceEntanglement {
    /// Each qubit with the next, the last pair first. It gives the same as
    /// `QRACE_ENTANGLEMENT_FULL`, with fewer gates.
    QRACE_ENTANGLEMENT_REVERSE_LINEAR = 0,
    /// Each qubit with the next, the first pair first.
    QRACE_ENTANGLEMENT_LINEAR = 1,
    /// The last qubit with the first, and then as `QRACE_ENTANGLEMENT_LINEAR`.
    QRACE_ENTANGLEMENT_CIRCULAR = 2,
    /// Each qubit with every one after it.
    QRACE_ENTANGLEMENT_FULL = 3,
}

/// Makes the Fourier transform of a state of `num_qubits` qubits: the amplitude of each number
/// `y` becomes the sum of `e^(2πi·x·y/N)/√N` times the amplitude of `x`, over all `N` numbers
/// `x`. Its inverse undoes it. More than 1024 qubits are `QRACE_UNSUPPORTED`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
///
/// # Safety
///
/// `circuit` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_qft(
    num_qubits: usize,
    circuit: *mut *mut QraceQuantumCircuit,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(circuit, "circuit", || {
            QraceQuantumCircuit::new(qrace_sdk::qft(num_qubits)?)
        })
    }
}

/// Makes the circuit that estimates the phase of `unitary`, on qubits in a state that it turns
/// by a part `φ` of a whole turn and changes in no other way.
///
/// The first `num_evaluation_qubits` qubits are measured afterwards: the number they make,
/// divided by `2^num_evaluation_qubits`, is `φ`, or most likely one of the two nearest to it.
/// The qubits of `unitary` follow them. More than 30 evaluation qubits are `QRACE_INVALID_INPUT`,
/// and so is a `unitary` that is not of gates only. More than 900,000 gates of it are
/// `QRACE_UNSUPPORTED`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
///
/// # Safety
///
/// `unitary` must be a handle of a circuit, and `circuit` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_phase_estimation(
    num_evaluation_qubits: usize,
    unitary: *const QraceQuantumCircuit,
    circuit: *mut *mut QraceQuantumCircuit,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(circuit, "circuit", || {
            let unitary = get(unitary, "unitary")?;
            let estimation = qrace_sdk::phase_estimation(num_evaluation_qubits, &unitary.circuit)?;
            QraceQuantumCircuit::new(estimation)
        })
    }
}

/// Makes the circuit that turns the sign of the amplitude of each marked value, and of no
/// other: what `qrace_grover_operator` looks for. A value is written as a key of counts is, qubit
/// 0 last: `011`. More than 400,000 digits together are `QRACE_UNSUPPORTED`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
///
/// # Safety
///
/// `marked_states` must point to `marked_state_count` pointers to zero-terminated text, and
/// `circuit` to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_grover_oracle(
    marked_states: *const *const c_char,
    marked_state_count: usize,
    circuit: *mut *mut QraceQuantumCircuit,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(circuit, "circuit", || {
            let marked_states = get_texts(marked_states, marked_state_count, "marked_states")?;
            QraceQuantumCircuit::new(qrace_sdk::grover_oracle(&marked_states)?)
        })
    }
}

/// Makes one step of a search: `oracle`, and then what turns the state about the one the search
/// starts from. That is what `state_preparation` makes of qubits at 0, or every value alike if
/// it is null.
///
/// The search is the start, and then this step as many times as `qrace_optimal_num_iterations`
/// says. A circuit that is not of gates only is `QRACE_INVALID_INPUT`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
///
/// # Safety
///
/// `oracle` must be a handle of a circuit, `state_preparation` null or a handle of one, and
/// `circuit` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_grover_operator(
    oracle: *const QraceQuantumCircuit,
    state_preparation: *const QraceQuantumCircuit,
    circuit: *mut *mut QraceQuantumCircuit,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(circuit, "circuit", || {
            let oracle = get(oracle, "oracle")?;
            let start = state_preparation.as_ref().map(|handle| &handle.circuit);
            QraceQuantumCircuit::new(qrace_sdk::grover_operator(&oracle.circuit, start)?)
        })
    }
}

/// Writes to `*num_iterations` how many steps of a search make a marked value most likely to be
/// measured, where `num_solutions` of the values of `num_qubits` qubits are marked and the
/// search starts from every value alike. More steps than this make it less likely again.
///
/// More than 52 qubits are `QRACE_UNSUPPORTED`.
///
/// # Safety
///
/// `num_iterations` must point to memory a `uint32_t` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_optimal_num_iterations(
    num_solutions: u64,
    num_qubits: usize,
    num_iterations: *mut u32,
) -> QraceStatus {
    run(|| {
        let steps = qrace_sdk::optimal_num_iterations(num_solutions, num_qubits)?;
        // SAFETY: as the caller guarantees.
        unsafe { set(num_iterations, "num_iterations", steps) }
    })
}

/// Makes an ansatz of `ry` on each qubit, `reps` times followed by a layer of `cx` and `ry`
/// again. It has real amplitudes only.
///
/// Its parameters are `theta_0`, `theta_1` and on, in the order of the gates: `reps + 1` for
/// each qubit. An ansatz of more than 100,000 gates is `QRACE_UNSUPPORTED`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
///
/// # Safety
///
/// `entanglement` must be one of `QraceEntanglement`, and `circuit` must point to memory a
/// pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_real_amplitudes(
    num_qubits: usize,
    entanglement: QraceEntanglement,
    reps: usize,
    circuit: *mut *mut QraceQuantumCircuit,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(circuit, "circuit", || {
            let entanglement = get_entanglement(entanglement);
            let ansatz = qrace_sdk::real_amplitudes(num_qubits, entanglement, reps)?;
            QraceQuantumCircuit::new(ansatz)
        })
    }
}

/// Makes an ansatz as `qrace_real_amplitudes` does, with an `rz` on each qubit after each layer
/// of `ry`: `2 * (reps + 1)` parameters for each qubit.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
///
/// # Safety
///
/// `entanglement` must be one of `QraceEntanglement`, and `circuit` must point to memory a
/// pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_efficient_su2(
    num_qubits: usize,
    entanglement: QraceEntanglement,
    reps: usize,
    circuit: *mut *mut QraceQuantumCircuit,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(circuit, "circuit", || {
            let entanglement = get_entanglement(entanglement);
            let ansatz = qrace_sdk::efficient_su2(num_qubits, entanglement, reps)?;
            QraceQuantumCircuit::new(ansatz)
        })
    }
}

/// Makes the ansatz of QAOA for a cost to make the least: every value alike, and then `reps`
/// times the evolution under the cost, `e^(-i·gamma·C)`, and an `rx(2·beta)` on each qubit.
///
/// Its parameters are `beta_0`, `beta_1` and on, and then `gamma_0` and on. The strings of a
/// cost that do not commute are done one after the other. An ansatz of more than 100,000 gates
/// is `QRACE_UNSUPPORTED`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
///
/// # Safety
///
/// `cost_operator` must be a handle of an observable, and `circuit` must point to memory a
/// pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_qaoa_ansatz(
    cost_operator: *const QraceSparsePauliOp,
    reps: usize,
    circuit: *mut *mut QraceQuantumCircuit,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(circuit, "circuit", || {
            let cost_operator = get(cost_operator, "cost_operator")?;
            QraceQuantumCircuit::new(qrace_sdk::qaoa_ansatz(&cost_operator.operator, reps)?)
        })
    }
}

/// Makes the circuit that adds a number to another: `b` becomes `a + b`, and `a` stays. Its
/// inverse subtracts.
///
/// The registers are `a` and `b`, of `num_state_qubits` each with the lowest bit first, then
/// `carry`, one qubit that is flipped where the sum is too large for `b`, and `helper`, one
/// qubit that has to be 0 and is 0 again after. More than 10,000 qubits a number are
/// `QRACE_UNSUPPORTED`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
///
/// # Safety
///
/// `circuit` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_adder(
    num_state_qubits: usize,
    circuit: *mut *mut QraceQuantumCircuit,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(circuit, "circuit", || {
            QraceQuantumCircuit::new(qrace_sdk::adder(num_state_qubits)?)
        })
    }
}

/// Makes the circuit that multiplies two numbers: `product` becomes `a * b`, and `a` and `b`
/// stay.
///
/// The registers are `a` and `b`, of `num_state_qubits` each with the lowest bit first, then
/// `product`, twice as long, and `helper`, one qubit. The last two have to be 0, and `helper`
/// is 0 again after. More than 128 qubits a number are `QRACE_UNSUPPORTED`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
///
/// # Safety
///
/// `circuit` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_multiplier(
    num_state_qubits: usize,
    circuit: *mut *mut QraceQuantumCircuit,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(circuit, "circuit", || {
            QraceQuantumCircuit::new(qrace_sdk::multiplier(num_state_qubits)?)
        })
    }
}

/// Makes the circuit that gives qubits at 0 a state. `amplitudes` has an amplitude for each
/// value of the qubits, as `qrace_statevector_get_amplitudes` gives them.
///
/// The squares of their sizes add up to 1, or they are `QRACE_INVALID_INPUT`. A state of more
/// than 16 qubits is `QRACE_UNSUPPORTED`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
///
/// # Safety
///
/// `amplitudes` must point to `amplitude_count` numbers, and `circuit` to memory a pointer can
/// be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_prepare_state(
    amplitudes: *const QraceComplex,
    amplitude_count: usize,
    circuit: *mut *mut QraceQuantumCircuit,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(circuit, "circuit", || {
            let mut state = Vec::new();
            for amplitude in get_array(amplitudes, amplitude_count, "amplitudes")? {
                state.push(Complex64::new(amplitude.re, amplitude.im));
            }
            QraceQuantumCircuit::new(qrace_sdk::prepare_state(&state)?)
        })
    }
}

fn get_entanglement(entanglement: QraceEntanglement) -> Entanglement {
    match entanglement {
        QraceEntanglement::QRACE_ENTANGLEMENT_REVERSE_LINEAR => Entanglement::ReverseLinear,
        QraceEntanglement::QRACE_ENTANGLEMENT_LINEAR => Entanglement::Linear,
        QraceEntanglement::QRACE_ENTANGLEMENT_CIRCULAR => Entanglement::Circular,
        QraceEntanglement::QRACE_ENTANGLEMENT_FULL => Entanglement::Full,
    }
}
