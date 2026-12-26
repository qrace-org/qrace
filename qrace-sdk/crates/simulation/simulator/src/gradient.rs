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

//! How what a circuit is expected to measure changes with its parameters.
//!
//! A gate whose angle grows a little does what it did and then a small turn. How fast the
//! expected value grows with that turn follows from two states at the gate: that of the circuit,
//! and what the operator makes of the end of the circuit, taken back to the gate. Both are taken
//! back one gate at a time, so the circuit is gone through once each way for all its parameters.

use alqontrol_evaluator::{
    Gate, Instruction, Operation, bind_inputs, evaluate, get_input_names, get_size,
};
use alqontrol_observables::{SparsePauliOp, apply_operator};
use rfqontrol_error::{Error, ErrorKind, Result};
use rfqontrol_gates::one_qubit::get_inverse;
use rfqontrol_qasm::ast::Program;

use crate::shots;
use crate::simulate::check_has_state;
use crate::state::State;
use crate::turns::{Axis, ParameterChange, get_axis_matrix, list_changes};

/// How fast the value of an operator that a program is expected to measure grows with each
/// input, where the inputs have `values`: a number an input, in the order they are declared.
///
/// Every input is given a value. The program is one that `get_statevector` takes, whose gates
/// stay the same ones and change smoothly as an input does.
pub fn get_gradient(
    program: &Program,
    values: &[(&str, f64)],
    operator: &SparsePauliOp,
) -> Result<Vec<f64>> {
    let evaluation = evaluate(&bind_inputs(program, values)?)?;
    check_has_state(&evaluation)?;
    check_is_on_qubits(operator, get_size(&evaluation.qregs))?;
    let changes = list_changes(program, values, &evaluation)?;

    let mut gradient = vec![0.0; get_input_names(program).len()];
    let mut state = shots::play_gates(&evaluation)?;
    let mut measured = State::from(apply_operator(state.amplitudes(), operator)?);
    // From the last gate back to the first.
    for (instruction, changes) in evaluation.instructions.iter().zip(&changes).rev() {
        if let Instruction::Gate(gate) = instruction {
            add_slopes(&mut gradient, changes, &state, &measured, gate);
            let inverse = get_inverse_gate(gate);
            state.apply(&inverse);
            measured.apply(&inverse);
        }
    }
    Ok(gradient)
}

fn check_is_on_qubits(operator: &SparsePauliOp, num_qubits: usize) -> Result<()> {
    if operator.num_qubits() == num_qubits {
        return Ok(());
    }
    let message = format!(
        "the operator is on {} qubits, and the circuit on {num_qubits}",
        operator.num_qubits()
    );
    Err(Error::new(ErrorKind::InvalidInput, message))
}

/// Adds to the gradient what comes from one gate. `state` and `measured` are as they are right
/// after it.
fn add_slopes(
    gradient: &mut [f64],
    changes: &[ParameterChange],
    state: &State,
    measured: &State,
    gate: &Gate,
) {
    for axis in Axis::ALL {
        if changes.iter().all(|change| change.get_speed(axis) == 0.0) {
            continue;
        }
        let slope = get_slope(state, measured, gate, axis);
        for change in changes {
            gradient[change.parameter] += change.get_speed(axis) * slope;
        }
    }
}

/// How fast the expected value grows with a turn about an axis after a gate, where there is none
/// yet.
///
/// A small turn by `s` adds `-i·s·P` times the state to it, with `P` the matrix of the axis, and
/// the expected value grows by twice the real part of how much of that is in `measured`.
fn get_slope(state: &State, measured: &State, gate: &Gate, axis: Axis) -> f64 {
    let turned = Gate {
        operation: Operation::Unitary(get_axis_matrix(axis)),
        ..gate.clone()
    };
    2.0 * measured.get_overlap_with_applied(state, &turned).im
}

/// The gate that undoes a gate. A swap undoes itself.
fn get_inverse_gate(gate: &Gate) -> Gate {
    let mut inverse = gate.clone();
    if let Operation::Unitary(matrix) = gate.operation {
        inverse.operation = Operation::Unitary(get_inverse(&matrix));
    }
    inverse
}
