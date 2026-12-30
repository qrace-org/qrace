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

//! Phase estimation: how far a circuit turns the phase of a state it leaves as it is.

use qrace_control::{Error, ErrorKind, Result};

use crate::algorithms::fourier::qft;
use crate::algorithms::given::get_gates_alone;
use crate::circuit::QuantumCircuit;

/// The names of the registers: of the qubits that are measured, and of those the circuit is on.
const EVALUATION_NAME: &str = "evaluation";
const STATE_NAME: &str = "q";
/// With this many the circuit is done 2^30 times, far more than there may be gates.
const MAX_EVALUATION_QUBITS: usize = 30;
/// The most gates that the unitary comes to in all. A program may come to 1,000,000, which
/// leaves room for the transform.
const MAX_GATES: usize = 900_000;

/// Estimates the phase of `unitary`, on qubits prepared in a state that it turns by `φ` of a
/// whole turn and changes in no other way.
///
/// The first `num_evaluation_qubits` qubits are measured afterwards: the number they make,
/// divided by `2^num_evaluation_qubits`, is `φ`, or most likely one of the two nearest to it.
/// The qubits of `unitary` follow them.
///
/// `unitary` is done `2^num_evaluation_qubits - 1` times, so each qubit more doubles the
/// circuit. More than 900,000 gates of it are refused.
pub fn phase_estimation(
    num_evaluation_qubits: usize,
    unitary: &QuantumCircuit,
) -> Result<QuantumCircuit> {
    check_evaluation_qubits(num_evaluation_qubits)?;
    let controlled = get_gates_alone(unitary, "the unitary")?.control(1)?;
    check_gates(num_evaluation_qubits, &controlled)?;
    let mut circuit = QuantumCircuit::new(0, 0)?;
    circuit.add_quantum_register(num_evaluation_qubits, EVALUATION_NAME)?;
    circuit.add_quantum_register(unitary.num_qubits(), STATE_NAME)?;
    for qubit in 0..num_evaluation_qubits {
        circuit.h(qubit)?;
    }
    for qubit in 0..num_evaluation_qubits {
        circuit = add_power(&circuit, &controlled, num_evaluation_qubits, qubit)?;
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

fn check_gates(num_evaluation_qubits: usize, controlled: &QuantumCircuit) -> Result<()> {
    let num_times = (1_usize << num_evaluation_qubits) - 1;
    let num_gates = controlled.evaluate()?.instructions.len();
    if num_gates.saturating_mul(num_times) <= MAX_GATES {
        return Ok(());
    }
    let message = format!(
        "with {num_evaluation_qubits} evaluation qubits the {num_gates} gates of the unitary are \
         done {num_times} times, and at most {MAX_GATES} gates are written"
    );
    Err(Error::new(ErrorKind::Unsupported, message))
}

/// Adds the controlled unitary, with an evaluation qubit as its control, as many times as that
/// qubit stands for in a number.
fn add_power(
    circuit: &QuantumCircuit,
    controlled: &QuantumCircuit,
    num_evaluation_qubits: usize,
    qubit: usize,
) -> Result<QuantumCircuit> {
    let mut qubits = vec![qubit];
    qubits.extend(num_evaluation_qubits..circuit.num_qubits());
    circuit.compose(&controlled.power(1 << qubit)?, &qubits, &[])
}
