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

//! Tests of how long converting takes: it is bounded, whatever a program nests or loops
//! over.

use std::time::{Duration, Instant};

use qrace_control_error::{Detail, Error, ErrorKind};
use qrace_control_qasm::parse;
use qrace_control_schedule::{ConversionOptions, Schedule, convert_to_schedule_with};

const MAX_WORK: u64 = 10_000_000;

/// Far more than a release build takes, and what a debug build does on a slow machine.
const TIME: Duration = Duration::from_secs(if cfg!(debug_assertions) { 30 } else { 1 });

fn convert_with(program: &str, options: &ConversionOptions) -> Result<Schedule, Error> {
    let tree = parse(program).unwrap_or_else(|error| panic!("{program}: {error}"));
    let start = Instant::now();
    let converted = convert_to_schedule_with(&tree, options);
    let taken = start.elapsed();
    assert!(taken < TIME, "{program}: {taken:?}");
    converted
}

fn convert(program: &str) -> Result<Schedule, Error> {
    convert_with(program, &ConversionOptions::default())
}

fn get_refusal(program: &str) -> Error {
    match convert(program) {
        Ok(_) => panic!("{program}: converted"),
        Err(error) => error,
    }
}

/// `count` boxes inside one another, each with what `get_start` gives of its number.
fn get_boxes(count: usize, get_start: impl Fn(usize) -> String) -> String {
    let open: String = (0..count).map(get_start).collect();
    format!("qubit q; {open}delay[1ns] q; {}", "}".repeat(count))
}

#[test]
fn boxes_with_nothing_to_solve_are_converted_once() {
    // A stretch elsewhere in the program does not make them be converted twice.
    let boxes = get_boxes(31, |_| "box { ".to_owned());
    convert(&format!("{boxes} stretch s; delay[s] q;")).unwrap();
    // Nor do delays of a length that is known.
    let boxes = get_boxes(31, |_| "box { delay[0ns] q; ".to_owned());
    convert(&format!("stretch s; {boxes}")).unwrap();
}

#[test]
fn boxes_that_solve_stretches_are_inside_one_another_only_so_deep() {
    let get_start = |index: usize| {
        let length = 4000 - 100 * index;
        format!("stretch s{index}; box[{length}ns] {{ delay[s{index}] q; ")
    };
    convert(&get_boxes(3, get_start)).unwrap();
    for count in [4, 31] {
        let error = get_refusal(&get_boxes(count, get_start));
        assert_eq!(error.kind, ErrorKind::Unsupported, "{error}");
        assert_eq!(error.detail.as_deref(), Some(&Detail::TooDeep { max: 3 }));
    }
}

#[test]
fn a_loop_of_boxes_with_stretches_takes_time_in_step_with_its_passes() {
    let program = "qubit q; stretch s; for int i in [0:19999] { box[100ns] { delay[s] q; } }";
    let tree = parse(program).unwrap();
    let start = Instant::now();
    convert_to_schedule_with(&tree, &ConversionOptions::default()).unwrap();
    let taken = start.elapsed();
    assert!(taken < TIME, "{taken:?}");
}

#[test]
fn loops_that_write_nothing_are_bounded() {
    convert("for int i in [0:999999] { }").unwrap();
    for program in [
        "for int i in [0:1000000000] { }",
        "for int i in [0:999999] { for int j in [0:999999] { } }",
        "int n = 0; while (n < 100000000) { n += 1; }",
    ] {
        let error = get_refusal(program);
        assert_eq!(error.kind, ErrorKind::InvalidInput, "{program}: {error}");
    }
}

#[test]
fn a_program_that_takes_too_many_steps_is_refused() {
    for program in [
        // Each inner loop makes its list, and leaves off at once.
        "for int i in [0:999999] { for int j in [0:999999] { break; } }",
        "for int i in [0:999999] { stretch a; }",
    ] {
        let error = get_refusal(program);
        assert_eq!(error.kind, ErrorKind::Unsupported, "{program}: {error}");
        let detail = Detail::TooMuchWork { max: MAX_WORK };
        assert_eq!(error.detail.as_deref(), Some(&detail), "{program}");
    }
}

#[test]
fn the_operations_in_boxes_count_as_they_are_written() {
    let mut options = ConversionOptions::default();
    options.max_operations = Some(100);
    let program = "qubit q; for int i in [0:999999] { box { box[1us] { x q; } } }";
    let tree = parse(program).unwrap();
    let start = Instant::now();
    let error = convert_to_schedule_with(&tree, &options).unwrap_err();
    assert!(start.elapsed() < TIME);
    assert_eq!(
        error.detail.as_deref(),
        Some(&Detail::TooManyOperations { max: 100 })
    );
    // What is refused as it is written is where it is in the program.
    assert!(error.to_string().contains("line 1"), "{error}");
}
