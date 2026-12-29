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

//! What a circuit is fitted to: the gates of a device, and which of its qubits are coupled.

use std::collections::BTreeSet;

use qrace_control_error::{Error, ErrorKind, Result};
use qrace_control_schedule::QuantumDevice;
use qrace_control_schedule::device::{
    BasicTransmonElement, CompositeSquareEdge, DeviceElement, Edge,
};

/// The most qubits a target has: a distance is kept for every pair of them, which takes 32 MB.
pub const MAX_TARGET_QUBITS: usize = 2048;
/// What qrace-control plays as one pulse or none on one qubit, and as one pulse between two.
const DEVICE_GATES: [&str; 4] = ["rx", "ry", "rz", "cz"];

/// A device, as the transpiler sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    /// The numbers of its qubits: `$3` of a fitted circuit is qubit 3.
    pub qubits: Vec<usize>,
    /// The pairs of qubits a gate can be on. A pair is coupled both ways round.
    pub coupling_map: Vec<(usize, usize)>,
    /// The gates it has, by their names in `stdgates.inc`, and `U`.
    pub basis_gates: Vec<String>,
}

impl Target {
    /// A device of `num_qubits` qubits, counted from 0.
    pub fn new(num_qubits: usize, coupling_map: &[(usize, usize)], basis_gates: &[&str]) -> Self {
        Self {
            qubits: (0..num_qubits).collect(),
            coupling_map: coupling_map.to_vec(),
            basis_gates: basis_gates.iter().map(|gate| (*gate).to_owned()).collect(),
        }
    }

    /// The device a device configuration of qrace-control describes, from the text of its JSON or
    /// YAML file.
    ///
    /// Qubit `n` is the element qrace-control plays `$n` on: `q<n>`, or the one `program_rules`
    /// names. A qubit or a coupling whose pulses are not calibrated is left out, since
    /// qrace-control would refuse a gate on it.
    pub fn from_device_config(text: &str) -> Result<Self> {
        let device = QuantumDevice::from_json_or_yaml(text)?;
        let names = get_qubit_names(&device)?;
        let mut qubits = Vec::new();
        for (qubit, name) in names.iter().enumerate() {
            if is_qubit_calibrated(&device, name) {
                qubits.push(qubit);
            }
        }
        Ok(Self {
            coupling_map: get_coupling_map(&device, &names, &qubits),
            qubits,
            basis_gates: DEVICE_GATES.map(str::to_owned).to_vec(),
        })
    }
}

/// The element that each qubit is, by the qubit's number. An element that is no qubit, such as a
/// coupler, is passed over.
fn get_qubit_names(device: &QuantumDevice) -> Result<Vec<String>> {
    if let Some(rules) = &device.program_rules
        && !rules.qubits.is_empty()
    {
        return Ok(rules.qubits.clone());
    }
    let numbers = device.elements.keys().filter_map(|name| get_number(name));
    let num_qubits = numbers.max().map_or(0, |highest| highest + 1);
    if num_qubits == 0 && !device.elements.is_empty() {
        let message = "no element of the device configuration is named as a qubit, 'q0' or 'q1', \
                       and 'program_rules.qubits' does not say which are";
        return Err(Error::new(ErrorKind::InvalidInput, message));
    }
    Ok((0..num_qubits).map(|number| format!("q{number}")).collect())
}

/// The number of a qubit named as qrace-control names them: 3 for `q3`.
fn get_number(name: &str) -> Option<usize> {
    let digits = name.strip_prefix('q')?;
    let number: u16 = digits.parse().ok()?;
    // `q03` and `q+3` are names, but not the name of qubit 3.
    (number.to_string() == digits).then_some(usize::from(number))
}

fn is_qubit_calibrated(device: &QuantumDevice, name: &str) -> bool {
    match device.elements.get(name) {
        Some(DeviceElement::BasicTransmonElement(element)) => has_drive_pulse(element),
        None => false,
    }
}

/// Whether an element has what a rotation about x or y is played with.
fn has_drive_pulse(element: &BasicTransmonElement) -> bool {
    let rxy = &element.rxy;
    let has_shape = rxy.amp180.is_some() && rxy.beta.is_some() && rxy.duration.is_some();
    element.clock_freqs.f01.is_some() && (has_shape || !rxy.samples.is_empty())
}

/// The pairs of calibrated qubits that have a calibrated `cz` both ways round, each once.
fn get_coupling_map(
    device: &QuantumDevice,
    names: &[String],
    qubits: &[usize],
) -> Vec<(usize, usize)> {
    let get_qubit = |name: &str| {
        let number = names.iter().position(|other| other == name)?;
        qubits.contains(&number).then_some(number)
    };
    let mut pairs = BTreeSet::new();
    for edge in device.edges.values() {
        let Edge::CompositeSquareEdge(edge) = edge;
        let (parent, child) = (&edge.parent_element_name, &edge.child_element_name);
        if let (Some(qubit1), Some(qubit2)) = (get_qubit(parent), get_qubit(child))
            && has_controlled_z(device, parent, child)
            && has_controlled_z(device, child, parent)
        {
            pairs.insert((qubit1.min(qubit2), qubit1.max(qubit2)));
        }
    }
    pairs.into_iter().collect()
}

/// Whether qrace-control plays a `cz` on two elements. The edge from the control to the target is
/// the one it plays, and without one the edge from the target to the control.
fn has_controlled_z(device: &QuantumDevice, control: &str, target: &str) -> bool {
    for (parent, child) in [(control, target), (target, control)] {
        let edges = get_edges(device, parent, child);
        if edges.is_empty() {
            continue;
        }
        // Of several edges, qrace-control takes the one named after the two elements.
        let usual = format!("{parent}_{child}");
        let edge = match edges.as_slice() {
            [(_, only)] => Some(only),
            several => (several.iter().find(|(name, _)| **name == usual)).map(|(_, edge)| edge),
        };
        return edge.is_some_and(|edge| has_flux_pulse(edge));
    }
    false
}

/// The edges from a parent to a child, with their names.
fn get_edges<'a>(
    device: &'a QuantumDevice,
    parent: &str,
    child: &str,
) -> Vec<(&'a String, &'a CompositeSquareEdge)> {
    let mut edges = Vec::new();
    for (name, edge) in &device.edges {
        let Edge::CompositeSquareEdge(edge) = edge;
        if edge.parent_element_name == parent && edge.child_element_name == child {
            edges.push((name, edge));
        }
    }
    edges
}

/// Whether an edge has what a `cz` is played with.
fn has_flux_pulse(edge: &CompositeSquareEdge) -> bool {
    let cz = &edge.cz;
    cz.flux_pulse.is_some() || (cz.square_amp.is_some() && cz.square_duration.is_some())
}
