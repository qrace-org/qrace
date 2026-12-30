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

//! Writes the steps of a circuit in the gates a target has.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use num_complex::Complex64;
use qrace_control::gates::one_qubit::{Rotations, get_matrix, get_rotations, multiply};
use qrace_control::{Error, ErrorKind, Result};

use crate::evaluator::{Branch, Gate, Instruction, Matrix, get_operation, get_standard_gate};
use crate::transpiler::step::{Step, get_qubits, get_qubits_of_steps};

/// How close to 0 or to a whole turn an angle is no rotation, in radians.
const SMALLEST_ANGLE: f64 = 1e-9;
const ONE: Complex64 = Complex64::new(1.0, 0.0);
const ZERO: Complex64 = Complex64::new(0.0, 0.0);
const IDENTITY: Matrix = [[ONE, ZERO], [ZERO, ONE]];

/// The gates of a target that a circuit is written in.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Basis {
    turn: TurnBasis,
    /// None if the target has no gate on two qubits.
    pair: Option<PairGate>,
}

/// The gates that make every gate on one qubit.
#[derive(Debug, Clone, Copy, PartialEq)]
enum TurnBasis {
    /// `rz` and `ry`, and `rx` where it saves an `rz`.
    RzRy { has_rx: bool },
    /// `rz` and `rx`.
    RzRx,
    /// `rz` and `sx`, and `x` for half a turn.
    RzSx { has_x: bool },
    /// `U`.
    U,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum PairGate {
    Cz,
    Cx,
}

/// The gates of a target to write in, or an error if they do not make every gate.
pub(crate) fn choose_basis(basis_gates: &[String]) -> Result<Basis> {
    let has = |name: &str| basis_gates.iter().any(|gate| gate == name);
    let turn = if has("rz") && has("ry") {
        TurnBasis::RzRy { has_rx: has("rx") }
    } else if has("rz") && has("rx") {
        TurnBasis::RzRx
    } else if has("rz") && has("sx") {
        TurnBasis::RzSx { has_x: has("x") }
    } else if has("U") {
        TurnBasis::U
    } else {
        let message = format!(
            "the gates of a target have 'rz' with 'ry', 'rx' or 'sx' among them, or 'U', and \
             these are {basis_gates:?}"
        );
        return Err(Error::new(ErrorKind::Unsupported, message));
    };
    let pair = if has("cz") {
        Some(PairGate::Cz)
    } else if has("cx") {
        Some(PairGate::Cx)
    } else {
        None
    };
    Ok(Basis { turn, pair })
}

/// Steps as instructions with gates of the basis only. With `is_merging`, the gates that follow
/// one another on a qubit are one, and an `rz` is moved as late as it can be: past every `cz`,
/// and away where the qubit is measured, which it does not change.
pub(crate) fn write_in_basis(
    steps: &[Step],
    basis: Basis,
    num_qubits: usize,
    is_merging: bool,
) -> Result<Vec<Instruction>> {
    let mut writer = Writer {
        basis,
        is_merging,
        waiting: vec![IDENTITY; num_qubits],
        instructions: Vec::with_capacity(steps.len()),
    };
    for step in steps {
        writer.write(step)?;
    }
    for qubit in 0..num_qubits {
        writer.write_turn(qubit);
    }
    Ok(writer.instructions)
}

struct Writer {
    basis: Basis,
    is_merging: bool,
    /// What is yet to be done to each qubit.
    waiting: Vec<Matrix>,
    instructions: Vec<Instruction>,
}

impl Writer {
    fn write(&mut self, step: &Step) -> Result<()> {
        match step {
            Step::Turn { qubit, matrix } => {
                self.waiting[*qubit] = multiply(matrix, &self.waiting[*qubit]);
                if !self.is_merging {
                    self.write_turn(*qubit);
                }
            }
            Step::Flip { control, target } => return self.write_flip(*control, *target),
            Step::Other(instruction) => {
                let is_measured = matches!(instruction, Instruction::Measure { .. });
                for qubit in get_qubits(instruction) {
                    if is_measured && self.is_merging {
                        self.write_all_but_rz(qubit);
                        self.waiting[qubit] = IDENTITY;
                    } else {
                        self.write_turn(qubit);
                    }
                }
                self.instructions.push(instruction.clone());
            }
            Step::Branch {
                condition,
                if_steps,
                else_steps,
            } => {
                let mut qubits = get_qubits_of_steps(if_steps);
                qubits.extend(get_qubits_of_steps(else_steps));
                for qubit in qubits {
                    self.write_turn(qubit);
                }
                let branch = Branch {
                    condition: condition.clone(),
                    if_block: self.write_side(if_steps)?,
                    else_block: self.write_side(else_steps)?,
                };
                if !branch.if_block.is_empty() || !branch.else_block.is_empty() {
                    self.instructions.push(Instruction::Branch(branch));
                }
            }
        }
        Ok(())
    }

    /// The instructions of one side of a branch.
    fn write_side(&self, steps: &[Step]) -> Result<Vec<Instruction>> {
        write_in_basis(steps, self.basis, self.waiting.len(), self.is_merging)
    }

    /// Writes a `cx`: as itself, or as a `cz` with an `h` on the target before and after it.
    fn write_flip(&mut self, control: usize, target: usize) -> Result<()> {
        let Some(pair) = self.basis.pair else {
            let message = "the target has neither 'cz' nor 'cx', and the circuit has a gate on \
                           two qubits";
            return Err(Error::new(ErrorKind::Unsupported, message));
        };
        match pair {
            PairGate::Cz => {
                let h = get_named("h");
                self.waiting[target] = multiply(&h, &self.waiting[target]);
                self.write_before_cz(control);
                self.write_before_cz(target);
                self.push("cz", &[], &[control, target]);
                self.waiting[target] = multiply(&h, &self.waiting[target]);
                if !self.is_merging {
                    self.write_turn(target);
                }
            }
            PairGate::Cx => {
                self.write_before_cz(control);
                self.write_turn(target);
                self.push("cx", &[], &[control, target]);
            }
        }
        Ok(())
    }

    /// Writes what has to be done to a qubit before it is in a `cz`, or controls a `cx`: an `rz`
    /// can as well be done after.
    fn write_before_cz(&mut self, qubit: usize) {
        if self.is_merging {
            self.write_all_but_rz(qubit);
        } else {
            self.write_turn(qubit);
        }
    }

    /// Writes all that is waiting for a qubit but a last `rz`, which waits on.
    fn write_all_but_rz(&mut self, qubit: usize) {
        let rotations = get_rotations(&self.waiting[qubit]);
        if is_whole_turn(rotations.gamma) {
            return;
        }
        let (gates, last_rz) = self.basis.turn.get_gates(&rotations);
        for (name, params) in gates {
            self.push(name, &params, &[qubit]);
        }
        self.waiting[qubit] = get_rz(last_rz);
    }

    /// Writes all that is waiting for a qubit.
    fn write_turn(&mut self, qubit: usize) {
        self.write_all_but_rz(qubit);
        let rotations = get_rotations(&self.waiting[qubit]);
        self.waiting[qubit] = IDENTITY;
        let angle = get_within_turn(rotations.beta + rotations.delta);
        if is_whole_turn(angle) {
            return;
        }
        match self.basis.turn {
            TurnBasis::U => self.push("U", &[0.0, 0.0, angle], &[qubit]),
            _ => self.push("rz", &[angle], &[qubit]),
        }
    }

    /// Writes a gate of `stdgates.inc`, which has its controls first.
    fn push(&mut self, name: &str, params: &[f64], qubits: &[usize]) {
        let Some(standard) = get_standard_gate(name) else {
            return;
        };
        let Some(operation) = get_operation(&standard, params) else {
            return;
        };
        let (controls, targets) = qubits.split_at(standard.num_ctrl_qubits);
        self.instructions.push(Instruction::Gate(Gate {
            name: name.to_owned(),
            base: standard.base.to_owned(),
            params: params.to_vec(),
            controls: controls.to_vec(),
            open_controls: Vec::new(),
            targets: targets.to_vec(),
            operation,
        }));
    }
}

/// A gate by its name, with its angles.
type NamedGate = (&'static str, Vec<f64>);

impl TurnBasis {
    /// The gates that `Rz(beta) Ry(gamma) Rz(delta)` is, the first one first, and the angle of
    /// an `rz` that is left to do after them.
    fn get_gates(self, rotations: &Rotations) -> (Vec<NamedGate>, f64) {
        let Rotations {
            beta, gamma, delta, ..
        } = *rotations;
        match self {
            Self::RzRy { has_rx } => {
                // `Ry(gamma)` is `Rx(gamma)` between two `rz` of a quarter turn.
                if has_rx && is_whole_turn(delta - FRAC_PI_2) && !is_whole_turn(delta) {
                    return (vec![("rx", vec![gamma])], beta + FRAC_PI_2);
                }
                (get_after_rz(delta, "ry", vec![gamma]), beta)
            }
            Self::RzRx => {
                let gates = get_after_rz(delta - FRAC_PI_2, "rx", vec![gamma]);
                (gates, beta + FRAC_PI_2)
            }
            Self::RzSx { has_x } => {
                if has_x && is_whole_turn(gamma - PI) {
                    return (get_after_rz(delta + PI, "x", Vec::new()), beta);
                }
                if is_whole_turn(gamma - FRAC_PI_2) {
                    let gates = get_after_rz(delta - FRAC_PI_2, "sx", Vec::new());
                    return (gates, beta + FRAC_PI_2);
                }
                let mut gates = get_after_rz(delta, "sx", Vec::new());
                gates.extend(get_after_rz(gamma + PI, "sx", Vec::new()));
                (gates, beta + PI)
            }
            Self::U => (vec![("U", vec![gamma, 0.0, get_within_turn(delta)])], beta),
        }
    }
}

/// A gate after an `rz`, which is left out if it is no rotation.
fn get_after_rz(angle: f64, name: &'static str, params: Vec<f64>) -> Vec<NamedGate> {
    let angle = get_within_turn(angle);
    if is_whole_turn(angle) {
        return vec![(name, params)];
    }
    vec![("rz", vec![angle]), (name, params)]
}

fn get_named(name: &str) -> Matrix {
    get_matrix(name, &[]).unwrap_or(IDENTITY)
}

fn get_rz(angle: f64) -> Matrix {
    get_matrix("rz", &[angle]).unwrap_or(IDENTITY)
}

/// An angle as the same one between minus half a turn and half a turn.
fn get_within_turn(angle: f64) -> f64 {
    let within = angle - TAU * (angle / TAU).round();
    // Minus half a turn is half a turn.
    if within <= -PI + SMALLEST_ANGLE {
        within + TAU
    } else {
        within
    }
}

fn is_whole_turn(angle: f64) -> bool {
    (angle - TAU * (angle / TAU).round()).abs() < SMALLEST_ANGLE
}
