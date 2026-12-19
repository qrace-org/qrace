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

//! The timed schedule: pulse-level operations, each with its absolute time.

use std::collections::BTreeMap;

use rfqontrol_error::{Error, ErrorKind, Result};
use serde::{Deserialize, Serialize};

use crate::pulse::{
    BASEBAND_CLOCK, DIGITAL_CLOCK, HARDWARE_BUFFER_TIME, PulseOperation, get_clock, get_duration,
    get_number_not_finite, get_window_fault,
};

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

/// Seconds two times may differ by and be the same: far less than the nanosecond of a grid.
const TIME_TOLERANCE: f64 = 1e-12;

impl TimedSchedule {
    /// Every operation that is not made of others: those of a `ConditionalOperation` in
    /// its place, in the order the schedule has them.
    pub fn get_leaf_operations(&self) -> Vec<&TimedOperation> {
        let mut leaves = Vec::with_capacity(self.operations.len());
        for timed in &self.operations {
            match &timed.operation {
                PulseOperation::ConditionalOperation { operations, .. } => {
                    leaves.extend(operations);
                }
                _ => leaves.push(timed),
            }
        }
        leaves
    }

    /// Reads a schedule and checks that it can be compiled: see [`check_timed_schedule`].
    pub fn from_json(text: &str) -> Result<Self> {
        let schedule: Self = serde_json::from_str(text).map_err(|error| {
            let error = error.to_string();
            // What a schedule of gates and pulses without times fails with.
            let hint = if error.contains("missing field `time`") {
                "; a schedule whose operations have no 'time' is compiled to a timed schedule \
                 with a device configuration first"
            } else {
                ""
            };
            Error::new(
                ErrorKind::InvalidInput,
                format!("the timed schedule cannot be read: {error}{hint}"),
            )
        })?;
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
        let name = format!("operation {index}");
        check_operation(schedule, timed, &name)?;
        let PulseOperation::ConditionalOperation {
            feedback_trigger_label,
            duration,
            operations,
        } = &timed.operation
        else {
            continue;
        };
        if feedback_trigger_label.is_empty() {
            return Err(get_error(&format!(
                "{name} is a ConditionalOperation with no 'feedback_trigger_label'"
            )));
        }
        if operations.is_empty() {
            return Err(get_error(&format!(
                "{name} is a ConditionalOperation with no operations"
            )));
        }
        // What is played ends before the time the hardware needs.
        let end = timed.time + duration - HARDWARE_BUFFER_TIME;
        for (inner_index, inner) in operations.iter().enumerate() {
            let inner_name = format!("operation {inner_index} of {name}");
            if matches!(inner.operation, PulseOperation::ConditionalOperation { .. }) {
                return Err(Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "{inner_name} is a ConditionalOperation in a ConditionalOperation, \
                         which is not implemented"
                    ),
                ));
            }
            check_operation(schedule, inner, &inner_name)?;
            let inner_end = inner.time + get_duration(&inner.operation);
            if inner.time < timed.time - TIME_TOLERANCE || inner_end > end + TIME_TOLERANCE {
                return Err(get_error(&format!(
                    "{inner_name} is from {} s to {inner_end} s, and what a ConditionalOperation \
                     plays is within it but for its last {HARDWARE_BUFFER_TIME} s: from {} s to \
                     {end} s",
                    inner.time, timed.time
                )));
            }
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

fn get_one() -> u32 {
    1
}

#[cfg(test)]
mod tests {
    use num_complex::Complex64;

    use super::*;
    use crate::pulse::Interpolation;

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
            crate::get_feedback_trigger_label(&leaves[0].operation),
            Some("q0")
        );
        let json = serde_json::to_string(&schedule).unwrap();
        assert_eq!(TimedSchedule::from_json(&json).unwrap(), schedule);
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
