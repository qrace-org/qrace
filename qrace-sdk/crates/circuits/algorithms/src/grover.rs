// This code is part of alqontrol.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! Grover's search: makes the values that are looked for likely to be measured.

use alqontrol_circuit::QuantumCircuit;
use rfqontrol_error::{Error, ErrorKind, Result};

use crate::given::get_gates_alone;

/// The most qubits a search is counted for: beyond them the count is no whole `f64`.
const MAX_SEARCH_QUBITS: usize = 52;
/// Turns the sign of every amplitude.
const SIGN_FLIP: &str = "OPENQASM 3.0; gphase(pi);";

/// The circuit that turns the sign of the amplitude of each marked value, and of no other: what
/// [`grover_operator`] looks for. A value is written as a key of counts is, qubit 0 last:
/// `011`.
pub fn grover_oracle(marked_states: &[&str]) -> Result<QuantumCircuit> {
    let Some(first) = marked_states.first() else {
        return Err(get_invalid("an oracle marks 1 value or more"));
    };
    let num_qubits = first.len();
    let mut oracle = QuantumCircuit::new(num_qubits, 0)?;
    for (index, state) in marked_states.iter().enumerate() {
        check_state(state, num_qubits)?;
        // The sign of a value marked twice would be turned back.
        if marked_states[..index].contains(state) {
            return Err(get_invalid(format!("'{state}' is marked twice")));
        }
        oracle = oracle.compose(&get_marker(state)?, &[], &[])?;
    }
    Ok(oracle)
}

/// One step of a search: `oracle`, and then what turns the state about the one the search
/// starts from. That is what `state_preparation` makes of qubits at 0, or every value alike if
/// it is `None`.
///
/// The search is the start, and the [`power`](QuantumCircuit::power) of this circuit that
/// [`optimal_num_iterations`] says.
pub fn grover_operator(
    oracle: &QuantumCircuit,
    state_preparation: Option<&QuantumCircuit>,
) -> Result<QuantumCircuit> {
    let oracle = get_gates_alone(oracle, "the oracle")?;
    let start = match state_preparation {
        Some(circuit) => get_gates_alone(circuit, "the preparation of the state")?,
        None => get_even_start(oracle.num_qubits())?,
    };
    if start.num_qubits() != oracle.num_qubits() {
        return Err(get_invalid(format!(
            "the oracle is on {} qubits, and the preparation of the state on {}",
            oracle.num_qubits(),
            start.num_qubits()
        )));
    }
    QuantumCircuit::new(oracle.num_qubits(), 0)?
        .compose(&oracle, &[], &[])?
        .compose(&start.inverse()?, &[], &[])?
        .compose(&get_reflection_about_zero(oracle.num_qubits())?, &[], &[])?
        .compose(&start, &[], &[])
}

/// How many steps of a search make a marked value most likely to be measured, where
/// `num_solutions` of the values of `num_qubits` qubits are marked and the search starts from
/// every value alike. More steps than this make it less likely again.
pub fn optimal_num_iterations(num_solutions: u64, num_qubits: usize) -> Result<u32> {
    if num_qubits > MAX_SEARCH_QUBITS {
        return Err(Error::new(
            ErrorKind::Unsupported,
            format!("a search is of at most {MAX_SEARCH_QUBITS} qubits, not {num_qubits}"),
        ));
    }
    let num_values = 1_u64 << num_qubits;
    if num_solutions == 0 || num_solutions > num_values {
        return Err(get_invalid(format!(
            "{num_qubits} qubits have 1 to {num_values} solutions, not {num_solutions}"
        )));
    }
    // Each step turns the state by twice this angle towards the marked values.
    let amplitude = (num_solutions as f64 / num_values as f64).sqrt();
    let steps = amplitude.acos() / (2.0 * amplitude.asin());
    Ok(steps.round() as u32)
}

fn check_state(state: &str, num_qubits: usize) -> Result<()> {
    let is_binary = state.chars().all(|digit| digit == '0' || digit == '1');
    if state.is_empty() || !is_binary {
        let message = format!("a marked value is written with 0 and 1, not as '{state}'");
        return Err(get_invalid(message));
    }
    if state.len() != num_qubits {
        let message = format!("'{state}' is not of {num_qubits} qubits, as the first value is");
        return Err(get_invalid(message));
    }
    Ok(())
}

/// Turns the sign of one value: its zeros become ones, the sign is turned where all are one,
/// and they become zeros again.
fn get_marker(state: &str) -> Result<QuantumCircuit> {
    let mut flips = QuantumCircuit::new(state.len(), 0)?;
    for (qubit, digit) in state.chars().rev().enumerate() {
        if digit == '0' {
            flips.x(qubit)?;
        }
    }
    let marker = flips.compose(&get_marker_of_ones(state.len())?, &[], &[])?;
    marker.compose(&flips, &[], &[])
}

/// A `z` on the last qubit, controlled by all the others.
fn get_marker_of_ones(num_qubits: usize) -> Result<QuantumCircuit> {
    let mut z = QuantumCircuit::new(1, 0)?;
    z.z(0)?;
    if num_qubits == 1 {
        return Ok(z);
    }
    z.control(num_qubits - 1)
}

/// Turns the sign of every value but 0.
fn get_reflection_about_zero(num_qubits: usize) -> Result<QuantumCircuit> {
    let zero = "0".repeat(num_qubits);
    get_marker(&zero)?.compose(&QuantumCircuit::from_qasm(SIGN_FLIP)?, &[], &[])
}

/// Every value alike: an `h` on each qubit.
fn get_even_start(num_qubits: usize) -> Result<QuantumCircuit> {
    let mut start = QuantumCircuit::new(num_qubits, 0)?;
    for qubit in 0..num_qubits {
        start.h(qubit)?;
    }
    Ok(start)
}

fn get_invalid(message: impl Into<String>) -> Error {
    Error::new(ErrorKind::InvalidInput, message)
}
