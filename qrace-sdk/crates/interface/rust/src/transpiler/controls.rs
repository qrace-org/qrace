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

//! A gate with any number of controls, as gates on one qubit and `cx`.
//!
//! The ways are those of Barenco and others, "Elementary gates for quantum computation" (1995),
//! as qrace-control does them.

use qrace_control::gates::one_qubit::{X, Z, get_inverse, get_matrix, get_power, is_close};
use qrace_control::gates::two_qubits::{self, TwoQubitMatrix};
use qrace_control::{Error, ErrorKind, Result};

use crate::evaluator::Matrix;
use crate::transpiler::step::Step;

/// The numbers of the two qubits in a matrix on both: the control is the lower bit of a state.
const CONTROL: usize = 0;

/// Adds a matrix on `target` that is applied where all of `controls` are 1.
pub(crate) fn add_controlled(
    matrix: &Matrix,
    controls: &[usize],
    target: usize,
    steps: &mut Vec<Step>,
) -> Result<()> {
    if controls.is_empty() {
        steps.push(Step::Turn {
            qubit: target,
            matrix: *matrix,
        });
        return Ok(());
    }
    if is_close(matrix, &X) {
        return add_flip(controls, target, &[], steps);
    }
    if controls.len() > 1 && is_close(matrix, &Z) {
        add_named("h", target, steps);
        add_flip(controls, target, &[], steps)?;
        add_named("h", target, steps);
        return Ok(());
    }
    match controls {
        [control] => add_controlled_by_one(matrix, *control, target, steps),
        _ => add_by_root(matrix, controls, target, steps),
    }
}

/// A flip of `target` where all of `controls` are 1.
///
/// `borrowed` are other qubits. They may be in any state, are used, and are left as they were:
/// with them a flip takes fewer gates.
fn add_flip(
    controls: &[usize],
    target: usize,
    borrowed: &[usize],
    steps: &mut Vec<Step>,
) -> Result<()> {
    match controls {
        [] => add_named("x", target, steps),
        [control] => add_cx(*control, target, steps),
        [first, second] => add_ccx(*first, *second, target, steps),
        _ if borrowed.len() >= controls.len() - 2 => {
            add_ladder(controls, target, borrowed, steps);
        }
        _ => {
            return match borrowed.first() {
                Some(spare) => add_flip_in_halves(controls, target, *spare, steps),
                None => add_by_root(&X, controls, target, steps),
            };
        }
    }
    Ok(())
}

/// With V the root of the gate: V where the last control is 1, a flip of the last control where
/// the others are 1, V undone where the last is 1, the flip again, and V where the others are
/// 1. The target borrows itself to the two flips.
fn add_by_root(
    matrix: &Matrix,
    controls: &[usize],
    target: usize,
    steps: &mut Vec<Step>,
) -> Result<()> {
    let Some((last, others)) = controls.split_last() else {
        return add_controlled(matrix, controls, target, steps);
    };
    let root = get_power(matrix, 0.5);
    add_controlled_by_one(&root, *last, target, steps)?;
    add_flip(others, *last, &[target], steps)?;
    add_controlled_by_one(&get_inverse(&root), *last, target, steps)?;
    add_flip(others, *last, &[target], steps)?;
    add_controlled(&root, others, target, steps)
}

/// A matrix with one control, as the fewest `cx` there are.
fn add_controlled_by_one(
    matrix: &Matrix,
    control: usize,
    target: usize,
    steps: &mut Vec<Step>,
) -> Result<()> {
    let both = get_controlled_matrix(matrix);
    let Some(found) = two_qubits::decompose(&both) else {
        let message = "a controlled gate has no decomposition: its matrix is not unitary";
        return Err(Error::new(ErrorKind::Unsupported, message));
    };
    let qubits = [control, target];
    for step in found {
        steps.push(get_step(step, qubits));
    }
    Ok(())
}

/// A step of a decomposition, on the two qubits it is for.
pub(crate) fn get_step(step: two_qubits::Step, qubits: [usize; 2]) -> Step {
    match step {
        two_qubits::Step::Local { qubit, matrix } => Step::Turn {
            qubit: qubits[qubit],
            matrix,
        },
        two_qubits::Step::Cnot { control, target } => Step::Flip {
            control: qubits[control],
            target: qubits[target],
        },
    }
}

/// The matrix on both qubits of one that the first controls: nothing where it is 0.
fn get_controlled_matrix(matrix: &Matrix) -> TwoQubitMatrix {
    let mut both = TwoQubitMatrix::default();
    for state in 0..4 {
        let is_controlled = (state >> CONTROL) & 1 == 1;
        if !is_controlled {
            both[state][state] = 1.0.into();
            continue;
        }
        for bit in 0..2 {
            both[state][1 + 2 * bit] = matrix[state / 2][bit];
        }
    }
    both
}

/// A flip with one qubit to borrow: `spare` is flipped where the first half of the controls are
/// 1, and the target where it and the other half are. Done twice, `spare` is as it was, and the
/// target is flipped where all the controls are 1. Each half borrows the qubits of the other.
fn add_flip_in_halves(
    controls: &[usize],
    target: usize,
    spare: usize,
    steps: &mut Vec<Step>,
) -> Result<()> {
    let (near, far) = controls.split_at(controls.len().div_ceil(2));
    let for_near = [far, &[target]].concat();
    let with_spare = [far, &[spare]].concat();
    for _ in 0..2 {
        add_flip(near, spare, &for_near, steps)?;
        add_flip(&with_spare, target, near, steps)?;
    }
    Ok(())
}

/// A flip with two fewer borrowed qubits than its three or more controls.
///
/// Each borrowed qubit is flipped where the controls below it are 1, and the target where the
/// last control and the last borrowed qubit are; then all but the target once more, which leaves
/// the borrowed qubits as they were.
fn add_ladder(controls: &[usize], target: usize, borrowed: &[usize], steps: &mut Vec<Step>) {
    let top = controls.len() - 1;
    for highest in [top, top - 1] {
        for rung in (2..=highest).rev() {
            add_rung(rung, controls, target, borrowed, steps);
        }
        add_rccx(controls[0], controls[1], borrowed[0], steps);
        for rung in 2..=highest {
            add_rung(rung, controls, target, borrowed, steps);
        }
    }
}

/// A flip of a borrowed qubit, or on the top rung of the target, by a control and the borrowed
/// qubit below. Only the target's need the signs right: each of the others is done again, which
/// undoes its signs.
fn add_rung(
    rung: usize,
    controls: &[usize],
    target: usize,
    borrowed: &[usize],
    steps: &mut Vec<Step>,
) {
    let (control, below) = (controls[rung], borrowed[rung - 2]);
    if rung == controls.len() - 1 {
        add_ccx(control, below, target, steps);
    } else {
        add_rccx(control, below, borrowed[rung - 1], steps);
    }
}

/// `ccx`, with six `cx`.
fn add_ccx(first: usize, second: usize, target: usize, steps: &mut Vec<Step>) {
    add_named("h", target, steps);
    for (control, after) in [(second, "tdg"), (first, "t"), (second, "tdg")] {
        add_cx(control, target, steps);
        add_named(after, target, steps);
    }
    add_cx(first, target, steps);
    add_named("t", target, steps);
    add_named("h", target, steps);
    add_named("t", second, steps);
    add_cx(first, second, steps);
    add_named("t", first, steps);
    add_named("tdg", second, steps);
    add_cx(first, second, steps);
}

/// `rccx`: a `ccx` with three `cx`, which gives some states a sign. Done twice, it is nothing.
fn add_rccx(first: usize, second: usize, target: usize, steps: &mut Vec<Step>) {
    add_named("h", target, steps);
    for (before, control) in [("t", second), ("tdg", first), ("t", second)] {
        add_named(before, target, steps);
        add_cx(control, target, steps);
    }
    add_named("tdg", target, steps);
    add_named("h", target, steps);
}

pub(crate) fn add_cx(control: usize, target: usize, steps: &mut Vec<Step>) {
    steps.push(Step::Flip { control, target });
}

/// A gate of `stdgates.inc` on one qubit, without angles.
pub(crate) fn add_named(name: &str, qubit: usize, steps: &mut Vec<Step>) {
    if let Some(matrix) = get_matrix(name, &[]) {
        steps.push(Step::Turn { qubit, matrix });
    }
}
