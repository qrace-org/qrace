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

//! How large a circuit is: its depth, its size and how many of each operation it has.
//!
//! Each is of what the program comes to, so a loop counts every pass and a gate the program
//! defines counts as the gates in it.

use std::collections::BTreeMap;

use alqontrol_evaluator::{Instruction, evaluate};
use rfqontrol_error::Result;

use crate::circuit::QuantumCircuit;

const MEASURE: &str = "measure";
const RESET: &str = "reset";
const BARRIER: &str = "barrier";
const DELAY: &str = "delay";

impl QuantumCircuit {
    /// How many steps the circuit takes if operations on different qubits are done at once:
    /// the longest row of operations that each wait for the one before. A barrier is no step.
    pub fn depth(&self) -> Result<usize> {
        let evaluation = evaluate(self.get_program())?;
        let mut qubit_steps = vec![0; self.num_qubits()];
        let mut clbit_steps = vec![0; self.num_clbits()];
        for instruction in &evaluation.instructions {
            let Some((qubits, clbit)) = get_wires(instruction) else {
                continue;
            };
            let mut step = 0;
            for qubit in &qubits {
                step = step.max(qubit_steps[*qubit]);
            }
            if let Some(clbit) = clbit {
                step = step.max(clbit_steps[clbit]);
            }
            for qubit in qubits {
                qubit_steps[qubit] = step + 1;
            }
            if let Some(clbit) = clbit {
                clbit_steps[clbit] = step + 1;
            }
        }
        let deepest_qubit = qubit_steps.into_iter().max().unwrap_or(0);
        let deepest_clbit = clbit_steps.into_iter().max().unwrap_or(0);
        Ok(deepest_qubit.max(deepest_clbit))
    }

    /// How many operations the circuit has: its gates, measurements, resets and delays.
    pub fn size(&self) -> Result<usize> {
        let evaluation = evaluate(self.get_program())?;
        let operations = evaluation.instructions.iter().filter_map(get_wires);
        Ok(operations.count())
    }

    /// How many of each operation the circuit has, by name: `{"cx": 1, "h": 1, "measure": 2}`.
    pub fn count_ops(&self) -> Result<BTreeMap<String, usize>> {
        let evaluation = evaluate(self.get_program())?;
        let mut counts = BTreeMap::new();
        for instruction in &evaluation.instructions {
            if let Some(name) = get_name(instruction) {
                *counts.entry(name.to_owned()).or_insert(0) += 1;
            }
        }
        Ok(counts)
    }
}

/// The qubits an operation is on, and the bit it writes. None for what is no step of a
/// circuit: a barrier, a phase of the whole state, and a bit the program sets.
fn get_wires(instruction: &Instruction) -> Option<(Vec<usize>, Option<usize>)> {
    match instruction {
        Instruction::Gate(gate) => {
            let qubits = [
                gate.controls.as_slice(),
                gate.open_controls.as_slice(),
                gate.targets.as_slice(),
            ]
            .concat();
            Some((qubits, None))
        }
        Instruction::Measure { qubit, clbit } => Some((vec![*qubit], *clbit)),
        Instruction::Reset { qubit } => Some((vec![*qubit], None)),
        Instruction::Delay { qubits, .. } => Some((qubits.clone(), None)),
        Instruction::Barrier { .. }
        | Instruction::GlobalPhase { .. }
        | Instruction::SetClbit { .. } => None,
    }
}

/// The name an operation is counted under. None for what is counted under no name.
fn get_name(instruction: &Instruction) -> Option<&str> {
    match instruction {
        Instruction::Gate(gate) => Some(&gate.name),
        Instruction::Measure { .. } => Some(MEASURE),
        Instruction::Reset { .. } => Some(RESET),
        Instruction::Barrier { .. } => Some(BARRIER),
        Instruction::Delay { .. } => Some(DELAY),
        Instruction::GlobalPhase { .. } | Instruction::SetClbit { .. } => None,
    }
}
