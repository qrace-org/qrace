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

//! What the passes work on: a circuit as gates on one qubit, `cx`, and all that is no gate.

use std::collections::BTreeSet;

use alqontrol_evaluator::{Condition, Instruction, Matrix};

/// A step of a circuit. Its phase as a whole is not kept: nothing measures it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Step {
    /// A matrix on one qubit.
    Turn { qubit: usize, matrix: Matrix },
    /// A `cx`.
    Flip { control: usize, target: usize },
    /// A measurement, a reset, a barrier, a delay, or a bit the program sets.
    Other(Instruction),
    /// An `if` on what is measured, with the steps of its two sides.
    Branch {
        condition: Condition,
        if_steps: Vec<Step>,
        else_steps: Vec<Step>,
    },
}

/// The pairs of qubits the flips are on, in order: those of an `if` before those of its `else`.
pub(crate) fn get_pairs(steps: &[Step]) -> Vec<(usize, usize)> {
    let mut pairs = Vec::new();
    for step in steps {
        match step {
            Step::Flip { control, target } => pairs.push((*control, *target)),
            Step::Branch {
                if_steps,
                else_steps,
                ..
            } => {
                pairs.extend(get_pairs(if_steps));
                pairs.extend(get_pairs(else_steps));
            }
            Step::Turn { .. } | Step::Other(_) => {}
        }
    }
    pairs
}

/// The qubits steps are on, each once.
pub(crate) fn get_qubits_of_steps(steps: &[Step]) -> BTreeSet<usize> {
    let mut qubits = BTreeSet::new();
    for step in steps {
        match step {
            Step::Turn { qubit, .. } => {
                qubits.insert(*qubit);
            }
            Step::Flip { control, target } => qubits.extend([*control, *target]),
            Step::Other(instruction) => qubits.extend(get_qubits(instruction)),
            Step::Branch {
                if_steps,
                else_steps,
                ..
            } => {
                qubits.extend(get_qubits_of_steps(if_steps));
                qubits.extend(get_qubits_of_steps(else_steps));
            }
        }
    }
    qubits
}

/// The qubits an instruction is on.
pub(crate) fn get_qubits(instruction: &Instruction) -> Vec<usize> {
    match instruction {
        Instruction::Gate(gate) => {
            [&gate.controls[..], &gate.open_controls, &gate.targets].concat()
        }
        Instruction::Measure { qubit, .. } | Instruction::Reset { qubit } => vec![*qubit],
        Instruction::Barrier { qubits } | Instruction::Delay { qubits, .. } => qubits.clone(),
        Instruction::GlobalPhase { .. } | Instruction::SetClbit { .. } => Vec::new(),
        Instruction::Branch(branch) => {
            let mut qubits = Vec::new();
            for inner in branch.if_block.iter().chain(&branch.else_block) {
                qubits.extend(get_qubits(inner));
            }
            qubits
        }
    }
}
