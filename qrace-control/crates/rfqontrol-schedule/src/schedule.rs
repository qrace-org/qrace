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

//! The schedule: gates and pulse-level operations, each placed against another.

use std::collections::BTreeMap;

use rfqontrol_error::{Error, ErrorKind, Result};
use serde::de::Error as _;
use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value};

use crate::deferred::{DEFERRED_NAMES, DeferredOperation};
use crate::gate::{GATE_NAMES, GateOperation};
use crate::pulse::{
    PulseOperation, TriggerOperator, get_acq_label, get_clock, get_duration, get_number_not_finite,
    get_port, get_window_fault,
};
use crate::stepped::get_stepped_fault;

const NESTED_SCHEDULE: &str = "Schedule";
const LOOP: &str = "LoopOperation";
const CONDITIONAL: &str = "ConditionalOperation";

/// What to do, without the times: qblox-scheduler's `TimeableSchedule`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Schedule {
    #[serde(default)]
    pub name: String,
    /// How many times the whole schedule is run.
    #[serde(default = "get_one")]
    pub repetitions: u32,
    /// The frequency, in hertz, of clocks the device configuration does not have, or has with
    /// another frequency.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub clocks: BTreeMap<String, f64>,
    /// How long the schedule lasts, in seconds, if it is given a length: its operations end
    /// within it, and what follows it waits for all of it. qblox-scheduler has no such field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<f64>,
    /// What each numbered acquisition of a converted program is for, in the order of the
    /// program: see [`AcquisitionNaming::Numbered`](crate::device::AcquisitionNaming).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub acquisitions: Vec<Acquisition>,
    /// The calibrations a converted program does, for a device with `program_rules`, in the
    /// order of the program.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub calibration_blocks: Vec<CalibrationBlock>,
    /// The bits that a converted program gives a value by assigning to them, by their
    /// labels, `c` or `c[1]`, with aliases resolved, in the order first assigned. What is
    /// acquired into a bit is not what such a bit holds, and the schedule's operations do not
    /// say it. A measurement or a capture assigned to a bit is not among them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub assigned_bits: Vec<String>,
    /// The bits that are declared with a value that is not measured, by their labels.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub initialized_bits: Vec<String>,
    pub operations: Vec<Schedulable>,
}

/// The label an acquisition of a program is kept under, and the bit the program measures
/// or captures into.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Acquisition {
    pub label: String,
    /// None for a measurement that the program keeps nowhere.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bit: Option<String>,
}

/// A `cal`, or one use of a `defcal`, and how long its frames are busy.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CalibrationBlock {
    /// The gate, `measure` or `reset` that the `defcal` is for; none for a `cal`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gate: Option<String>,
    /// The device elements the `defcal` is used on; none for a `cal`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub qubits: Vec<String>,
    /// Seconds its longest frame takes, each frame playing, waiting and capturing one thing
    /// after the other, a `barrier` making those it names, or all, meet. Times are as the
    /// program writes them, before any grid, and changes of phase or frequency take none.
    pub duration: f64,
}

/// An operation and where it goes: `rel_time` seconds from the point `ref_pt` of the
/// operation `ref_op` to its own point `ref_pt_new`, or later if one of its
/// `timing_constraints` says so.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Schedulable {
    /// A name others refer to; no two operations of a schedule have the same.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rel_time: f64,
    /// The label of the operation this one is placed against; the one before it when there is
    /// none, and the start of the schedule for the first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ref_op: Option<String>,
    /// `end` when there is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ref_pt: Option<ReferencePoint>,
    /// `start` when there is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ref_pt_new: Option<ReferencePoint>,
    /// More places the operation may go, as qblox-scheduler's `add_timing_constraint` adds
    /// them. It starts at the latest of them all.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub timing_constraints: Vec<TimingConstraint>,
    #[serde(flatten)]
    pub operation: Operation,
}

/// A place an operation may go: `rel_time` seconds from the point `ref_pt` of the operation
/// labelled `ref_schedulable` to its own point `ref_pt_new`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimingConstraint {
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rel_time: f64,
    /// The start of the schedule when there is none: unlike `ref_op`, not the operation before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ref_schedulable: Option<String>,
    /// `end` when there is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ref_pt: Option<ReferencePoint>,
    /// `start` when there is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ref_pt_new: Option<ReferencePoint>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReferencePoint {
    Start,
    Center,
    End,
}

/// In JSON a gate and a pulse-level operation are told apart by `name`; a schedule inside a
/// schedule is `{"name": "Schedule", "schedule": {...}}`, and a loop
/// `{"name": "LoopOperation", "body": {...}, "repetitions": 3}`.
#[derive(Debug, Clone, PartialEq)]
pub enum Operation {
    Gate(GateOperation),
    Pulse(PulseOperation),
    /// A schedule inside a schedule. One with `repetitions` is done that many times, one after
    /// the other.
    Schedule(Box<Schedule>),
    Loop(LoopOperation),
    Conditional(ConditionalOperation),
    /// What compiling for a device works out.
    Deferred(DeferredOperation),
}

/// An operation that is done only if the last measurement with the same
/// `feedback_trigger_label` came to 1. If it came to 0, nothing is played for as long.
///
/// It lasts [`HARDWARE_BUFFER_TIME`](crate::HARDWARE_BUFFER_TIME) longer than its body.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConditionalOperation {
    pub body: Box<Operation>,
    pub feedback_trigger_label: String,
    /// The labels of more measurements that it is done on, with the first.
    #[serde(default)]
    pub other_feedback_trigger_labels: Vec<String>,
    /// Which of the measurements came to 1 for it to be done: any of them, if not given.
    #[serde(default)]
    pub feedback_trigger_operator: TriggerOperator,
}

impl ConditionalOperation {
    pub fn new(body: impl Into<Operation>, feedback_trigger_label: &str) -> Self {
        Self {
            body: Box::new(body.into()),
            feedback_trigger_label: feedback_trigger_label.to_owned(),
            other_feedback_trigger_labels: Vec::new(),
            feedback_trigger_operator: TriggerOperator::Or,
        }
    }

    /// An operation done on several measurements: `labels` are theirs, one at least, and the
    /// operator says which of them came to 1 for it to be done.
    pub fn on(body: impl Into<Operation>, labels: &[String], operator: TriggerOperator) -> Self {
        let (first, others) = match labels.split_first() {
            Some((first, others)) => (first.clone(), others.to_vec()),
            None => (String::new(), Vec::new()),
        };
        Self {
            body: Box::new(body.into()),
            feedback_trigger_label: first,
            other_feedback_trigger_labels: others,
            feedback_trigger_operator: operator,
        }
    }
}

/// An operation done `repetitions` times, one after the other.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoopOperation {
    pub body: Box<Operation>,
    pub repetitions: u32,
    /// How the loop is run; written out if it is not given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strategy: Option<LoopStrategy>,
}

/// How a loop is run. What is acquired is the same either way: each pass has its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoopStrategy {
    /// The instrument runs the loop: its program has the body once.
    Realtime,
    /// The body is written out in the timed schedule, pass after pass.
    Unrolled,
}

impl LoopOperation {
    pub fn new(body: impl Into<Operation>, repetitions: u32) -> Self {
        Self {
            body: Box::new(body.into()),
            repetitions,
            strategy: None,
        }
    }

    #[must_use]
    pub fn with_strategy(mut self, strategy: LoopStrategy) -> Self {
        self.strategy = Some(strategy);
        self
    }
}

impl Schedule {
    pub fn new(name: &str, repetitions: u32) -> Self {
        Self {
            name: name.to_owned(),
            repetitions,
            clocks: BTreeMap::new(),
            duration: None,
            acquisitions: Vec::new(),
            calibration_blocks: Vec::new(),
            assigned_bits: Vec::new(),
            initialized_bits: Vec::new(),
            operations: Vec::new(),
        }
    }

    /// Reads a schedule from JSON, and checks it.
    pub fn from_json(text: &str) -> Result<Self> {
        let schedule: Self = serde_json::from_str(text).map_err(|error| {
            let error = error.to_string();
            let hint = if error.contains("unknown field `time`") {
                "; an operation of a schedule has no 'time': a timed schedule is not compiled \
                 with a device configuration"
            } else {
                ""
            };
            Error::new(
                ErrorKind::InvalidInput,
                format!("the schedule cannot be read: {error}{hint}"),
            )
        })?;
        schedule.check()?;
        Ok(schedule)
    }

    /// Checks what the schedule holds, whatever device it is compiled for: that it runs at
    /// least once, that its times, its length and its clocks' frequencies are numbers, that each
    /// operation is one ([`Operation::check`]), and that no two operations have one label and
    /// each label an operation is placed against is one of them.
    ///
    /// # Errors
    ///
    /// A value is out of its range.
    pub fn check(&self) -> Result<()> {
        let get_error = |message: String| Err(Error::new(ErrorKind::InvalidInput, message));
        if self.repetitions == 0 {
            return get_error("a schedule is run at least once; 'repetitions' is 0".to_owned());
        }
        if let Some(duration) = self.duration
            && !(duration.is_finite() && duration >= 0.0)
        {
            return get_error(format!(
                "the schedule lasts {duration} s; it must be 0 or more"
            ));
        }
        if let Some((clock, frequency)) = (self.clocks.iter()).find(|(_, f)| !f.is_finite()) {
            return get_error(format!(
                "clock '{clock}' is at {frequency} Hz; it must be a number"
            ));
        }
        let mut labels = BTreeMap::new();
        for (index, schedulable) in self.operations.iter().enumerate() {
            schedulable.check().map_err(|fault| {
                Error::new(
                    ErrorKind::InvalidInput,
                    format!(
                        "operation {index} of {} {fault}",
                        get_schedule_name(&self.name)
                    ),
                )
            })?;
            if let Some(label) = &schedulable.label
                && labels.insert(label.as_str(), index).is_some()
            {
                return get_error(format!(
                    "two operations of {} have the label '{label}'",
                    get_schedule_name(&self.name)
                ));
            }
        }
        let references = (self.operations.iter()).flat_map(|schedulable| {
            let constraints = schedulable.timing_constraints.iter();
            (schedulable.ref_op.iter())
                .chain(constraints.filter_map(|c| c.ref_schedulable.as_ref()))
        });
        for reference in references {
            if !labels.contains_key(reference.as_str()) {
                return get_error(format!(
                    "an operation of {} is placed against '{reference}', a label no operation \
                     of it has",
                    get_schedule_name(&self.name)
                ));
            }
        }
        Ok(())
    }

    /// Adds an operation that starts when the one before it ends.
    pub fn add(&mut self, operation: impl Into<Operation>) -> &mut Schedulable {
        self.operations.push(Schedulable::new(operation));
        self.operations.last_mut().expect("just pushed")
    }
}

impl Schedulable {
    /// An operation that starts when the one before it ends.
    pub fn new(operation: impl Into<Operation>) -> Self {
        Self {
            label: None,
            rel_time: 0.0,
            ref_op: None,
            ref_pt: None,
            ref_pt_new: None,
            timing_constraints: Vec::new(),
            operation: operation.into(),
        }
    }

    /// Checks where the operation goes and the operation: a fault, as the end of a sentence
    /// that starts with what the operation is, if there is one.
    pub fn check(&self) -> std::result::Result<(), String> {
        if !self.rel_time.is_finite() {
            return Err(format!(
                "starts {} s after its reference; it must be a number",
                self.rel_time
            ));
        }
        let labels = [&self.label, &self.ref_op].into_iter().flatten();
        let constraints = self.timing_constraints.iter();
        if (labels.chain(
            constraints
                .clone()
                .filter_map(|c| c.ref_schedulable.as_ref()),
        ))
        .any(String::is_empty)
        {
            return Err("has an empty label; leave one out instead".to_owned());
        }
        if let Some(constraint) = constraints.clone().find(|c| !c.rel_time.is_finite()) {
            return Err(format!(
                "has a timing constraint {} s after its reference; it must be a number",
                constraint.rel_time
            ));
        }
        self.operation.check()
    }
}

impl Operation {
    /// Checks the operation, whatever device it is compiled for: that its numbers are
    /// numbers, its durations not negative, the qubits, ports, clocks and labels it names not
    /// empty, and what it is made of each an operation too. A fault is the end of a sentence
    /// that starts with what the operation is.
    pub fn check(&self) -> std::result::Result<(), String> {
        match self {
            Self::Gate(gate) => check_gate(gate),
            Self::Pulse(pulse) => check_pulse(pulse),
            Self::Deferred(operation) => operation.check(),
            Self::Schedule(schedule) => schedule.check().map_err(|error| {
                let name = get_schedule_name(&schedule.name);
                format!("is {name}, which cannot be: {}", error.message)
            }),
            Self::Loop(operation) => {
                if operation.repetitions == 0 {
                    return Err(
                        "is a LoopOperation with 'repetitions' 0; a LoopOperation is done \
                                at least once"
                            .to_owned(),
                    );
                }
                (operation.body.check())
                    .map_err(|fault| format!("is a LoopOperation whose body {fault}"))
            }
            Self::Conditional(operation) => {
                if operation.feedback_trigger_label.is_empty() {
                    return Err(
                        "is a ConditionalOperation with no 'feedback_trigger_label': it is \
                                the one of the measurement it is done after"
                            .to_owned(),
                    );
                }
                let others = &operation.other_feedback_trigger_labels;
                if others.iter().any(String::is_empty) {
                    return Err("is a ConditionalOperation with an empty label among its \
                                'other_feedback_trigger_labels'"
                        .to_owned());
                }
                let labels: Vec<&String> = std::iter::once(&operation.feedback_trigger_label)
                    .chain(others)
                    .collect();
                if let Some((_, label)) = (labels.iter().enumerate())
                    .find(|(index, label)| labels[..*index].contains(label))
                {
                    return Err(format!(
                        "is a ConditionalOperation with the label '{label}' twice"
                    ));
                }
                (operation.body.check())
                    .map_err(|fault| format!("is a ConditionalOperation whose body {fault}"))
            }
        }
    }
}

fn check_gate(gate: &GateOperation) -> std::result::Result<(), String> {
    let name = gate.get_name();
    let (qubits, angles): (Vec<&String>, Vec<(&str, f64)>) = match gate {
        GateOperation::Rxy {
            theta, phi, qubit, ..
        } => (vec![qubit], vec![("theta", *theta), ("phi", *phi)]),
        GateOperation::Rz { theta, qubit, .. } => (vec![qubit], vec![("theta", *theta)]),
        GateOperation::X(gate)
        | GateOperation::Y(gate)
        | GateOperation::X90(gate)
        | GateOperation::Y90(gate)
        | GateOperation::Z(gate)
        | GateOperation::Z90(gate)
        | GateOperation::S(gate)
        | GateOperation::SDagger(gate)
        | GateOperation::T(gate)
        | GateOperation::TDagger(gate) => (vec![&gate.qubit], Vec::new()),
        GateOperation::H(gate) | GateOperation::Reset(gate) => {
            (gate.qubits.iter().collect(), Vec::new())
        }
        GateOperation::Cz(gate) | GateOperation::Cnot(gate) => {
            (vec![&gate.control, &gate.target], Vec::new())
        }
        GateOperation::Measure { qubits, .. } => (qubits.iter().collect(), Vec::new()),
        GateOperation::ConditionalReset { qubit, .. } => (vec![qubit], Vec::new()),
    };
    if qubits.is_empty() {
        return Err(format!("is the gate {name} on no qubits"));
    }
    if qubits.iter().any(|qubit| qubit.is_empty()) {
        return Err(format!("is the gate {name} on a qubit with an empty name"));
    }
    if let Some(qubit) = (qubits.iter().enumerate())
        .find(|(index, qubit)| qubits[..*index].contains(qubit))
        .map(|(_, qubit)| qubit)
    {
        return Err(format!("is the gate {name} on the qubit '{qubit}' twice"));
    }
    if let Some((angle, value)) = angles.iter().find(|(_, value)| !value.is_finite()) {
        return Err(format!(
            "is the gate {name} with a '{angle}' of {value}; it must be a number"
        ));
    }
    let labels = match gate {
        GateOperation::Measure {
            acq_label,
            acq_protocol,
            feedback_trigger_label,
            ..
        } => vec![acq_label, acq_protocol, feedback_trigger_label],
        GateOperation::ConditionalReset { acq_label, .. } => vec![acq_label],
        _ => Vec::new(),
    };
    if labels.into_iter().flatten().any(String::is_empty) {
        return Err(format!(
            "is the gate {name} with an empty label or protocol; leave one out instead"
        ));
    }
    Ok(())
}

fn check_pulse(pulse: &PulseOperation) -> std::result::Result<(), String> {
    let name = get_pulse_name(pulse);
    if matches!(
        pulse,
        PulseOperation::LoopOperation { .. } | PulseOperation::ConditionalOperation { .. }
    ) {
        return Err(format!(
            "is the {name} with 'operations', which is of a timed schedule: in a schedule it has \
             a 'body'"
        ));
    }
    if let PulseOperation::SteppedOperation { step, operation } = pulse {
        if let Some(fault) = get_stepped_fault(*step, operation) {
            return Err(format!("is the {name} that {fault}"));
        }
        return check_pulse(operation);
    }
    if let Some(field) = get_number_not_finite(pulse) {
        return Err(format!("is the {name} whose '{field}' is not a number"));
    }
    let duration = get_duration(pulse);
    if duration < 0.0 {
        return Err(format!(
            "is the {name} that lasts {duration} s; a duration is zero or more"
        ));
    }
    if let Some(fault) = get_window_fault(pulse) {
        return Err(format!("is the {name} that {fault}"));
    }
    let names = [
        ("port", get_port(pulse)),
        ("clock", get_clock(pulse)),
        ("acq_label", get_acq_label(pulse)),
    ];
    if let Some((field, _)) = names.iter().find(|(_, value)| *value == Some("")) {
        return Err(format!("is the {name} with an empty '{field}'"));
    }
    if let PulseOperation::NumericalPulse {
        samples, t_samples, ..
    } = pulse
        && samples.len() != t_samples.len()
    {
        return Err(format!(
            "is the {name} with {} samples and {} times; each sample has a time",
            samples.len(),
            t_samples.len()
        ));
    }
    Ok(())
}

/// The name of a pulse-level operation, as it is written in a schedule.
fn get_pulse_name(pulse: &PulseOperation) -> String {
    serde_json::to_value(pulse)
        .ok()
        .and_then(|value| value.get("name")?.as_str().map(str::to_owned))
        .unwrap_or_else(|| "pulse-level operation".to_owned())
}

impl From<GateOperation> for Operation {
    fn from(gate: GateOperation) -> Self {
        Self::Gate(gate)
    }
}

impl From<DeferredOperation> for Operation {
    fn from(operation: DeferredOperation) -> Self {
        Self::Deferred(operation)
    }
}

impl From<PulseOperation> for Operation {
    fn from(pulse: PulseOperation) -> Self {
        Self::Pulse(pulse)
    }
}

impl From<Schedule> for Operation {
    fn from(schedule: Schedule) -> Self {
        Self::Schedule(Box::new(schedule))
    }
}

impl From<LoopOperation> for Operation {
    fn from(operation: LoopOperation) -> Self {
        Self::Loop(operation)
    }
}

impl From<ConditionalOperation> for Operation {
    fn from(operation: ConditionalOperation) -> Self {
        Self::Conditional(operation)
    }
}

impl Serialize for Operation {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        match self {
            Self::Gate(gate) => gate.serialize(serializer),
            Self::Pulse(pulse) => pulse.serialize(serializer),
            Self::Deferred(operation) => operation.serialize(serializer),
            Self::Schedule(schedule) => {
                let mut map = serializer.serialize_map(Some(2))?;
                map.serialize_entry("name", NESTED_SCHEDULE)?;
                map.serialize_entry("schedule", schedule)?;
                map.end()
            }
            Self::Loop(operation) => {
                let mut map = serializer.serialize_map(None)?;
                map.serialize_entry("name", LOOP)?;
                map.serialize_entry("body", &operation.body)?;
                map.serialize_entry("repetitions", &operation.repetitions)?;
                if let Some(strategy) = &operation.strategy {
                    map.serialize_entry("strategy", strategy)?;
                }
                map.end()
            }
            Self::Conditional(operation) => {
                let mut map = serializer.serialize_map(None)?;
                map.serialize_entry("name", CONDITIONAL)?;
                map.serialize_entry("body", &operation.body)?;
                let label = &operation.feedback_trigger_label;
                map.serialize_entry("feedback_trigger_label", label)?;
                let others = &operation.other_feedback_trigger_labels;
                if !others.is_empty() {
                    map.serialize_entry("other_feedback_trigger_labels", others)?;
                }
                let operator = &operation.feedback_trigger_operator;
                if !operator.is_or() {
                    map.serialize_entry("feedback_trigger_operator", operator)?;
                }
                map.end()
            }
        }
    }
}

impl<'de> Deserialize<'de> for Operation {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let mut fields = Map::<String, Value>::deserialize(deserializer)?;
        let Some(name) = fields
            .get("name")
            .and_then(Value::as_str)
            .map(str::to_owned)
        else {
            return Err(D::Error::custom(
                "an operation has no 'name', or one that is not text",
            ));
        };
        let get_error = |error: serde_json::Error| D::Error::custom(format!("{name}: {error}"));
        if GATE_NAMES.contains(&name.as_str()) {
            return serde_json::from_value(Value::Object(fields))
                .map(Self::Gate)
                .map_err(get_error);
        }
        if DEFERRED_NAMES.contains(&name.as_str()) {
            return serde_json::from_value(Value::Object(fields))
                .map(Self::Deferred)
                .map_err(get_error);
        }
        if name == NESTED_SCHEDULE {
            fields.remove("name");
            let nested: NestedSchedule =
                serde_json::from_value(Value::Object(fields)).map_err(get_error)?;
            return Ok(Self::Schedule(Box::new(nested.schedule)));
        }
        if name == LOOP {
            fields.remove("name");
            // With times, it is the operation of a timed schedule.
            let hint = if fields.contains_key("operations") {
                "; in a schedule that is not timed, it has a 'body' and no 'operations' or \
                 'pass_duration'"
            } else {
                ""
            };
            return serde_json::from_value(Value::Object(fields))
                .map(Self::Loop)
                .map_err(|error| D::Error::custom(format!("{name}: {error}{hint}")));
        }
        if name == CONDITIONAL {
            fields.remove("name");
            // With times, it is the operation of a timed schedule.
            let hint = if fields.contains_key("operations") {
                "; in a schedule that is not timed, it has a 'body' and no 'operations' or \
                 'duration'"
            } else {
                ""
            };
            return serde_json::from_value(Value::Object(fields))
                .map(Self::Conditional)
                .map_err(|error| D::Error::custom(format!("{name}: {error}{hint}")));
        }
        serde_json::from_value(Value::Object(fields))
            .map(Self::Pulse)
            .map_err(|error| {
                // A field may be of an unknown variant too: only that of the name is no operation.
                if error
                    .to_string()
                    .starts_with(&format!("unknown variant `{name}`"))
                {
                    D::Error::custom(format!("there is no operation named '{name}'"))
                } else {
                    get_error(error)
                }
            })
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NestedSchedule {
    schedule: Schedule,
}

/// What a schedule is called in an error: by its name, if it has one.
fn get_schedule_name(name: &str) -> String {
    if name.is_empty() {
        "the schedule".to_owned()
    } else {
        format!("the schedule '{name}'")
    }
}

fn get_one() -> u32 {
    1
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde passes a reference"
)]
fn is_zero(value: &f64) -> bool {
    *value == 0.0
}
