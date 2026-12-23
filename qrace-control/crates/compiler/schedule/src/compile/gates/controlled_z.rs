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

//! Controlled-Z gates: on the edge between two qubits, one pair at a time.

use num_complex::Complex64;
use rfqontrol_error::{Detail, Result};

use super::{Target, get_error, get_list, get_sequence, get_target};
use crate::compile::{Block, Item, Node};
use crate::device::{CompositeSquareEdge, Edge, FluxPulse, QuantumDevice};
use crate::gate::TwoQubitGate;
use crate::pulse::{BASEBAND_CLOCK, PulseOperation, get_numerical_pulse};
use crate::schedule::ReferencePoint;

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
    let (control, target) = (gate.control.as_str(), gate.target.as_str());
    if control == target {
        return Err(get_error(format!("{name} is on '{control}' twice")));
    }
    for qubit in [control, target] {
        get_target(name, qubit, &gate.device_overrides, device)?;
    }
    let (edge_name, edge) = get_edge(name, control, target, device)?;
    let (parent, child) = (&edge.parent_element_name, &edge.child_element_name);
    let values = Target {
        gate: name,
        qubit: edge_name,
        element: get_target(name, parent, &gate.device_overrides, device)?.element,
        overrides: &gate.device_overrides,
    };
    values.check_overrides(CONTROLLED_Z_OVERRIDES)?;
    if let Some(flux) = &edge.cz.flux_pulse {
        let child = get_target(name, child, &gate.device_overrides, device)?.element;
        let update = values.element.rz.duration.max(child.rz.duration);
        return get_controlled_z_in_turn(&values, edge, flux, update);
    }
    let flux = values.element.ports.flux.clone();
    let square = PulseOperation::SquarePulse {
        amplitude: Complex64::new(
            values.get_number("square_amp", edge.cz.square_amp, "cz.square_amp")?,
            0.0,
        ),
        duration: values.get_number(
            "square_duration",
            edge.cz.square_duration,
            "cz.square_duration",
        )?,
        port: values.get_text(
            "square_port",
            flux.unwrap_or_else(|| format!("{parent}:fl")),
        )?,
        clock: values.get_text("square_clock", BASEBAND_CLOCK.to_owned())?,
        phase: 0.0,
    };
    let get_shift = |key: &str, correction: Option<f64>, qubit: &str| {
        let phase_shift =
            values.get_number(&format!("{key}_phase"), Some(correction.unwrap_or(0.0)), "")?;
        let clock = values.get_text(&format!("{key}_clock"), format!("{qubit}.01"))?;
        Ok(Item {
            ref_pt: ReferencePoint::Start,
            ..Item::new(Node::Operation(PulseOperation::ShiftClockPhase {
                phase_shift,
                clock,
            }))
        })
    };
    Ok(Node::Block(Block {
        duration: None,
        is_late: false,
        is_in_order: false,
        repetitions: 1,
        pass_duration: 0.0,
        is_realtime: false,
        is_loop: false,
        name: "SquarePulse".to_owned(),
        items: vec![
            Item::new(Node::Operation(square)),
            get_shift(
                "virt_z_parent_qubit",
                edge.cz.parent_phase_correction,
                parent,
            )?,
            get_shift("virt_z_child_qubit", edge.cz.child_phase_correction, child)?,
        ],
    }))
}

/// The edge that joins two elements, whichever of them is its parent.
pub(super) fn get_edge<'a>(
    gate: &str,
    control: &str,
    target: &str,
    device: &'a QuantumDevice,
) -> Result<(&'a str, &'a CompositeSquareEdge)> {
    // The edges from a parent to a child. qblox-scheduler names the edge of a gate
    // `<parent>_<child>`, so of several that one is it.
    let find = |parent: &str, child: &str| -> Result<Option<(&'a str, &'a CompositeSquareEdge)>> {
        let joining = device.edges.iter().filter_map(|(name, edge)| {
            let Edge::CompositeSquareEdge(edge) = edge;
            (edge.parent_element_name == parent && edge.child_element_name == child)
                .then_some((name.as_str(), edge))
        });
        let joining: Vec<_> = joining.collect();
        let usual = format!("{parent}_{child}");
        match joining.as_slice() {
            [] => Ok(None),
            [only] => Ok(Some(*only)),
            several => match several.iter().find(|(name, _)| *name == usual) {
                Some(named) => Ok(Some(*named)),
                None => {
                    let names: Vec<&str> = several.iter().map(|(name, _)| *name).collect();
                    Err(get_error(format!(
                        "{gate} is on '{control}' and '{target}', which the edges {} join; \
                         name the one to use '{usual}'",
                        get_list(&names)
                    )))
                }
            },
        }
    };
    if let Some(edge) = find(control, target)? {
        return Ok(edge);
    }
    find(target, control)?.ok_or_else(|| {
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
    })
}

/// A controlled-Z of a [`FluxPulse`]: the pulse between its waits, the phase corrections,
/// and the time the qubits' phases take to be updated.
pub(super) fn get_controlled_z_in_turn(
    values: &Target,
    edge: &CompositeSquareEdge,
    flux: &FluxPulse,
    update: f64,
) -> Result<Node> {
    let (parent, child) = (&edge.parent_element_name, &edge.child_element_name);
    let get_idle =
        |duration: f64| (duration > 0.0).then_some(PulseOperation::IdlePulse { duration });
    let mut operations = Vec::new();
    if !flux.samples.is_empty() {
        let port = flux.port.clone();
        let port = port.unwrap_or_else(|| format!("{parent}:fl"));
        let clock = flux.clock.clone();
        let clock = clock.unwrap_or_else(|| BASEBAND_CLOCK.to_owned());
        operations.extend(get_idle(flux.wait_time));
        operations.push(get_numerical_pulse(
            flux.samples.clone(),
            values.get_text("square_port", port)?,
            values.get_text("square_clock", clock)?,
        ));
        operations.extend(get_idle(flux.wait_time));
    }
    for (key, correction, qubit) in [
        (
            "virt_z_parent_qubit",
            edge.cz.parent_phase_correction,
            parent,
        ),
        ("virt_z_child_qubit", edge.cz.child_phase_correction, child),
    ] {
        let correction = Some(correction.unwrap_or(0.0));
        let phase_shift = values.get_number(&format!("{key}_phase"), correction, "")?;
        if phase_shift != 0.0 {
            operations.push(PulseOperation::ShiftClockPhase {
                phase_shift,
                clock: values.get_text(&format!("{key}_clock"), format!("{qubit}.01"))?,
            });
        }
    }
    operations.extend(get_idle(update));
    let nodes = operations.into_iter().map(Node::Operation);
    Ok(get_sequence("CZ", nodes.collect()))
}
