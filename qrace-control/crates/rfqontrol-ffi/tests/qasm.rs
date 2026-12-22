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

//! OpenQASM 3 programs through the C ABI.

mod common;

use std::ffi::{CString, c_char};
use std::ptr;

use common::*;
use rfqontrol_ffi::*;
use serde_json::Value;

const PROGRAM: &str = include_str!("../../rfqontrol/examples/data/program.qasm");
const CALIBRATED: &str = include_str!("../../rfqontrol/examples/data/calibrated.qasm");
const DEVICE: &str = include_str!("../../rfqontrol/examples/data/device_config.yaml");
const HARDWARE: &str = include_str!("../../rfqontrol/examples/data/hardware_config.json");

fn parse(program: &str) -> (RfqStatus, *mut c_char) {
    let program = CString::new(program).unwrap();
    let mut json = ptr::null_mut();
    // SAFETY: the string is zero-terminated and `json` can be written to.
    let status = unsafe { rfq_qasm_parse(program.as_ptr(), &mut json) };
    (status, json)
}

fn convert(program: &str, options: Option<&Handle<RfqConversionOptions>>) -> Outcome<RfqSchedule> {
    let program = CString::new(program).unwrap();
    let options = options.map_or(ptr::null(), Handle::get);
    let mut schedule = ptr::dangling_mut();
    // SAFETY: the string is zero-terminated, `options` null or live, and `schedule` can be
    // written to.
    let status = unsafe { rfq_convert_to_schedule(program.as_ptr(), options, &mut schedule) };
    take(status, schedule)
}

fn compile(
    program: &str,
    device: &str,
    repetitions: u32,
    options: Option<&Handle<RfqConversionOptions>>,
) -> Outcome<RfqCompiledInstructions> {
    let program = CString::new(program).unwrap();
    let (device, hardware) = (
        common::device(device, YAML),
        common::hardware(HARDWARE, JSON),
    );
    let options = options.map_or(ptr::null(), Handle::get);
    let mut compiled = ptr::dangling_mut();
    // SAFETY: the string is zero-terminated, the handles live, and `compiled` can be written to.
    let status = unsafe {
        rfq_compile(
            program.as_ptr(),
            device.get(),
            hardware.get(),
            repetitions,
            options,
            &mut compiled,
        )
    };
    take(status, compiled)
}

fn get_schedule(program: &str) -> Value {
    convert(program, None).unwrap().to_json()
}

#[test]
fn a_program_is_parsed_to_its_syntax_tree() {
    let (status, json) = parse(PROGRAM);

    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    let tree = take_json(json);
    assert_eq!(tree["version"], "3");
    let nodes: Vec<&str> = tree["statements"]
        .as_array()
        .unwrap()
        .iter()
        .map(|statement| statement["node"].as_str().unwrap())
        .collect();
    assert_eq!(
        nodes,
        [
            "Include",
            "QubitDeclaration",
            "ClassicalDeclaration",
            "QuantumReset",
            "QuantumGate",
            "QuantumMeasurementStatement"
        ]
    );
}

#[test]
fn a_program_is_converted_to_a_schedule_the_device_compiler_takes() {
    let schedule = convert(PROGRAM, None).unwrap();

    let written = schedule.to_json();
    assert_eq!(written["repetitions"], 1);
    let operations = written["operations"].as_array().unwrap();
    assert_eq!(operations.len(), 3);
    assert_eq!(operations[1]["name"], "H");
    assert_eq!(operations[2]["acq_label"], "c");

    let device = device(DEVICE, YAML);
    let mut timed = ptr::dangling_mut();
    // SAFETY: both handles are live and `timed` can be written to.
    let status = unsafe { rfq_compile_to_device(schedule.get(), device.get(), &mut timed) };
    let timed = take(status, timed).unwrap().to_json();
    assert_eq!(timed["operations"][5]["name"], "ThresholdedIQIntegration");
}

#[test]
fn a_program_with_calibrations_is_converted_to_pulses() {
    let (status, json) = parse(CALIBRATED);
    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    let tree = take_json(json);
    // The body of a calibration is statements, with the types of OpenPulse.
    let port = &tree["statements"][1]["body"][0];
    assert_eq!(port["node"], "ClassicalDeclaration");
    assert_eq!(port["type"]["node"], "PortType");

    let schedule = get_schedule(CALIBRATED);

    assert_eq!(schedule["clocks"]["q0.ro"], 7.2e9);
    let names: Vec<&str> = schedule["operations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|operation| operation["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "Reset",
            "DRAGPulse",
            "SquarePulse",
            "IdlePulse",
            "ThresholdedIQIntegration"
        ]
    );

    let compiled = compile(CALIBRATED, DEVICE, 100, None).unwrap().to_json();
    let readout = &compiled["cluster0"]["modules"]["4"]["sequencers"]["0"];
    assert_eq!(readout["acq_hardware_mapping"][0]["acq_label"], "c");
}

#[test]
fn a_program_is_compiled_to_instructions_in_one_call() {
    let compiled = compile(PROGRAM, DEVICE, 100, None).unwrap();

    let written = compiled.to_json();
    let cluster = &written["cluster0"];
    assert_eq!(cluster["repetitions"], 100);
    let readout = &cluster["modules"]["4"]["sequencers"]["0"];
    assert_eq!(readout["acq_hardware_mapping"][0]["acq_label"], "c");
    assert_eq!(readout["acq_hardware_mapping"][0]["bin_mode"], "append");
    assert_eq!(readout["sequence"]["acquisitions"]["0"]["num_bins"], 100);

    // The instructions of a cluster are its part of the whole, and are read back as they are.
    let name = CString::new("cluster0").unwrap();
    let mut instructions = ptr::dangling_mut();
    // SAFETY: the handle is live, the name zero-terminated and `instructions` can be written to.
    let status = unsafe {
        rfq_compiled_instructions_get_cluster(compiled.get(), name.as_ptr(), &mut instructions)
    };
    let instructions = take(status, instructions).unwrap();
    assert_eq!(&instructions.to_json(), cluster);
    assert_eq!(
        common::instructions(&cluster.to_string())
            .unwrap()
            .to_json(),
        *cluster
    );

    // The names to ask for, and no local oscillators outside the clusters.
    for (get, expected) in [
        (
            rfq_compiled_instructions_get_names as unsafe extern "C" fn(_, _) -> _,
            serde_json::json!(["cluster0"]),
        ),
        (rfq_compiled_instructions_get_generic, serde_json::json!({})),
    ] {
        let mut json: *mut c_char = ptr::null_mut();
        // SAFETY: the handle is live and `json` can be written to.
        assert_eq!(unsafe { get(compiled.get(), &mut json) }, RfqStatus::RFQ_OK);
        assert_eq!(take_json(json), expected);
    }

    let name = CString::new("cluster9").unwrap();
    let mut instructions = ptr::dangling_mut();
    // SAFETY: as above.
    let status = unsafe {
        rfq_compiled_instructions_get_cluster(compiled.get(), name.as_ptr(), &mut instructions)
    };
    let (status, message) = take(status, instructions).err().unwrap();
    assert_eq!(status, RfqStatus::RFQ_INVALID_INPUT);
    assert!(
        message.contains(r#"no cluster 'cluster9' was compiled for; there are ["cluster0"]"#),
        "{message}"
    );
}

#[test]
fn instructions_with_an_attribute_they_do_not_have_are_refused() {
    let compiled = compile(PROGRAM, DEVICE, 100, None).unwrap().to_json();
    let cluster = &compiled["cluster0"];
    let mut misspelt = cluster.clone();
    let settings = &mut misspelt["modules"]["4"]["sequencers"]["0"]["settings"];
    settings["nco_enabled"] = Value::Bool(true);
    let (status, message) = instructions(&misspelt.to_string()).err().unwrap();
    assert_eq!(status, RfqStatus::RFQ_INVALID_INPUT);
    assert!(
        message.contains("they have no attribute modules/4/sequencers/0/settings/nco_enabled"),
        "{message}"
    );
    // What is null is taken to be left out, as an attribute of no value is.
    let mut nulled = cluster.clone();
    nulled["modules"]["4"]["sequencers"]["0"]["settings"]["timetag"] = Value::Null;
    instructions(&nulled.to_string()).unwrap();
    let mut wrong = cluster.clone();
    wrong["settings"]["reference_source"] = Value::from("sideways");
    let (status, message) = instructions(&wrong.to_string()).err().unwrap();
    assert_eq!(status, RfqStatus::RFQ_INVALID_INPUT);
    assert!(message.contains("sideways"), "{message}");
}

#[test]
fn a_program_that_is_refused_fails_with_its_status_and_its_place() {
    let (status, json) = parse("qubit q;\nh q");
    assert_eq!(status, RfqStatus::RFQ_INVALID_INPUT);
    assert!(json.is_null());
    assert!(
        get_last_error().contains("line 2, column 4"),
        "{}",
        get_last_error()
    );
    let cases = [
        (
            "qubit q;\nh q",
            RfqStatus::RFQ_INVALID_INPUT,
            "line 2, column 4",
        ),
        (
            "qubit q;\nfoo q;",
            RfqStatus::RFQ_INVALID_INPUT,
            "line 2, column 1",
        ),
        (
            "extern f(int) -> int;",
            RfqStatus::RFQ_UNSUPPORTED,
            "'extern'",
        ),
    ];
    for (program, expected_status, expected_text) in cases {
        let (status, message) = convert(program, None).err().unwrap();

        assert_eq!(status, expected_status, "{message}");
        assert!(message.contains(expected_text), "{message}");
        // The place is in the message, and on its own.
        let place = (rfq_last_error_line(), rfq_last_error_column());
        let shown = format!("line {}, column {}: ", place.0, place.1);
        assert!(message.contains(&shown), "{place:?}");
    }
    let (status, _) = parse("qubit q;\n\n  ¤");
    assert_eq!(status, RfqStatus::RFQ_INVALID_INPUT);
    assert_eq!((rfq_last_error_line(), rfq_last_error_column()), (3, 3));

    let cases = [
        (
            "qubit q; output float t;",
            1,
            RfqStatus::RFQ_UNSUPPORTED,
            "'output'",
        ),
        (
            "qubit[2] q; x q[1];",
            1,
            RfqStatus::RFQ_INVALID_INPUT,
            "'q1'",
        ),
        (PROGRAM, 0, RfqStatus::RFQ_INVALID_INPUT, "repetitions"),
    ];
    for (program, repetitions, expected_status, expected_text) in cases {
        let (status, message) = compile(program, DEVICE, repetitions, None).err().unwrap();

        assert_eq!(status, expected_status, "{message}");
        // A failure after the program is converted has no place in it.
        let has_place = message.contains(": line ");
        let place = (rfq_last_error_line(), rfq_last_error_column());
        assert_eq!(place != (0, 0), has_place, "{message}");
        assert!(message.contains(expected_text), "{message}");
    }
}

#[test]
fn a_null_pointer_is_invalid_input() {
    let program = CString::new(PROGRAM).unwrap();
    let text = program.as_ptr();
    let (device, hardware) = (device(DEVICE, YAML), hardware(HARDWARE, JSON));
    let (device, hardware) = (device.get(), hardware.get());
    let mut json = ptr::null_mut();
    let mut schedule = ptr::dangling_mut();
    let mut compiled = ptr::dangling_mut();

    // SAFETY: a null pointer is what each call is given on purpose; the others are valid.
    let statuses = unsafe {
        [
            rfq_qasm_parse(ptr::null(), &mut json),
            rfq_qasm_parse(text, ptr::null_mut()),
            rfq_convert_to_schedule(ptr::null(), ptr::null(), &mut schedule),
            rfq_convert_to_schedule(text, ptr::null(), ptr::null_mut()),
            rfq_compile(ptr::null(), device, hardware, 1, ptr::null(), &mut compiled),
            rfq_compile(text, ptr::null(), hardware, 1, ptr::null(), &mut compiled),
            rfq_compile(text, device, ptr::null(), 1, ptr::null(), &mut compiled),
            rfq_compile(text, device, hardware, 1, ptr::null(), ptr::null_mut()),
        ]
    };

    assert_eq!(statuses, [RfqStatus::RFQ_INVALID_INPUT; 8]);
    assert!(json.is_null());
    assert!(schedule.is_null());
    assert!(compiled.is_null());
}

#[test]
fn dt_is_as_long_as_the_time_step_that_is_given() {
    let program = "qubit q; box[50dt] { x q; } delay[25dt] q; x q;";

    let schedule = convert(program, Some(&options(r#"{"time_step": 4e-9}"#).unwrap())).unwrap();

    let written = "qubit q; box[200ns] { x q; } delay[100ns] q; x q;";
    let schedule = schedule.to_json();
    assert_eq!(schedule, get_schedule(written));
    assert_eq!(schedule["operations"][0]["schedule"]["duration"], 2e-7);

    let (status, message) = convert(program, None).err().unwrap();
    assert_eq!(status, RfqStatus::RFQ_UNSUPPORTED);
    assert!(
        message.contains("the unit 'dt' has no length here"),
        "{message}"
    );
    let zero = options(r#"{"time_step": 0}"#).unwrap();
    let (status, message) = convert(program, Some(&zero)).err().unwrap();
    assert_eq!(status, RfqStatus::RFQ_INVALID_INPUT);
    assert!(
        message.contains("the time step is a number of seconds above 0"),
        "{message}"
    );
}

#[test]
fn a_program_is_given_its_inputs_and_the_files_it_includes() {
    let program = "include \"mygates.inc\";\ninput angle theta; input int n; input bool flip;\n\
                   input duration wait;\nqubit[4] q;\nturn(theta) q[n];\nif (flip) x q[0];\n\
                   delay[wait] q[0];";
    let given = options(
        r#"{
        "inputs": {"theta": 1.5707963267948966, "n": 3, "flip": true, "wait": 40e-9},
        "includes": {"mygates.inc": "gate turn(a) q { rx(a) q; }"}
    }"#,
    )
    .unwrap();

    let schedule = convert(program, Some(&given)).unwrap();

    let written = "qubit[4] q; rx(pi / 2) q[3]; x q[0]; delay[40ns] q[0];";
    assert_eq!(schedule.to_json(), get_schedule(written));

    // The same in one call, down to the instructions.
    let one_qubit = "input float theta; qubit q; bit c; rx(theta) q; c = measure q;";
    let given = options(r#"{"inputs": {"theta": 3.141592653589793}}"#).unwrap();
    let compiled = compile(one_qubit, DEVICE, 100, Some(&given)).unwrap();
    let expected = compile("qubit q; bit c; x q; c = measure q;", DEVICE, 100, None).unwrap();
    assert_eq!(compiled.to_json(), expected.to_json());
}

#[test]
fn what_a_program_is_given_wrongly_fails_with_its_place() {
    let program = "input float theta;\ninclude \"a.inc\";";
    let cases = [
        ("{}", "the input 'theta' is given no value", (1, 13)),
        (
            r#"{"inputs": {"theta": 1.0, "phi": 2.0}, "includes": {"a.inc": ""}}"#,
            "the program has no input 'phi'",
            (0, 0),
        ),
        (
            r#"{"inputs": {"theta": 1.0}}"#,
            "the file 'a.inc' is included and was not given",
            (2, 1),
        ),
        (
            r#"{"inputs": {"theta": 1.0}, "includes": {"a.inc": "foo $0;"}}"#,
            "in 'a.inc', line 1, column 1: there is no gate named 'foo'",
            (2, 1),
        ),
    ];
    for (given, text, place) in cases {
        let (status, message) = convert(program, Some(&options(given).unwrap()))
            .err()
            .unwrap();

        assert_eq!(status, RfqStatus::RFQ_INVALID_INPUT, "{message}");
        assert!(message.contains(text), "{message}");
        assert_eq!((rfq_last_error_line(), rfq_last_error_column()), place);
    }
    // Options that are not options are never read.
    for (given, text) in [
        (
            r#"{"inputs": {"theta": "1"}}"#,
            "the value of the input 'theta' is not a number, true or false",
        ),
        ("", "the conversion options cannot be read"),
    ] {
        let (status, message) = options(given).err().unwrap();
        assert_eq!(status, RfqStatus::RFQ_INVALID_INPUT, "{message}");
        assert!(message.contains(text), "{message}");
    }
}
