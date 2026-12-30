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

//! A circuit without the qubits it leaves alone, which would double its state each for nothing.

use std::collections::{BTreeMap, BTreeSet};

use crate::evaluator::{Evaluation, Instruction, Register, get_size};

use crate::simulator::shots::get_qubits;

/// The number that each qubit in use has once the idle ones are gone.
pub(crate) type NewNumbers = BTreeMap<usize, usize>;

/// The same circuit on the qubits it uses, in their order: those that a gate, a measurement or
/// a reset is on. Its bits are as they were, so its counts are too. Gives the new numbers too, or
/// none if every qubit is in use.
pub(crate) fn drop_idle_qubits(mut evaluation: Evaluation) -> (Evaluation, Option<NewNumbers>) {
    let mut used = BTreeSet::new();
    add_used_qubits(&mut used, &evaluation.instructions);
    if used.len() == get_size(&evaluation.qregs) {
        return (evaluation, None);
    }
    let numbers: NewNumbers = used.into_iter().zip(0..).collect();
    evaluation.qregs = vec![Register {
        name: "q".to_owned(),
        size: numbers.len(),
        is_indexed: true,
    }];
    renumber_all(&mut evaluation.instructions, &numbers);
    (evaluation, Some(numbers))
}

fn add_used_qubits(used: &mut BTreeSet<usize>, instructions: &[Instruction]) {
    for instruction in instructions {
        match instruction {
            Instruction::Gate(gate) => used.extend(get_qubits(gate)),
            Instruction::Measure { qubit, .. } | Instruction::Reset { qubit } => {
                used.insert(*qubit);
            }
            Instruction::Branch(branch) => {
                add_used_qubits(used, &branch.if_block);
                add_used_qubits(used, &branch.else_block);
            }
            Instruction::GlobalPhase { .. }
            | Instruction::Barrier { .. }
            | Instruction::Delay { .. }
            | Instruction::SetClbit { .. } => {}
        }
    }
}

fn renumber_all(instructions: &mut [Instruction], numbers: &NewNumbers) {
    for instruction in instructions {
        renumber(instruction, numbers);
    }
}

/// Gives the qubits of an instruction their new numbers. A barrier and a delay may be on idle
/// ones, which they lose.
fn renumber(instruction: &mut Instruction, numbers: &NewNumbers) {
    match instruction {
        Instruction::Gate(gate) => {
            gate.controls = get_numbers(&gate.controls, numbers);
            gate.open_controls = get_numbers(&gate.open_controls, numbers);
            gate.targets = get_numbers(&gate.targets, numbers);
        }
        Instruction::Measure { qubit, .. } | Instruction::Reset { qubit } => {
            *qubit = numbers[qubit];
        }
        Instruction::Barrier { qubits } | Instruction::Delay { qubits, .. } => {
            *qubits = get_numbers(qubits, numbers);
        }
        Instruction::Branch(branch) => {
            renumber_all(&mut branch.if_block, numbers);
            renumber_all(&mut branch.else_block, numbers);
        }
        Instruction::GlobalPhase { .. } | Instruction::SetClbit { .. } => {}
    }
}

fn get_numbers(qubits: &[usize], numbers: &NewNumbers) -> Vec<usize> {
    let mut renumbered = Vec::with_capacity(qubits.len());
    for qubit in qubits {
        renumbered.extend(numbers.get(qubit));
    }
    renumbered
}
