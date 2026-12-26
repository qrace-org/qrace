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

use alqontrol_evaluator::{Instruction, Matrix};

/// A step of a circuit. Its phase as a whole is not kept: nothing measures it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Step {
    /// A matrix on one qubit.
    Turn { qubit: usize, matrix: Matrix },
    /// A `cx`.
    Flip { control: usize, target: usize },
    /// A measurement, a reset, a barrier, a delay, or a bit the program sets.
    Other(Instruction),
}

/// The pairs of qubits the flips are on, in order.
pub(crate) fn get_pairs(steps: &[Step]) -> Vec<(usize, usize)> {
    let mut pairs = Vec::new();
    for step in steps {
        if let Step::Flip { control, target } = step {
            pairs.push((*control, *target));
        }
    }
    pairs
}

/// The qubits an instruction that is no gate is on.
pub(crate) fn get_qubits(instruction: &Instruction) -> Vec<usize> {
    match instruction {
        Instruction::Measure { qubit, .. } | Instruction::Reset { qubit } => vec![*qubit],
        Instruction::Barrier { qubits } | Instruction::Delay { qubits, .. } => qubits.clone(),
        Instruction::Gate(_)
        | Instruction::GlobalPhase { .. }
        | Instruction::SetClbit { .. }
        | Instruction::Branch(_) => Vec::new(),
    }
}
