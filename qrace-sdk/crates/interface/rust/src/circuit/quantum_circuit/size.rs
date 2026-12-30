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

//! How large a circuit is: its depth, its size and how many of each operation it has.
//!
//! Each is of what the program comes to, so a loop counts every pass and a gate the program
//! defines counts as the gates in it. An `if` on what is measured is one operation, `if_else`.

use std::collections::BTreeMap;

use qrace_control::Result;

use crate::circuit::quantum_circuit::QuantumCircuit;
use crate::evaluator::Instruction;

impl QuantumCircuit {
    /// How many steps the circuit takes if operations on different qubits are done at once:
    /// the longest row of operations that each wait for the one before. A barrier is no step.
    pub fn depth(&self) -> Result<usize> {
        let evaluation = self.evaluate()?;
        let num_qubits = self.num_qubits();
        // How many steps each wire has had: the qubits first, then the bits.
        let mut step_counts = vec![0; num_qubits + self.num_clbits()];
        for instruction in &evaluation.instructions {
            if !is_step(instruction) {
                continue;
            }
            let mut wires = instruction.qubits();
            wires.extend(instruction.clbits().iter().map(|clbit| num_qubits + clbit));
            let step = get_highest(&step_counts, &wires) + 1;
            for wire in wires {
                step_counts[wire] = step;
            }
        }
        Ok(step_counts.into_iter().max().unwrap_or(0))
    }

    /// How many operations the circuit has: its gates, measurements, resets and delays.
    pub fn size(&self) -> Result<usize> {
        let evaluation = self.evaluate()?;
        let instructions = evaluation.instructions.iter();
        Ok(instructions
            .filter(|instruction| is_step(instruction))
            .count())
    }

    /// How many of each operation the circuit has, by name: `{"cx": 1, "h": 1, "measure": 2}`.
    pub fn count_ops(&self) -> Result<BTreeMap<String, usize>> {
        let evaluation = self.evaluate()?;
        let mut counts = BTreeMap::new();
        for instruction in &evaluation.instructions {
            if is_operation(instruction) {
                *counts.entry(instruction.name()).or_insert(0) += 1;
            }
        }
        Ok(counts)
    }
}

/// The most steps any of some wires has had.
fn get_highest(step_counts: &[usize], wires: &[usize]) -> usize {
    let mut highest = 0;
    for wire in wires {
        highest = highest.max(step_counts[*wire]);
    }
    highest
}

/// Whether an instruction is a step of a circuit. A barrier is an operation, and no step.
fn is_step(instruction: &Instruction) -> bool {
    is_operation(instruction) && !matches!(instruction, Instruction::Barrier { .. })
}

/// Whether an instruction is counted among the operations: a phase of the whole state, and a bit
/// the program sets, are not.
fn is_operation(instruction: &Instruction) -> bool {
    !matches!(
        instruction,
        Instruction::GlobalPhase { .. } | Instruction::SetClbit { .. }
    )
}
