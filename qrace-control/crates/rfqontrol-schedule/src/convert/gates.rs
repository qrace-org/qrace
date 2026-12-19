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
/// built in, and those of `stdgates.inc`.
const ONE_QUBIT_GATES: &[(&str, usize)] = &[
    ("U", 3),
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
    ("id", 0),
];
/// The gates on a control and a target qubit that are converted.
const TWO_QUBIT_GATES: &[&str] = &["cx", "CX", "cz"];
/// The gates of `stdgates.inc` on two or three qubits that are not converted yet.
const SEVERAL_QUBIT_GATES: &[&str] = &[
    "cy", "cp", "cphase", "crx", "cry", "crz", "ch", "cu", "swap", "ccx", "cswap",
];
const FULL_TURN: f64 = 360.0;
/// The angle, from x, of the y axis.
const Y_AXIS: f64 = 90.0;

/// How many angles a gate on one qubit takes; none if there is no such gate.
pub(crate) fn get_angle_count(name: &str) -> Option<usize> {
    let gate = ONE_QUBIT_GATES.iter().find(|(gate, _)| *gate == name)?;
    Some(gate.1)
}

pub(crate) fn is_on_several_qubits(name: &str) -> bool {
    SEVERAL_QUBIT_GATES.contains(&name)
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
    let rotation = |theta: f64, phi: f64| {
        let theta = theta.to_degrees();
        (theta % FULL_TURN != 0.0).then(|| GateOperation::Rxy {
            theta,
            phi,
            qubit: qubit.to_owned(),
            device_overrides: DeviceOverrides::new(),
        })
    };
    let phase = |theta: f64| {
        let theta = theta.to_degrees();
        (theta % FULL_TURN != 0.0).then(|| GateOperation::Rz {
            theta,
            qubit: qubit.to_owned(),
            device_overrides: DeviceOverrides::new(),
        })
    };
    // U(θ, φ, λ) is, but for a global phase, a rotation about z by λ, then one about y by θ,
    // then one about z by φ.
    let get_u = |theta, phi, lambda| vec![phase(lambda), rotation(theta, Y_AXIS), phase(phi)];
    let gates = match (name, angles) {
        ("U" | "u3", &[theta, phi, lambda]) => get_u(theta, phi, lambda),
        ("u2", &[phi, lambda]) => get_u(std::f64::consts::FRAC_PI_2, phi, lambda),
        ("u1" | "p" | "phase" | "rz", &[lambda]) => vec![phase(lambda)],
        ("rx", &[theta]) => vec![rotation(theta, 0.0)],
        ("ry", &[theta]) => vec![rotation(theta, Y_AXIS)],
        ("x", []) => vec![Some(GateOperation::X(gate))],
        ("y", []) => vec![Some(GateOperation::Y(gate))],
        ("z", []) => vec![Some(GateOperation::Z(gate))],
        ("s", []) => vec![Some(GateOperation::S(gate))],
        ("sdg", []) => vec![Some(GateOperation::SDagger(gate))],
        ("t", []) => vec![Some(GateOperation::T(gate))],
        ("tdg", []) => vec![Some(GateOperation::TDagger(gate))],
        ("sx", []) => vec![Some(GateOperation::X90(gate))],
        _ => Vec::new(),
    };
    gates.into_iter().flatten().collect()
}
