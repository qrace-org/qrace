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

//! Tests of durations: a `box` and a gate of a given length, and the unit `dt`.

use rfqontrol_error::{Error, ErrorKind};
use rfqontrol_qasm::parse;
use rfqontrol_schedule::{
    ConversionOptions, GateOperation, QuantumDevice, QubitGate, Schedule, compile_to_device,
    convert_to_schedule, convert_to_schedule_with,
};
use serde_json::Value;

const ONE_QUBIT: &str = include_str!("../../../tests/reference/devices/one_qubit.json");
const TWO_QUBITS: &str = include_str!("../../../tests/reference/devices/two_qubits.json");

fn convert(program: &str) -> Schedule {
    let tree = parse(program).unwrap_or_else(|error| panic!("{program}: {error}"));
    convert_to_schedule(&tree).unwrap_or_else(|error| panic!("{program}: {error}"))
}

fn get_refusal(program: &str) -> Error {
    let tree = parse(program).unwrap_or_else(|error| panic!("{program}: {error}"));
    convert_to_schedule(&tree).expect_err(program)
}

/// When each operation of a program that is not idle starts on a device, in nanoseconds,
/// with its name and the port it is on.
fn get_times(program: &str, device: &str) -> Vec<String> {
    let device = QuantumDevice::from_json(device).unwrap();
    let timed = compile_to_device(&convert(program), &device)
        .unwrap_or_else(|error| panic!("{program}: {error}"));
    let timed = serde_json::to_value(timed).unwrap();
    let operations = timed["operations"].as_array().unwrap().iter();
    operations
        .filter(|operation| operation["name"] != "IdlePulse")
        .map(|operation| {
            let time = (operation["time"].as_f64().unwrap() * 1e9).round();
            let name = operation["name"].as_str().unwrap();
            let port = operation["port"].as_str().unwrap_or("");
            format!("{time} {name} {port}").trim_end().to_owned()
        })
        .collect()
}

#[test]
fn what_follows_a_box_waits_for_all_of_its_length() {
    // A gate on the qubit takes 40 ns.
    assert_eq!(
        get_times("qubit q; box[100ns] { x q; } y q;", ONE_QUBIT),
        ["0 DRAGPulse q0:mw", "100 DRAGPulse q0:mw"]
    );
    assert_eq!(
        get_times(
            "qubit q; box[100ns] { x q; delay[20ns] q; x q; } y q;",
            ONE_QUBIT
        ),
        [
            "0 DRAGPulse q0:mw",
            "60 DRAGPulse q0:mw",
            "100 DRAGPulse q0:mw"
        ]
    );
    // A box whose operations take all of its length.
    assert_eq!(
        get_times("qubit q; box[80ns] { x q; x q; } y q;", ONE_QUBIT),
        [
            "0 DRAGPulse q0:mw",
            "40 DRAGPulse q0:mw",
            "80 DRAGPulse q0:mw"
        ]
    );
    // A box in a box, and one whose length is worked out.
    assert_eq!(
        get_times(
            "qubit q; const duration d = 50ns;
             box[2 * d + 40ns] { box[d] { x q; } x q; } y q;",
            ONE_QUBIT
        ),
        [
            "0 DRAGPulse q0:mw",
            "50 DRAGPulse q0:mw",
            "140 DRAGPulse q0:mw"
        ]
    );
    // A box in a loop, each of its own length.
    assert_eq!(
        get_times(
            "qubit q; for int i in [1:3] { box[i * 40ns] { x q; } }",
            ONE_QUBIT
        ),
        [
            "0 DRAGPulse q0:mw",
            "40 DRAGPulse q0:mw",
            "120 DRAGPulse q0:mw"
        ]
    );
}

#[test]
fn a_box_starts_when_every_qubit_it_is_on_is_free() {
    // The box is on both qubits, and the first is busy for 80 ns.
    assert_eq!(
        get_times(
            "qubit[2] q; x q[0]; x q[0]; box[60ns] { y q[0]; y q[1]; } x q[1]; x q[0];",
            TWO_QUBITS
        ),
        [
            "0 DRAGPulse q0:mw",
            "40 DRAGPulse q0:mw",
            "80 DRAGPulse q0:mw",
            "80 DRAGPulse q1:mw",
            "140 DRAGPulse q1:mw",
            "140 DRAGPulse q0:mw"
        ]
    );
    // A box that is on one qubit holds up no other.
    assert_eq!(
        get_times(
            "qubit[2] q; box[100ns] { y q[1]; } x q[0]; x q[1];",
            TWO_QUBITS
        ),
        [
            "0 DRAGPulse q1:mw",
            "0 DRAGPulse q0:mw",
            "100 DRAGPulse q1:mw"
        ]
    );
    // A delay in it puts a qubit in it that has no gate there.
    assert_eq!(
        get_times(
            "qubit[2] q; box[100ns] { y q[1]; delay[10ns] q[0]; } x q[0];",
            TWO_QUBITS
        ),
        ["0 DRAGPulse q1:mw", "100 DRAGPulse q0:mw"]
    );
}

#[test]
fn a_gate_that_is_nothing_holds_its_qubit_for_the_duration_it_is_given() {
    // 'id' with a duration is how a wait is often written.
    for wait in [
        "id[100ns] q;",
        "box[100ns] { id q; }",
        "rx(0)[100ns] q;",
        "U(0, 0, 0)[100ns] q;",
        "pow(0) @ x[100ns] q;",
        "box[100ns] { rz(0) q; }",
    ] {
        let program = format!("qubit q; {wait} x q;");
        assert_eq!(
            get_times(&program, ONE_QUBIT),
            ["100 DRAGPulse q0:mw"],
            "{wait}"
        );
    }
    // The other qubits are not held.
    assert_eq!(
        get_times("qubit[2] q; id[100ns] q[0]; x q[1]; x q[0];", TWO_QUBITS),
        ["0 DRAGPulse q1:mw", "100 DRAGPulse q0:mw"]
    );
    // A box with nothing in it is on no qubit.
    assert_eq!(
        get_times("qubit q; box[100ns] { } x q;", ONE_QUBIT),
        ["0 DRAGPulse q0:mw"]
    );
}

#[test]
fn a_box_of_an_included_file_is_named_with_its_file() {
    let tree = parse("include \"my.inc\";\nqubit q;\nwait(q);").unwrap();
    let mut options = ConversionOptions::default();
    let file = "def wait(qubit a) {\n  box[5ns] { x a; }\n}";
    options.includes = [("my.inc".to_owned(), file.to_owned())].into();
    let schedule = convert_to_schedule_with(&tree, &options).unwrap();
    let device = QuantumDevice::from_json(ONE_QUBIT).unwrap();

    let error = compile_to_device(&schedule, &device).unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert_eq!(
        error.message,
        "the schedule 'box at line 2, column 3 of my.inc' is given 5 ns and its operations take 40 ns"
    );
}

#[test]
fn the_duration_of_the_outermost_schedule_is_checked_as_that_of_an_inner_one() {
    let device = QuantumDevice::from_json(ONE_QUBIT).unwrap();
    let get = |duration: &str| {
        let text = format!(
            r#"{{"name": "outer", "duration": {duration}, "operations": [{{"name": "X", "qubit": "q0"}}]}}"#
        );
        compile_to_device(&Schedule::from_json(&text).unwrap(), &device)
    };
    assert!(get("100e-9").is_ok());
    let error = get("10e-9").unwrap_err();
    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert_eq!(
        error.message,
        "the schedule 'outer' is given 10 ns and its operations take 40 ns"
    );
}

#[test]
fn a_gate_that_is_given_a_duration_is_a_box_of_that_length() {
    assert_eq!(
        get_times("qubit q; x[50ns] q; y q;", ONE_QUBIT),
        ["0 DRAGPulse q0:mw", "50 DRAGPulse q0:mw"]
    );
    assert_eq!(
        get_times("qubit[2] q; rx(pi / 2)[60ns] q; x q[1];", TWO_QUBITS),
        [
            "0 DRAGPulse q0:mw",
            "0 DRAGPulse q1:mw",
            "60 DRAGPulse q1:mw"
        ]
    );
    let schedule = serde_json::to_value(convert("qubit q; x[50ns] q;")).unwrap();
    let gate = &schedule["operations"][0];
    assert_eq!(gate["name"], "Schedule");
    assert_eq!(gate["schedule"]["name"], "gate at line 1, column 10");
    assert_eq!(gate["schedule"]["duration"], 50e-9);
}

#[test]
fn a_gate_that_is_given_a_duration_in_a_gate_definition_is_a_box_where_the_gate_is_used() {
    assert_eq!(
        get_times(
            "gate slow a { x[50ns] a; y a; } qubit q; slow q; z q; slow q;",
            ONE_QUBIT
        ),
        [
            "0 DRAGPulse q0:mw",
            "50 DRAGPulse q0:mw",
            "90 ShiftClockPhase",
            "90 DRAGPulse q0:mw",
            "140 DRAGPulse q0:mw"
        ]
    );
    // A definition that uses it, and its inverse, have the box too.
    assert_eq!(
        get_times(
            "gate slow a { x[50ns] a; } gate two a { slow a; y a; } qubit q; inv @ two q;",
            ONE_QUBIT
        ),
        ["0 DRAGPulse q0:mw", "40 DRAGPulse q0:mw"]
    );
}

#[test]
fn a_box_is_a_schedule_of_its_length_in_the_schedule() {
    let schedule = convert("qubit[2] q;\nx q[1];\nbox[100ns] { x q[0]; y q[0]; z q[1]; }");
    let schedule = serde_json::to_value(schedule).unwrap();
    let operations = schedule["operations"].as_array().unwrap();
    assert_eq!(operations.len(), 2);
    let inner = &operations[1]["schedule"];
    assert_eq!(inner["name"], "box at line 3, column 1");
    assert_eq!(inner["duration"], 100e-9);
    let names: Vec<&str> = inner["operations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|operation| operation["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["IdlePulse", "X", "Y", "Z"]);
    // What starts the box starts with what holds its length.
    assert_eq!(inner["operations"][1]["ref_pt"], "start");
    assert_eq!(inner["operations"][3]["ref_pt"], "start");
    assert_eq!(inner["operations"][2].get("ref_op"), None);
    // It is written and read back the same.
    let text = serde_json::to_string(&schedule).unwrap();
    let read = Schedule::from_json(&text).unwrap();
    assert_eq!(serde_json::to_value(read).unwrap(), schedule);

    // A box with nothing on a qubit is nothing, and so is a box that the program ends in
    // before anything.
    for program in [
        "qubit q; box[100ns] { }",
        "qubit q; box[100ns] { int n = 1; }",
        "qubit q; box[100ns] { end; x q; }",
    ] {
        assert!(convert(program).operations.is_empty(), "{program}");
    }
    // A schedule with no duration has no such field.
    let plain = serde_json::to_value(convert("qubit q; x q;")).unwrap();
    assert_eq!(plain.get("duration"), None);
}

#[test]
fn a_box_that_is_too_short_for_its_operations_is_invalid_input() {
    let device = QuantumDevice::from_json(ONE_QUBIT).unwrap();
    let cases = [
        (
            "qubit q;\nbox[30ns] { x q; x q; }",
            "the schedule 'box at line 2, column 1' is given 30 ns and its operations take 80 ns",
        ),
        (
            "qubit q; x[10ns] q;",
            "the schedule 'gate at line 1, column 10' is given 10 ns and its operations take 40 ns",
        ),
        (
            "qubit q; box[100ns] { x q; box[39.5ns] { x q; } }",
            "the schedule 'box at line 1, column 28' is given 39.5 ns and its operations take 40 ns",
        ),
    ];
    for (program, message) in cases {
        let error = compile_to_device(&convert(program), &device).expect_err(program);
        assert_eq!(error.kind, ErrorKind::InvalidInput, "{program}: {error}");
        assert_eq!(error.message, message, "{program}");
    }
    // A schedule that is given a length that is none: refused when it is read, and compiling
    // one made in code refuses it too.
    let text = r#"{"operations": [{"name": "Schedule", "schedule": {"name": "inner", "duration": -1e-9,
            "operations": [{"name": "X", "qubit": "q0"}]}}]}"#;
    let error = Schedule::from_json(text).unwrap_err();
    assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
    assert!(
        error.message.contains("the schedule 'inner'") && error.message.contains("-0.000000001 s"),
        "{error}"
    );
    let mut inner = Schedule::new("inner", 1);
    inner.duration = Some(-1e-9);
    inner.add(GateOperation::X(QubitGate::new("q0")));
    let mut schedule = Schedule::new("", 1);
    schedule.add(inner);
    let error = compile_to_device(&schedule, &device).unwrap_err();
    assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
    assert_eq!(
        error.message,
        "the schedule 'inner' is given a duration of -0.000000001 s; a duration is a number, zero or more"
    );
}

#[test]
fn a_duration_that_makes_no_sense_is_refused_with_its_place() {
    let cases = [
        (
            "qubit q; box[-10ns] { x q; }",
            ErrorKind::InvalidInput,
            "line 1, column 13: a duration cannot be negative",
        ),
        (
            "qubit q; box[3] { x q; }",
            ErrorKind::InvalidInput,
            "line 1, column 13: expected a duration, such as 100ns",
        ),
        (
            "qubit q; x[2.5] q;",
            ErrorKind::InvalidInput,
            "line 1, column 11: expected a duration, such as 100ns",
        ),
        (
            "qubit q; delay[10dt] q;",
            ErrorKind::Unsupported,
            "line 1, column 15: the unit 'dt' has no length here: give the time step with the program, or write ns, us, ms or s",
        ),
        (
            "qubit q; stretch s;",
            ErrorKind::Unsupported,
            "line 1, column 10: the variable 's' is not a float, an angle, an int, a uint, a bool or a duration",
        ),
        (
            "qubit q; duration d = durationof({ x q; });",
            ErrorKind::Unsupported,
            "line 1, column 23: 'durationof' is not converted yet: how long a gate takes is known when the schedule is compiled for a device",
        ),
        (
            "gate g a { x[40ns] a; } qubit q; pow(0.5) @ g q;",
            ErrorKind::Unsupported,
            "line 1, column 13: a gate that is given a duration in the definition of 'g' is not \
             converted yet where 'g' is worked out as one gate: with a power that is not a whole \
             number, or more controls than a gate has",
        ),
    ];
    for (program, kind, message) in cases {
        let error = get_refusal(program);
        assert_eq!(error.kind, kind, "{program}: {error}");
        let text = error.to_string();
        let (_, text) = text.split_once(": ").unwrap();
        assert_eq!(text, message, "{program}");
    }
}

#[test]
fn dt_is_as_long_as_the_time_step_that_is_given() {
    let tree =
        parse("qubit q; delay[40dt] q; box[100dt] { x q; } duration d = 2dt + 1ns;").unwrap();
    let options = ConversionOptions::from_json(r#"{"time_step": 1e-9}"#).unwrap();
    let schedule = convert_to_schedule_with(&tree, &options).unwrap();
    let schedule = serde_json::to_value(schedule).unwrap();
    assert_eq!(schedule["operations"][0]["duration"], 40e-9);
    assert_eq!(schedule["operations"][1]["schedule"]["duration"], 100e-9);
    // Another step, another length.
    let mut options = ConversionOptions::default();
    options.time_step = Some(4e-9);
    let schedule = convert_to_schedule_with(&tree, &options).unwrap();
    let schedule = serde_json::to_value(schedule).unwrap();
    assert_eq!(schedule["operations"][0]["duration"], 160e-9);
    // It is seen in a gate definition, a subroutine and a calibration.
    let tree = parse(
        "def wait(qubit a) { delay[10dt] a; }
defcal x $0 { delay[20dt] $0; }
wait($0); x $0;",
    )
    .unwrap();
    let schedule = convert_to_schedule_with(&tree, &options).unwrap();
    let schedule = serde_json::to_value(schedule).unwrap();
    let durations: Vec<&Value> = schedule["operations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|operation| &operation["duration"])
        .collect();
    assert_eq!(durations, [40e-9, 80e-9]);

    for time_step in [0.0, -1e-9, f64::NAN, f64::INFINITY] {
        let mut options = ConversionOptions::default();
        options.time_step = Some(time_step);
        let error = convert_to_schedule_with(&tree, &options).unwrap_err();
        assert_eq!(error.kind, ErrorKind::InvalidInput, "{time_step}: {error}");
        assert_eq!(
            error.message,
            "the time step is a number of seconds above 0"
        );
        assert_eq!(error.position, None);
    }

    // A length that no number holds is refused where it is written.
    let tree = parse("qubit q;\ndelay[2dt] q;").unwrap();
    let options = ConversionOptions::from_json(r#"{"time_step": 1e308}"#).unwrap();
    let error = convert_to_schedule_with(&tree, &options).unwrap_err();
    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert_eq!(
        error.to_string(),
        "invalid input: line 2, column 6: the value is not a finite number"
    );
}
