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

//! The timed schedule: pulse-level operations, each with its absolute time.

use std::collections::BTreeMap;

use crate::error::{Error, ErrorKind, Result};
use serde::{Deserialize, Serialize};

use crate::schedule::pulse::{
    BASEBAND_CLOCK, DIGITAL_CLOCK, HARDWARE_BUFFER_TIME, PulseOperation, TriggerOperator,
    get_clock, get_duration, get_number_not_finite, get_window_fault,
};
use crate::schedule::stepped::{get_delay_step, get_pass_fault, get_stepped_fault, get_stretch};

/// Seconds two times may differ by and be the same: far less than the nanosecond of a grid.
const TIME_TOLERANCE: f64 = 1e-12;
const NANOSECOND: f64 = 1e-9;

/// What to play and acquire, and when. It names no instrument.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimedSchedule {
    #[serde(default)]
    pub name: String,
    /// How many times the whole schedule is run.
    #[serde(default = "get_one")]
    pub repetitions: u32,
    /// The frequency, in hertz, of each clock an operation is on.
    #[serde(default)]
    pub clocks: BTreeMap<String, f64>,
    pub operations: Vec<TimedOperation>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimedOperation {
    /// Seconds from the start of a repetition.
    pub time: f64,
    #[serde(flatten)]
    pub operation: PulseOperation,
}

impl TimedSchedule {
    /// Every operation that is not made of others: those of a `ConditionalOperation`, and
    /// those of the first pass of a `LoopOperation`, in its place, in the order the schedule
    /// has them.
    pub fn get_leaf_operations(&self) -> Vec<&TimedOperation> {
        let mut leaves = Vec::with_capacity(self.operations.len());
        add_leaves(&self.operations, &mut leaves);
        leaves
    }

    /// Reads a schedule and checks that it can be compiled: see [`check_timed_schedule`].
    pub fn from_json(text: &str) -> Result<Self> {
        let schedule: Self = serde_json::from_str(text).map_err(|error| get_read_error(&error))?;
        check_timed_schedule(&schedule)?;
        Ok(schedule)
    }
}

/// Fails with `InvalidInput` unless every time and duration is a number that is not negative,
/// there is at least one repetition, and every clock in use has a frequency.
pub fn check_timed_schedule(schedule: &TimedSchedule) -> Result<()> {
    if schedule.repetitions == 0 {
        return Err(get_error(
            "a schedule is run at least once; 'repetitions' is 0",
        ));
    }
    for (index, timed) in schedule.operations.iter().enumerate() {
        check_operation_tree(schedule, timed, &format!("operation {index}"), false)?;
    }
    Ok(())
}

/// Adds the operations that are not made of others. `'a`: they are borrowed from the
/// schedule, not copied.
fn add_leaves<'a>(operations: &'a [TimedOperation], leaves: &mut Vec<&'a TimedOperation>) {
    for timed in operations {
        match &timed.operation {
            PulseOperation::ConditionalOperation { operations, .. }
            | PulseOperation::LoopOperation { operations, .. } => add_leaves(operations, leaves),
            _ => leaves.push(timed),
        }
    }
}

/// Checks an operation and, if it is made of others, each of those.
fn check_operation_tree(
    schedule: &TimedSchedule,
    timed: &TimedOperation,
    name: &str,
    is_in_conditional: bool,
) -> Result<()> {
    match &timed.operation {
        PulseOperation::ConditionalOperation {
            feedback_trigger_label,
            other_feedback_trigger_labels,
            feedback_trigger_operator,
            duration,
            operations,
        } => {
            if is_in_conditional {
                return Err(get_nested_unsupported(
                    name,
                    "ConditionalOperation",
                    "ConditionalOperation",
                    "",
                ));
            }
            check_operation(schedule, timed, name)?;
            check_trigger_labels(
                name,
                feedback_trigger_label,
                other_feedback_trigger_labels,
                *feedback_trigger_operator,
            )?;
            check_conditional_body(schedule, timed, name, *duration, operations)
        }
        PulseOperation::LoopOperation {
            repetitions,
            pass_duration,
            operations,
        } => {
            if is_in_conditional {
                return Err(get_nested_unsupported(
                    name,
                    "LoopOperation",
                    "ConditionalOperation",
                    "; a loop that is written out can be in one",
                ));
            }
            check_operation(schedule, timed, name)?;
            check_loop_length(name, *repetitions, *pass_duration, operations)?;
            check_loop_body(
                schedule,
                timed,
                name,
                *repetitions,
                *pass_duration,
                operations,
            )
        }
        PulseOperation::SteppedOperation { .. } => Err(get_error(&format!(
            "{name} is a SteppedOperation that is in no LoopOperation: what it steps with \
             is the pass of the loop it is directly in"
        ))),
        _ => check_operation(schedule, timed, name),
    }
}

fn get_nested_unsupported(name: &str, what: &str, within: &str, hint: &str) -> Error {
    Error::new(
        ErrorKind::Unsupported,
        format!("{name} is a {what} in a {within}, which is not implemented{hint}"),
    )
}

/// Checks the labels a `ConditionalOperation` waits for, and how many its operator takes.
fn check_trigger_labels(
    name: &str,
    feedback_trigger_label: &String,
    other_feedback_trigger_labels: &[String],
    operator: TriggerOperator,
) -> Result<()> {
    if feedback_trigger_label.is_empty() {
        return Err(get_error(&format!(
            "{name} is a ConditionalOperation with no 'feedback_trigger_label'"
        )));
    }
    let mut labels: Vec<&String> = vec![feedback_trigger_label];
    labels.extend(other_feedback_trigger_labels);
    if labels.iter().any(|label| label.is_empty()) {
        return Err(get_error(&format!(
            "{name} is a ConditionalOperation with an empty label among its \
             'other_feedback_trigger_labels'"
        )));
    }
    for (index, label) in labels.iter().enumerate() {
        if labels[..index].contains(label) {
            return Err(get_error(&format!(
                "{name} is a ConditionalOperation with the label '{label}' twice"
            )));
        }
    }
    let is_of_two = matches!(operator, TriggerOperator::Xor | TriggerOperator::Xnor);
    if is_of_two && labels.len() != 2 {
        let count = match labels.len() {
            1 => "one label".to_owned(),
            count => format!("{count} labels"),
        };
        return Err(get_error(&format!(
            "{name} is a ConditionalOperation with the operator 'xor' or 'xnor' and {count} \
             in all; either is on two labels"
        )));
    }
    Ok(())
}

/// Checks what a `ConditionalOperation` plays, each operation and when it is.
fn check_conditional_body(
    schedule: &TimedSchedule,
    timed: &TimedOperation,
    name: &str,
    duration: f64,
    operations: &[TimedOperation],
) -> Result<()> {
    if operations.is_empty() {
        return Err(get_error(&format!(
            "{name} is a ConditionalOperation with no operations"
        )));
    }
    // What is played ends before the time the hardware needs.
    let end = timed.time + duration - HARDWARE_BUFFER_TIME;
    for (inner_index, inner) in operations.iter().enumerate() {
        let inner_name = format!("operation {inner_index} of {name}");
        check_operation_tree(schedule, inner, &inner_name, true)?;
        let inner_end = inner.time + get_duration(&inner.operation);
        if inner.time < timed.time - TIME_TOLERANCE || inner_end > end + TIME_TOLERANCE {
            return Err(get_error(&format!(
                "{inner_name} is from {} s to {inner_end} s, and what a \
                 ConditionalOperation plays is within it but for its last \
                 {HARDWARE_BUFFER_TIME} s: from {} s to {end} s",
                inner.time, timed.time
            )));
        }
    }
    Ok(())
}

/// Checks that a loop is done, has something to do, and that its passes take long enough.
fn check_loop_length(
    name: &str,
    repetitions: u32,
    pass_duration: f64,
    operations: &[TimedOperation],
) -> Result<()> {
    if repetitions == 0 {
        return Err(get_error(&format!(
            "{name} is a LoopOperation that is done 0 times; a loop is done at least once"
        )));
    }
    if operations.is_empty() {
        return Err(get_error(&format!(
            "{name} is a LoopOperation with no operations"
        )));
    }
    if pass_duration < NANOSECOND - TIME_TOLERANCE {
        return Err(get_error(&format!(
            "a pass of {name}, a LoopOperation, lasts {pass_duration} s; an instrument \
             runs a loop whose passes take a nanosecond or more. A loop that is \
             written out pass after pass, as one of a schedule without the strategy \
             'realtime' is, may have passes that take no time"
        )));
    }
    let shortest = pass_duration + get_stretch(operations) * f64::from(repetitions - 1);
    if shortest < NANOSECOND - TIME_TOLERANCE {
        return Err(get_error(&format!(
            "the last pass of {name}, a LoopOperation, lasts {shortest} s; a pass \
             takes a nanosecond or more"
        )));
    }
    Ok(())
}

/// Checks what a loop repeats, each operation and when it is in the first pass.
fn check_loop_body(
    schedule: &TimedSchedule,
    timed: &TimedOperation,
    name: &str,
    repetitions: u32,
    pass_duration: f64,
    operations: &[TimedOperation],
) -> Result<()> {
    let end = timed.time + pass_duration;
    for (inner_index, inner) in operations.iter().enumerate() {
        let inner_name = format!("operation {inner_index} of {name}");
        if let PulseOperation::SteppedOperation { step, operation } = &inner.operation {
            check_stepped(schedule, inner, *step, operation, repetitions, &inner_name)?;
            if get_delay_step(&inner.operation).is_some() {
                check_delay_is_alone(operations, inner_index, &inner_name)?;
            }
        } else {
            // A loop is in no conditional, so neither is what it repeats.
            check_operation_tree(schedule, inner, &inner_name, false)?;
        }
        let inner_end = inner.time + get_duration(&inner.operation);
        if inner.time < timed.time - TIME_TOLERANCE || inner_end > end + TIME_TOLERANCE {
            return Err(get_error(&format!(
                "{inner_name} is from {} s to {inner_end} s, and what a LoopOperation \
                 repeats is within its first pass: from {} s to {end} s",
                inner.time, timed.time
            )));
        }
    }
    Ok(())
}

/// Checks an operation of a loop of which a parameter steps, in the first and the last pass.
fn check_stepped(
    schedule: &TimedSchedule,
    timed: &TimedOperation,
    step: f64,
    operation: &PulseOperation,
    repetitions: u32,
    name: &str,
) -> Result<()> {
    if let Some(fault) = get_stepped_fault(step, operation) {
        return Err(get_error(&format!(
            "{name} is a SteppedOperation that {fault}"
        )));
    }
    check_operation(schedule, timed, name)?;
    for pass in [0, repetitions.saturating_sub(1)] {
        if let Some(fault) = get_pass_fault(&timed.operation, pass) {
            return Err(get_error(&format!("{name} {fault}")));
        }
    }
    Ok(())
}

/// Checks that nothing is done during a delay that steps: what is after it moves with it.
fn check_delay_is_alone(
    operations: &[TimedOperation],
    delay_index: usize,
    name: &str,
) -> Result<()> {
    let Some(delay) = operations.get(delay_index) else {
        return Ok(());
    };
    let end = delay.time + get_duration(&delay.operation);
    for (index, other) in operations.iter().enumerate() {
        if index == delay_index {
            continue;
        }
        let is_before = other.time + get_duration(&other.operation) <= delay.time + TIME_TOLERANCE;
        let is_after = other.time >= end - TIME_TOLERANCE;
        if !is_before && !is_after {
            return Err(get_error(&format!(
                "{name} is a delay that steps, and operation {index} of its loop is done during \
                 it; nothing is, as what is after the delay moves with it"
            )));
        }
    }
    Ok(())
}

/// Checks one operation, whatever it is in.
fn check_operation(schedule: &TimedSchedule, timed: &TimedOperation, name: &str) -> Result<()> {
    let duration = get_duration(&timed.operation);
    if !timed.time.is_finite() || timed.time < 0.0 {
        return Err(get_error(&format!(
            "{name} is at {} s; a time is a number, zero or more",
            timed.time
        )));
    }
    if !duration.is_finite() || duration < 0.0 {
        return Err(get_error(&format!(
            "{name} lasts {duration} s; a duration is a number, zero or more"
        )));
    }
    if matches!(timed.operation, PulseOperation::SetClockPhase { .. }) {
        return Err(get_error(&format!(
            "{name} is a SetClockPhase, which a schedule has before it is compiled for a \
             device: a timed schedule has the ShiftClockPhase it comes to"
        )));
    }
    if let Some(field) = get_number_not_finite(&timed.operation) {
        return Err(get_error(&format!(
            "'{field}' of {name} is not a finite number"
        )));
    }
    if let Some(fault) = get_window_fault(&timed.operation) {
        return Err(get_error(&format!("{name} {fault}")));
    }
    if let Some(clock) = get_clock(&timed.operation)
        && clock != BASEBAND_CLOCK
        && clock != DIGITAL_CLOCK
        && !schedule.clocks.contains_key(clock)
    {
        return Err(get_error(&format!(
            "{name} is on the clock '{clock}', which has no frequency in 'clocks'"
        )));
    }
    Ok(())
}

fn get_error(message: &str) -> Error {
    Error::new(
        ErrorKind::InvalidInput,
        format!("the timed schedule is not valid: {message}"),
    )
}

/// The error of a text that is not a timed schedule, with a hint if it has no times.
fn get_read_error(error: &serde_json::Error) -> Error {
    let error = error.to_string();
    // What a schedule of gates and pulses without times fails with.
    let hint = if error.contains("missing field `time`") {
        "; a schedule whose operations have no 'time' is compiled to a timed schedule with a \
         device configuration first"
    } else {
        ""
    };
    Error::new(
        ErrorKind::InvalidInput,
        format!("the timed schedule cannot be read: {error}{hint}"),
    )
}

fn get_one() -> u32 {
    1
}

#[cfg(test)]
mod tests {
    use num_complex::Complex64;

    use super::*;
    use crate::schedule::pulse::Interpolation;

    const JSON: &str = r#"{
        "name": "readout",
        "repetitions": 1024,
        "clocks": {"q0.01": 5.1e9, "q0.ro": 7.2e9},
        "operations": [
            {"time": 0, "name": "IdlePulse", "duration": 200e-6},
            {"time": 200e-6, "name": "DRAGPulse", "amplitude": 0.5, "beta": 1e-10, "phase": 90,
             "duration": 20e-9, "port": "q0:mw", "clock": "q0.01"},
            {"time": 200.02e-6, "name": "SquarePulse", "amplitude": [0.25, 0.1], "duration": 300e-9,
             "port": "q0:res", "clock": "q0.ro"},
            {"time": 200.02e-6, "name": "NumericalPulse", "samples": [0.1, [0.2, -0.2]],
             "t_samples": [0, 1e-9], "port": "q0:fl"},
            {"time": 200.12e-6, "name": "IQIntegration", "port": "q0:res", "clock": "q0.ro",
             "duration": 300e-9, "acq_label": "m0"}
        ]
    }"#;

    /// A schedule with a conditional that has these fields.
    fn get_conditional_schedule(fields: &str) -> Result<TimedSchedule> {
        TimedSchedule::from_json(&format!(
            r#"{{"name": "feedback", "repetitions": 1, "clocks": {{"q0.01": 5.1e9, "q0.ro": 7.2e9}},
                "operations": [
                    {{"time": 0, "name": "ThresholdedIQIntegration", "port": "q0:res", "clock": "q0.ro",
                      "duration": 300e-9, "acq_label": "m0", "feedback_trigger_label": "q0"}},
                    {{"time": 700e-9, "name": "ConditionalOperation", {fields}}}]}}"#
        ))
    }

    const PLAYED: &str = r#"{"time": 700e-9, "name": "SquarePulse", "amplitude": 0.25,
        "duration": 20e-9, "port": "q0:mw", "clock": "q0.01"}"#;

    #[test]
    fn a_conditional_has_what_it_plays_at_times_from_the_start_of_the_schedule() {
        let fields = format!(
            r#""feedback_trigger_label": "q0", "duration": 24e-9, "operations": [{PLAYED}]"#
        );

        let schedule = get_conditional_schedule(&fields).unwrap();

        let leaves = schedule.get_leaf_operations();
        assert_eq!(leaves.len(), 2);
        assert_eq!(leaves[1].time, 700e-9);
        assert_eq!(
            crate::schedule::get_feedback_trigger_label(&leaves[0].operation),
            Some("q0")
        );
        let json = serde_json::to_string(&schedule).unwrap();
        assert_eq!(TimedSchedule::from_json(&json).unwrap(), schedule);
    }

    fn get_loop_schedule(fields: &str) -> Result<TimedSchedule> {
        TimedSchedule::from_json(&format!(
            r#"{{"name": "looped", "repetitions": 1, "clocks": {{"q0.01": 5.1e9}},
                "operations": [{{"time": 700e-9, "name": "LoopOperation", {fields}}}]}}"#
        ))
    }

    #[test]
    fn a_loop_has_what_its_first_pass_does() {
        let inner = format!(
            r#"{{"time": 720e-9, "name": "LoopOperation", "repetitions": 2, "pass_duration": 40e-9,
                "operations": [{}]}}"#,
            PLAYED.replace("700e-9", "720e-9")
        );
        let fields = format!(
            r#""repetitions": 3, "pass_duration": 100e-9, "operations": [{PLAYED}, {inner}]"#
        );

        let schedule = get_loop_schedule(&fields).unwrap();

        let leaves = schedule.get_leaf_operations();
        assert_eq!(leaves.len(), 2);
        assert_eq!((leaves[0].time, leaves[1].time), (700e-9, 720e-9));
        // It lasts as long as all its passes.
        let duration = get_duration(&schedule.operations[0].operation);
        assert!((duration - 300e-9).abs() < 1e-15, "{duration}");
    }

    #[test]
    fn a_loop_may_have_a_conditional() {
        let fields = format!(
            r#""repetitions": 3, "pass_duration": 100e-9, "operations": [
                {{"time": 700e-9, "name": "ConditionalOperation", "feedback_trigger_label": "q0",
                  "duration": 24e-9, "operations": [{PLAYED}]}}]"#
        );

        let schedule = get_loop_schedule(&fields).unwrap();

        let leaves = schedule.get_leaf_operations();
        assert_eq!(leaves.len(), 1);
        assert_eq!(leaves[0].time, 700e-9);
    }

    #[test]
    fn a_loop_that_cannot_be_is_refused() {
        let get_fields = |repetitions: u32, pass: &str, operations: &str| {
            format!(
                r#""repetitions": {repetitions}, "pass_duration": {pass}, "operations": [{operations}]"#
            )
        };
        let conditional = format!(
            r#"{{"time": 700e-9, "name": "ConditionalOperation", "feedback_trigger_label": "q0",
                "duration": 24e-9, "operations": [{PLAYED}]}}"#
        );
        let looped = format!(
            r#"{{"time": 700e-9, "name": "LoopOperation", {}}}"#,
            get_fields(2, "10e-9", PLAYED)
        );
        let cases = [
            (get_fields(0, "100e-9", PLAYED), "done 0 times"),
            (
                get_fields(2, "100e-9", ""),
                "a LoopOperation with no operations",
            ),
            (
                get_fields(2, "0", PLAYED),
                "a pass of operation 0, a LoopOperation, lasts 0 s",
            ),
            (get_fields(2, "-1e-7", PLAYED), "lasts -0.0000002 s"),
            (
                get_fields(2, "10e-9", PLAYED),
                "operation 0 of operation 0 is from 0.0000007 s to 0.00000072 s, and what a \
                 LoopOperation repeats is within its first pass",
            ),
            (
                get_fields(2, "100e-9", &PLAYED.replace("700e-9", "600e-9")),
                "within its first pass",
            ),
            (
                get_fields(2, "100e-9", &conditional.replace(PLAYED, &looped)),
                "operation 0 of operation 0 of operation 0 is a LoopOperation in a \
                 ConditionalOperation, which is not implemented",
            ),
            (
                r#""repetitions": 2, "operations": []"#.to_owned(),
                "missing field `pass_duration`",
            ),
        ];

        for (fields, part) in cases {
            let error = get_loop_schedule(&fields).unwrap_err();

            assert!(error.message.contains(part), "no {part:?} in: {error}");
        }
    }

    #[test]
    fn a_conditional_that_cannot_be_is_refused() {
        let late = PLAYED.replace("700e-9", "704e-9");
        let early = PLAYED.replace("700e-9", "696e-9");
        let unknown = PLAYED.replace("q0.01", "q0.12");
        let nested = format!(
            r#"{{"time": 700e-9, "name": "ConditionalOperation", "feedback_trigger_label": "q0",
                "duration": 24e-9, "operations": [{PLAYED}]}}"#
        );
        let cases = [
            (
                format!(
                    r#""feedback_trigger_label": "", "duration": 24e-9, "operations": [{PLAYED}]"#
                ),
                ErrorKind::InvalidInput,
                "operation 1 is a ConditionalOperation with no 'feedback_trigger_label'",
            ),
            (
                r#""feedback_trigger_label": "q0", "duration": 24e-9, "operations": []"#.to_owned(),
                ErrorKind::InvalidInput,
                "operation 1 is a ConditionalOperation with no operations",
            ),
            // The last 4 ns are the hardware's.
            (
                format!(
                    r#""feedback_trigger_label": "q0", "duration": 24e-9, "operations": [{late}]"#
                ),
                ErrorKind::InvalidInput,
                "operation 0 of operation 1 is from",
            ),
            (
                format!(
                    r#""feedback_trigger_label": "q0", "duration": 24e-9, "operations": [{early}]"#
                ),
                ErrorKind::InvalidInput,
                "operation 0 of operation 1 is from",
            ),
            (
                format!(
                    r#""feedback_trigger_label": "q0", "duration": 24e-9, "operations": [{unknown}]"#
                ),
                ErrorKind::InvalidInput,
                "operation 0 of operation 1 is on the clock 'q0.12'",
            ),
            (
                format!(
                    r#""feedback_trigger_label": "q0", "duration": -1, "operations": [{PLAYED}]"#
                ),
                ErrorKind::InvalidInput,
                "operation 1 lasts",
            ),
            (
                format!(
                    r#""feedback_trigger_label": "q0", "duration": 28e-9, "operations": [{nested}]"#
                ),
                ErrorKind::Unsupported,
                "operation 0 of operation 1 is a ConditionalOperation in a ConditionalOperation",
            ),
        ];
        for (fields, kind, part) in cases {
            let error = get_conditional_schedule(&fields).unwrap_err();
            assert_eq!(error.kind, kind, "{error}");
            assert!(error.message.contains(part), "no '{part}' in: {error}");
        }
    }

    #[test]
    fn a_schedule_is_read_from_json() {
        let schedule = TimedSchedule::from_json(JSON).unwrap();

        assert_eq!(schedule.repetitions, 1024);
        assert_eq!(schedule.clocks["q0.ro"], 7.2e9);
        assert_eq!(schedule.operations.len(), 5);
        assert_eq!(schedule.operations[1].time, 200e-6);
        assert_eq!(
            schedule.operations[1].operation,
            PulseOperation::DragPulse {
                amplitude: 0.5,
                beta: 1e-10,
                duration: 20e-9,
                port: "q0:mw".to_owned(),
                clock: "q0.01".to_owned(),
                sigma: None,
                phase: 90.0,
            }
        );
        let PulseOperation::SquarePulse { amplitude, .. } = &schedule.operations[2].operation
        else {
            panic!("operation 2 should be a square pulse");
        };
        assert_eq!(*amplitude, Complex64::new(0.25, 0.1));
        assert_eq!(
            schedule.operations[3].operation,
            PulseOperation::NumericalPulse {
                samples: vec![Complex64::new(0.1, 0.0), Complex64::new(0.2, -0.2)],
                t_samples: vec![0.0, 1e-9],
                port: "q0:fl".to_owned(),
                clock: BASEBAND_CLOCK.to_owned(),
                amplitude: Complex64::new(1.0, 0.0),
                interpolation: Interpolation::Linear,
                phase: 0.0,
            }
        );
    }

    #[test]
    fn a_schedule_survives_a_round_trip_through_json() {
        let schedule = TimedSchedule::from_json(JSON).unwrap();

        let json = serde_json::to_string(&schedule).unwrap();

        assert_eq!(TimedSchedule::from_json(&json).unwrap(), schedule);
    }

    #[test]
    fn an_operation_that_does_not_exist_is_invalid_input() {
        let json = JSON.replace("IdlePulse", "IdelPulse");

        let error = TimedSchedule::from_json(&json).unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput);
        assert!(error.message.contains("IdelPulse"), "{}", error.message);
    }

    #[test]
    fn a_field_an_operation_does_not_have_is_invalid_input() {
        let json = JSON.replace("\"beta\": 1e-10,", "\"beta\": 1e-10, \"betta\": 1,");

        assert_eq!(
            TimedSchedule::from_json(&json).unwrap_err().kind,
            ErrorKind::InvalidInput
        );
    }

    #[test]
    fn a_clock_without_a_frequency_is_invalid_input() {
        let json = JSON.replace("\"q0.ro\": 7.2e9", "\"q1.ro\": 7.2e9");

        let error = TimedSchedule::from_json(&json).unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput);
        assert!(error.message.contains("q0.ro"), "{}", error.message);
    }

    #[test]
    fn a_negative_time_or_no_repetitions_is_invalid_input() {
        for (from, to) in [("\"time\": 0,", "\"time\": -1e-9,"), ("1024", "0")] {
            assert_eq!(
                TimedSchedule::from_json(&JSON.replace(from, to))
                    .unwrap_err()
                    .kind,
                ErrorKind::InvalidInput
            );
        }
    }
}
