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

//! What an operator is expected to measure of the state a program leaves.

use alqontrol_evaluator::{Evaluation, evaluate, get_size};
use alqontrol_observables::{SparsePauliOp, get_expectation_value_of_amplitudes};
use rfqontrol_error::{Error, ErrorKind, Result};
use rfqontrol_qasm::ast::Program;

use crate::shots;
use crate::simulate::{
    SimulationOptions, check_has_one_state, check_has_state, is_for_stabilizers,
};
use crate::stabilizers::PauliString;

/// What an operator is expected to measure of the state a program leaves: its mean over many
/// shots, exactly.
///
/// The program is one that [`get_statevector`](crate::get_statevector) takes, or one of Clifford
/// gates alone on up to 10,000 qubits.
pub fn get_expectation_value(program: &Program, operator: &SparsePauliOp) -> Result<f64> {
    let evaluation = evaluate(program)?;
    check_is_on_qubits(operator, get_size(&evaluation.qregs))?;
    check_has_one_state(&evaluation)?;
    if is_for_stabilizers(&evaluation, &SimulationOptions::default()) {
        return Ok(get_value_of_stabilizers(&evaluation, operator));
    }
    check_has_state(&evaluation)?;
    let state = shots::play_gates(&evaluation)?;
    get_expectation_value_of_amplitudes(state.amplitudes(), operator)
}

/// Refuses an operator that is not on the qubits of the circuit, every one of them.
pub(crate) fn check_is_on_qubits(operator: &SparsePauliOp, num_qubits: usize) -> Result<()> {
    if operator.num_qubits() == num_qubits {
        return Ok(());
    }
    let message = format!(
        "the operator is on {} qubits, and the circuit on {num_qubits}",
        operator.num_qubits()
    );
    Err(Error::new(ErrorKind::InvalidInput, message))
}

fn get_value_of_stabilizers(evaluation: &Evaluation, operator: &SparsePauliOp) -> f64 {
    let state = shots::play_clifford_gates(evaluation);
    let mut value = 0.0;
    for (label, coefficient) in operator.to_list() {
        value += coefficient * state.get_mean(&PauliString::from_label(&label));
    }
    value
}
