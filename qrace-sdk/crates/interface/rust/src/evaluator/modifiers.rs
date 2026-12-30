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

//! What a gate comes to under `inv`, `pow`, `ctrl` and `negctrl`.
//!
//! A gate is first worked out without its modifiers, as the gates and phases it is made of.
//! Each modifier then changes that list, the one written nearest the gate first.

use std::f64::consts::PI;

use qrace_control::gates::one_qubit::{Matrix, X, get_inverse, get_phase_gate, get_power, scale};

use crate::evaluator::evaluation::{Gate, Instruction, Operation};
use crate::evaluator::values::Fault;

/// Gates that undo themselves.
const SELF_INVERSES: [&str; 6] = ["id", "x", "y", "z", "h", "swap"];
/// Gates undone by the same gate with its angle the other way.
const ROTATIONS: [&str; 5] = ["rx", "ry", "rz", "p", "u1"];
/// Gates whose inverse has a name of its own.
const INVERSE_NAMES: [(&str, &str); 6] = [
    ("s", "sdg"),
    ("sdg", "s"),
    ("t", "tdg"),
    ("tdg", "t"),
    ("sx", "sxdg"),
    ("sxdg", "sx"),
];
/// What the name of any other gate gains when it is inverted, as in Qiskit.
const INVERSE_SUFFIX: &str = "_dg";
/// What the name of a gate gains for each qubit that controls it.
const CONTROL_PREFIX: &str = "c";
/// How near half a turn the other way an angle is to be half a turn: rounding leaves it on
/// either side.
const HALF_TURN_TOLERANCE: f64 = 1e-12;
const PHASE_GATE: &str = "p";
const X_GATE: &str = "x";

/// One modifier of a gate: `inv @`, `pow(2) @`, `ctrl @` or `negctrl(2) @`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Modifier {
    Inverse,
    Power(f64),
    /// `count` qubits that must be 1 for the gate to be applied, or 0 if they are open.
    Control {
        count: usize,
        is_open: bool,
    },
}

/// How many qubits modifiers take as controls. They come before the qubits of the gate.
pub(crate) fn count_controls(modifiers: &[Modifier]) -> usize {
    let mut total = 0;
    for modifier in modifiers {
        if let Modifier::Control { count, .. } = modifier {
            total += count;
        }
    }
    total
}

/// What a gate comes to under its modifiers.
///
/// `instructions` is the gate without them, and `controls` the qubits its modifiers take, in
/// the order they are written. The modifier nearest the gate is applied first, so that
/// `ctrl @ inv @ s` controls the inverse of `s`. No more than `max_instructions` are given.
pub(crate) fn modify(
    mut instructions: Vec<Instruction>,
    modifiers: &[Modifier],
    controls: &[usize],
    max_instructions: usize,
) -> Result<Vec<Instruction>, Fault> {
    let mut controls_left = controls;
    for modifier in modifiers.iter().rev() {
        instructions = match *modifier {
            Modifier::Inverse => invert(&instructions),
            Modifier::Power(exponent) => raise(instructions, exponent, max_instructions)?,
            Modifier::Control { count, is_open } => {
                // The last modifier takes the last controls.
                let (others, taken) = controls_left.split_at(controls_left.len() - count);
                controls_left = others;
                control(&instructions, taken, is_open)
            }
        };
    }
    Ok(instructions)
}

/// What undoes instructions: the inverse of each, the last first.
fn invert(instructions: &[Instruction]) -> Vec<Instruction> {
    let mut inverse = Vec::with_capacity(instructions.len());
    for instruction in instructions.iter().rev() {
        inverse.push(match instruction {
            Instruction::Gate(gate) => Instruction::Gate(invert_gate(gate)),
            Instruction::GlobalPhase { angle } => Instruction::GlobalPhase { angle: -angle },
            // The body of a gate has nothing else but barriers, which stay as they are.
            other => other.clone(),
        });
    }
    inverse
}

fn invert_gate(gate: &Gate) -> Gate {
    let mut inverse = gate.clone();
    if let Operation::Unitary(matrix) = gate.operation {
        inverse.operation = Operation::Unitary(get_inverse(&matrix));
    }
    name_inverse(&mut inverse);
    inverse
}

/// Names a gate that was inverted, so that a drawing says what it is: `s` becomes `sdg`,
/// `rx(a)` becomes `rx(-a)`, and a gate with no such name `name_dg`.
fn name_inverse(gate: &mut Gate) {
    let base = gate.base.as_str();
    if SELF_INVERSES.contains(&base) {
        return;
    }
    if ROTATIONS.contains(&base) {
        for param in &mut gate.params {
            *param = -*param;
        }
        return;
    }
    let is_named_as_base = gate.name == gate.base;
    gate.base = get_inverse_name(base);
    gate.name = if is_named_as_base {
        gate.base.clone()
    } else {
        get_inverse_name(&gate.name)
    };
}

fn get_inverse_name(name: &str) -> String {
    for (gate, inverse) in INVERSE_NAMES {
        if name == gate {
            return inverse.to_owned();
        }
    }
    match name.strip_suffix(INVERSE_SUFFIX) {
        Some(original) => original.to_owned(),
        None => format!("{name}{INVERSE_SUFFIX}"),
    }
}

/// Instructions to a power. A whole power repeats them, and one below zero repeats their
/// inverse. Any other power is taken of one gate only.
fn raise(
    instructions: Vec<Instruction>,
    exponent: f64,
    max_instructions: usize,
) -> Result<Vec<Instruction>, Fault> {
    let is_whole = exponent.fract() == 0.0;
    if !is_whole {
        return raise_to_fraction(&instructions, exponent);
    }
    let repeated = if exponent < 0.0 {
        invert(&instructions)
    } else {
        instructions
    };
    let times = exponent.abs();
    if times * repeated.len() as f64 > max_instructions as f64 {
        let message = format!("a power comes to more than {max_instructions} instructions");
        return Err(message);
    }
    let mut power = Vec::new();
    if repeated.is_empty() {
        return Ok(power);
    }
    for _ in 0..times as u64 {
        power.extend(repeated.iter().cloned());
    }
    Ok(power)
}

/// Instructions to a power that is no whole number: the principal power of the one gate they
/// have, with their phase of the whole state as part of its matrix. A gate with controls keeps
/// the phase apart, as the phase is not under them, and each is raised alone.
fn raise_to_fraction(
    instructions: &[Instruction],
    exponent: f64,
) -> Result<Vec<Instruction>, Fault> {
    check_has_one_gate_at_most(instructions, exponent)?;
    let phase = get_total_phase(instructions);
    let is_phase_in_gate = instructions.iter().any(is_gate_without_controls);
    let mut power = Vec::with_capacity(instructions.len());
    if !is_phase_in_gate && phase != 0.0 {
        let angle = get_principal_angle(phase) * exponent;
        power.push(Instruction::GlobalPhase { angle });
    }
    for instruction in instructions {
        match instruction {
            Instruction::GlobalPhase { .. } => {}
            Instruction::Gate(gate) if is_phase_in_gate => {
                let raised = raise_gate(&add_phase(gate, phase), exponent)?;
                power.push(Instruction::Gate(raised));
            }
            Instruction::Gate(gate) => power.push(Instruction::Gate(raise_gate(gate, exponent)?)),
            other => power.push(other.clone()),
        }
    }
    Ok(power)
}

fn check_has_one_gate_at_most(instructions: &[Instruction], exponent: f64) -> Result<(), Fault> {
    let mut gate_count = 0;
    for instruction in instructions {
        if matches!(instruction, Instruction::Gate(_)) {
            gate_count += 1;
        }
    }
    if gate_count <= 1 {
        return Ok(());
    }
    Err(format!(
        "the power {exponent} is not a whole number, and is taken of a gate made of \
         {gate_count} gates: only one gate has such a power"
    ))
}

/// The sum of the phases of the whole state among instructions.
fn get_total_phase(instructions: &[Instruction]) -> f64 {
    let mut total = 0.0;
    for instruction in instructions {
        if let Instruction::GlobalPhase { angle } = instruction {
            total += angle;
        }
    }
    total
}

fn is_gate_without_controls(instruction: &Instruction) -> bool {
    match instruction {
        Instruction::Gate(gate) => {
            let is_matrix = matches!(gate.operation, Operation::Unitary(_));
            is_matrix && gate.controls.is_empty() && gate.open_controls.is_empty()
        }
        _ => false,
    }
}

/// A gate with a phase of the whole state made part of its matrix.
fn add_phase(gate: &Gate, phase: f64) -> Gate {
    let mut with_phase = gate.clone();
    if let Operation::Unitary(matrix) = gate.operation {
        with_phase.operation = Operation::Unitary(scale(&matrix, phase));
    }
    with_phase
}

/// An angle as the same turn from -pi to pi, with half a turn as pi.
fn get_principal_angle(angle: f64) -> f64 {
    // `atan2` gives the angle of a point: here the point the angle itself turns to.
    let principal = angle.sin().atan2(angle.cos());
    if (principal + PI).abs() < HALF_TURN_TOLERANCE {
        return PI;
    }
    principal
}

fn raise_gate(gate: &Gate, exponent: f64) -> Result<Gate, Fault> {
    let Operation::Unitary(matrix) = gate.operation else {
        let message = format!("a swap is raised to whole powers only, and not to {exponent}");
        return Err(message);
    };
    let mut power = gate.clone();
    power.operation = Operation::Unitary(get_power(&matrix, exponent));
    power.name = format!("{}^{exponent}", gate.name);
    power.base = format!("{}^{exponent}", gate.base);
    Ok(power)
}

/// Instructions that are done only where every one of `controls` is 1, or 0 if they are open.
fn control(instructions: &[Instruction], controls: &[usize], is_open: bool) -> Vec<Instruction> {
    let mut controlled = Vec::with_capacity(instructions.len());
    for instruction in instructions {
        match instruction {
            Instruction::Gate(gate) => {
                controlled.push(Instruction::Gate(control_gate(gate, controls, is_open)));
            }
            Instruction::GlobalPhase { angle } => {
                let gates = control_phase(*angle, controls, is_open);
                controlled.extend(gates.into_iter().map(Instruction::Gate));
            }
            other => controlled.push(other.clone()),
        }
    }
    controlled
}

fn control_gate(gate: &Gate, controls: &[usize], is_open: bool) -> Gate {
    let mut controlled = gate.clone();
    controlled.name = format!("{}{}", CONTROL_PREFIX.repeat(controls.len()), gate.name);
    if is_open {
        controlled.open_controls = [controls, &gate.open_controls].concat();
    } else {
        controlled.controls = [controls, &gate.controls].concat();
    }
    controlled
}

/// A phase of the whole state that is controlled is a phase gate on the last control, under
/// the other controls. Where the controls are open, the last is flipped for it and flipped
/// back: the phase gate acts on a 1.
fn control_phase(angle: f64, controls: &[usize], is_open: bool) -> Vec<Gate> {
    let Some((target, others)) = controls.split_last() else {
        return Vec::new();
    };
    let phase = get_gate(PHASE_GATE, vec![angle], *target, get_phase_gate(angle));
    let phase = control_gate(&phase, others, is_open);
    if !is_open {
        return vec![phase];
    }
    let flip = get_gate(X_GATE, Vec::new(), *target, X);
    vec![flip.clone(), phase, flip]
}

fn get_gate(name: &str, params: Vec<f64>, target: usize, matrix: Matrix) -> Gate {
    Gate {
        name: name.to_owned(),
        base: name.to_owned(),
        params,
        controls: Vec::new(),
        open_controls: Vec::new(),
        targets: vec![target],
        operation: Operation::Unitary(matrix),
    }
}
