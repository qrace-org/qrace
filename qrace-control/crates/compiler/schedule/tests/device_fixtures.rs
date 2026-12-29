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

//! Compares the timed schedule qrace-control compiles a schedule to with what qblox-scheduler's
//! device passes made of the same schedule and device configuration.
//!
//! The fixtures are written by `tests/reference/device_compile_fixtures.py` from the scenarios
//! in `tests/reference/gate_scenarios`.

use std::fs;
use std::path::PathBuf;

use qrace_control_error::ErrorKind;
use qrace_control_schedule::{QuantumDevice, Schedule, TimedSchedule, compile_to_device};
use serde_json::Value;

const FEWEST_COMPILED: usize = 31;
const FEWEST_REFUSED: usize = 15;

fn get_fixtures() -> Vec<(String, Value)> {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut fixtures: Vec<(String, Value)> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .map(|path| {
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            let fixture = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
            (name, fixture)
        })
        .collect();
    fixtures.sort_by(|first, second| first.0.cmp(&second.0));
    fixtures
}

fn compile(fixture: &Value) -> qrace_control_error::Result<TimedSchedule> {
    let schedule = Schedule::from_json(&fixture["schedule"].to_string())?;
    let device = QuantumDevice::from_json(&fixture["device"].to_string())?;
    compile_to_device(&schedule, &device)
}

#[test]
fn timed_schedules_are_those_of_the_reference() {
    let mut compared = 0;
    for (name, fixture) in get_fixtures() {
        let Some(expected) = fixture.get("timed_schedule") else {
            continue;
        };
        let expected = TimedSchedule::from_json(&expected.to_string())
            .unwrap_or_else(|error| panic!("{name}: the fixture cannot be read: {error}"));

        let timed = compile(&fixture).unwrap_or_else(|error| panic!("{name}: {error}"));

        assert_eq!(timed.name, expected.name, "{name}");
        assert_eq!(timed.repetitions, expected.repetitions, "{name}");
        assert_eq!(timed.clocks, expected.clocks, "{name}");
        assert_eq!(
            timed.operations.len(),
            expected.operations.len(),
            "{name}: {:#?}",
            timed.operations
        );
        for (index, (ours, theirs)) in timed
            .operations
            .iter()
            .zip(&expected.operations)
            .enumerate()
        {
            // Times and values are equal to the last bit: the arithmetic is the reference's.
            assert_eq!(ours, theirs, "{name}: operation {index}");
        }
        compared += 1;
    }
    assert!(compared >= FEWEST_COMPILED, "only {compared} were compared");
}

#[test]
fn what_the_reference_refuses_is_refused() {
    let mut refused = 0;
    for (name, fixture) in get_fixtures() {
        if fixture.get("error").is_none() {
            continue;
        }

        let error = compile(&fixture).expect_err(&name);

        assert!(
            matches!(error.kind, ErrorKind::InvalidInput | ErrorKind::Unsupported),
            "{name}: {error}"
        );
        refused += 1;
    }
    assert!(refused >= FEWEST_REFUSED, "only {refused} were refused");
}
