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

//! The lines of a drawing: one for each qubit, then one for each register of bits.

use alqontrol_evaluator::{Evaluation, Register, get_size};

pub(crate) struct Wires {
    /// What is written before each wire: `q_0: `, and `c: 2/` for a register of two bits.
    pub(crate) labels: Vec<String>,
    num_qubits: usize,
    /// For each bit, the wire of its register and its place in the register.
    clbits: Vec<Clbit>,
}

/// Where a bit is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Clbit {
    pub(crate) wire: usize,
    pub(crate) place: usize,
}

impl Wires {
    pub(crate) fn new(evaluation: &Evaluation) -> Self {
        let num_qubits = get_size(&evaluation.qregs);
        let mut labels = get_qubit_labels(&evaluation.qregs);
        labels.extend(evaluation.cregs.iter().map(get_register_label));
        Self {
            labels,
            num_qubits,
            clbits: get_clbits(&evaluation.cregs, num_qubits),
        }
    }

    pub(crate) fn get_count(&self) -> usize {
        self.labels.len()
    }

    pub(crate) fn get_clbit(&self, clbit: usize) -> Clbit {
        self.clbits[clbit]
    }

    pub(crate) fn is_qubit(&self, wire: usize) -> bool {
        wire < self.num_qubits
    }
}

/// The row of a wire on the canvas. Wires are two rows apart, so that a box on one has a row
/// for its top and a row for its bottom, and the first has a row above it.
pub(crate) fn get_row(wire: usize) -> usize {
    2 * wire + 1
}

/// The wire that is drawn on a row, if one is: every other row is between two wires.
pub(crate) fn get_wire(row: usize) -> Option<usize> {
    if row % 2 == 1 { Some(row / 2) } else { None }
}

/// How many rows the canvas of some wires has.
pub(crate) fn get_row_count(wire_count: usize) -> usize {
    2 * wire_count + 1
}

fn get_qubit_labels(qregs: &[Register]) -> Vec<String> {
    let mut labels = Vec::new();
    for register in qregs {
        if !register.is_indexed {
            labels.push(format!("{}: ", register.name));
            continue;
        }
        for place in 0..register.size {
            labels.push(format!("{}_{place}: ", register.name));
        }
    }
    labels
}

fn get_register_label(register: &Register) -> String {
    format!("{}: {}/", register.name, register.size)
}

fn get_clbits(cregs: &[Register], first_wire: usize) -> Vec<Clbit> {
    let mut clbits = Vec::new();
    for (position, register) in cregs.iter().enumerate() {
        for place in 0..register.size {
            clbits.push(Clbit {
                wire: first_wire + position,
                place,
            });
        }
    }
    clbits
}
