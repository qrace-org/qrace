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

//! The gates of OpenQASM 3's standard library, as gates of the schedule.

use crate::gate::{DeviceOverrides, GateOperation, QubitGate, TwoQubitGate};

/// The gates on one qubit, each with how many angles it takes: `U`, which the language has
/// built in, and those of `stdgates.inc` and `qelib1.inc`.
const ONE_QUBIT_GATES: &[(&str, usize)] = &[
    ("U", 3),
    ("u", 3),
    ("u0", 1),
    ("u3", 3),
    ("u2", 2),
    ("u1", 1),
    ("p", 1),
    ("phase", 1),
    ("rx", 1),
    ("ry", 1),
    ("rz", 1),
    ("x", 0),
    ("y", 0),
    ("z", 0),
    ("h", 0),
    ("s", 0),
    ("sdg", 0),
    ("t", 0),
    ("tdg", 0),
    ("sx", 0),
    ("sxdg", 0),
    ("id", 0),
    // What Qiskit also calls the identity.
    ("i", 0),
];
/// The gates on a control and a target qubit that are converted.
const TWO_QUBIT_GATES: &[&str] = &["cx", "CX", "cz"];
const FULL_TURN: f64 = 360.0;
/// The angle, from x, of the y axis.
const Y_AXIS: f64 = 90.0;

/// How many angles a gate on one qubit takes; none if there is no such gate.
pub(crate) fn get_angle_count(name: &str) -> Option<usize> {
    let gate = ONE_QUBIT_GATES.iter().find(|(gate, _)| *gate == name)?;
    Some(gate.1)
}

pub(crate) fn is_on_two_qubits(name: &str) -> bool {
    TWO_QUBIT_GATES.contains(&name)
}

/// The gate of the schedule that a gate on a control and a target qubit is.
pub(crate) fn get_two_qubit_gate(name: &str, control: &str, target: &str) -> GateOperation {
    let gate = TwoQubitGate::new(control, target);
    if name == "cz" {
        GateOperation::Cz(gate)
    } else {
        GateOperation::Cnot(gate)
    }
}

/// The gates of the schedule that a gate on one qubit is, in the order they are done. A global
/// phase is left out, and so is a rotation by a whole number of turns.
///
/// `angles` are in radians, and as many as [`get_angle_count`] says.
pub(crate) fn get_gates(name: &str, angles: &[f64], qubit: &str) -> Vec<GateOperation> {
    let gate = QubitGate::new(qubit);
    // A rotation by a whole number of turns is `None`, which `flatten` below leaves out.
    let gates = match (name, angles) {
        ("U" | "u3" | "u", &[theta, phi, lambda]) => get_u_gates(theta, phi, lambda, qubit),
        ("u2", &[phi, lambda]) => get_u_gates(std::f64::consts::FRAC_PI_2, phi, lambda, qubit),
        ("u1" | "p" | "phase" | "rz", &[lambda]) => vec![get_z_rotation(lambda, qubit)],
        ("rx", &[theta]) => vec![get_equator_rotation(theta, 0.0, qubit)],
        ("ry", &[theta]) => vec![get_equator_rotation(theta, Y_AXIS, qubit)],
        ("x", []) => vec![Some(GateOperation::X(gate))],
        ("y", []) => vec![Some(GateOperation::Y(gate))],
        ("z", []) => vec![Some(GateOperation::Z(gate))],
        ("s", []) => vec![Some(GateOperation::S(gate))],
        ("sdg", []) => vec![Some(GateOperation::SDagger(gate))],
        ("t", []) => vec![Some(GateOperation::T(gate))],
        ("tdg", []) => vec![Some(GateOperation::TDagger(gate))],
        ("sx", []) => vec![Some(GateOperation::X90(gate))],
        ("sxdg", []) => vec![get_equator_rotation(
            -std::f64::consts::FRAC_PI_2,
            0.0,
            qubit,
        )],
        _ => Vec::new(),
    };
    gates.into_iter().flatten().collect()
}

/// `U(theta, phi, lambda)`: but for a global phase, a rotation about z by lambda, then one
/// about y by theta, then one about z by phi.
fn get_u_gates(theta: f64, phi: f64, lambda: f64, qubit: &str) -> Vec<Option<GateOperation>> {
    vec![
        get_z_rotation(lambda, qubit),
        get_equator_rotation(theta, Y_AXIS, qubit),
        get_z_rotation(phi, qubit),
    ]
}

/// A rotation by `theta`, in radians, about the axis of the equator at `phi`, in degrees; none
/// for a whole number of turns.
fn get_equator_rotation(theta: f64, phi: f64, qubit: &str) -> Option<GateOperation> {
    let theta = theta.to_degrees();
    if theta % FULL_TURN == 0.0 {
        return None;
    }
    Some(GateOperation::Rxy {
        theta,
        phi,
        qubit: qubit.to_owned(),
        device_overrides: DeviceOverrides::new(),
    })
}

/// A rotation about z by `theta`, in radians; none for a whole number of turns.
fn get_z_rotation(theta: f64, qubit: &str) -> Option<GateOperation> {
    let theta = theta.to_degrees();
    if theta % FULL_TURN == 0.0 {
        return None;
    }
    Some(GateOperation::Rz {
        theta,
        qubit: qubit.to_owned(),
        device_overrides: DeviceOverrides::new(),
    })
}
