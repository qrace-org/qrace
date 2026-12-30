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

//! Fewer gates for what one statement was worked out as: gates on one qubit that follow one
//! another become one rotation, and a gate on two qubits that is done twice is not done.
//!
//! Only what the library made is touched. Gates that a program writes one after the other,
//! such as the two `x` of an echo, stay as they are written.

use std::collections::BTreeMap;

use crate::gates::one_qubit::{self, Matrix};

use crate::schedule::convert::expand::Placed;
use crate::schedule::gate::{DeviceOverrides, GateOperation};

/// An angle below this, in degrees, is no rotation.
const SMALLEST_ANGLE: f64 = 1e-9;
const HALF_TURN: f64 = 180.0;
const FULL_TURN: f64 = 360.0;
/// How often the gates are gone through again: taking a pair of gates on two qubits away
/// leaves gates on one qubit next to each other.
const MAX_PASSES: usize = 4;

/// A gate of a schedule, the qubits it is on, and whether the library made it: a gate that a
/// program wrote, and that is one gate of a schedule, is not made.
type Gate = (Placed, bool);

/// Gates on one qubit with nothing else on the qubit between them.
struct Run {
    gates: Vec<Gate>,
    /// What all of them do, the first one first.
    matrix: Matrix,
}

/// The gates that a pass has merged so far.
#[derive(Default)]
struct Merged {
    /// `None` where a gate was taken away again.
    gates: Vec<Option<Gate>>,
    /// For each qubit, where in `gates` the gates on it are, the last one last.
    places: BTreeMap<String, Vec<usize>>,
}

/// The same as `placed` does, in fewer gates where there are fewer.
///
/// `is_made` says of each gate whether the library made it. A run of gates on one qubit is
/// made one rotation if any of them is, and two of the same gate on two qubits are left out if
/// either is.
pub(crate) fn merge(placed: Vec<Placed>, is_made: &[bool]) -> Vec<Placed> {
    let mut gates: Vec<Gate> = placed.into_iter().zip(is_made.iter().copied()).collect();
    if !gates.iter().any(|(_, is_made)| *is_made) {
        return gates.into_iter().map(|(gate, _)| gate).collect();
    }
    for _ in 0..MAX_PASSES {
        let count = gates.len();
        gates = merge_once(gates);
        if gates.len() == count {
            break;
        }
    }
    gates.into_iter().map(|(gate, _)| gate).collect()
}

/// The gates after one pass that merges runs on one qubit and drops pairs that undo.
fn merge_once(gates: Vec<Gate>) -> Vec<Gate> {
    let mut merged = Merged {
        gates: Vec::with_capacity(gates.len()),
        ..Merged::default()
    };
    let mut runs: BTreeMap<String, Run> = BTreeMap::new();
    for gate in gates {
        let ((operation, qubits), _) = &gate;
        if let ([qubit], Some(matrix)) = (qubits.as_slice(), get_matrix(operation)) {
            let run = runs.entry(qubit.clone()).or_insert_with(Run::new);
            run.add(&matrix, gate);
            continue;
        }
        for qubit in qubits {
            if let Some(run) = runs.remove(qubit) {
                merged.add_run(run, qubit);
            }
        }
        if !merged.remove_undone(&gate) {
            merged.add(gate);
        }
    }
    for (qubit, run) in runs {
        merged.add_run(run, &qubit);
    }
    merged.gates.into_iter().flatten().collect()
}

impl Run {
    /// A run with no gates yet, which does nothing.
    fn new() -> Self {
        Self {
            gates: Vec::new(),
            matrix: one_qubit::get_phase_gate(0.0),
        }
    }

    /// Adds a gate on one qubit, and the matrix of what it does.
    fn add(&mut self, matrix: &Matrix, gate: Gate) {
        // What is done later is on the left.
        self.matrix = one_qubit::multiply(matrix, &self.matrix);
        self.gates.push(gate);
    }
}

impl Merged {
    /// Adds a gate after those on its qubits.
    fn add(&mut self, gate: Gate) {
        let ((_, qubits), _) = &gate;
        for qubit in qubits {
            let places = self.places.entry(qubit.clone()).or_default();
            places.push(self.gates.len());
        }
        self.gates.push(Some(gate));
    }

    /// Adds the gates of a run: as one rotation, if the library made any of them and the
    /// rotation is fewer gates.
    fn add_run(&mut self, run: Run, qubit: &str) {
        let is_made = run.gates.iter().any(|(_, is_made)| *is_made);
        let mut gates = run.gates;
        // One gate too: what the library made may be a rotation by nothing.
        if is_made {
            let rotation = get_rotation(&run.matrix, qubit);
            if rotation.len() < gates.len() {
                let name = vec![qubit.to_owned()];
                let get_gate = |operation| ((operation, name.clone()), true);
                gates = rotation.into_iter().map(get_gate).collect();
            }
        }
        let places = self.places.entry(qubit.to_owned()).or_default();
        for gate in gates {
            places.push(self.gates.len());
            self.gates.push(Some(gate));
        }
    }

    /// Takes away the gate that `gate` would undo, and says whether there was one: the same
    /// gate on the same two qubits, with nothing between the two.
    fn remove_undone(&mut self, gate: &Gate) -> bool {
        let ((operation, qubits), is_made) = gate;
        if !is_self_inverse(operation) {
            return false;
        }
        let Some(before) = qubits.first().and_then(|qubit| self.get_last_place(qubit)) else {
            return false;
        };
        let Some(((other, _), was_made)) = &self.gates[before] else {
            return false;
        };
        let is_same = other == operation && (*is_made || *was_made);
        let is_last_on_all = qubits
            .iter()
            .all(|qubit| self.get_last_place(qubit) == Some(before));
        if !is_same || !is_last_on_all {
            return false;
        }
        self.gates[before] = None;
        for qubit in qubits {
            if let Some(places) = self.places.get_mut(qubit) {
                places.pop();
            }
        }
        true
    }

    /// Where in `gates` the last gate on a qubit is.
    fn get_last_place(&self, qubit: &str) -> Option<usize> {
        self.places.get(qubit)?.last().copied()
    }
}

/// Whether a gate on two qubits undoes itself.
fn is_self_inverse(operation: &GateOperation) -> bool {
    matches!(operation, GateOperation::Cnot(_) | GateOperation::Cz(_))
}

/// An angle in degrees as the one from -180 to 180 that is the same rotation.
fn get_principal(angle: f64) -> f64 {
    let angle = angle % FULL_TURN;
    if angle > HALF_TURN {
        angle - FULL_TURN
    } else if angle <= -HALF_TURN {
        angle + FULL_TURN
    } else {
        angle
    }
}

/// A unitary on one qubit as gates of a schedule: at most a rotation about an axis in the
/// equator, and then one about z. A phase of the whole is left out.
fn get_rotation(matrix: &Matrix, qubit: &str) -> Vec<GateOperation> {
    // The matrix is a rotation about z by delta, then about y by gamma, then about z by beta.
    let rotations = one_qubit::get_rotations(matrix);
    let (theta, beta, delta) = (
        rotations.gamma.to_degrees(),
        rotations.beta.to_degrees(),
        rotations.delta.to_degrees(),
    );
    let mut gates = Vec::new();
    if get_principal(theta).abs() > SMALLEST_ANGLE {
        // The first rotation about z turns the axis of the one about y, and is done after it.
        gates.push(GateOperation::Rxy {
            theta,
            phi: get_principal(HALF_TURN / 2.0 - delta),
            qubit: qubit.to_owned(),
            device_overrides: DeviceOverrides::new(),
        });
    }
    let about_z = get_principal(beta + delta);
    if about_z.abs() > SMALLEST_ANGLE {
        gates.push(GateOperation::Rz {
            theta: about_z,
            qubit: qubit.to_owned(),
            device_overrides: DeviceOverrides::new(),
        });
    }
    gates
}

/// What a gate of a schedule on one qubit does; none for a gate that is not one, or that the
/// device does in a way of its own.
fn get_matrix(operation: &GateOperation) -> Option<Matrix> {
    let quarter = HALF_TURN / 2.0;
    let (matrix, device_overrides) = match operation {
        GateOperation::Rxy {
            theta,
            phi,
            device_overrides,
            ..
        } => (one_qubit::get_rxy(*theta, *phi), device_overrides),
        GateOperation::Rz {
            theta,
            device_overrides,
            ..
        } => (one_qubit::get_rz(*theta), device_overrides),
        GateOperation::X(gate) => (one_qubit::get_rxy(HALF_TURN, 0.0), &gate.device_overrides),
        GateOperation::Y(gate) => (
            one_qubit::get_rxy(HALF_TURN, quarter),
            &gate.device_overrides,
        ),
        GateOperation::X90(gate) => (one_qubit::get_rxy(quarter, 0.0), &gate.device_overrides),
        GateOperation::Y90(gate) => (one_qubit::get_rxy(quarter, quarter), &gate.device_overrides),
        GateOperation::Z(gate) => (one_qubit::get_rz(HALF_TURN), &gate.device_overrides),
        GateOperation::Z90(gate) | GateOperation::S(gate) => {
            (one_qubit::get_rz(quarter), &gate.device_overrides)
        }
        GateOperation::SDagger(gate) => (one_qubit::get_rz(-quarter), &gate.device_overrides),
        GateOperation::T(gate) => (one_qubit::get_rz(quarter / 2.0), &gate.device_overrides),
        GateOperation::TDagger(gate) => (one_qubit::get_rz(-quarter / 2.0), &gate.device_overrides),
        GateOperation::H(gate) if gate.qubits.len() == 1 => (
            one_qubit::get_matrix("h", &[]).unwrap_or(one_qubit::X),
            &gate.device_overrides,
        ),
        _ => return None,
    };
    device_overrides.is_empty().then_some(matrix)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schedule::gate::{QubitGate, QubitsGate, TwoQubitGate};

    fn get_names(placed: &[Placed]) -> Vec<String> {
        let get_name = |(operation, qubits): &Placed| {
            let text = serde_json::to_value(operation).unwrap();
            let name = text["name"].as_str().unwrap().to_owned();
            let angles: Vec<String> = ["theta", "phi"]
                .iter()
                .filter_map(|key| text[*key].as_f64())
                .map(|angle| format!("{}", (angle * 1e6).round() / 1e6))
                .collect();
            format!("{name} {} {}", qubits.join(" "), angles.join(" "))
                .trim_end()
                .to_owned()
        };
        placed.iter().map(get_name).collect()
    }

    fn get_gate(name: &str, qubit: &str) -> Placed {
        let gate = QubitGate::new(qubit);
        let operation = match name {
            "x" => GateOperation::X(gate),
            "s" => GateOperation::S(gate),
            "t" => GateOperation::T(gate),
            "tdg" => GateOperation::TDagger(gate),
            _ => GateOperation::H(QubitsGate::new(&[qubit])),
        };
        (operation, vec![qubit.to_owned()])
    }

    fn get_flip(control: &str, target: &str) -> Placed {
        let gate = GateOperation::Cnot(TwoQubitGate::new(control, target));
        (gate, vec![control.to_owned(), target.to_owned()])
    }

    #[test]
    fn gates_that_a_program_wrote_stay_as_they_are() {
        let placed = vec![
            get_gate("x", "a"),
            get_gate("x", "a"),
            get_flip("a", "b"),
            get_flip("a", "b"),
        ];

        let merged = merge(placed.clone(), &[false; 4]);

        assert_eq!(merged, placed);
    }

    #[test]
    fn gates_on_one_qubit_that_follow_one_another_are_one_rotation() {
        // Three turns about z, with a gate on another qubit between them.
        let placed = vec![
            get_gate("t", "a"),
            get_gate("x", "b"),
            get_gate("t", "a"),
            get_gate("s", "a"),
        ];

        let merged = merge(placed, &[true, false, true, true]);

        assert_eq!(get_names(&merged), ["Rz a 180", "X b"]);
    }

    #[test]
    fn a_rotation_is_made_of_gates_only_if_it_is_fewer_of_them() {
        let placed = vec![get_gate("t", "a"), get_gate("h", "a")];
        let merged = merge(placed.clone(), &[true, true]);
        assert_eq!(merged, placed);

        let placed = vec![get_gate("t", "a"), get_gate("h", "a"), get_gate("t", "a")];
        let merged = merge(placed.clone(), &[true, true, true]);
        assert_eq!(merged.len(), 2);
        // The two do what the three did, but for a phase.
        let get_product = |placed: &[Placed]| {
            let matrices = placed.iter().map(|(gate, _)| get_matrix(gate).unwrap());
            matrices.fold(one_qubit::get_phase_gate(0.0), |product, matrix| {
                one_qubit::multiply(&matrix, &product)
            })
        };
        let undone = one_qubit::multiply(
            &get_product(&merged),
            &one_qubit::get_inverse(&get_product(&placed)),
        );
        let phase = undone[0][0].arg();
        assert!(one_qubit::is_close(
            &undone,
            &one_qubit::scale(&one_qubit::get_phase_gate(0.0), phase)
        ));
    }

    #[test]
    fn what_undoes_itself_is_left_out() {
        // The gates on one qubit between the two flips are nothing, and so are the flips then.
        let placed = vec![
            get_gate("h", "b"),
            get_flip("a", "b"),
            get_gate("t", "b"),
            get_gate("tdg", "b"),
            get_flip("a", "b"),
            get_gate("h", "b"),
            get_flip("b", "a"),
        ];

        let merged = merge(placed, &[true; 7]);

        assert_eq!(get_names(&merged), ["CNOT b a"]);
    }

    #[test]
    fn a_flip_the_other_way_round_is_another_gate() {
        let placed = vec![get_flip("a", "b"), get_flip("b", "a"), get_flip("a", "b")];

        let merged = merge(placed.clone(), &[true; 3]);

        assert_eq!(merged, placed);
    }
}
