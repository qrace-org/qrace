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

//! Controlled-Z gates: on the edge between two qubits, one pair at a time.

use crate::error::{Detail, Error, Result};
use num_complex::Complex64;

use super::{Target, get_block_of, get_error, get_list, get_sequence, get_target};
use crate::schedule::compile::{Item, Node};
use crate::schedule::device::{CompositeSquareEdge, Edge, FluxPulse, QuantumDevice};
use crate::schedule::gate::TwoQubitGate;
use crate::schedule::pulse::{BASEBAND_CLOCK, PulseOperation, get_numerical_pulse};
use crate::schedule::untimed::ReferencePoint;

pub(super) const CONTROLLED_Z_OVERRIDES: &[&str] = &[
    "square_amp",
    "square_duration",
    "square_port",
    "square_clock",
    "virt_z_parent_qubit_phase",
    "virt_z_parent_qubit_clock",
    "virt_z_child_qubit_phase",
    "virt_z_child_qubit_clock",
];

/// A square pulse on the flux line of the edge's parent, and with it a shift of the phase of
/// each qubit's clock: qblox-scheduler's `composite_square_pulse`.
pub(super) fn get_controlled_z(
    name: &'static str,
    gate: &TwoQubitGate,
    device: &QuantumDevice,
) -> Result<Node> {
    let (edge_name, edge) = get_edge(name, gate, device)?;
    let parent = &edge.parent_element_name;
    // The edge stands in for a qubit: what the gate overrides is checked against it, and
    // errors name it. Its ports and `rz` are the parent's.
    let edge_target = Target {
        gate: name,
        qubit: edge_name,
        element: get_target(name, parent, &gate.device_overrides, device)?.element,
        overrides: &gate.device_overrides,
    };
    edge_target.check_overrides(CONTROLLED_Z_OVERRIDES)?;
    if let Some(flux) = &edge.cz.flux_pulse {
        let child_name = &edge.child_element_name;
        let child = get_target(name, child_name, &gate.device_overrides, device)?.element;
        let update_duration = edge_target.element.rz.duration.max(child.rz.duration);
        return get_controlled_z_in_turn(&edge_target, edge, flux, update_duration);
    }
    get_square_controlled_z(&edge_target, edge)
}

/// The edge that joins the two elements of a gate, whichever of them is its parent.
///
/// `'a`: the name and the edge returned are borrowed from the device.
pub(super) fn get_edge<'a>(
    name: &'static str,
    gate: &TwoQubitGate,
    device: &'a QuantumDevice,
) -> Result<(&'a str, &'a CompositeSquareEdge)> {
    check_qubits(name, gate, device)?;
    let (control, target) = (gate.control.as_str(), gate.target.as_str());
    // The control as the parent first, and only without such an edge the target.
    for (parent, child) in [(control, target), (target, control)] {
        let joining = get_joining_edges(parent, child, device);
        match joining.as_slice() {
            [] => {}
            [only] => return Ok(*only),
            several => {
                // qblox-scheduler names the edge of a gate `<parent>_<child>`, so of several
                // that one is it.
                let usual = format!("{parent}_{child}");
                if let Some(named) = several.iter().find(|(edge, _)| *edge == usual) {
                    return Ok(*named);
                }
                let names: Vec<&str> = several.iter().map(|(edge, _)| *edge).collect();
                return Err(get_error(format!(
                    "{name} is on '{control}' and '{target}', which the edges {} join; \
                     name the one to use '{usual}'",
                    get_list(&names)
                )));
            }
        }
    }
    Err(get_uncoupled_error(name, control, target, device))
}

/// A controlled-Z of a [`FluxPulse`]: the pulse between its waits, the phase corrections,
/// and the time the qubits' phases take to be updated.
pub(super) fn get_controlled_z_in_turn(
    edge_target: &Target,
    edge: &CompositeSquareEdge,
    flux: &FluxPulse,
    update_duration: f64,
) -> Result<Node> {
    let mut operations = get_flux_operations(edge_target, &edge.parent_element_name, flux)?;
    add_phase_corrections(edge_target, edge, &mut operations)?;
    operations.extend(get_idle(update_duration));
    let nodes = operations.into_iter().map(Node::Operation);
    Ok(get_sequence("CZ", nodes.collect()))
}

/// Fails unless the control and the target are two elements of the device.
fn check_qubits(name: &'static str, gate: &TwoQubitGate, device: &QuantumDevice) -> Result<()> {
    let (control, target) = (gate.control.as_str(), gate.target.as_str());
    if control == target {
        return Err(get_error(format!("{name} is on '{control}' twice")));
    }
    for qubit in [control, target] {
        get_target(name, qubit, &gate.device_overrides, device)?;
    }
    Ok(())
}

/// The square pulse and the two shifts, all at once.
fn get_square_controlled_z(edge_target: &Target, edge: &CompositeSquareEdge) -> Result<Node> {
    let square = get_flux_square(edge_target, edge)?;
    let parent_shift = get_shift_at_start(
        edge_target,
        "virt_z_parent_qubit",
        edge.cz.parent_phase_correction,
        &edge.parent_element_name,
    )?;
    let child_shift = get_shift_at_start(
        edge_target,
        "virt_z_child_qubit",
        edge.cz.child_phase_correction,
        &edge.child_element_name,
    )?;
    let items = vec![
        Item::new(Node::Operation(square)),
        parent_shift,
        child_shift,
    ];
    Ok(Node::Block(get_block_of("SquarePulse", items)))
}

/// The square pulse of a `CZ`, on the flux line of the edge's parent.
fn get_flux_square(edge_target: &Target, edge: &CompositeSquareEdge) -> Result<PulseOperation> {
    let flux_port = edge_target.element.ports.flux.clone();
    let amplitude = edge_target.get_number("square_amp", edge.cz.square_amp, "cz.square_amp")?;
    let duration = edge_target.get_number(
        "square_duration",
        edge.cz.square_duration,
        "cz.square_duration",
    )?;
    let parent = &edge.parent_element_name;
    let port = edge_target.get_text(
        "square_port",
        flux_port.unwrap_or_else(|| format!("{parent}:fl")),
    )?;
    let clock = edge_target.get_text("square_clock", BASEBAND_CLOCK.to_owned())?;
    Ok(PulseOperation::SquarePulse {
        amplitude: Complex64::new(amplitude, 0.0),
        duration,
        port,
        clock,
        phase: 0.0,
    })
}

/// The shift of one qubit's clock, placed at the start of the item before it.
fn get_shift_at_start(
    edge_target: &Target,
    key: &str,
    correction: Option<f64>,
    qubit: &str,
) -> Result<Item> {
    let phase_shift = get_correction_phase(edge_target, key, correction)?;
    let shift = get_correction_shift(edge_target, key, qubit, phase_shift)?;
    Ok(Item {
        ref_pt: ReferencePoint::Start,
        ..Item::new(Node::Operation(shift))
    })
}

/// The pulse of the samples between two waits; nothing without samples.
fn get_flux_operations(
    edge_target: &Target,
    parent: &str,
    flux: &FluxPulse,
) -> Result<Vec<PulseOperation>> {
    let mut operations = Vec::new();
    if flux.samples.is_empty() {
        return Ok(operations);
    }
    let port = flux.port.clone();
    let port = port.unwrap_or_else(|| format!("{parent}:fl"));
    let clock = flux.clock.clone();
    let clock = clock.unwrap_or_else(|| BASEBAND_CLOCK.to_owned());
    // `extend` with an `Option` adds the wait if there is one.
    operations.extend(get_idle(flux.wait_time));
    operations.push(get_numerical_pulse(
        flux.samples.clone(),
        edge_target.get_text("square_port", port)?,
        edge_target.get_text("square_clock", clock)?,
    ));
    operations.extend(get_idle(flux.wait_time));
    Ok(operations)
}

/// Adds the shift of the parent's clock and of the child's, each if it is not zero.
fn add_phase_corrections(
    edge_target: &Target,
    edge: &CompositeSquareEdge,
    operations: &mut Vec<PulseOperation>,
) -> Result<()> {
    for (key, correction, qubit) in [
        (
            "virt_z_parent_qubit",
            edge.cz.parent_phase_correction,
            &edge.parent_element_name,
        ),
        (
            "virt_z_child_qubit",
            edge.cz.child_phase_correction,
            &edge.child_element_name,
        ),
    ] {
        let phase_shift = get_correction_phase(edge_target, key, correction)?;
        if phase_shift != 0.0 {
            operations.push(get_correction_shift(edge_target, key, qubit, phase_shift)?);
        }
    }
    Ok(())
}

/// The phase that corrects one qubit after a `CZ`; 0 where the edge gives none.
fn get_correction_phase(edge_target: &Target, key: &str, correction: Option<f64>) -> Result<f64> {
    let correction = Some(correction.unwrap_or(0.0));
    edge_target.get_number(&format!("{key}_phase"), correction, "")
}

/// The shift of a qubit's clock that corrects its phase after a `CZ`.
fn get_correction_shift(
    edge_target: &Target,
    key: &str,
    qubit: &str,
    phase_shift: f64,
) -> Result<PulseOperation> {
    let clock = edge_target.get_text(&format!("{key}_clock"), format!("{qubit}.01"))?;
    Ok(PulseOperation::ShiftClockPhase { phase_shift, clock })
}

/// A wait of `duration`; none if that is 0.
fn get_idle(duration: f64) -> Option<PulseOperation> {
    (duration > 0.0).then_some(PulseOperation::IdlePulse { duration })
}

/// The edges from a parent to a child, with their names.
fn get_joining_edges<'a>(
    parent: &str,
    child: &str,
    device: &'a QuantumDevice,
) -> Vec<(&'a str, &'a CompositeSquareEdge)> {
    let mut joining = Vec::new();
    for (name, edge) in &device.edges {
        // There is one kind of edge, so this takes it out of the enum without a `match`.
        let Edge::CompositeSquareEdge(edge) = edge;
        if edge.parent_element_name == parent && edge.child_element_name == child {
            joining.push((name.as_str(), edge));
        }
    }
    joining
}

/// The error of a gate on two qubits that no edge joins, which says which edges there are.
fn get_uncoupled_error(gate: &str, control: &str, target: &str, device: &QuantumDevice) -> Error {
    let edges: Vec<&str> = device.edges.keys().map(String::as_str).collect();
    get_error(format!(
        "{gate} is on '{control}' and '{target}', which no edge of the device configuration \
         joins; it has {}",
        get_list(&edges)
    ))
    .with_detail(Detail::UncoupledQubits {
        gate: gate.to_string(),
        qubits: [control.to_string(), target.to_string()],
    })
}
