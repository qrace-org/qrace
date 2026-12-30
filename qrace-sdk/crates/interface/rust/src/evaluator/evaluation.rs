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

//! What a program comes to, as data.

use qrace_control::gates::one_qubit::Matrix;

/// What a program comes to: its qubits and bits, and what it does to them, in order.
///
/// A qubit is the number of its place among the qubits of `qregs`, and a bit that of its place
/// among the bits of `cregs`.
#[derive(Debug, Clone, PartialEq)]
pub struct Evaluation {
    pub qregs: Vec<Register>,
    pub cregs: Vec<Register>,
    pub instructions: Vec<Instruction>,
}

/// The qubits and the bits a program declares, in the order it declares them. Its hardware
/// qubits come first, `$0` and up, each a register of its own.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Registers {
    pub qregs: Vec<Register>,
    pub cregs: Vec<Register>,
}

/// Qubits or bits declared under one name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Register {
    pub name: String,
    pub size: usize,
    /// Whether it is declared with a size, as `qubit[2] q;`, so that its members are `q[0]`
    /// and `q[1]`. One declared without, as `qubit q;`, is `q`.
    pub is_indexed: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Instruction {
    Gate(Gate),
    /// A phase of the whole state, in radians: `gphase`.
    GlobalPhase {
        angle: f64,
    },
    /// A qubit measured into a bit, or into none.
    Measure {
        qubit: usize,
        clbit: Option<usize>,
    },
    Reset {
        qubit: usize,
    },
    Barrier {
        qubits: Vec<usize>,
    },
    /// Qubits left alone for a time: `delay[100ns] q;`
    Delay {
        qubits: Vec<usize>,
        seconds: f64,
    },
    /// A bit given a value the program works out, and does not measure: `c[0] = 1;`
    SetClbit {
        clbit: usize,
        value: bool,
    },
    /// Instructions done only if what was measured says so: `if (c[0]) { x q; }`
    Branch(Branch),
}

impl Instruction {
    /// What it is called: the name of a gate in the program, or `gphase`, `measure`, `reset`,
    /// `barrier`, `delay`, `set_bit` or `if_else`. A gate with open controls ends in what its
    /// controls are to be, as Qiskit writes it: `cx_o0` for an `x` where the first qubit is 0.
    pub fn name(&self) -> String {
        let name = match self {
            Self::Gate(gate) => return get_name_with_controls(gate),
            Self::GlobalPhase { .. } => "gphase",
            Self::Measure { .. } => "measure",
            Self::Reset { .. } => "reset",
            Self::Barrier { .. } => "barrier",
            Self::Delay { .. } => "delay",
            Self::SetClbit { .. } => "set_bit",
            Self::Branch(_) => "if_else",
        };
        name.to_owned()
    }

    /// The angles of a gate or a phase, in radians, the seconds of a delay, or the 0 or 1 a bit is
    /// set to.
    pub fn params(&self) -> Vec<f64> {
        match self {
            Self::Gate(gate) => gate.params.clone(),
            Self::GlobalPhase { angle } => vec![*angle],
            Self::Delay { seconds, .. } => vec![*seconds],
            Self::SetClbit { value, .. } => vec![f64::from(u8::from(*value))],
            Self::Measure { .. } | Self::Reset { .. } | Self::Barrier { .. } | Self::Branch(_) => {
                Vec::new()
            }
        }
    }

    /// The qubits it is on, the controls of a gate first. One may be in those of a branch twice.
    pub fn qubits(&self) -> Vec<usize> {
        match self {
            Self::Gate(gate) => [
                gate.controls.as_slice(),
                gate.open_controls.as_slice(),
                gate.targets.as_slice(),
            ]
            .concat(),
            Self::Measure { qubit, .. } | Self::Reset { qubit } => vec![*qubit],
            Self::Barrier { qubits } | Self::Delay { qubits, .. } => qubits.clone(),
            Self::GlobalPhase { .. } | Self::SetClbit { .. } => Vec::new(),
            Self::Branch(branch) => branch.instructions().flat_map(Self::qubits).collect(),
        }
    }

    /// The bits it writes, and those a branch reads before them. One may be in those of a branch
    /// twice.
    pub fn clbits(&self) -> Vec<usize> {
        match self {
            Self::Measure { clbit, .. } => clbit.iter().copied().collect(),
            Self::SetClbit { clbit, .. } => vec![*clbit],
            Self::Branch(branch) => {
                let mut clbits = branch.condition.clbits.clone();
                clbits.extend(branch.instructions().flat_map(Self::clbits));
                clbits
            }
            Self::Gate(_)
            | Self::GlobalPhase { .. }
            | Self::Reset { .. }
            | Self::Barrier { .. }
            | Self::Delay { .. } => Vec::new(),
        }
    }
}

/// An `if` on bits that were measured, and its `else`.
#[derive(Debug, Clone, PartialEq)]
pub struct Branch {
    pub condition: Condition,
    /// What is done if the condition holds.
    pub if_block: Vec<Instruction>,
    /// What is done if it does not.
    pub else_block: Vec<Instruction>,
}

impl Branch {
    /// The instructions of its two blocks, one after the other.
    // `impl Iterator` is what a generator is in Python: it gives them one at a time.
    fn instructions(&self) -> impl Iterator<Item = &Instruction> {
        self.if_block.iter().chain(&self.else_block)
    }
}

/// What an `if` asks of bits: whether it holds for each value they can have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Condition {
    /// The bits it reads.
    pub clbits: Vec<usize>,
    /// Whether it holds, by the number the bits make, the first of them its lowest bit.
    pub holds: Vec<bool>,
}

impl Condition {
    /// The numbers that the bits make and it holds for, the first bit the lowest of each.
    pub fn values(&self) -> Vec<u64> {
        let numbers = 0..;
        let pairs = numbers.zip(&self.holds);
        pairs
            .filter(|(_, holds)| **holds)
            .map(|(value, _)| value)
            .collect()
    }
}

/// A gate of `stdgates.inc`, or `U`, on qubits.
#[derive(Debug, Clone, PartialEq)]
pub struct Gate {
    /// Its name in the program: `cx`.
    pub name: String,
    /// The gate it does to its targets, by name: `x` for `cx`.
    pub base: String,
    /// Its angles, in radians.
    pub params: Vec<f64>,
    /// The qubits that must be 1 for the targets to change.
    pub controls: Vec<usize>,
    /// The qubits that must be 0 for the targets to change: those of `negctrl`.
    pub open_controls: Vec<usize>,
    /// The qubits it changes: one, or the two of a swap.
    pub targets: Vec<usize>,
    pub operation: Operation,
}

/// What a gate does to its targets.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Operation {
    /// A matrix on its one target.
    Unitary(Matrix),
    /// Its two targets change places.
    Swap,
}

/// How many qubits or bits registers have between them.
pub fn get_size(registers: &[Register]) -> usize {
    registers.iter().map(|register| register.size).sum()
}

/// The name of each qubit or bit of registers, in order: `q[0]`, `q[1]`, `a`.
pub fn get_names(registers: &[Register]) -> Vec<String> {
    let mut names = Vec::with_capacity(get_size(registers));
    for register in registers {
        if !register.is_indexed {
            names.push(register.name.clone());
            continue;
        }
        for index in 0..register.size {
            names.push(format!("{}[{index}]", register.name));
        }
    }
    names
}

/// The name of a gate, with the number its controls make when it is applied, if some are open. The
/// first control is the lowest bit, and those that are to be 1 come first.
fn get_name_with_controls(gate: &Gate) -> String {
    if gate.open_controls.is_empty() {
        return gate.name.clone();
    }
    let closed_count = u32::try_from(gate.controls.len()).unwrap_or(u32::MAX);
    let number = 1u128
        .checked_shl(closed_count)
        .map_or(u128::MAX, |power| power - 1);
    format!("{}_o{number}", gate.name)
}
