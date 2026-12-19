// This code is part of rfqontrol.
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

//! Gates as gates on one qubit with control qubits: what a gate definition, a gate modifier
//! and a gate on several qubits are worked out as, and how each becomes gates of a schedule.

use crate::convert::gates;
use crate::convert::unitary::{self, Matrix};
use crate::gate::{GateOperation, QubitGate, QubitsGate, TwoQubitGate};

/// The gates of `stdgates.inc` on several qubits, each with how many angles and qubits it
/// takes.
const SEVERAL_QUBIT_GATES: &[(&str, usize, usize)] = &[
    ("cx", 0, 2),
    ("CX", 0, 2),
    ("cy", 0, 2),
    ("cz", 0, 2),
    ("ch", 0, 2),
    ("cp", 1, 2),
    ("cphase", 1, 2),
    ("crx", 1, 2),
    ("cry", 1, 2),
    ("crz", 1, 2),
    ("cu", 4, 2),
    ("swap", 0, 2),
    ("ccx", 0, 3),
    ("cswap", 0, 3),
];
/// The gates that are their own inverse.
const OWN_INVERSES: &[&str] = &["x", "y", "z", "h", "id"];
/// The gates whose inverse is another gate.
const INVERSES: &[(&str, &str)] = &[("s", "sdg"), ("sdg", "s"), ("t", "tdg"), ("tdg", "t")];
/// The gates whose inverse is the same gate by the opposite angle.
const ROTATIONS: &[&str] = &["rx", "ry", "rz", "p", "phase", "u1"];

/// A gate on one qubit: one that has a name, or any other by its matrix.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Basic {
    /// A gate of `stdgates.inc` on one qubit, or `U`, with its angles in radians.
    Named {
        name: String,
        angles: Vec<f64>,
    },
    Matrix(Matrix),
}

/// A gate on one qubit that is done if every control qubit is 1, or a phase that is.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Applied {
    Gate {
        basic: Basic,
        controls: Vec<String>,
        target: String,
    },
    /// `gphase`: with no control it changes nothing that is measured.
    Phase { angle: f64, controls: Vec<String> },
}

impl Basic {
    fn new(name: &str, angles: &[f64]) -> Self {
        Self::Named {
            name: name.to_owned(),
            angles: angles.to_vec(),
        }
    }

    fn get_matrix(&self) -> Matrix {
        match self {
            Self::Named { name, angles } => unitary::get_matrix(name, angles).unwrap_or(unitary::X),
            Self::Matrix(matrix) => *matrix,
        }
    }

    fn is_named(&self, gate: &str) -> bool {
        matches!(self, Self::Named { name, .. } if name == gate)
    }

    fn get_inverse(&self) -> Self {
        let Self::Named { name, angles } = self else {
            return Self::Matrix(unitary::get_inverse(&self.get_matrix()));
        };
        let name = name.as_str();
        if OWN_INVERSES.contains(&name) {
            return self.clone();
        }
        if let Some((_, inverse)) = INVERSES.iter().find(|(gate, _)| *gate == name) {
            return Self::new(inverse, &[]);
        }
        if ROTATIONS.contains(&name) {
            let opposite: Vec<f64> = angles.iter().map(|angle| -angle).collect();
            return Self::new(name, &opposite);
        }
        Self::Matrix(unitary::get_inverse(&self.get_matrix()))
    }
}

impl Applied {
    fn new(name: &str, angles: &[f64], controls: &[&String], target: &str) -> Self {
        Self::Gate {
            basic: Basic::new(name, angles),
            controls: controls.iter().map(|&control| control.clone()).collect(),
            target: target.to_owned(),
        }
    }

    /// The same, done only if every one of `more` is 1 too.
    pub(crate) fn get_controlled(self, more: &[String]) -> Self {
        let add = |controls: Vec<String>| more.iter().cloned().chain(controls).collect();
        match self {
            Self::Gate {
                basic,
                controls,
                target,
            } => Self::Gate {
                basic,
                controls: add(controls),
                target,
            },
            Self::Phase { angle, controls } => Self::Phase {
                angle,
                controls: add(controls),
            },
        }
    }

    fn get_inverse(&self) -> Self {
        match self {
            Self::Gate {
                basic,
                controls,
                target,
            } => Self::Gate {
                basic: basic.get_inverse(),
                controls: controls.clone(),
                target: target.clone(),
            },
            Self::Phase { angle, controls } => Self::Phase {
                angle: -angle,
                controls: controls.clone(),
            },
        }
    }
}

/// How many angles and qubits a gate of `stdgates.inc`, or `U`, takes; none if there is no
/// such gate.
pub(crate) fn get_counts(name: &str) -> Option<(usize, usize)> {
    if let Some(angle_count) = gates::get_angle_count(name) {
        return Some((angle_count, 1));
    }
    let gate = SEVERAL_QUBIT_GATES.iter().find(|gate| gate.0 == name)?;
    Some((gate.1, gate.2))
}

/// What a gate of `stdgates.inc`, or `U`, is. `angles` and `qubits` are as many as
/// [`get_counts`] says.
pub(crate) fn get_standard_gate(name: &str, angles: &[f64], qubits: &[String]) -> Vec<Applied> {
    let controlled = |gate: &str, angles: &[f64]| match qubits {
        [controls @ .., target] => {
            let controls: Vec<&String> = controls.iter().collect();
            vec![Applied::new(gate, angles, &controls, target)]
        }
        [] => Vec::new(),
    };
    match (name, qubits) {
        ("cx" | "CX" | "ccx", _) => controlled("x", &[]),
        ("cy", _) => controlled("y", &[]),
        ("cz", _) => controlled("z", &[]),
        ("ch", _) => controlled("h", &[]),
        ("cp" | "cphase", _) => controlled("p", angles),
        ("crx", _) => controlled("rx", angles),
        ("cry", _) => controlled("ry", angles),
        ("crz", _) => controlled("rz", angles),
        // `U` as it was before OpenQASM 3 gave it a phase of half its first angle, if the
        // control is 1, and a phase of the fourth angle with it.
        ("cu", [control, target]) => {
            let old_u = unitary::get_matrix("u3", &angles[..3]).unwrap_or(unitary::X);
            let old_u = unitary::scale(&old_u, (angles[1] + angles[2]) / 2.0);
            vec![
                Applied::Phase {
                    angle: angles[3],
                    controls: vec![control.clone()],
                },
                Applied::Gate {
                    basic: Basic::Matrix(old_u),
                    controls: vec![control.clone()],
                    target: target.clone(),
                },
            ]
        }
        ("swap", [a, b]) => vec![
            Applied::new("x", &[], &[a], b),
            Applied::new("x", &[], &[b], a),
            Applied::new("x", &[], &[a], b),
        ],
        ("cswap", [control, a, b]) => vec![
            Applied::new("x", &[], &[b], a),
            Applied::new("x", &[], &[control, a], b),
            Applied::new("x", &[], &[b], a),
        ],
        (_, [qubit]) => vec![Applied::new(name, angles, &[], qubit)],
        _ => Vec::new(),
    }
}

/// The gates that undo `gates`: the inverse of each, last first.
pub(crate) fn get_inverse(gates: &[Applied]) -> Vec<Applied> {
    gates.iter().rev().map(Applied::get_inverse).collect()
}

/// `gates` to a power that is not a whole number: one gate, if all of them are on the same
/// qubit with the same controls. None otherwise.
pub(crate) fn get_power(gates: &[Applied], exponent: f64) -> Option<Vec<Applied>> {
    let get_place = |gate: &Applied| match gate {
        Applied::Gate {
            controls, target, ..
        } => Some((controls.clone(), target.clone())),
        Applied::Phase { .. } => None,
    };
    let Some((controls, target)) = gates.iter().find_map(get_place) else {
        // Phases only: a power of a phase is the phase times the exponent.
        let scaled = gates.iter().map(|gate| match gate {
            Applied::Phase { angle, controls } => Applied::Phase {
                angle: angle * exponent,
                controls: controls.clone(),
            },
            gate @ Applied::Gate { .. } => gate.clone(),
        });
        return Some(scaled.collect());
    };
    let mut product = unitary::get_phase_gate(0.0);
    for gate in gates {
        match gate {
            Applied::Gate {
                basic,
                controls: its_controls,
                target: its_target,
            } if *its_controls == controls && *its_target == target => {
                // What is done later is on the left.
                product = unitary::multiply(&basic.get_matrix(), &product);
            }
            Applied::Phase {
                angle,
                controls: its_controls,
            } if *its_controls == controls => product = unitary::scale(&product, *angle),
            _ => return None,
        }
    }
    Some(vec![Applied::Gate {
        basic: Basic::Matrix(unitary::get_power(&product, exponent)),
        controls,
        target,
    }])
}

/// A flip of each of `qubits`.
pub(crate) fn get_flips(qubits: &[String]) -> Vec<Applied> {
    let flips = qubits
        .iter()
        .map(|qubit| Applied::new("x", &[], &[], qubit));
    flips.collect()
}

/// A gate of a schedule and the qubits it is on.
pub(crate) type Placed = (GateOperation, Vec<String>);

/// Adds the gates of a schedule that a gate is, in the order they are done, to `placed`.
///
/// Stops, and returns false, once `placed` has more than `limit` gates: a gate with many
/// controls is more gates than can be kept, and is refused long before it is worked out.
pub(crate) fn add_gates(applied: &Applied, placed: &mut Vec<Placed>, limit: usize) -> bool {
    if placed.len() > limit {
        return false;
    }
    let (basic, controls, target) = match applied {
        // A phase that depends on qubits is the gate `p` on any one of them, if the rest are
        // 1. One that depends on none changes nothing that is measured.
        Applied::Phase { angle, controls } => {
            if let Some((target, rest)) = controls.split_last() {
                let gate = Applied::Gate {
                    basic: Basic::new("p", &[*angle]),
                    controls: rest.to_vec(),
                    target: target.clone(),
                };
                return add_gates(&gate, placed, limit);
            }
            return true;
        }
        Applied::Gate {
            basic,
            controls,
            target,
        } => (basic, controls, target),
    };
    match controls.as_slice() {
        [] => add_gate(basic, target, placed),
        [control] => add_controlled_gate(basic, control, target, placed),
        [first, second] if basic.is_named("x") || basic.is_named("z") => {
            add_toffoli(first, second, target, basic.is_named("x"), placed);
        }
        [rest @ .., last] => {
            // With V the root of the gate: V if the last control is 1; flip the last control if
            // the others are 1; undo V if the last is 1; flip it back; V if the others are 1.
            let root = unitary::get_power(&basic.get_matrix(), 0.5);
            let get_gate = |matrix: Matrix, controls: &[String]| Applied::Gate {
                basic: Basic::Matrix(matrix),
                controls: controls.to_vec(),
                target: target.clone(),
            };
            let flip = Applied::Gate {
                basic: Basic::new("x", &[]),
                controls: rest.to_vec(),
                target: last.clone(),
            };
            let by_last = std::slice::from_ref(last);
            let steps = [
                get_gate(root, by_last),
                flip.clone(),
                get_gate(unitary::get_inverse(&root), by_last),
                flip,
                get_gate(root, rest),
            ];
            return steps.iter().all(|step| add_gates(step, placed, limit));
        }
    }
    placed.len() <= limit
}

/// A gate on one qubit.
fn add_gate(basic: &Basic, qubit: &str, placed: &mut Vec<Placed>) {
    let gates = match basic {
        Basic::Named { name, .. } if name == "h" => {
            vec![GateOperation::H(QubitsGate::new(&[qubit]))]
        }
        Basic::Named { name, angles } => gates::get_gates(name, angles, qubit),
        Basic::Matrix(matrix) => {
            let rotations = unitary::get_rotations(matrix);
            let angles = [rotations.gamma, rotations.beta, rotations.delta];
            gates::get_gates("U", &angles, qubit)
        }
    };
    placed.extend(gates.into_iter().map(|gate| (gate, vec![qubit.to_owned()])));
}

fn add_named(name: &str, angles: &[f64], qubit: &str, placed: &mut Vec<Placed>) {
    add_gate(&Basic::new(name, angles), qubit, placed);
}

fn add_cnot(control: &str, target: &str, placed: &mut Vec<Placed>) {
    let gate = GateOperation::Cnot(TwoQubitGate::new(control, target));
    placed.push((gate, vec![control.to_owned(), target.to_owned()]));
}

/// A gate on one qubit that is done if the control qubit is 1.
fn add_controlled_gate(basic: &Basic, control: &str, target: &str, placed: &mut Vec<Placed>) {
    if basic.is_named("x") {
        return add_cnot(control, target, placed);
    }
    if basic.is_named("z") {
        let gate = GateOperation::Cz(TwoQubitGate::new(control, target));
        placed.push((gate, vec![control.to_owned(), target.to_owned()]));
        return;
    }
    if basic.is_named("y") {
        placed.push((
            GateOperation::SDagger(QubitGate::new(target)),
            vec![target.to_owned()],
        ));
        add_cnot(control, target, placed);
        placed.push((
            GateOperation::S(QubitGate::new(target)),
            vec![target.to_owned()],
        ));
        return;
    }
    // The gate is e^(i alpha) A X B X C with A B C the identity: C, a flip if the control is 1,
    // B, the flip again, A, and the phase on the control.
    let matrix = basic.get_matrix();
    let rotations = unitary::get_rotations(&matrix);
    let (alpha, beta, gamma, delta) = (
        rotations.alpha,
        rotations.beta,
        rotations.gamma,
        rotations.delta,
    );
    let phase_only = unitary::scale(&unitary::get_phase_gate(0.0), alpha);
    if !unitary::is_close(&matrix, &phase_only) {
        add_named("rz", &[(delta - beta) / 2.0], target, placed);
        add_cnot(control, target, placed);
        add_named("rz", &[-(delta + beta) / 2.0], target, placed);
        add_named("ry", &[-gamma / 2.0], target, placed);
        add_cnot(control, target, placed);
        add_named("ry", &[gamma / 2.0], target, placed);
        add_named("rz", &[beta], target, placed);
    }
    add_named("p", &[alpha], control, placed);
}

/// A flip of the target if both controls are 1, or with `is_flip` false a change of sign.
fn add_toffoli(first: &str, second: &str, target: &str, is_flip: bool, placed: &mut Vec<Placed>) {
    if is_flip {
        add_named("h", &[], target, placed);
    }
    let steps = [(second, "tdg"), (first, "t"), (second, "tdg"), (first, "")];
    for (control, after) in steps {
        add_cnot(control, target, placed);
        if !after.is_empty() {
            add_named(after, &[], target, placed);
        }
    }
    add_named("t", &[], second, placed);
    add_named("t", &[], target, placed);
    if is_flip {
        add_named("h", &[], target, placed);
    }
    add_cnot(first, second, placed);
    add_named("t", &[], first, placed);
    add_named("tdg", &[], second, placed);
    add_cnot(first, second, placed);
}
