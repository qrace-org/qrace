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

use rfqontrol_gates::one_qubit::{self, Matrix};
use rfqontrol_gates::two_qubits::{self, Step, TwoQubitMatrix};

use crate::convert::gates;
use crate::convert::power;
use crate::gate::{GateOperation, QubitGate, QubitsGate, TwoQubitGate};

/// The gates of `stdgates.inc` and `qelib1.inc` on several qubits, each with how many angles
/// and qubits it takes.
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
    ("cu1", 1, 2),
    ("cu3", 3, 2),
    ("csx", 0, 2),
    ("rxx", 1, 2),
    ("rzz", 1, 2),
    ("rccx", 0, 3),
    ("rc3x", 0, 4),
    ("c3x", 0, 4),
    ("c3sqrtx", 0, 4),
    ("c4x", 0, 5),
];
/// The gates of `qelib1.inc` that `stdgates.inc` does not have.
const OLD_LIBRARY_ALONE: &[&str] = &[
    "u", "u0", "sxdg", "cu1", "cu3", "csx", "rxx", "rzz", "rccx", "rc3x", "c3x", "c3sqrtx", "c4x",
];
/// The gates that are their own inverse.
const OWN_INVERSES: &[&str] = &["x", "y", "z", "h", "id", "i", "u0"];
/// The gates whose inverse is another gate.
const INVERSES: &[(&str, &str)] = &[
    ("s", "sdg"),
    ("sdg", "s"),
    ("t", "tdg"),
    ("tdg", "t"),
    ("sx", "sxdg"),
    ("sxdg", "sx"),
];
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
    /// A matrix on two qubits, with its phase, that is done if every control qubit is 1.
    TwoQubit {
        matrix: Box<TwoQubitMatrix>,
        controls: Vec<String>,
        qubits: [String; 2],
    },
}

impl Basic {
    pub(crate) fn new(name: &str, angles: &[f64]) -> Self {
        Self::Named {
            name: name.to_owned(),
            angles: angles.to_vec(),
        }
    }

    pub(crate) fn get_matrix(&self) -> Matrix {
        match self {
            Self::Named { name, angles } => {
                one_qubit::get_matrix(name, angles).unwrap_or(one_qubit::X)
            }
            Self::Matrix(matrix) => *matrix,
        }
    }

    fn is_named(&self, gate: &str) -> bool {
        matches!(self, Self::Named { name, .. } if name == gate)
    }

    fn get_inverse(&self) -> Self {
        let Self::Named { name, angles } = self else {
            return Self::Matrix(one_qubit::get_inverse(&self.get_matrix()));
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
        Self::Matrix(one_qubit::get_inverse(&self.get_matrix()))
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

    /// Whether this is one gate of a schedule that a program wrote by name, such as `h` or
    /// `cx`: what is not, the library makes out of several gates.
    pub(crate) fn is_written(&self) -> bool {
        match self {
            Self::Gate {
                basic: Basic::Named { name, .. },
                controls,
                ..
            } => match controls.as_slice() {
                [] => true,
                [_] => name == "x" || name == "z",
                _ => false,
            },
            _ => false,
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
            Self::TwoQubit {
                matrix,
                controls,
                qubits,
            } => Self::TwoQubit {
                matrix,
                controls: add(controls),
                qubits,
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
            Self::TwoQubit {
                matrix,
                controls,
                qubits,
            } => Self::TwoQubit {
                matrix: Box::new(two_qubits::get_inverse(matrix)),
                controls: controls.clone(),
                qubits: qubits.clone(),
            },
        }
    }
}

/// Whether a gate is one of `qelib1.inc` and not of `stdgates.inc`.
pub(crate) fn is_of_old_library_alone(name: &str) -> bool {
    OLD_LIBRARY_ALONE.contains(&name)
}

/// How many angles and qubits a gate of `stdgates.inc` or `qelib1.inc`, or `U`, takes; none
/// if there is no such gate.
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
    match (name, qubits) {
        ("cx" | "CX" | "ccx" | "c3x" | "c4x", _) => get_controlled_gate("x", &[], qubits),
        ("csx" | "c3sqrtx", _) => get_controlled_gate("sx", &[], qubits),
        ("cy", _) => get_controlled_gate("y", &[], qubits),
        ("cz", _) => get_controlled_gate("z", &[], qubits),
        ("ch", _) => get_controlled_gate("h", &[], qubits),
        ("cp" | "cphase" | "cu1", _) => get_controlled_gate("p", angles, qubits),
        // `u3` as Qiskit has it, with no phase of half the sum of its angles.
        ("cu3", [control, target]) => vec![get_controlled_old_u(angles, control, target)],
        ("crx", _) => get_controlled_gate("rx", angles, qubits),
        ("cry", _) => get_controlled_gate("ry", angles, qubits),
        ("crz", _) => get_controlled_gate("rz", angles, qubits),
        // `U` as it was before OpenQASM 3 gave it a phase of half its first angle, if the
        // control is 1, and a phase of the fourth angle with it.
        ("cu", [control, target]) => vec![
            Applied::Phase {
                angle: angles[3],
                controls: vec![control.clone()],
            },
            get_controlled_old_u(angles, control, target),
        ],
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
        // `e^(-i theta / 2 Z Z)`, and the same of `X X`.
        ("rzz", [a, b]) => vec![
            Applied::new("x", &[], &[a], b),
            Applied::new("rz", angles, &[], b),
            Applied::new("x", &[], &[a], b),
        ],
        ("rxx", [a, b]) => {
            let turn = |qubit: &String| Applied::new("h", &[], &[], qubit);
            let mut gates = vec![turn(a), turn(b)];
            gates.extend(get_standard_gate("rzz", angles, qubits));
            gates.extend([turn(a), turn(b)]);
            gates
        }
        ("rccx", [a, b, target]) => get_relative_toffoli(a, b, target),
        ("rc3x", [a, b, c, target]) => get_relative_c3x(a, b, c, target),
        (_, [qubit]) => vec![Applied::new(name, angles, &[], qubit)],
        _ => Vec::new(),
    }
}

/// A gate on the last of `qubits` that the others control.
fn get_controlled_gate(gate: &str, angles: &[f64], qubits: &[String]) -> Vec<Applied> {
    let [controls @ .., target] = qubits else {
        return Vec::new();
    };
    let controls: Vec<&String> = controls.iter().collect();
    vec![Applied::new(gate, angles, &controls, target)]
}

/// The matrix of [`get_old_u`] on the target, if the control is 1.
fn get_controlled_old_u(angles: &[f64], control: &str, target: &str) -> Applied {
    Applied::Gate {
        basic: Basic::Matrix(get_old_u(angles)),
        controls: vec![control.to_owned()],
        target: target.to_owned(),
    }
}

/// `rc3x`: a flip of the target if all three controls are 1, but for a phase that depends on
/// the state.
fn get_relative_c3x(a: &String, b: &String, c: &String, target: &str) -> Vec<Applied> {
    let get = |name: &str| Applied::new(name, &[], &[], target);
    let flip = |control: &String| Applied::new("x", &[], &[control], target);
    let ends = [get("h"), get("t"), flip(c), get("tdg"), get("h")];
    let middle = [flip(a), get("t"), flip(b), get("tdg")];
    [&ends[..], &middle, &middle, &ends].concat()
}

/// The first three angles of `cu` and `cu3` as a matrix: `U` as it was before OpenQASM 3 gave
/// it a phase of half its first angle.
fn get_old_u(angles: &[f64]) -> Matrix {
    let old_u = one_qubit::get_matrix("u3", &angles[..3]).unwrap_or(one_qubit::X);
    one_qubit::scale(&old_u, (angles[1] + angles[2]) / 2.0)
}

/// `rccx`: a flip of the target if both controls are 1, but for a sign that depends on the
/// state. It is three gates on two qubits where the flip itself is six, and it undoes itself.
fn get_relative_toffoli(a: &String, b: &String, target: &str) -> Vec<Applied> {
    let get = |name: &str| Applied::new(name, &[], &[], target);
    let flip = |control: &String| Applied::new("x", &[], &[control], target);
    let (first, second) = (flip(a), flip(b));
    vec![
        get("h"),
        get("t"),
        second.clone(),
        get("tdg"),
        first,
        get("t"),
        second,
        get("tdg"),
        get("h"),
    ]
}

/// The gates that undo `gates`: the inverse of each, last first.
pub(crate) fn get_inverse(gates: &[Applied]) -> Vec<Applied> {
    gates.iter().rev().map(Applied::get_inverse).collect()
}

/// `gates` to a power that is not a whole number: one gate, if all of them are on the same
/// qubit with the same controls. None otherwise.
pub(crate) fn get_power(gates: &[Applied], exponent: f64) -> Option<Vec<Applied>> {
    let has_two_qubit_gate = gates
        .iter()
        .any(|gate| matches!(gate, Applied::TwoQubit { .. }));
    if has_two_qubit_gate {
        return None;
    }
    let Some((controls, target)) = get_first_target(gates) else {
        // Phases only: a power of a phase is the phase times the exponent.
        return Some(get_scaled_phases(gates, exponent));
    };
    let product = get_product_on(gates, controls, target)?;
    Some(vec![Applied::Gate {
        basic: Basic::Matrix(one_qubit::get_power(&product, exponent)),
        controls: controls.to_vec(),
        target: target.to_owned(),
    }])
}

/// The controls and the target of the first gate on one qubit; none if there are only phases
/// and matrices on two qubits.
fn get_first_target(gates: &[Applied]) -> Option<(&[String], &str)> {
    for gate in gates {
        if let Applied::Gate {
            controls, target, ..
        } = gate
        {
            return Some((controls, target));
        }
    }
    None
}

/// The same gates, with each phase times `factor`.
fn get_scaled_phases(gates: &[Applied], factor: f64) -> Vec<Applied> {
    let scaled = gates.iter().map(|gate| match gate {
        Applied::Phase { angle, controls } => Applied::Phase {
            angle: angle * factor,
            controls: controls.clone(),
        },
        gate => gate.clone(),
    });
    scaled.collect()
}

/// What gates and phases do as one matrix on `target`; none if one of them has other controls
/// or is on another qubit.
fn get_product_on(gates: &[Applied], controls: &[String], target: &str) -> Option<Matrix> {
    let mut product = one_qubit::get_phase_gate(0.0);
    for gate in gates {
        match gate {
            Applied::Gate {
                basic,
                controls: its_controls,
                target: its_target,
            } if its_controls == controls && its_target == target => {
                // What is done later is on the left.
                product = one_qubit::multiply(&basic.get_matrix(), &product);
            }
            Applied::Phase {
                angle,
                controls: its_controls,
            } if its_controls == controls => product = one_qubit::scale(&product, *angle),
            _ => return None,
        }
    }
    Some(product)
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
        Applied::Phase { angle, controls } => {
            return add_phase(*angle, controls, placed, limit);
        }
        Applied::Gate {
            basic,
            controls,
            target,
        } => (basic, controls, target),
        Applied::TwoQubit {
            matrix,
            controls,
            qubits,
        } => return add_two_qubit_gate(matrix, controls, qubits, placed, limit),
    };
    match controls.as_slice() {
        [] => add_gate(basic, target, placed),
        [control] => add_controlled_gate(basic, control, target, placed),
        [first, second] if basic.is_named("x") || basic.is_named("z") => {
            add_toffoli(first, second, target, basic.is_named("x"), placed);
        }
        [rest @ .., last] => {
            return add_deeply_controlled_gate(basic, rest, last, target, placed, limit);
        }
    }
    placed.len() <= limit
}

/// A phase that depends on qubits is the gate `p` on any one of them, if the rest are 1. One
/// that depends on none changes nothing that is measured.
fn add_phase(angle: f64, controls: &[String], placed: &mut Vec<Placed>, limit: usize) -> bool {
    let Some((target, rest)) = controls.split_last() else {
        return true;
    };
    let gate = Applied::Gate {
        basic: Basic::new("p", &[angle]),
        controls: rest.to_vec(),
        target: target.clone(),
    };
    add_gates(&gate, placed, limit)
}

/// A gate on one qubit that is done if the qubits of `rest` and `last` are all 1.
///
/// With V the root of the gate: V if the last control is 1; flip the last control if the
/// others are 1; undo V if the last is 1; flip it back; V if the others are 1.
fn add_deeply_controlled_gate(
    basic: &Basic,
    rest: &[String],
    last: &String,
    target: &String,
    placed: &mut Vec<Placed>,
    limit: usize,
) -> bool {
    let root = one_qubit::get_power(&basic.get_matrix(), 0.5);
    let get_gate = |matrix: Matrix, controls: &[String]| Applied::Gate {
        basic: Basic::Matrix(matrix),
        controls: controls.to_vec(),
        target: target.clone(),
    };
    let by_last = std::slice::from_ref(last);
    // The target is in the way of neither flip, so they borrow it. What is between them only
    // reads the last control, so a sign of the first is undone by the other.
    let spare = std::slice::from_ref(target);
    add_gates(&get_gate(root, by_last), placed, limit)
        && add_flip(rest, last, spare, true, placed, limit)
        && add_gates(
            &get_gate(one_qubit::get_inverse(&root), by_last),
            placed,
            limit,
        )
        && add_flip(rest, last, spare, true, placed, limit)
        && add_gates(&get_gate(root, rest), placed, limit)
}

/// A matrix on two qubits: with no control, as at most three `CNOT` and gates on one qubit;
/// with controls, as gates on one qubit that each have the other qubit as a control too.
fn add_two_qubit_gate(
    matrix: &TwoQubitMatrix,
    controls: &[String],
    qubits: &[String; 2],
    placed: &mut Vec<Placed>,
    limit: usize,
) -> bool {
    let steps = if controls.is_empty() {
        two_qubits::decompose(matrix)
    } else {
        None
    };
    let Some(steps) = steps else {
        let gates = power::get_gates_of(matrix, qubits);
        return gates
            .into_iter()
            .all(|gate| add_gates(&gate.get_controlled(controls), placed, limit));
    };
    for step in steps {
        match step {
            Step::Local { qubit, matrix } => {
                add_gate(&Basic::Matrix(matrix), &qubits[qubit], placed);
            }
            Step::Cnot { control, target } => add_cnot(&qubits[control], &qubits[target], placed),
        }
    }
    placed.len() <= limit
}

/// A flip of `target` if all of `controls` are 1.
///
/// `borrowed` are qubits that are none of those: they are in any state, are used, and are left
/// as they were. With them a flip is as many gates as it has controls, times a constant; with
/// none it is the square of that. With `is_relative`, a state may get a sign of its own: the
/// same flip again takes it away, if what is between the two only reads the target.
fn add_flip(
    controls: &[String],
    target: &str,
    borrowed: &[String],
    is_relative: bool,
    placed: &mut Vec<Placed>,
    limit: usize,
) -> bool {
    if placed.len() > limit {
        return false;
    }
    match controls {
        [] => add_named("x", &[], target, placed),
        [control] => add_cnot(control, target, placed),
        [first, second] if is_relative => add_relative_toffoli(first, second, target, placed),
        [first, second] => add_toffoli(first, second, target, true, placed),
        _ if borrowed.len() >= controls.len() - 2 => {
            return add_ladder(controls, target, borrowed, placed, limit);
        }
        _ => {
            return match borrowed.first() {
                Some(spare) => add_flip_in_halves(controls, target, spare, placed, limit),
                // Nothing to borrow: as any gate with controls is done.
                None => {
                    let gate = Applied::Gate {
                        basic: Basic::new("x", &[]),
                        controls: controls.to_vec(),
                        target: target.to_owned(),
                    };
                    add_gates(&gate, placed, limit)
                }
            };
        }
    }
    placed.len() <= limit
}

/// A flip of `target` if all of `controls` are 1, with one qubit to borrow: `spare` is flipped
/// if the first half of the controls are 1, and the target if it and the other half are. Done
/// twice, the borrowed qubit is as it was, and the target is flipped if all the controls are 1.
/// Each half borrows the qubits of the other.
fn add_flip_in_halves(
    controls: &[String],
    target: &str,
    spare: &str,
    placed: &mut Vec<Placed>,
    limit: usize,
) -> bool {
    let (near, far) = controls.split_at(controls.len().div_ceil(2));
    let mut for_near = far.to_vec();
    for_near.push(target.to_owned());
    let mut with_spare = far.to_vec();
    with_spare.push(spare.to_owned());
    for _ in 0..2 {
        if !add_flip(near, spare, &for_near, true, placed, limit)
            || !add_flip(&with_spare, target, near, false, placed, limit)
        {
            return false;
        }
    }
    placed.len() <= limit
}

/// A flip of `target` if all of three or more `controls` are 1, with two fewer `borrowed`
/// qubits than controls.
///
/// Each borrowed qubit is flipped if the controls below it are 1, and the target if the last
/// control and the last borrowed qubit are; then all but the target once more, which leaves
/// the borrowed qubits as they were. Every flip but the two of the target is done four times
/// or twice, so that it may be the shorter one with signs of its own: they cancel.
fn add_ladder(
    controls: &[String],
    target: &str,
    borrowed: &[String],
    placed: &mut Vec<Placed>,
    limit: usize,
) -> bool {
    let count = controls.len();
    let add_step = |step: usize, placed: &mut Vec<Placed>| {
        let (control, below) = (&controls[step], &borrowed[step - 2]);
        if step == count - 1 {
            add_toffoli(control, below, target, true, placed);
        } else {
            add_relative_toffoli(control, below, &borrowed[step - 1], placed);
        }
    };
    for top in [count - 1, count - 2] {
        for step in (2..=top).rev() {
            add_step(step, placed);
        }
        add_relative_toffoli(&controls[0], &controls[1], &borrowed[0], placed);
        for step in 2..=top {
            add_step(step, placed);
        }
        if placed.len() > limit {
            return false;
        }
    }
    true
}

/// `rccx` as gates of a schedule: see [`get_relative_toffoli`].
fn add_relative_toffoli(first: &str, second: &str, target: &str, placed: &mut Vec<Placed>) {
    add_named("h", &[], target, placed);
    for (before, control) in [("t", second), ("tdg", first), ("t", second)] {
        add_named(before, &[], target, placed);
        add_cnot(control, target, placed);
    }
    add_named("tdg", &[], target, placed);
    add_named("h", &[], target, placed);
}

/// A gate on one qubit.
fn add_gate(basic: &Basic, qubit: &str, placed: &mut Vec<Placed>) {
    let gates = match basic {
        Basic::Named { name, .. } if name == "h" => {
            vec![GateOperation::H(QubitsGate::new(&[qubit]))]
        }
        Basic::Named { name, angles } => gates::get_gates(name, angles, qubit),
        Basic::Matrix(matrix) => {
            let rotations = one_qubit::get_rotations(matrix);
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
        return add_controlled_y(control, target, placed);
    }
    add_controlled_matrix(&basic.get_matrix(), control, target, placed);
}

/// A `y` that is done if the control qubit is 1: a flip of the target, turned about z.
fn add_controlled_y(control: &str, target: &str, placed: &mut Vec<Placed>) {
    placed.push((
        GateOperation::SDagger(QubitGate::new(target)),
        vec![target.to_owned()],
    ));
    add_cnot(control, target, placed);
    placed.push((
        GateOperation::S(QubitGate::new(target)),
        vec![target.to_owned()],
    ));
}

/// Any matrix on the target that is done if the control qubit is 1.
///
/// The matrix is e^(i alpha) A X B X C with A B C the identity: C, a flip if the control is 1,
/// B, the flip again, A, and the phase on the control.
fn add_controlled_matrix(matrix: &Matrix, control: &str, target: &str, placed: &mut Vec<Placed>) {
    let rotations = one_qubit::get_rotations(matrix);
    let (alpha, beta, gamma, delta) = (
        rotations.alpha,
        rotations.beta,
        rotations.gamma,
        rotations.delta,
    );
    let phase_only = one_qubit::scale(&one_qubit::get_phase_gate(0.0), alpha);
    if !one_qubit::is_close(matrix, &phase_only) {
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
