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

//! Every gate as the pulse-level operations the device configuration has for it.

use std::collections::BTreeMap;

use num_complex::Complex64;
use rfqontrol_error::{Detail, Error, ErrorKind, Result};
use serde_json::Value;

use super::{Block, Constraint, Item, Node, Reference, get_schedule_name};
use crate::device::{
    BasicTransmonElement, CompositeSquareEdge, DeviceElement, Edge, FluxPulse, PhaseDirection,
    QuantumDevice, SchedulingStrategy,
};
use crate::gate::{DeviceOverrides, GateOperation, QubitGate, TwoQubitGate};
use crate::pulse::{BASEBAND_CLOCK, PulseOperation, get_numerical_pulse};
use crate::schedule::{LoopStrategy, Operation, ReferencePoint, Schedule};

const ROTATION_OVERRIDES: &[&str] = &["amp180", "beta", "duration", "port", "clock"];
const FIXED_ROTATION_OVERRIDES: &[&str] = &[
    "amp180", "beta", "duration", "port", "clock", "theta", "phi",
];
const PHASE_OVERRIDES: &[&str] = &["clock"];
const FIXED_PHASE_OVERRIDES: &[&str] = &["clock", "theta"];
const RESET_OVERRIDES: &[&str] = &["duration"];
const MEASURE_OVERRIDES: &[&str] = &[
    "pulse_amp",
    "pulse_duration",
    "acq_delay",
    "acq_duration",
    "acq_rotation",
    "acq_threshold",
    "reset_clock_phase",
    "port",
    "clock",
];
const CONTROLLED_Z_OVERRIDES: &[&str] = &[
    "square_amp",
    "square_duration",
    "square_port",
    "square_clock",
    "virt_z_parent_qubit_phase",
    "virt_z_parent_qubit_clock",
    "virt_z_child_qubit_phase",
    "virt_z_child_qubit_clock",
];
static NO_OVERRIDES: DeviceOverrides = DeviceOverrides::new();
const SUPPORTED_PULSE_TYPE: &str = "SquarePulse";
const DEFAULT_PROTOCOL: &str = "IQIntegration";
const THRESHOLDED_PROTOCOL: &str = "ThresholdedIQIntegration";
/// Seconds from the end of an acquisition to when a sequencer can play on its result: what
/// qblox-scheduler puts between the two in a `ConditionalReset`.
/// Protocols of qblox-scheduler that a `Measure` cannot ask for here.
const UNSUPPORTED_PROTOCOLS: &[&str] = &[
    "IQIntegrationMixed",
    "ThresholdedIQIntegrationMixed",
    "LongTimeTrace",
];
/// Protocols that are acquisitions of their own and never those of a `Measure`, in
/// qblox-scheduler too.
const PROTOCOLS_OF_AN_OPERATION: &[&str] = &[
    "Timetag",
    "TimetagTrace",
    "TriggerCount",
    "TriggerCountDistribution",
    "ThresholdedTriggerCount",
];

/// A gate on one qubit, with what its values come from.
struct Target<'a> {
    gate: &'static str,
    qubit: &'a str,
    element: &'a BasicTransmonElement,
    overrides: &'a DeviceOverrides,
}

/// What a `Measure` says besides its qubits.
struct Acquisition<'a> {
    label: Option<&'a str>,
    protocol: &'a str,
    is_averaged: bool,
    feedback_trigger_label: Option<&'a str>,
}

pub(super) fn get_block(schedule: &Schedule, device: &QuantumDevice) -> Result<Block> {
    let is_alap = device.scheduling_strategy == SchedulingStrategy::Alap;
    let is_in_order = is_alap && is_in_order(schedule)?;
    // As late as possible and not in order, an operation ends where the one after it starts.
    let is_late = is_alap && !is_in_order;
    let (ref_pt, ref_pt_new) = if is_late {
        (ReferencePoint::Start, ReferencePoint::End)
    } else {
        (ReferencePoint::End, ReferencePoint::Start)
    };
    let mut items = Vec::with_capacity(schedule.operations.len());
    for schedulable in &schedule.operations {
        let node = get_node(&schedulable.operation, device)?;
        let reference = match &schedulable.ref_op {
            Some(label) => Reference::Label(label.clone()),
            None => Reference::Neighbour,
        };
        if is_late && !schedulable.timing_constraints.is_empty() {
            return Err(Error::new(
                ErrorKind::Unsupported,
                format!(
                    "an operation of {} has 'timing_constraints': with the scheduling strategy \
                     'alap' an operation that is placed against the one after it is placed in \
                     one place",
                    get_schedule_name(&schedule.name)
                ),
            ));
        }
        items.push(Item {
            label: schedulable.label.clone(),
            reference,
            ref_pt: schedulable.ref_pt.unwrap_or(ref_pt),
            ref_pt_new: schedulable.ref_pt_new.unwrap_or(ref_pt_new),
            rel_time: schedulable.rel_time,
            is_exact: schedulable.ref_pt_new.is_some(),
            more: schedulable
                .timing_constraints
                .iter()
                .map(|constraint| Constraint {
                    reference: constraint.ref_schedulable.clone(),
                    ref_pt: constraint.ref_pt.unwrap_or(ref_pt),
                    ref_pt_new: constraint.ref_pt_new.unwrap_or(ref_pt_new),
                    rel_time: constraint.rel_time,
                    is_exact: constraint.ref_pt_new.is_some(),
                })
                .collect(),
            node,
            time: 0.0,
        });
    }
    Ok(Block {
        duration: schedule.duration,
        is_late,
        is_in_order,
        repetitions: 1,
        pass_duration: 0.0,
        is_realtime: false,
        is_loop: false,
        name: schedule.name.clone(),
        items,
    })
}

/// Whether a schedule is in order, as late as possible: an operation of it is placed against
/// one before it, as a converted program places each against what it follows. Otherwise each
/// is placed against the one after it, as qblox-scheduler places them.
///
/// Fails with `Unsupported` if an operation is placed against one before it and another
/// against one after it: which of the two a placement that names no operation is against
/// cannot be told.
fn is_in_order(schedule: &Schedule) -> Result<bool> {
    let mut positions = BTreeMap::new();
    for (index, schedulable) in schedule.operations.iter().enumerate() {
        if let Some(label) = &schedulable.label {
            // A label twice is refused when the times are set.
            positions.entry(label.as_str()).or_insert(index);
        }
    }
    let (mut has_earlier, mut has_later) = (false, false);
    for (index, schedulable) in schedule.operations.iter().enumerate() {
        let constraints = schedulable.timing_constraints.iter();
        let references = schedulable
            .ref_op
            .iter()
            .chain(constraints.filter_map(|constraint| constraint.ref_schedulable.as_ref()));
        for label in references {
            match positions.get(label.as_str()) {
                Some(&position) if position < index => has_earlier = true,
                Some(&position) if position > index => has_later = true,
                _ => {}
            }
        }
    }
    if has_earlier && has_later {
        return Err(Error::new(
            ErrorKind::Unsupported,
            format!(
                "an operation of {} is placed against one before it and another against one \
                 after it: with the scheduling strategy 'alap' a schedule places each operation \
                 either against the one after it, or in order against what it follows",
                get_schedule_name(&schedule.name)
            ),
        ));
    }
    Ok(has_earlier)
}

fn get_node(operation: &Operation, device: &QuantumDevice) -> Result<Node> {
    let check_repetitions = |name: String, repetitions: u32| {
        if repetitions == 0 {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!("{name} is done at least once; 'repetitions' is 0"),
            ));
        }
        Ok(repetitions)
    };
    Ok(match operation {
        Operation::Pulse(PulseOperation::LoopOperation { .. }) => {
            return Err(get_error(
                "a LoopOperation with 'operations' is of a timed schedule: in a schedule it has \
                 a 'body'"
                    .to_owned(),
            ));
        }
        Operation::Pulse(PulseOperation::ConditionalOperation { .. }) => {
            return Err(get_error(
                "a ConditionalOperation with 'operations' is of a timed schedule: in a schedule \
                 it has a 'body'"
                    .to_owned(),
            ));
        }
        Operation::Conditional(operation) => {
            if operation.feedback_trigger_label.is_empty() {
                return Err(get_error(
                    "a ConditionalOperation has no 'feedback_trigger_label': it is the one of \
                     the measurement it is done after"
                        .to_owned(),
                ));
            }
            let others = &operation.other_feedback_trigger_labels;
            if others.iter().any(String::is_empty) {
                return Err(get_error(
                    "a ConditionalOperation has an empty label among its \
                     'other_feedback_trigger_labels'"
                        .to_owned(),
                ));
            }
            Node::Conditional {
                label: operation.feedback_trigger_label.clone(),
                others: others.clone(),
                operator: operation.feedback_trigger_operator,
                body: Box::new(get_node(&operation.body, device)?),
                duration: 0.0,
            }
        }
        Operation::Pulse(pulse) => Node::Operation(pulse.clone()),
        Operation::Deferred(operation) => Node::Deferred(operation.clone()),
        Operation::Gate(gate) => get_gate_node(gate, device)?,
        Operation::Schedule(inner) => {
            let mut block = get_block(inner, device)?;
            block.repetitions =
                check_repetitions(get_schedule_name(&inner.name), inner.repetitions)?;
            Node::Block(block)
        }
        Operation::Loop(operation) => Node::Block(Block {
            duration: None,
            is_late: false,
            is_in_order: false,
            repetitions: check_repetitions("a LoopOperation".to_owned(), operation.repetitions)?,
            pass_duration: 0.0,
            is_realtime: operation.strategy == Some(LoopStrategy::Realtime),
            is_loop: true,
            name: "LoopOperation".to_owned(),
            items: vec![Item::new(get_node(&operation.body, device)?)],
        }),
    })
}

fn get_gate_node(gate: &GateOperation, device: &QuantumDevice) -> Result<Node> {
    let name = gate.get_name();
    let get_fixed_rotation = |gate: &QubitGate, theta: f64, phi: f64| {
        let target = get_target(name, &gate.qubit, &gate.device_overrides, device)?;
        target.check_overrides(FIXED_ROTATION_OVERRIDES)?;
        get_fixed_rotation(&target, theta, phi)
    };
    let get_fixed_phase_shift = |gate: &QubitGate, theta: f64| {
        let target = get_target(name, &gate.qubit, &gate.device_overrides, device)?;
        target.check_overrides(FIXED_PHASE_OVERRIDES)?;
        get_fixed_phase_shift(&target, theta)
    };
    match gate {
        GateOperation::Rxy {
            theta,
            phi,
            qubit,
            device_overrides,
        } => {
            let target = get_target(name, qubit, device_overrides, device)?;
            target.check_overrides(ROTATION_OVERRIDES)?;
            check_is_finite(name, "theta", *theta)?;
            check_is_finite(name, "phi", *phi)?;
            // A sampled waveform is scaled by the angle as it is given.
            let theta = match target.element.rxy.samples.is_empty() {
                true => get_rounded(get_wrapped(*theta)),
                false => *theta,
            };
            let phi = get_rounded(get_modulo(*phi, 360.0));
            get_rotation(&target, theta, phi)
        }
        GateOperation::Rz {
            theta,
            qubit,
            device_overrides,
        } => {
            let target = get_target(name, qubit, device_overrides, device)?;
            target.check_overrides(PHASE_OVERRIDES)?;
            check_is_finite(name, "theta", *theta)?;
            // A device that holds the drive for the shift takes the angle as it is given.
            let theta = match target.element.rz.duration == 0.0 {
                true => get_wrapped(*theta),
                false => *theta,
            };
            get_phase_shift(&target, theta)
        }
        GateOperation::X(gate) => get_fixed_rotation(gate, 180.0, 0.0),
        GateOperation::Y(gate) => get_fixed_rotation(gate, 180.0, 90.0),
        GateOperation::X90(gate) => get_fixed_rotation(gate, 90.0, 0.0),
        GateOperation::Y90(gate) => get_fixed_rotation(gate, 90.0, 90.0),
        GateOperation::Z(gate) => get_fixed_phase_shift(gate, 180.0),
        GateOperation::Z90(gate) | GateOperation::S(gate) => get_fixed_phase_shift(gate, 90.0),
        GateOperation::SDagger(gate) => get_fixed_phase_shift(gate, -90.0),
        GateOperation::T(gate) => get_fixed_phase_shift(gate, 45.0),
        GateOperation::TDagger(gate) => get_fixed_phase_shift(gate, -45.0),
        GateOperation::H(gate) => get_on_each(name, &gate.qubits, |qubit| {
            let target = get_target(name, qubit, &gate.device_overrides, device)?;
            target.check_overrides(FIXED_ROTATION_OVERRIDES)?;
            get_hadamard(&target)
        }),
        GateOperation::Cz(gate) => get_controlled_z(name, gate, device),
        GateOperation::Cnot(gate) => {
            let get_hadamard =
                || get_hadamard(&get_target(name, &gate.target, &NO_OVERRIDES, device)?);
            let controlled_z = get_controlled_z(name, gate, device)?;
            Ok(Node::Block(Block {
                duration: None,
                is_late: false,
                is_in_order: false,
                repetitions: 1,
                pass_duration: 0.0,
                is_realtime: false,
                is_loop: false,
                name: name.to_owned(),
                items: vec![
                    Item::new(get_hadamard()?),
                    Item::new(controlled_z),
                    Item::new(get_hadamard()?),
                ],
            }))
        }
        GateOperation::Reset(gate) => get_on_each(name, &gate.qubits, |qubit| {
            let target = get_target(name, qubit, &gate.device_overrides, device)?;
            target.check_overrides(RESET_OVERRIDES)?;
            let duration =
                target.get_number("duration", target.element.reset.duration, "reset.duration")?;
            Ok(Node::Operation(PulseOperation::IdlePulse { duration }))
        }),
        GateOperation::ConditionalReset {
            qubit,
            acq_label,
            average_segment_repetitions,
        } => {
            let overrides = DeviceOverrides::new();
            let acquisition = Acquisition {
                label: acq_label.as_deref(),
                protocol: THRESHOLDED_PROTOCOL,
                is_averaged: *average_segment_repetitions,
                feedback_trigger_label: Some(qubit),
            };
            let measurement =
                get_measurement(&get_target(name, qubit, &overrides, device)?, &acquisition)?;
            let flip = get_fixed_rotation(&QubitGate::new(qubit), 180.0, 0.0)?;
            Ok(Node::Block(Block {
                duration: None,
                is_late: false,
                is_in_order: false,
                repetitions: 1,
                pass_duration: 0.0,
                is_realtime: false,
                is_loop: false,
                name: "conditional_reset".to_owned(),
                items: vec![
                    Item::new(measurement),
                    Item {
                        rel_time: crate::TRIGGER_DELAY,
                        ..Item::new(Node::Conditional {
                            label: qubit.clone(),
                            others: Vec::new(),
                            operator: crate::TriggerOperator::Or,
                            body: Box::new(flip),
                            duration: 0.0,
                        })
                    },
                ],
            }))
        }
        GateOperation::Measure {
            qubits,
            acq_label,
            acq_protocol,
            average_segment_repetitions,
            feedback_trigger_label,
            device_overrides,
        } => {
            let acquisition = Acquisition {
                label: acq_label.as_deref(),
                protocol: acq_protocol.as_deref().unwrap_or(DEFAULT_PROTOCOL),
                is_averaged: *average_segment_repetitions,
                feedback_trigger_label: feedback_trigger_label.as_deref(),
            };
            if feedback_trigger_label.is_some() && acquisition.protocol != THRESHOLDED_PROTOCOL {
                return Err(get_error(format!(
                    "Measure has a 'feedback_trigger_label' and the protocol '{}': only a \
                     result of '{THRESHOLDED_PROTOCOL}' is sent to a ConditionalOperation",
                    acquisition.protocol
                )));
            }
            get_on_each(name, qubits, |qubit| {
                let target = get_target(name, qubit, device_overrides, device)?;
                target.check_overrides(MEASURE_OVERRIDES)?;
                get_measurement(&target, &acquisition)
            })
        }
    }
}

fn get_target<'a>(
    gate: &'static str,
    qubit: &'a str,
    overrides: &'a DeviceOverrides,
    device: &'a QuantumDevice,
) -> Result<Target<'a>> {
    let Some(DeviceElement::BasicTransmonElement(element)) = device.elements.get(qubit) else {
        let elements: Vec<&str> = device.elements.keys().map(String::as_str).collect();
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "{gate} is on '{qubit}', which is not an element of the device configuration; \
                 it has {}",
                get_list(&elements)
            ),
        ));
    };
    Ok(Target {
        gate,
        qubit,
        element,
        overrides,
    })
}

/// A gate on several qubits is done on all of them at once.
fn get_on_each(
    gate: &str,
    qubits: &[String],
    get_node: impl Fn(&str) -> Result<Node>,
) -> Result<Node> {
    if qubits.is_empty() {
        return Err(get_error(format!("{gate} is on no qubit")));
    }
    for (index, qubit) in qubits.iter().enumerate() {
        if qubits[..index].contains(qubit) {
            return Err(get_error(format!("{gate} is on '{qubit}' twice")));
        }
    }
    let mut nodes = Vec::with_capacity(qubits.len());
    for qubit in qubits {
        nodes.push(get_node(qubit)?);
    }
    if nodes.len() == 1 {
        return Ok(nodes.remove(0));
    }
    let mut items: Vec<Item> = nodes.into_iter().map(Item::new).collect();
    for item in &mut items[1..] {
        item.reference = Reference::Index(0);
        item.ref_pt = ReferencePoint::Start;
    }
    Ok(Node::Block(Block {
        duration: None,
        is_late: false,
        is_in_order: false,
        repetitions: 1,
        pass_duration: 0.0,
        is_realtime: false,
        is_loop: false,
        name: format!("{gate} on {}", qubits.join(", ")),
        items,
    }))
}

fn get_fixed_rotation(target: &Target, theta: f64, phi: f64) -> Result<Node> {
    let theta = target.get_number("theta", Some(theta), "")?;
    let phi = target.get_number("phi", Some(phi), "")?;
    get_rotation(target, theta, phi)
}

fn get_rotation(target: &Target, theta: f64, phi: f64) -> Result<Node> {
    let rxy = &target.element.rxy;
    if !rxy.samples.is_empty() {
        return get_sampled_rotation(target, theta, phi);
    }
    let amp180 = target.get_number("amp180", rxy.amp180, "rxy.amp180")?;
    let microwave = target.element.ports.microwave.clone();
    Ok(Node::Operation(PulseOperation::DragPulse {
        amplitude: amp180 * theta / 180.0,
        beta: target.get_number("beta", rxy.beta, "rxy.beta")?,
        duration: target.get_number("duration", rxy.duration, "rxy.duration")?,
        port: target.get_text(
            "port",
            microwave.unwrap_or_else(|| format!("{}:mw", target.qubit)),
        )?,
        clock: target.get_text("clock", format!("{}.01", target.qubit))?,
        sigma: None,
        phase: phi,
    }))
}

/// A rotation whose waveform the device gives sample by sample.
fn get_sampled_rotation(target: &Target, theta: f64, phi: f64) -> Result<Node> {
    if let Some(key) = ["amp180", "beta", "duration"]
        .into_iter()
        .find(|key| target.overrides.contains_key(*key))
    {
        return Err(get_error(format!(
            "'{key}' of {} on '{}' cannot be overridden: its waveform is given by \
             'rxy.samples'",
            target.gate, target.qubit
        )));
    }
    let factor = Complex64::from_polar(1.0, phi.to_radians()) * (theta / 180.0);
    let samples = target
        .element
        .rxy
        .samples
        .iter()
        .map(|sample| sample * factor);
    let microwave = target.element.ports.microwave.clone();
    Ok(Node::Operation(get_numerical_pulse(
        samples.collect(),
        target.get_text(
            "port",
            microwave.unwrap_or_else(|| format!("{}:mw", target.qubit)),
        )?,
        target.get_text("clock", format!("{}.01", target.qubit))?,
    )))
}

fn get_fixed_phase_shift(target: &Target, theta: f64) -> Result<Node> {
    let theta = target.get_number("theta", Some(theta), "")?;
    get_phase_shift(target, theta)
}

/// A rotation about z by `theta` is a shift of the clock's phase the other way.
fn get_phase_shift(target: &Target, theta: f64) -> Result<Node> {
    let rz = target.element.rz;
    let shift = PulseOperation::ShiftClockPhase {
        phase_shift: match rz.phase_direction {
            PhaseDirection::Ahead => -theta,
            PhaseDirection::Behind => theta,
        },
        clock: target.get_text("clock", format!("{}.01", target.qubit))?,
    };
    if rz.duration == 0.0 {
        return Ok(Node::Operation(shift));
    }
    let idle = PulseOperation::IdlePulse {
        duration: rz.duration,
    };
    let shift = (theta != 0.0).then_some(shift);
    let items = shift.into_iter().chain(std::iter::once(idle));
    Ok(get_sequence("Rz", items.map(Node::Operation).collect()))
}

/// Nodes that follow one another, as one gate.
fn get_sequence(name: &str, nodes: Vec<Node>) -> Node {
    Node::Block(Block {
        duration: None,
        is_late: false,
        is_in_order: false,
        repetitions: 1,
        pass_duration: 0.0,
        is_realtime: false,
        is_loop: false,
        name: name.to_owned(),
        items: nodes.into_iter().map(Item::new).collect(),
    })
}

/// A Hadamard is a Z and then a Y90; the Z takes no time.
fn get_hadamard(target: &Target) -> Result<Node> {
    Ok(Node::Block(Block {
        duration: None,
        is_late: false,
        is_in_order: false,
        repetitions: 1,
        pass_duration: 0.0,
        is_realtime: false,
        is_loop: false,
        name: "Hadamard".to_owned(),
        items: vec![
            Item::new(get_fixed_phase_shift(target, 180.0)?),
            Item::new(get_fixed_rotation(target, 90.0, 90.0)?),
        ],
    }))
}

/// A square pulse on the flux line of the edge's parent, and with it a shift of the phase of
/// each qubit's clock: qblox-scheduler's `composite_square_pulse`.
fn get_controlled_z(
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
fn get_edge<'a>(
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
fn get_controlled_z_in_turn(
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

/// A readout pulse, and an acquisition that starts `acq_delay` after the pulse does.
fn get_measurement(target: &Target, acquisition: &Acquisition) -> Result<Node> {
    let measure = &target.element.measure;
    if measure.pulse_type != SUPPORTED_PULSE_TYPE {
        return Err(Error::new(
            ErrorKind::Unsupported,
            format!(
                "'measure.pulse_type' of '{}' is '{}'; only '{SUPPORTED_PULSE_TYPE}' is supported",
                target.qubit, measure.pulse_type
            ),
        ));
    }
    let readout = target.element.ports.readout.clone();
    let port = target.get_text(
        "port",
        readout.unwrap_or_else(|| format!("{}:res", target.qubit)),
    )?;
    let clock = target.get_text("clock", format!("{}.ro", target.qubit))?;
    let pulse_amp = target.get_number("pulse_amp", measure.pulse_amp, "measure.pulse_amp")?;
    let pulse = PulseOperation::SquarePulse {
        amplitude: Complex64::new(pulse_amp, 0.0),
        duration: target.get_number(
            "pulse_duration",
            measure.pulse_duration,
            "measure.pulse_duration",
        )?,
        port: port.clone(),
        clock: clock.clone(),
        phase: 0.0,
    };

    let mut items = Vec::with_capacity(3);
    if target.get_flag("reset_clock_phase", measure.reset_clock_phase)? {
        let reset = PulseOperation::ResetClockPhase {
            clock: clock.clone(),
        };
        items.push(Item::new(Node::Operation(reset)));
    }
    items.push(Item {
        ref_pt: ReferencePoint::Start,
        ..Item::new(Node::Operation(pulse))
    });
    items.push(Item {
        ref_pt: ReferencePoint::Start,
        rel_time: target.get_number("acq_delay", measure.acq_delay, "measure.acq_delay")?,
        ..Item::new(Node::Operation(get_acquisition(
            target,
            acquisition,
            port,
            clock,
        )?))
    });
    Ok(Node::Block(Block {
        duration: None,
        is_late: false,
        is_in_order: false,
        repetitions: 1,
        pass_duration: 0.0,
        is_realtime: false,
        is_loop: false,
        name: "dispersive_measurement".to_owned(),
        items,
    }))
}

fn get_acquisition(
    target: &Target,
    acquisition: &Acquisition,
    port: String,
    clock: String,
) -> Result<PulseOperation> {
    let measure = &target.element.measure;
    let duration = target.get_number(
        "acq_duration",
        measure.integration_time,
        "measure.integration_time",
    )?;
    let acq_label = acquisition.label.unwrap_or(&measure.acq_label).to_owned();
    let average_segment_repetitions = acquisition.is_averaged;
    match acquisition.protocol {
        "IQIntegration" | "SSBIntegrationComplex" => Ok(PulseOperation::IqIntegration {
            port,
            clock,
            duration: Some(duration),
            acq_label,
            weights_a: None,
            weights_b: None,
            average_segment_repetitions,
        }),
        "NumericalSeparatedWeightedIntegration" => {
            if measure.acq_weights_a.is_empty() || measure.acq_weights_b.is_empty() {
                return Err(get_error(format!(
                    "Measure with the protocol '{}' needs 'measure.acq_weights_a' and \
                     'measure.acq_weights_b' of '{}', which the device configuration does not set",
                    acquisition.protocol, target.qubit
                )));
            }
            Ok(PulseOperation::IqIntegration {
                port,
                clock,
                duration: Some(duration),
                acq_label,
                weights_a: Some(measure.acq_weights_a.clone()),
                weights_b: Some(measure.acq_weights_b.clone()),
                average_segment_repetitions,
            })
        }
        THRESHOLDED_PROTOCOL => Ok(PulseOperation::ThresholdedIqIntegration {
            port,
            clock,
            duration,
            acq_label,
            acq_rotation: target.get_number(
                "acq_rotation",
                Some(measure.acq_rotation.unwrap_or(0.0)),
                "",
            )?,
            acq_threshold: target.get_number(
                "acq_threshold",
                Some(measure.acq_threshold.unwrap_or(0.0)),
                "",
            )?,
            average_segment_repetitions,
            feedback_trigger_label: acquisition.feedback_trigger_label.map(str::to_owned),
        }),
        "Trace" => Ok(PulseOperation::Trace {
            duration,
            port,
            clock,
            acq_label,
        }),
        protocol if UNSUPPORTED_PROTOCOLS.contains(&protocol) => Err(Error::new(
            ErrorKind::Unsupported,
            format!("Measure with the protocol '{protocol}' is not supported"),
        )),
        protocol if PROTOCOLS_OF_AN_OPERATION.contains(&protocol) => Err(get_error(format!(
            "Measure is not done with the protocol '{protocol}': add a '{protocol}' operation \
             to the schedule itself"
        ))),
        protocol => Err(get_error(format!(
            "Measure has no protocol named '{protocol}'"
        ))),
    }
}

impl Target<'_> {
    /// Fails if the gate is given a value to override that it does not have.
    fn check_overrides(&self, allowed: &[&str]) -> Result<()> {
        match self
            .overrides
            .keys()
            .find(|key| !allowed.contains(&key.as_str()))
        {
            None => Ok(()),
            Some(key) => Err(get_error(format!(
                "{} has no '{key}' to override; it has {}",
                self.gate,
                get_list(allowed)
            ))),
        }
    }

    /// The gate's own value if it has one, else the device configuration's at `path`.
    fn get_number(&self, key: &str, device_value: Option<f64>, path: &str) -> Result<f64> {
        match self.overrides.get(key) {
            Some(value) => value
                .as_f64()
                .ok_or_else(|| self.get_type_error(key, "a number")),
            None => device_value.ok_or_else(|| {
                get_error(format!(
                    "{} on '{}' needs '{path}', which the device configuration does not set",
                    self.gate, self.qubit
                ))
            }),
        }
    }

    fn get_text(&self, key: &str, device_value: String) -> Result<String> {
        match self.overrides.get(key) {
            Some(Value::String(text)) => Ok(text.clone()),
            Some(_) => Err(self.get_type_error(key, "text")),
            None => Ok(device_value),
        }
    }

    fn get_flag(&self, key: &str, device_value: bool) -> Result<bool> {
        match self.overrides.get(key) {
            Some(Value::Bool(flag)) => Ok(*flag),
            Some(_) => Err(self.get_type_error(key, "true or false")),
            None => Ok(device_value),
        }
    }

    fn get_type_error(&self, key: &str, expected: &str) -> Error {
        get_error(format!(
            "{} on '{}' overrides '{key}' with {}, which is not {expected}",
            self.gate,
            self.qubit,
            self.overrides.get(key).unwrap_or(&Value::Null)
        ))
    }
}

/// An angle in ]-180, 180], as qblox-scheduler wraps the angle of a rotation.
fn get_wrapped(theta: f64) -> f64 {
    -get_modulo(-theta - 180.0, 360.0) + 180.0
}

/// What is left of a division by a positive divisor, as Python's `%` computes it.
fn get_modulo(value: f64, divisor: f64) -> f64 {
    let remainder = value % divisor;
    if remainder < 0.0 {
        remainder + divisor
    } else {
        // Zero, also when the remainder is the negative zero.
        remainder + 0.0
    }
}

/// A number rounded to eight decimals, as Python's `round` does it.
fn get_rounded(value: f64) -> f64 {
    format!("{value:.8}")
        .parse()
        .expect("a number that was just written")
}

fn check_is_finite(gate: &str, name: &str, value: f64) -> Result<()> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(get_error(format!(
            "'{name}' of {gate} is {value}; an angle is a number"
        )))
    }
}

fn get_list(names: &[&str]) -> String {
    if names.is_empty() {
        "none".to_owned()
    } else {
        names.join(", ")
    }
}

fn get_error(message: String) -> Error {
    Error::new(ErrorKind::InvalidInput, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_angle_is_wrapped_as_python_wraps_it() {
        assert_eq!(get_wrapped(180.0), 180.0);
        assert_eq!(get_wrapped(-180.0), 180.0);
        assert_eq!(get_wrapped(540.0), 180.0);
        assert_eq!(get_wrapped(270.0), -90.0);
        assert_eq!(get_wrapped(360.0), 0.0);
        assert_eq!(get_wrapped(180.000_000_004), -179.999_999_996_000_04);
        assert_eq!(get_wrapped(1e-9), 9.999_894_245_993_346e-10);
    }

    #[test]
    fn a_remainder_is_never_negative() {
        assert_eq!(get_modulo(-90.0, 360.0), 270.0);
        assert_eq!(get_modulo(450.0, 360.0), 90.0);
        assert!(get_modulo(-360.0, 360.0).is_sign_positive());
    }

    #[test]
    fn rounding_is_to_eight_decimals() {
        assert_eq!(get_rounded(0.123_456_789_123), 0.123_456_79);
        assert_eq!(get_rounded(359.999_999_999_9), 360.0);
        assert_eq!(get_rounded(-179.999_999_996), -180.0);
    }
}
