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

//! Every gate of a circuit, opened into gates on one qubit and `cx`.

use qrace_control::gates::one_qubit::X;
use qrace_control::{Error, ErrorKind, Result};

use crate::evaluator::{Gate, Instruction, Operation};
use crate::transpiler::controls::{add_controlled, add_cx, add_named};
use crate::transpiler::step::Step;

/// How many controls a gate may have: with 64 it is some 100,000 gates.
const MAX_CONTROLS: usize = 64;
/// How many steps a circuit may come to, which take about 1 GB.
const MAX_STEPS: usize = 10_000_000;

/// The steps instructions come to. A phase of the whole state is left out.
pub(crate) fn open_gates(instructions: &[Instruction]) -> Result<Vec<Step>> {
    let mut step_count = 0;
    open_block(instructions, &mut step_count)
}

/// Opens the instructions of a circuit, or of a side of a branch, and adds how many steps they
/// come to to `step_count`.
fn open_block(instructions: &[Instruction], step_count: &mut usize) -> Result<Vec<Step>> {
    let mut steps = Vec::with_capacity(instructions.len());
    for instruction in instructions {
        let count_before = steps.len();
        match instruction {
            Instruction::Gate(gate) => open_gate(gate, &mut steps)?,
            Instruction::GlobalPhase { .. } => {}
            Instruction::Branch(branch) => steps.push(Step::Branch {
                condition: branch.condition.clone(),
                if_steps: open_block(&branch.if_block, step_count)?,
                else_steps: open_block(&branch.else_block, step_count)?,
            }),
            _ => steps.push(Step::Other(instruction.clone())),
        }
        *step_count += steps.len() - count_before;
        if *step_count > MAX_STEPS {
            let message = format!("the circuit comes to more than {MAX_STEPS} gates");
            return Err(Error::new(ErrorKind::Unsupported, message));
        }
    }
    Ok(steps)
}

/// A control that must be 0 is flipped before and after, and is one that must be 1 between.
fn open_gate(gate: &Gate, steps: &mut Vec<Step>) -> Result<()> {
    let controls = [gate.controls.as_slice(), &gate.open_controls].concat();
    if controls.len() > MAX_CONTROLS {
        let message = format!(
            "a gate is fitted with {MAX_CONTROLS} controls at most, and '{}' has {}",
            gate.name,
            controls.len()
        );
        return Err(Error::new(ErrorKind::Unsupported, message));
    }
    for qubit in &gate.open_controls {
        add_named("x", *qubit, steps);
    }
    add_operation(gate, &controls, steps)?;
    for qubit in &gate.open_controls {
        add_named("x", *qubit, steps);
    }
    Ok(())
}

fn add_operation(gate: &Gate, controls: &[usize], steps: &mut Vec<Step>) -> Result<()> {
    match (&gate.operation, gate.targets.as_slice()) {
        (Operation::Unitary(matrix), [target]) => add_controlled(matrix, controls, *target, steps),
        (Operation::Swap, [target1, target2]) => add_swap(controls, *target1, *target2, steps),
        _ => {
            let message = format!("the gate '{}' has no known targets", gate.name);
            Err(Error::new(ErrorKind::Unsupported, message))
        }
    }
}

/// A swap is three `cx`, and only the one in the middle needs the controls: where it is not
/// done, the other two undo one another.
fn add_swap(
    controls: &[usize],
    target1: usize,
    target2: usize,
    steps: &mut Vec<Step>,
) -> Result<()> {
    let middle_controls = [controls, &[target1]].concat();
    add_cx(target2, target1, steps);
    add_controlled(&X, &middle_controls, target2, steps)?;
    add_cx(target2, target1, steps);
    Ok(())
}
