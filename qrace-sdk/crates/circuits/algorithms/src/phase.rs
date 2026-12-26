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

//! Phase estimation: how far a circuit turns the phase of a state it leaves as it is.

use alqontrol_circuit::QuantumCircuit;
use rfqontrol_error::{Error, ErrorKind, Result};

use crate::fourier::qft;

/// The names of the registers: of the qubits that are measured, and of those the circuit is on.
const EVALUATION_NAME: &str = "evaluation";
const STATE_NAME: &str = "q";
/// The circuit is done up to 2 to the power of this many times.
const MAX_EVALUATION_QUBITS: usize = 30;

/// Estimates the phase of `unitary`, on qubits prepared in a state that it turns by `φ` of a
/// whole turn and changes in no other way.
///
/// The first `num_evaluation_qubits` qubits are measured afterwards: the number they make,
/// divided by `2^num_evaluation_qubits`, is `φ`, or most likely one of the two nearest to it.
/// The qubits of `unitary` follow them.
///
/// `unitary` is done `2^num_evaluation_qubits - 1` times, so each qubit more doubles the
/// circuit.
pub fn phase_estimation(
    num_evaluation_qubits: usize,
    unitary: &QuantumCircuit,
) -> Result<QuantumCircuit> {
    check_evaluation_qubits(num_evaluation_qubits)?;
    let mut circuit = QuantumCircuit::new(0, 0)?;
    circuit.add_quantum_register(num_evaluation_qubits, EVALUATION_NAME)?;
    circuit.add_quantum_register(unitary.num_qubits(), STATE_NAME)?;
    for qubit in 0..num_evaluation_qubits {
        circuit.h(qubit)?;
    }
    for qubit in 0..num_evaluation_qubits {
        circuit = add_controlled_power(&circuit, unitary, num_evaluation_qubits, qubit)?;
    }
    circuit.compose(&qft(num_evaluation_qubits)?.inverse()?, &[], &[])
}

fn check_evaluation_qubits(count: usize) -> Result<()> {
    if (1..=MAX_EVALUATION_QUBITS).contains(&count) {
        return Ok(());
    }
    let message = format!(
        "a phase is estimated with 1 to {MAX_EVALUATION_QUBITS} evaluation qubits, not {count}"
    );
    Err(Error::new(ErrorKind::InvalidInput, message))
}

/// Adds `unitary`, done as many times as the evaluation qubit stands for in a number, where
/// that qubit is 1.
fn add_controlled_power(
    circuit: &QuantumCircuit,
    unitary: &QuantumCircuit,
    num_evaluation_qubits: usize,
    qubit: usize,
) -> Result<QuantumCircuit> {
    let controlled = unitary.power(1 << qubit)?.control(1)?;
    let mut qubits = vec![qubit];
    qubits.extend(num_evaluation_qubits..circuit.num_qubits());
    circuit.compose(&controlled, &qubits, &[])
}
