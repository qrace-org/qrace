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

//! How what a circuit is expected to measure changes with its parameters, by the parameter shift
//! rule.
//!
//! A gate whose angle grows a little does what it did and then a small turn. What is expected
//! rises and falls as a sine with the angle of that turn, so its slope is worked out exactly
//! from a few turns that are far from small.

use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_4};

use alqontrol_evaluator::{
    Evaluation, Gate, Instruction, Operation, bind_inputs, evaluate, get_input_names, get_size,
};
use alqontrol_observables::{SparsePauliOp, get_expectation_value};
use rfqontrol_error::{Error, ErrorKind, Result};
use rfqontrol_qasm::ast::Program;

use crate::shots;
use crate::simulate::check_has_state;
use crate::state::State;
use crate::turns::{Axis, ParameterChange, get_turn, has_controls, list_changes};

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
    let mut shifts = Shifts::new(&evaluation, operator)?;
    for (place, instruction) in evaluation.instructions.iter().enumerate() {
        shots::play(&mut shifts.before, instruction);
        if let Instruction::Gate(gate) = instruction {
            add_slopes(&mut gradient, &changes[place], &mut shifts, gate, place)?;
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

/// Adds to the gradient what comes from the gate at one place of the circuit.
fn add_slopes(
    gradient: &mut [f64],
    changes: &[ParameterChange],
    shifts: &mut Shifts,
    gate: &Gate,
    place: usize,
) -> Result<()> {
    for axis in Axis::ALL {
        if changes.iter().all(|change| change.get_speed(axis) == 0.0) {
            continue;
        }
        let slope = shifts.get_slope(gate, place, axis)?;
        for change in changes {
            gradient[change.parameter] += change.get_speed(axis) * slope;
        }
    }
    Ok(())
}

/// A circuit played up to a gate, and what plays the rest of it with a turn put in after that
/// gate. The circuit and the operator are only borrowed: `'a` says that they outlive this.
struct Shifts<'a> {
    evaluation: &'a Evaluation,
    operator: &'a SparsePauliOp,
    /// The state right after the gate.
    before: State,
    /// The memory that the rest is played in.
    after: State,
}

impl<'a> Shifts<'a> {
    fn new(evaluation: &'a Evaluation, operator: &'a SparsePauliOp) -> Result<Self> {
        let num_qubits = get_size(&evaluation.qregs);
        Ok(Self {
            evaluation,
            operator,
            before: State::new(num_qubits)?,
            after: State::new(num_qubits)?,
        })
    }

    /// How fast the expected value grows with a turn about `axis` after the gate, where there is
    /// none yet.
    ///
    /// With a turn by `s` more, the value less that with a turn by `-s` is `a·sin(s) +
    /// b·sin(2s)`, whatever the circuit, and its slope at no turn is half of `a + 2b`. Without
    /// controls `a` is 0, and a turn by 45 degrees gives `b`, which is that slope. With controls
    /// a turn by 135 degrees is needed too: the two give `a/√2 + b` and `a/√2 - b`.
    fn get_slope(&mut self, gate: &Gate, place: usize, axis: Axis) -> Result<f64> {
        let near = self.get_difference(gate, place, axis, FRAC_PI_4)?;
        if !has_controls(gate) {
            return Ok(near);
        }
        let far = self.get_difference(gate, place, axis, 3.0 * FRAC_PI_4)?;
        let a = (near + far) * FRAC_1_SQRT_2;
        let b = (near - far) / 2.0;
        Ok(a / 2.0 + b)
    }

    /// The expected value with a turn put in, less that with the turn the other way.
    fn get_difference(&mut self, gate: &Gate, place: usize, axis: Axis, angle: f64) -> Result<f64> {
        let forward = self.get_expected_value(gate, place, axis, angle)?;
        let backward = self.get_expected_value(gate, place, axis, -angle)?;
        Ok(forward - backward)
    }

    /// The expected value of the circuit with a turn put in after the gate at `place`.
    fn get_expected_value(
        &mut self,
        gate: &Gate,
        place: usize,
        axis: Axis,
        angle: f64,
    ) -> Result<f64> {
        let turn = Gate {
            operation: Operation::Unitary(get_turn(axis, angle)),
            ..gate.clone()
        };
        self.after.copy_from(&self.before);
        self.after.apply(&turn);
        for instruction in &self.evaluation.instructions[place + 1..] {
            shots::play(&mut self.after, instruction);
        }
        get_expectation_value(self.after.amplitudes(), self.operator)
    }
}
