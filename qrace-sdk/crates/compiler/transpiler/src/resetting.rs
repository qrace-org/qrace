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

//! Starts a circuit with its qubits at 0, on a device that leaves them as they were.

use std::collections::BTreeSet;

use alqontrol_evaluator::Instruction;

use crate::step;

/// The instructions after a reset of every qubit they use, but for those they reset first.
pub(crate) fn reset_used_qubits(instructions: Vec<Instruction>) -> Vec<Instruction> {
    let qubits = get_qubits_to_reset(&instructions);
    if qubits.is_empty() {
        return instructions;
    }
    let mut all = Vec::with_capacity(instructions.len() + qubits.len() + 1);
    for qubit in &qubits {
        all.push(Instruction::Reset { qubit: *qubit });
    }
    if qubits.len() > 1 {
        // Resets may differ in length: without a barrier, a qubit that is ready first would lose
        // its state while it waits for the others.
        all.push(Instruction::Barrier { qubits });
    }
    all.extend(instructions);
    all
}

/// The qubits, in order, whose first instruction is not a reset. A barrier uses none.
fn get_qubits_to_reset(instructions: &[Instruction]) -> Vec<usize> {
    let mut seen = BTreeSet::new();
    let mut to_reset = BTreeSet::new();
    for instruction in instructions {
        if matches!(instruction, Instruction::Barrier { .. }) {
            continue;
        }
        let is_reset = matches!(instruction, Instruction::Reset { .. });
        for qubit in get_qubits(instruction) {
            if seen.insert(qubit) && !is_reset {
                to_reset.insert(qubit);
            }
        }
    }
    to_reset.into_iter().collect()
}

/// The qubits an instruction is on.
fn get_qubits(instruction: &Instruction) -> Vec<usize> {
    match instruction {
        Instruction::Gate(gate) => [&gate.controls[..], &gate.targets].concat(),
        other => step::get_qubits(other),
    }
}
