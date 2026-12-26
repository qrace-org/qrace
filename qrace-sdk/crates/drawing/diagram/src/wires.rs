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
    /// The name of each wire alone: `q_0`, and `c` for a register of bits.
    pub(crate) names: Vec<String>,
    /// Whether the name of each wire ends in its number in a register, as `q_0` does.
    pub(crate) are_numbered: Vec<bool>,
    num_qubits: usize,
    /// How many bits each register has, the first register first.
    register_sizes: Vec<usize>,
    /// For each bit, the wire of its register and its place in the register.
    clbits: Vec<Clbit>,
    clbit_names: Vec<String>,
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
        let mut names = get_qubit_names(&evaluation.qregs);
        let mut labels = get_qubit_labels(&names);
        let mut are_numbered = get_are_numbered(&evaluation.qregs);
        for register in &evaluation.cregs {
            names.push(register.name.clone());
            labels.push(format!("{}: {}/", register.name, register.size));
            are_numbered.push(false);
        }
        Self {
            labels,
            names,
            are_numbered,
            num_qubits,
            register_sizes: get_sizes(&evaluation.cregs),
            clbits: get_clbits(&evaluation.cregs, num_qubits),
            clbit_names: get_clbit_names(&evaluation.cregs),
        }
    }

    pub(crate) fn get_count(&self) -> usize {
        self.labels.len()
    }

    pub(crate) fn get_clbit(&self, clbit: usize) -> Clbit {
        self.clbits[clbit]
    }

    /// The name of a bit in its program: `c[0]`, or `c` for one declared without a size.
    pub(crate) fn get_clbit_name(&self, clbit: usize) -> String {
        self.clbit_names[clbit].clone()
    }

    pub(crate) fn is_qubit(&self, wire: usize) -> bool {
        wire < self.num_qubits
    }

    /// How many bits the register drawn on a wire has. The wire is not a qubit's.
    pub(crate) fn get_register_size(&self, wire: usize) -> usize {
        self.register_sizes[wire - self.num_qubits]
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

fn get_qubit_labels(names: &[String]) -> Vec<String> {
    let mut labels = Vec::with_capacity(names.len());
    for name in names {
        labels.push(format!("{name}: "));
    }
    labels
}

/// Whether each qubit is one of a register, and not one declared alone.
fn get_are_numbered(qregs: &[Register]) -> Vec<bool> {
    let mut are_numbered = Vec::with_capacity(get_size(qregs));
    for register in qregs {
        are_numbered.extend(vec![register.is_indexed; register.size]);
    }
    are_numbered
}

fn get_sizes(registers: &[Register]) -> Vec<usize> {
    let mut sizes = Vec::with_capacity(registers.len());
    for register in registers {
        sizes.push(register.size);
    }
    sizes
}

fn get_qubit_names(qregs: &[Register]) -> Vec<String> {
    let mut names = Vec::new();
    for register in qregs {
        if !register.is_indexed {
            names.push(register.name.clone());
            continue;
        }
        for place in 0..register.size {
            names.push(format!("{}_{place}", register.name));
        }
    }
    names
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

fn get_clbit_names(cregs: &[Register]) -> Vec<String> {
    let mut names = Vec::new();
    for register in cregs {
        if !register.is_indexed {
            names.push(register.name.clone());
            continue;
        }
        for place in 0..register.size {
            names.push(format!("{}[{place}]", register.name));
        }
    }
    names
}
