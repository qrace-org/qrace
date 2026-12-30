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

//! Which gates are Clifford gates, and the simple steps that each of them is.
//!
//! A Clifford gate on a qubit takes each of the Pauli matrices X, Y and Z to one of the three,
//! or to the negative of one: `h` takes X to Z, Z to X and Y to -Y.

use std::f64::consts::{FRAC_PI_2, PI};

use qrace_control::gates::one_qubit::{
    X, get_inverse, get_matrix, get_phase_gate, is_close, multiply, scale,
};
use qrace_sdk_evaluator::{Gate, Instruction, Matrix, Operation};

/// A Pauli matrix or its negative. Y has both an X and a Z.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct SignedPauli {
    pub(super) has_x: bool,
    pub(super) has_z: bool,
    pub(super) is_negative: bool,
}

/// What a gate on one qubit takes X, Y and Z to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Images {
    pub(super) of_x: SignedPauli,
    pub(super) of_y: SignedPauli,
    pub(super) of_z: SignedPauli,
}

/// What every Clifford gate is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Step {
    Turn { qubit: usize, images: Images },
    ControlledX { control: usize, target: usize },
    Swap { first: usize, second: usize },
}

/// Whether every gate of a circuit is a Clifford gate, those after an `if` with them.
pub(crate) fn has_clifford_gates_only(instructions: &[Instruction]) -> bool {
    instructions.iter().all(|instruction| match instruction {
        Instruction::Gate(gate) => get_steps(gate).is_some(),
        Instruction::Branch(branch) => {
            has_clifford_gates_only(&branch.if_block) && has_clifford_gates_only(&branch.else_block)
        }
        _ => true,
    })
}

/// The steps of a gate, in order. None if it is no Clifford gate, or one with more than one
/// control, which only a gate that does nothing could be.
pub(super) fn get_steps(gate: &Gate) -> Option<Vec<Step>> {
    let controls = [&gate.controls[..], &gate.open_controls].concat();
    match (gate.operation, &controls[..], &gate.targets[..]) {
        (Operation::Unitary(matrix), [], [target]) => Some(vec![get_turn(&matrix, *target)?]),
        (Operation::Unitary(matrix), [control], [target]) => {
            let steps = get_controlled_steps(&matrix, *control, *target)?;
            if gate.open_controls.is_empty() {
                return Some(steps);
            }
            // A gate for a control at 0 is one for a control at 1, between two flips of it.
            let flip = get_turn(&X, *control)?;
            Some([vec![flip], steps, vec![flip]].concat())
        }
        (Operation::Swap, [], [first, second]) => Some(vec![Step::Swap {
            first: *first,
            second: *second,
        }]),
        _ => None,
    }
}

/// The turn that a matrix does to a qubit, if it is a Clifford gate.
pub(super) fn get_turn(matrix: &Matrix, qubit: usize) -> Option<Step> {
    let images = Images {
        of_x: get_image(matrix, "x")?,
        of_y: get_image(matrix, "y")?,
        of_z: get_image(matrix, "z")?,
    };
    Some(Step::Turn { qubit, images })
}

/// What a gate takes the Pauli matrix `P` of a name to: `U·P·U⁻¹`, if that is one again.
fn get_image(matrix: &Matrix, pauli: &str) -> Option<SignedPauli> {
    let image = get_conjugate(matrix, &get_matrix(pauli, &[])?);
    for (other, has_x, has_z) in [("x", true, false), ("y", true, true), ("z", false, true)] {
        let other = get_matrix(other, &[])?;
        let is_negative = is_close(&image, &scale(&other, PI));
        if is_negative || is_close(&image, &other) {
            return Some(SignedPauli {
                has_x,
                has_z,
                is_negative,
            });
        }
    }
    None
}

/// `U·P·U⁻¹`: what doing `P` before `U` is, done after it.
fn get_conjugate(matrix: &Matrix, pauli: &Matrix) -> Matrix {
    multiply(&multiply(matrix, pauli), &get_inverse(matrix))
}

/// The steps of a gate with a control: it is one if its matrix is a Pauli matrix, or 1, times a
/// phase of a number of quarter turns, which is then a turn of the control.
fn get_controlled_steps(matrix: &Matrix, control: usize, target: usize) -> Option<Vec<Step>> {
    let one = get_matrix("id", &[])?;
    for quarters in 0..4 {
        let phase = f64::from(quarters) * FRAC_PI_2;
        let mut steps = vec![get_turn(&get_phase_gate(phase), control)?];
        let without_phase = scale(matrix, -phase);
        if is_close(&without_phase, &one) {
            return Some(steps);
        }
        if let Some(basis) = get_basis_change(&without_phase) {
            steps.push(get_turn(&get_inverse(&basis), target)?);
            steps.push(Step::ControlledX { control, target });
            steps.push(get_turn(&basis, target)?);
            return Some(steps);
        }
    }
    None
}

/// The gate that makes another Pauli matrix of X: `s` makes Y of it, and `h` makes Z.
fn get_basis_change(pauli: &Matrix) -> Option<Matrix> {
    for name in ["id", "s", "h"] {
        let basis = get_matrix(name, &[])?;
        if is_close(&get_conjugate(&basis, &X), pauli) {
            return Some(basis);
        }
    }
    None
}
