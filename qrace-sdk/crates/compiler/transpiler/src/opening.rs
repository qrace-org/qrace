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

//! Every gate of a circuit, opened into gates on one qubit and `cx`.

use alqontrol_evaluator::{Gate, Instruction, Operation};
use rfqontrol_error::{Error, ErrorKind, Result};
use rfqontrol_gates::one_qubit::X;

use crate::controls::{add_controlled, add_cx, add_named};
use crate::step::Step;

/// How many controls a gate may have: with 64 it is some 100,000 gates.
const MAX_CONTROLS: usize = 64;
/// How many steps a circuit may come to, which take about 1 GB.
const MAX_STEPS: usize = 10_000_000;

/// The steps instructions come to. A phase of the whole state is left out.
pub(crate) fn open_gates(instructions: &[Instruction]) -> Result<Vec<Step>> {
    let mut steps = Vec::with_capacity(instructions.len());
    for instruction in instructions {
        match instruction {
            Instruction::Gate(gate) => open_gate(gate, &mut steps)?,
            Instruction::GlobalPhase { .. } => {}
            Instruction::Branch(_) => {
                let message = "a circuit whose gates depend on what it measures is not fitted yet";
                return Err(Error::new(ErrorKind::Unsupported, message));
            }
            _ => steps.push(Step::Other(instruction.clone())),
        }
        if steps.len() > MAX_STEPS {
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
