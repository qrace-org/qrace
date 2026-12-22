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

use crate::gate::{GATE_NAMES, GateOperation};
use crate::pulse::{PulseOperation, TriggerOperator};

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
    pub operations: Vec<Schedulable>,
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
    /// least once, and that its times, its length and its clocks' frequencies are numbers.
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
        if let Some((index, schedulable)) = (self.operations.iter().enumerate())
            .find(|(_, schedulable)| !schedulable.rel_time.is_finite())
        {
            return get_error(format!(
                "operation {index} starts {} s after its reference; it must be a number",
                schedulable.rel_time
            ));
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
}

impl From<GateOperation> for Operation {
    fn from(gate: GateOperation) -> Self {
        Self::Gate(gate)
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
