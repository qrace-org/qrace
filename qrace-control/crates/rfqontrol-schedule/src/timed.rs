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
    BASEBAND_CLOCK, DIGITAL_CLOCK, PulseOperation, get_clock, get_duration, get_number_not_finite,
    get_window_fault,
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

impl TimedSchedule {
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
        let duration = get_duration(&timed.operation);
        if !timed.time.is_finite() || timed.time < 0.0 {
            return Err(get_error(&format!(
                "operation {index} is at {} s; a time is a number, zero or more",
                timed.time
            )));
        }
        if !duration.is_finite() || duration < 0.0 {
            return Err(get_error(&format!(
                "operation {index} lasts {duration} s; a duration is a number, zero or more"
            )));
        }
        if matches!(timed.operation, PulseOperation::SetClockPhase { .. }) {
            return Err(get_error(&format!(
                "operation {index} is a SetClockPhase, which a schedule has before it is \
                 compiled for a device: a timed schedule has the ShiftClockPhase it comes to"
            )));
        }
        if let Some(name) = get_number_not_finite(&timed.operation) {
            return Err(get_error(&format!(
                "'{name}' of operation {index} is not a finite number"
            )));
        }
        if let Some(fault) = get_window_fault(&timed.operation) {
            return Err(get_error(&format!("operation {index} {fault}")));
        }
        if let Some(clock) = get_clock(&timed.operation)
            && clock != BASEBAND_CLOCK
            && clock != DIGITAL_CLOCK
            && !schedule.clocks.contains_key(clock)
        {
            return Err(get_error(&format!(
                "operation {index} is on the clock '{clock}', which has no frequency in 'clocks'"
            )));
        }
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
