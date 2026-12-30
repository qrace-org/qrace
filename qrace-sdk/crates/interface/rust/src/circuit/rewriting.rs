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

//! Instructions changed one by one: undone, controlled, or put on other qubits.

use qrace_control::gates::one_qubit;
use qrace_control::{Error, ErrorKind, Result};

use crate::circuit::writing::is_standard;
use crate::evaluator::{Branch, Condition, Gate, Instruction, Operation, STANDARD_GATES};

/// The instruction that undoes another.
pub(crate) fn get_inverse(instruction: &Instruction) -> Result<Instruction> {
    match instruction {
        Instruction::Gate(gate) => Ok(Instruction::Gate(get_inverse_gate(gate))),
        Instruction::GlobalPhase { angle } => Ok(Instruction::GlobalPhase {
            angle: negate(*angle),
        }),
        Instruction::Barrier { .. } | Instruction::Delay { .. } => Ok(instruction.clone()),
        Instruction::Measure { .. }
        | Instruction::Reset { .. }
        | Instruction::SetClbit { .. }
        | Instruction::Branch(_) => Err(get_not_a_gate("undone")),
    }
}

/// The instruction where the first `count` qubits are controls, and its own come after them.
pub(crate) fn add_controls(instruction: &Instruction, count: usize) -> Result<Instruction> {
    let shift =
        |qubits: &[usize]| -> Vec<usize> { qubits.iter().map(|qubit| qubit + count).collect() };
    match instruction {
        Instruction::Gate(gate) => {
            let mut controls: Vec<usize> = (0..count).collect();
            controls.extend(shift(&gate.controls));
            Ok(Instruction::Gate(name_as_standard(Gate {
                controls,
                open_controls: shift(&gate.open_controls),
                targets: shift(&gate.targets),
                ..gate.clone()
            })))
        }
        Instruction::GlobalPhase { angle } => {
            Ok(Instruction::Gate(get_controlled_phase(*angle, count)))
        }
        Instruction::Barrier { qubits } => Ok(Instruction::Barrier {
            qubits: shift(qubits),
        }),
        Instruction::Delay { qubits, seconds } => Ok(Instruction::Delay {
            qubits: shift(qubits),
            seconds: *seconds,
        }),
        Instruction::Measure { .. }
        | Instruction::Reset { .. }
        | Instruction::SetClbit { .. }
        | Instruction::Branch(_) => Err(get_not_a_gate("controlled")),
    }
}

/// The instruction with qubit `n` the `n`th of `qubits`, and bit `n` the `n`th of `clbits`.
pub(crate) fn place(instruction: &Instruction, qubits: &[usize], clbits: &[usize]) -> Instruction {
    let move_all =
        |numbers: &[usize]| -> Vec<usize> { numbers.iter().map(|qubit| qubits[*qubit]).collect() };
    match instruction {
        Instruction::Gate(gate) => Instruction::Gate(Gate {
            controls: move_all(&gate.controls),
            open_controls: move_all(&gate.open_controls),
            targets: move_all(&gate.targets),
            ..gate.clone()
        }),
        Instruction::GlobalPhase { angle } => Instruction::GlobalPhase { angle: *angle },
        Instruction::Measure { qubit, clbit } => Instruction::Measure {
            qubit: qubits[*qubit],
            clbit: clbit.map(|clbit| clbits[clbit]),
        },
        Instruction::Reset { qubit } => Instruction::Reset {
            qubit: qubits[*qubit],
        },
        Instruction::Barrier { qubits } => Instruction::Barrier {
            qubits: move_all(qubits),
        },
        Instruction::Delay { qubits, seconds } => Instruction::Delay {
            qubits: move_all(qubits),
            seconds: *seconds,
        },
        Instruction::SetClbit { clbit, value } => Instruction::SetClbit {
            clbit: clbits[*clbit],
            value: *value,
        },
        Instruction::Branch(branch) => {
            let place_all = |block: &[Instruction]| -> Vec<Instruction> {
                block
                    .iter()
                    .map(|instruction| place(instruction, qubits, clbits))
                    .collect()
            };
            Instruction::Branch(Branch {
                condition: Condition {
                    clbits: branch
                        .condition
                        .clbits
                        .iter()
                        .map(|clbit| clbits[*clbit])
                        .collect(),
                    holds: branch.condition.holds.clone(),
                },
                if_block: place_all(&branch.if_block),
                else_block: place_all(&branch.else_block),
            })
        }
    }
}

fn get_inverse_gate(gate: &Gate) -> Gate {
    let operation = match &gate.operation {
        Operation::Unitary(matrix) => Operation::Unitary(one_qubit::get_inverse(matrix)),
        Operation::Swap => Operation::Swap,
    };
    name_as_standard(Gate {
        operation,
        params: get_inverse_params(&gate.params),
        ..gate.clone()
    })
}

/// The angles of the inverse of a gate: `U(-theta, -lambda, -phi)` undoes `U(theta, phi, lambda)`.
fn get_inverse_params(params: &[f64]) -> Vec<f64> {
    let mut inverse: Vec<f64> = params.iter().map(|angle| negate(*angle)).collect();
    if inverse.len() >= 3 {
        inverse.swap(1, 2);
    }
    inverse
}

/// A phase where the first `count` qubits are all 1: a `p` on the last, controlled by the others.
fn get_controlled_phase(angle: f64, count: usize) -> Gate {
    let target = count - 1;
    name_as_standard(Gate {
        name: "p".to_owned(),
        base: "p".to_owned(),
        params: vec![angle],
        controls: (0..target).collect(),
        open_controls: Vec::new(),
        targets: vec![target],
        operation: Operation::Unitary(one_qubit::get_phase_gate(angle)),
    })
}

/// A gate by the name `stdgates.inc` has for what it does with its angles: `cx` for an `x` that
/// was given a control. One it has no name for stays as it is, and is written as a `U`.
fn name_as_standard(gate: Gate) -> Gate {
    if is_standard(&gate) {
        return gate;
    }
    for standard in STANDARD_GATES {
        let named = Gate {
            name: standard.name.to_owned(),
            base: standard.base.to_owned(),
            ..gate.clone()
        };
        if is_standard(&named) {
            return named;
        }
    }
    gate
}

/// The angle the other way round. That of 0 is 0, and not the -0 that `-` gives.
fn negate(angle: f64) -> f64 {
    0.0 - angle
}

fn get_not_a_gate(change: &str) -> Error {
    let message = format!(
        "a circuit that measures, resets, sets a bit or has an 'if' or a 'switch' on a bit cannot \
         be {change}"
    );
    Error::new(ErrorKind::InvalidInput, message)
}
