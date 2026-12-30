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

//! Every gate as the pulse-level operations the device configuration has for it.

mod controlled_z;
mod measure;

use std::collections::BTreeMap;

use crate::error::{Error, ErrorKind, Result};
use num_complex::Complex64;
use serde_json::Value;

use self::controlled_z::{get_controlled_z, get_edge};
use self::measure::{
    Acquisition, DEFAULT_PROTOCOL, MEASURE_OVERRIDES, THRESHOLDED_PROTOCOL, get_measurement,
};
use super::{Block, Constraint, Item, Node, Reference};
use crate::schedule::device::{
    BasicTransmonElement, DeviceElement, PhaseDirection, QuantumDevice, SchedulingStrategy,
};
use crate::schedule::gate::{DeviceOverrides, GateOperation, QubitGate, TwoQubitGate};
use crate::schedule::pulse::{PulseOperation, get_numerical_pulse};
use crate::schedule::untimed::{
    ConditionalOperation, LoopOperation, LoopStrategy, Operation, ReferencePoint, Schedulable,
    Schedule, get_schedule_name,
};

const ROTATION_OVERRIDES: &[&str] = &["amp180", "beta", "duration", "port", "clock"];
const FIXED_ROTATION_OVERRIDES: &[&str] = &[
    "amp180", "beta", "duration", "port", "clock", "theta", "phi",
];
const PHASE_OVERRIDES: &[&str] = &["clock"];
const FIXED_PHASE_OVERRIDES: &[&str] = &["clock", "theta"];
const RESET_OVERRIDES: &[&str] = &["duration"];
static NO_OVERRIDES: DeviceOverrides = DeviceOverrides::new();

/// A gate on one qubit, with what its values come from.
///
/// The `'a` says it only borrows: it looks at the gate and the device without copying them,
/// and cannot outlive them.
struct Target<'a> {
    gate: &'static str,
    qubit: &'a str,
    element: &'a BasicTransmonElement,
    overrides: &'a DeviceOverrides,
}

pub(super) fn get_block(schedule: &Schedule, device: &QuantumDevice) -> Result<Block> {
    let is_alap = device.scheduling_strategy == SchedulingStrategy::Alap;
    let is_in_order = is_alap && is_placed_in_order(schedule)?;
    // As late as possible and not in order, an operation ends where the one after it starts.
    let is_late = is_alap && !is_in_order;
    let items = get_items(schedule, device, is_late)?;
    Ok(Block {
        duration: schedule.duration,
        is_late,
        is_in_order,
        ..get_block_of(&schedule.name, items)
    })
}

/// Each operation of a schedule as a node, at its place.
fn get_items(schedule: &Schedule, device: &QuantumDevice, is_late: bool) -> Result<Vec<Item>> {
    // The points of an operation that names none.
    let (ref_pt, ref_pt_new) = if is_late {
        (ReferencePoint::Start, ReferencePoint::End)
    } else {
        (ReferencePoint::End, ReferencePoint::Start)
    };
    let mut items = Vec::with_capacity(schedule.operations.len());
    for schedulable in &schedule.operations {
        let node = get_node(&schedulable.operation, device)?;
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
        items.push(get_item(schedulable, node, ref_pt, ref_pt_new));
    }
    Ok(items)
}

/// A node placed as a schedule places it, at the given points if it names none of its own.
fn get_item(
    schedulable: &Schedulable,
    node: Node,
    ref_pt: ReferencePoint,
    ref_pt_new: ReferencePoint,
) -> Item {
    let reference = match &schedulable.ref_op {
        Some(label) => Reference::Label(label.clone()),
        None => Reference::Neighbour,
    };
    let mut constraints = Vec::with_capacity(schedulable.timing_constraints.len());
    for constraint in &schedulable.timing_constraints {
        constraints.push(Constraint {
            reference: constraint.ref_schedulable.clone(),
            ref_pt: constraint.ref_pt.unwrap_or(ref_pt),
            ref_pt_new: constraint.ref_pt_new.unwrap_or(ref_pt_new),
            rel_time: constraint.rel_time,
            is_exact: constraint.ref_pt_new.is_some(),
        });
    }
    Item {
        label: schedulable.label.clone(),
        reference,
        ref_pt: schedulable.ref_pt.unwrap_or(ref_pt),
        ref_pt_new: schedulable.ref_pt_new.unwrap_or(ref_pt_new),
        rel_time: schedulable.rel_time,
        is_exact: schedulable.ref_pt_new.is_some(),
        constraints,
        node,
        time: 0.0,
    }
}

/// A block done once, its items as soon as possible: what a gate is made of.
fn get_block_of(name: &str, items: Vec<Item>) -> Block {
    Block {
        duration: None,
        is_late: false,
        is_in_order: false,
        repetitions: 1,
        pass_duration: 0.0,
        is_realtime: false,
        is_loop: false,
        name: name.to_owned(),
        items,
    }
}

/// Whether a schedule is in order, as late as possible: an operation of it is placed against
/// one before it, as a converted program places each against what it follows. Otherwise each
/// is placed against the one after it, as qblox-scheduler places them.
///
/// Fails with `Unsupported` if an operation is placed against one before it and another
/// against one after it: which of the two a placement that names no operation is against
/// cannot be told.
fn is_placed_in_order(schedule: &Schedule) -> Result<bool> {
    let positions = get_label_positions(schedule);
    let (mut has_earlier, mut has_later) = (false, false);
    for (index, schedulable) in schedule.operations.iter().enumerate() {
        for label in schedulable.get_references() {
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

/// The index of the operation that has each label.
fn get_label_positions(schedule: &Schedule) -> BTreeMap<&str, usize> {
    let mut positions = BTreeMap::new();
    for (index, schedulable) in schedule.operations.iter().enumerate() {
        if let Some(label) = &schedulable.label {
            // A label twice is refused when the times are set.
            positions.entry(label.as_str()).or_insert(index);
        }
    }
    positions
}

fn get_node(operation: &Operation, device: &QuantumDevice) -> Result<Node> {
    match operation {
        Operation::Pulse(PulseOperation::LoopOperation { .. }) => Err(get_error(
            "a LoopOperation with 'operations' is of a timed schedule: in a schedule it has a \
             'body'"
                .to_owned(),
        )),
        Operation::Pulse(PulseOperation::ConditionalOperation { .. }) => Err(get_error(
            "a ConditionalOperation with 'operations' is of a timed schedule: in a schedule it \
             has a 'body'"
                .to_owned(),
        )),
        Operation::Conditional(operation) => get_conditional_node(operation, device),
        Operation::Pulse(pulse) => Ok(Node::Operation(pulse.clone())),
        Operation::Deferred(operation) => Ok(Node::Deferred(operation.clone())),
        Operation::Gate(gate) => get_gate_node(gate, device),
        Operation::Schedule(inner) => get_schedule_node(inner, device),
        Operation::Loop(operation) => get_loop_node(operation, device),
    }
}

/// A schedule inside a schedule, done as many times as it says.
fn get_schedule_node(schedule: &Schedule, device: &QuantumDevice) -> Result<Node> {
    let mut block = get_block(schedule, device)?;
    check_repetitions(&get_schedule_name(&schedule.name), schedule.repetitions)?;
    block.repetitions = schedule.repetitions;
    Ok(Node::Block(block))
}

fn get_conditional_node(operation: &ConditionalOperation, device: &QuantumDevice) -> Result<Node> {
    if operation.feedback_trigger_label.is_empty() {
        return Err(get_error(
            "a ConditionalOperation has no 'feedback_trigger_label': it is the one of the \
             measurement it is done after"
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
    let body = get_node(&operation.body, device)?;
    Ok(Node::Conditional {
        label: operation.feedback_trigger_label.clone(),
        other_labels: others.clone(),
        operator: operation.feedback_trigger_operator,
        body: Box::new(body),
        duration: 0.0,
    })
}

fn get_loop_node(operation: &LoopOperation, device: &QuantumDevice) -> Result<Node> {
    check_repetitions("a LoopOperation", operation.repetitions)?;
    let body = get_node(&operation.body, device)?;
    Ok(Node::Block(Block {
        repetitions: operation.repetitions,
        is_realtime: operation.strategy == Some(LoopStrategy::Realtime),
        is_loop: true,
        ..get_block_of("LoopOperation", vec![Item::new(body)])
    }))
}

fn check_repetitions(name: &str, repetitions: u32) -> Result<()> {
    if repetitions == 0 {
        return Err(get_error(format!(
            "{name} is done at least once; 'repetitions' is 0"
        )));
    }
    Ok(())
}

fn get_gate_node(gate: &GateOperation, device: &QuantumDevice) -> Result<Node> {
    let name = gate.get_name();
    match gate {
        GateOperation::Rxy {
            theta,
            phi,
            qubit,
            device_overrides,
        } => {
            let target = get_target(name, qubit, device_overrides, device)?;
            get_rxy_gate(&target, *theta, *phi)
        }
        GateOperation::Rz {
            theta,
            qubit,
            device_overrides,
        } => {
            let target = get_target(name, qubit, device_overrides, device)?;
            get_rz_gate(&target, *theta)
        }
        GateOperation::X(gate) => get_fixed_rotation_gate(name, gate, device, 180.0, 0.0),
        GateOperation::Y(gate) => get_fixed_rotation_gate(name, gate, device, 180.0, 90.0),
        GateOperation::X90(gate) => get_fixed_rotation_gate(name, gate, device, 90.0, 0.0),
        GateOperation::Y90(gate) => get_fixed_rotation_gate(name, gate, device, 90.0, 90.0),
        GateOperation::Z(gate) => get_fixed_phase_gate(name, gate, device, 180.0),
        GateOperation::Z90(gate) | GateOperation::S(gate) => {
            get_fixed_phase_gate(name, gate, device, 90.0)
        }
        GateOperation::SDagger(gate) => get_fixed_phase_gate(name, gate, device, -90.0),
        GateOperation::T(gate) => get_fixed_phase_gate(name, gate, device, 45.0),
        GateOperation::TDagger(gate) => get_fixed_phase_gate(name, gate, device, -45.0),
        GateOperation::H(gate) => get_on_each(name, &gate.qubits, |qubit| {
            let target = get_target(name, qubit, &gate.device_overrides, device)?;
            target.check_overrides(FIXED_ROTATION_OVERRIDES)?;
            get_hadamard(&target)
        }),
        GateOperation::Cz(gate) => get_controlled_z(name, gate, device),
        GateOperation::Cnot(gate) => get_cnot(name, gate, device),
        GateOperation::Reset(gate) => get_on_each(name, &gate.qubits, |qubit| {
            let target = get_target(name, qubit, &gate.device_overrides, device)?;
            get_reset(&target)
        }),
        GateOperation::ConditionalReset {
            qubit,
            acq_label,
            average_segment_repetitions,
        } => {
            let acquisition = Acquisition {
                label: acq_label.as_deref(),
                protocol: THRESHOLDED_PROTOCOL,
                is_averaged: *average_segment_repetitions,
                feedback_trigger_label: Some(qubit),
            };
            get_conditional_reset(name, qubit, &acquisition, device)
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
            get_measure(name, qubits, &acquisition, device_overrides, device)
        }
    }
}

/// A rotation by any angle, about any axis of the equator.
fn get_rxy_gate(target: &Target, theta: f64, phi: f64) -> Result<Node> {
    target.check_overrides(ROTATION_OVERRIDES)?;
    check_is_finite(target.gate, "theta", theta)?;
    check_is_finite(target.gate, "phi", phi)?;
    // A sampled waveform is scaled by the angle as it is given.
    let theta = if target.element.rxy.samples.is_empty() {
        get_rounded(get_wrapped(theta))
    } else {
        theta
    };
    let phi = get_rounded(get_modulo(phi, 360.0));
    get_rotation(target, theta, phi)
}

/// A rotation about z by any angle.
fn get_rz_gate(target: &Target, theta: f64) -> Result<Node> {
    target.check_overrides(PHASE_OVERRIDES)?;
    check_is_finite(target.gate, "theta", theta)?;
    // A device that holds the drive for the shift takes the angle as it is given.
    let theta = if target.element.rz.duration == 0.0 {
        get_wrapped(theta)
    } else {
        theta
    };
    get_phase_shift(target, theta)
}

/// A gate that is a rotation by fixed angles.
fn get_fixed_rotation_gate(
    name: &'static str,
    gate: &QubitGate,
    device: &QuantumDevice,
    theta: f64,
    phi: f64,
) -> Result<Node> {
    let target = get_target(name, &gate.qubit, &gate.device_overrides, device)?;
    target.check_overrides(FIXED_ROTATION_OVERRIDES)?;
    get_fixed_rotation(&target, theta, phi)
}

/// A gate that is a rotation about z by a fixed angle.
fn get_fixed_phase_gate(
    name: &'static str,
    gate: &QubitGate,
    device: &QuantumDevice,
    theta: f64,
) -> Result<Node> {
    let target = get_target(name, &gate.qubit, &gate.device_overrides, device)?;
    target.check_overrides(FIXED_PHASE_OVERRIDES)?;
    get_fixed_phase_shift(&target, theta)
}

/// Refuses a gate on two qubits that no edge of the device configuration joins.
pub(crate) fn check_coupling(gate: &GateOperation, device: &QuantumDevice) -> Result<()> {
    match gate {
        GateOperation::Cz(pair) | GateOperation::Cnot(pair) => {
            get_edge(gate.get_name(), pair, device).map(|_| ())
        }
        _ => Ok(()),
    }
}

/// A CNOT is a controlled-Z between two Hadamards on the target.
fn get_cnot(name: &'static str, gate: &TwoQubitGate, device: &QuantumDevice) -> Result<Node> {
    let controlled_z = get_controlled_z(name, gate, device)?;
    let target = get_target(name, &gate.target, &NO_OVERRIDES, device)?;
    let before = get_hadamard(&target)?;
    let after = get_hadamard(&target)?;
    Ok(get_sequence(name, vec![before, controlled_z, after]))
}

fn get_reset(target: &Target) -> Result<Node> {
    target.check_overrides(RESET_OVERRIDES)?;
    let duration =
        target.get_number("duration", target.element.reset.duration, "reset.duration")?;
    Ok(Node::Operation(PulseOperation::IdlePulse { duration }))
}

/// A measurement, and then a flip that is done only if it came to 1.
fn get_conditional_reset(
    name: &'static str,
    qubit: &str,
    acquisition: &Acquisition,
    device: &QuantumDevice,
) -> Result<Node> {
    let target = get_target(name, qubit, &NO_OVERRIDES, device)?;
    let measurement = get_measurement(&target, acquisition)?;
    let flip = get_fixed_rotation(&target, 180.0, 0.0)?;
    let conditional = Node::Conditional {
        label: qubit.to_owned(),
        other_labels: Vec::new(),
        operator: crate::schedule::TriggerOperator::Or,
        body: Box::new(flip),
        duration: 0.0,
    };
    let items = vec![
        Item::new(measurement),
        Item {
            rel_time: crate::schedule::TRIGGER_DELAY,
            ..Item::new(conditional)
        },
    ];
    Ok(Node::Block(get_block_of("conditional_reset", items)))
}

fn get_measure(
    name: &'static str,
    qubits: &[String],
    acquisition: &Acquisition,
    overrides: &DeviceOverrides,
    device: &QuantumDevice,
) -> Result<Node> {
    if acquisition.feedback_trigger_label.is_some() && acquisition.protocol != THRESHOLDED_PROTOCOL
    {
        return Err(get_error(format!(
            "Measure has a 'feedback_trigger_label' and the protocol '{}': only a result of \
             '{THRESHOLDED_PROTOCOL}' is sent to a ConditionalOperation",
            acquisition.protocol
        )));
    }
    get_on_each(name, qubits, |qubit| {
        let target = get_target(name, qubit, overrides, device)?;
        target.check_overrides(MEASURE_OVERRIDES)?;
        get_measurement(&target, acquisition)
    })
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
///
/// `get_single` is the gate on one of them: `impl Fn` takes a closure, Python's `lambda`.
fn get_on_each(
    gate: &str,
    qubits: &[String],
    get_single: impl Fn(&str) -> Result<Node>,
) -> Result<Node> {
    check_qubits_differ(gate, qubits)?;
    let mut nodes = Vec::with_capacity(qubits.len());
    for qubit in qubits {
        nodes.push(get_single(qubit)?);
    }
    if nodes.len() == 1 {
        return Ok(nodes.remove(0));
    }
    let name = format!("{gate} on {}", qubits.join(", "));
    Ok(get_simultaneous(&name, nodes))
}

/// Refuses a gate that is on no qubit, or on one twice.
fn check_qubits_differ(gate: &str, qubits: &[String]) -> Result<()> {
    if qubits.is_empty() {
        return Err(get_error(format!("{gate} is on no qubit")));
    }
    for (index, qubit) in qubits.iter().enumerate() {
        if qubits[..index].contains(qubit) {
            return Err(get_error(format!("{gate} is on '{qubit}' twice")));
        }
    }
    Ok(())
}

/// Nodes that start together, as one gate.
fn get_simultaneous(name: &str, nodes: Vec<Node>) -> Node {
    let mut items: Vec<Item> = nodes.into_iter().map(Item::new).collect();
    for item in &mut items[1..] {
        item.reference = Reference::Index(0);
        item.ref_pt = ReferencePoint::Start;
    }
    Node::Block(get_block_of(name, items))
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
    Ok(Node::Operation(PulseOperation::DragPulse {
        amplitude: amp180 * theta / 180.0,
        beta: target.get_number("beta", rxy.beta, "rxy.beta")?,
        duration: target.get_number("duration", rxy.duration, "rxy.duration")?,
        port: target.get_drive_port()?,
        clock: target.get_drive_clock()?,
        sigma: None,
        phase: phi,
    }))
}

/// A rotation whose waveform the device gives sample by sample.
fn get_sampled_rotation(target: &Target, theta: f64, phi: f64) -> Result<Node> {
    for key in ["amp180", "beta", "duration"] {
        if target.overrides.contains_key(key) {
            return Err(get_error(format!(
                "'{key}' of {} on '{}' cannot be overridden: its waveform is given by \
                 'rxy.samples'",
                target.gate, target.qubit
            )));
        }
    }
    let factor = Complex64::from_polar(1.0, phi.to_radians()) * (theta / 180.0);
    let samples = target
        .element
        .rxy
        .samples
        .iter()
        .map(|sample| sample * factor);
    Ok(Node::Operation(get_numerical_pulse(
        samples.collect(),
        target.get_drive_port()?,
        target.get_drive_clock()?,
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
        clock: target.get_drive_clock()?,
    };
    if rz.duration == 0.0 {
        return Ok(Node::Operation(shift));
    }
    let idle = PulseOperation::IdlePulse {
        duration: rz.duration,
    };
    let mut nodes = Vec::new();
    if theta != 0.0 {
        nodes.push(Node::Operation(shift));
    }
    nodes.push(Node::Operation(idle));
    Ok(get_sequence("Rz", nodes))
}

/// Nodes that follow one another, as one gate.
fn get_sequence(name: &str, nodes: Vec<Node>) -> Node {
    let items = nodes.into_iter().map(Item::new).collect();
    Node::Block(get_block_of(name, items))
}

/// A Hadamard is a Z and then a Y90; the Z takes no time.
fn get_hadamard(target: &Target) -> Result<Node> {
    let z = get_fixed_phase_shift(target, 180.0)?;
    let y90 = get_fixed_rotation(target, 90.0, 90.0)?;
    Ok(get_sequence("Hadamard", vec![z, y90]))
}

impl Target<'_> {
    /// Fails if the gate is given a value to override that it does not have.
    fn check_overrides(&self, allowed: &[&str]) -> Result<()> {
        for key in self.overrides.keys() {
            if !allowed.contains(&key.as_str()) {
                return Err(get_error(format!(
                    "{} has no '{key}' to override; it has {}",
                    self.gate,
                    get_list(allowed)
                )));
            }
        }
        Ok(())
    }

    /// The gate's own value if it has one, else the device configuration's at `path`.
    fn get_number(&self, key: &str, device_value: Option<f64>, path: &str) -> Result<f64> {
        if let Some(value) = self.overrides.get(key) {
            return match value.as_f64() {
                Some(number) => Ok(number),
                None => Err(self.get_type_error(key, "a number")),
            };
        }
        match device_value {
            Some(number) => Ok(number),
            None => Err(get_error(format!(
                "{} on '{}' needs '{path}', which the device configuration does not set",
                self.gate, self.qubit
            ))),
        }
    }

    /// The port that drives the qubit, unless the gate overrides it.
    fn get_drive_port(&self) -> Result<String> {
        let microwave = self.element.ports.microwave.clone();
        let device_port = microwave.unwrap_or_else(|| format!("{}:mw", self.qubit));
        self.get_text("port", device_port)
    }

    /// The clock of the qubit's drive, unless the gate overrides it.
    fn get_drive_clock(&self) -> Result<String> {
        self.get_text("clock", format!("{}.01", self.qubit))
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
