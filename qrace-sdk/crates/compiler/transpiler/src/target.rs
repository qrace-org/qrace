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

//! What a circuit is fitted to: the gates of a device, and which of its qubits are coupled.

use std::collections::BTreeSet;

use rfqontrol_error::{Error, ErrorKind, Result};
use rfqontrol_schedule::QuantumDevice;
use rfqontrol_schedule::device::{BasicTransmonElement, CompositeSquareEdge, DeviceElement, Edge};

/// What rfqontrol plays as one pulse or none on one qubit, and as one pulse between two.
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

    /// The device a device configuration of rfqontrol describes, from the text of its JSON or
    /// YAML file.
    ///
    /// Qubit `n` is the element rfqontrol plays `$n` on: `q<n>`, or the one `program_rules`
    /// names. A qubit or a coupling whose pulses are not calibrated is left out, since
    /// rfqontrol would refuse a gate on it.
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

/// The element that each qubit is, by the qubit's number.
fn get_qubit_names(device: &QuantumDevice) -> Result<Vec<String>> {
    if let Some(rules) = &device.program_rules
        && !rules.qubits.is_empty()
    {
        return Ok(rules.qubits.clone());
    }
    let mut num_qubits = 0;
    for name in device.elements.keys() {
        let Some(number) = get_number(name) else {
            let message = format!(
                "the element '{name}' of the device configuration is not named as a qubit, \
                 'q0' or 'q1', and 'program_rules.qubits' does not say which qubit it is"
            );
            return Err(Error::new(ErrorKind::InvalidInput, message));
        };
        num_qubits = num_qubits.max(number + 1);
    }
    Ok((0..num_qubits).map(|number| format!("q{number}")).collect())
}

/// The number of a qubit named as rfqontrol names them: 3 for `q3`.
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
    !rxy.samples.is_empty() || (rxy.amp180.is_some() && rxy.duration.is_some())
}

/// The pairs of calibrated qubits with a calibrated `cz`, each once.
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
        let parent = get_qubit(&edge.parent_element_name);
        let child = get_qubit(&edge.child_element_name);
        if let (Some(parent), Some(child)) = (parent, child)
            && has_flux_pulse(edge)
        {
            pairs.insert((parent.min(child), parent.max(child)));
        }
    }
    pairs.into_iter().collect()
}

/// Whether an edge has what a `cz` is played with.
fn has_flux_pulse(edge: &CompositeSquareEdge) -> bool {
    let cz = &edge.cz;
    cz.flux_pulse.is_some() || (cz.square_amp.is_some() && cz.square_duration.is_some())
}
