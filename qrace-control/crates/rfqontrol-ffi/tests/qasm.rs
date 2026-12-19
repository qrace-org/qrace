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

use std::ffi::{CStr, CString, c_char};
use std::ptr;

use rfqontrol_ffi::{
    RfqStatus, rfq_compile, rfq_compile_to_device, rfq_compile_with, rfq_convert_to_schedule,
    rfq_convert_to_schedule_with, rfq_free_string, rfq_last_error_column, rfq_last_error_line,
    rfq_last_error_message, rfq_qasm_parse,
};
use serde_json::Value;

const PROGRAM: &str = include_str!("../../rfqontrol/examples/data/program.qasm");
const CALIBRATED: &str = include_str!("../../rfqontrol/examples/data/calibrated.qasm");
const DEVICE: &str = include_str!("../../rfqontrol/examples/data/device_config.yaml");
const HARDWARE: &str = include_str!("../../rfqontrol/examples/data/hardware_config.json");

type TextCall = unsafe extern "C" fn(*const c_char, *mut *mut c_char) -> RfqStatus;

fn get_last_error() -> String {
    // SAFETY: the library returns a valid C string that lives until its next call.
    unsafe { CStr::from_ptr(rfq_last_error_message()) }
        .to_str()
        .unwrap()
        .to_owned()
}

/// Reads and frees a JSON string the library returned.
fn take_json(json: *mut c_char) -> Value {
    assert!(!json.is_null());
    // SAFETY: `json` was just returned by the library and is freed exactly once below.
    let value = serde_json::from_str(unsafe { CStr::from_ptr(json) }.to_str().unwrap()).unwrap();
    // SAFETY: as above.
    unsafe { rfq_free_string(json) };
    value
}

fn call(function: TextCall, program: &str) -> (RfqStatus, *mut c_char) {
    let program = CString::new(program).unwrap();
    let mut json = ptr::null_mut();
    // SAFETY: the string is zero-terminated and `json` can be written to.
    let status = unsafe { function(program.as_ptr(), &mut json) };
    (status, json)
}

fn compile(program: &str, device: &str, repetitions: u32) -> (RfqStatus, *mut c_char) {
    let program = CString::new(program).unwrap();
    let device = CString::new(device).unwrap();
    let hardware = CString::new(HARDWARE).unwrap();
    let mut json = ptr::null_mut();
    // SAFETY: the strings are zero-terminated and `json` can be written to.
    let status = unsafe {
        rfq_compile(
            program.as_ptr(),
            device.as_ptr(),
            hardware.as_ptr(),
            repetitions,
            &mut json,
        )
    };
    (status, json)
}

#[test]
fn a_program_is_parsed_to_its_syntax_tree() {
    let (status, json) = call(rfq_qasm_parse, PROGRAM);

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
    let (status, json) = call(rfq_convert_to_schedule, PROGRAM);

    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    let schedule = take_json(json);
    assert_eq!(schedule["repetitions"], 1);
    let operations = schedule["operations"].as_array().unwrap();
    assert_eq!(operations.len(), 3);
    assert_eq!(operations[1]["name"], "H");
    assert_eq!(operations[2]["acq_label"], "c");

    let schedule = CString::new(schedule.to_string()).unwrap();
    let device = CString::new(DEVICE).unwrap();
    let mut json = ptr::null_mut();
    // SAFETY: both strings are zero-terminated and `json` can be written to.
    let status = unsafe { rfq_compile_to_device(schedule.as_ptr(), device.as_ptr(), &mut json) };
    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    let timed = take_json(json);
    assert_eq!(timed["operations"][5]["name"], "ThresholdedIQIntegration");
}

#[test]
fn a_program_with_calibrations_is_converted_to_pulses() {
    let (status, json) = call(rfq_qasm_parse, CALIBRATED);
    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    let tree = take_json(json);
    // The body of a calibration is statements, with the types of OpenPulse.
    let port = &tree["statements"][1]["body"][0];
    assert_eq!(port["node"], "ClassicalDeclaration");
    assert_eq!(port["type"]["node"], "PortType");

    let (status, json) = call(rfq_convert_to_schedule, CALIBRATED);

    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    let schedule = take_json(json);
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

    let (status, json) = compile(CALIBRATED, DEVICE, 100);
    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    let compiled = take_json(json);
    let readout = &compiled["cluster0"]["modules"]["4"]["sequencers"]["0"];
    assert_eq!(readout["acq_hardware_mapping"][0]["acq_label"], "c");
}

#[test]
fn a_program_is_compiled_to_instructions_in_one_call() {
    let (status, json) = compile(PROGRAM, DEVICE, 100);

    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    let compiled = take_json(json);
    let cluster = &compiled["cluster0"];
    assert_eq!(cluster["repetitions"], 100);
    let readout = &cluster["modules"]["4"]["sequencers"]["0"];
    assert_eq!(readout["acq_hardware_mapping"][0]["acq_label"], "c");
    assert_eq!(readout["acq_hardware_mapping"][0]["bin_mode"], "append");
    assert_eq!(readout["sequence"]["acquisitions"]["0"]["num_bins"], 100);
}

#[test]
fn a_program_that_is_refused_fails_with_its_status_and_its_place() {
    let cases: [(TextCall, &str, RfqStatus, &str); 4] = [
        (
            rfq_qasm_parse,
            "qubit q;\nh q",
            RfqStatus::RFQ_INVALID_INPUT,
            "line 2, column 4",
        ),
        (
            rfq_convert_to_schedule,
            "qubit q;\nh q",
            RfqStatus::RFQ_INVALID_INPUT,
            "line 2, column 4",
        ),
        (
            rfq_convert_to_schedule,
            "qubit q;\nfoo q;",
            RfqStatus::RFQ_INVALID_INPUT,
            "line 2, column 1",
        ),
        (
            rfq_convert_to_schedule,
            "extern f(int) -> int;",
            RfqStatus::RFQ_UNSUPPORTED,
            "'extern'",
        ),
    ];
    for (function, program, expected_status, expected_text) in cases {
        let (status, json) = call(function, program);

        assert_eq!(status, expected_status, "{}", get_last_error());
        assert!(json.is_null());
        assert!(
            get_last_error().contains(expected_text),
            "{}",
            get_last_error()
        );
        // The place is in the message, and on its own.
        let place = (rfq_last_error_line(), rfq_last_error_column());
        let shown = format!("line {}, column {}: ", place.0, place.1);
        assert!(get_last_error().contains(&shown), "{place:?}");
    }
    let (status, _) = call(rfq_qasm_parse, "qubit q;\n\n  ¤");
    assert_eq!(status, RfqStatus::RFQ_INVALID_INPUT);
    assert_eq!((rfq_last_error_line(), rfq_last_error_column()), (3, 3));

    let cases = [
        (
            "qubit q; output float t;",
            DEVICE,
            1,
            RfqStatus::RFQ_UNSUPPORTED,
            "'output'",
        ),
        (
            "qubit[2] q; x q[1];",
            DEVICE,
            1,
            RfqStatus::RFQ_INVALID_INPUT,
            "'q1'",
        ),
        (
            PROGRAM,
            "elements: [",
            1,
            RfqStatus::RFQ_INVALID_INPUT,
            "device configuration",
        ),
        (
            PROGRAM,
            DEVICE,
            0,
            RfqStatus::RFQ_INVALID_INPUT,
            "repetitions",
        ),
    ];
    for (program, device, repetitions, expected_status, expected_text) in cases {
        let (status, json) = compile(program, device, repetitions);

        assert_eq!(status, expected_status, "{}", get_last_error());
        assert!(json.is_null());
        // A failure after the program is converted has no place in it.
        let has_place = get_last_error().contains(": line ");
        let place = (rfq_last_error_line(), rfq_last_error_column());
        assert_eq!(place != (0, 0), has_place, "{}", get_last_error());
        assert!(
            get_last_error().contains(expected_text),
            "{}",
            get_last_error()
        );
    }
}

#[test]
fn a_null_pointer_is_invalid_input() {
    let program = CString::new(PROGRAM).unwrap();
    let text = program.as_ptr();
    let mut json = ptr::null_mut();

    // SAFETY: a null pointer is what each call is given on purpose; the others are valid.
    let statuses = unsafe {
        [
            rfq_qasm_parse(ptr::null(), &mut json),
            rfq_qasm_parse(text, ptr::null_mut()),
            rfq_convert_to_schedule(ptr::null(), &mut json),
            rfq_convert_to_schedule(text, ptr::null_mut()),
            rfq_compile(ptr::null(), text, text, 1, &mut json),
            rfq_compile(text, ptr::null(), text, 1, &mut json),
            rfq_compile(text, text, ptr::null(), 1, &mut json),
            rfq_compile(text, text, text, 1, ptr::null_mut()),
        ]
    };

    assert_eq!(statuses, [RfqStatus::RFQ_INVALID_INPUT; 8]);
    assert!(json.is_null());
}

fn convert_with(program: &str, options: &str) -> (RfqStatus, *mut c_char) {
    let program = CString::new(program).unwrap();
    let options = CString::new(options).unwrap();
    let mut json = ptr::null_mut();
    // SAFETY: the strings are zero-terminated and `json` can be written to.
    let status =
        unsafe { rfq_convert_to_schedule_with(program.as_ptr(), options.as_ptr(), &mut json) };
    (status, json)
}

#[test]
fn dt_is_as_long_as_the_time_step_that_is_given() {
    let program = "qubit q; box[50dt] { x q; } delay[25dt] q; x q;";

    let (status, json) = convert_with(program, r#"{"time_step": 4e-9}"#);

    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    let written = "qubit q; box[200ns] { x q; } delay[100ns] q; x q;";
    let (status, expected) = call(rfq_convert_to_schedule, written);
    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    let schedule = take_json(json);
    assert_eq!(schedule, take_json(expected));
    assert_eq!(schedule["operations"][0]["schedule"]["duration"], 2e-7);

    let (status, json) = call(rfq_convert_to_schedule, program);
    assert_eq!(status, RfqStatus::RFQ_UNSUPPORTED);
    assert!(json.is_null());
    assert!(get_last_error().contains("the unit 'dt' has no length here"));
    let (status, json) = convert_with(program, r#"{"time_step": 0}"#);
    assert_eq!(status, RfqStatus::RFQ_INVALID_INPUT);
    assert!(json.is_null());
    assert!(get_last_error().contains("the time step is a number of seconds above 0"));
}

#[test]
fn a_program_is_given_its_inputs_and_the_files_it_includes() {
    let program = "include \"mygates.inc\";\ninput angle theta; input int n; input bool flip;\n\
                   input duration wait;\nqubit[4] q;\nturn(theta) q[n];\nif (flip) x q[0];\n\
                   delay[wait] q[0];";
    let options = r#"{
        "inputs": {"theta": 1.5707963267948966, "n": 3, "flip": true, "wait": 40e-9},
        "includes": {"mygates.inc": "gate turn(a) q { rx(a) q; }"}
    }"#;

    let (status, json) = convert_with(program, options);

    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    let written = "qubit[4] q; rx(pi / 2) q[3]; x q[0]; delay[40ns] q[0];";
    let (status, expected) = call(rfq_convert_to_schedule, written);
    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    assert_eq!(take_json(json), take_json(expected));

    // The same in one call, down to the instructions.
    let one_qubit = "input float theta; qubit q; bit c; rx(theta) q; c = measure q;";
    let texts = [
        one_qubit,
        DEVICE,
        HARDWARE,
        r#"{"inputs": {"theta": 3.141592653589793}}"#,
    ];
    let [program, device, hardware, options] = texts.map(|text| CString::new(text).unwrap());
    let mut json = ptr::null_mut();
    // SAFETY: the strings are zero-terminated and `json` can be written to.
    let status = unsafe {
        rfq_compile_with(
            program.as_ptr(),
            device.as_ptr(),
            hardware.as_ptr(),
            100,
            options.as_ptr(),
            &mut json,
        )
    };
    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    let (status, expected) = compile("qubit q; bit c; x q; c = measure q;", DEVICE, 100);
    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    assert_eq!(take_json(json), take_json(expected));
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
            r#"{"inputs": {"theta": "1"}}"#,
            "the value of the input 'theta' is not a number, true or false",
            (0, 0),
        ),
        ("", "the conversion options cannot be read", (0, 0)),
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
    for (options, text, place) in cases {
        let (status, json) = convert_with(program, options);

        assert_eq!(status, RfqStatus::RFQ_INVALID_INPUT, "{}", get_last_error());
        assert!(json.is_null());
        assert!(get_last_error().contains(text), "{}", get_last_error());
        assert_eq!((rfq_last_error_line(), rfq_last_error_column()), place);
    }
    // No options at all is a null pointer, which is refused and not read.
    let program = CString::new(program).unwrap();
    let mut json = ptr::null_mut();
    // SAFETY: the program is zero-terminated, and a null pointer is checked for.
    let status = unsafe { rfq_convert_to_schedule_with(program.as_ptr(), ptr::null(), &mut json) };
    assert_eq!(status, RfqStatus::RFQ_INVALID_INPUT, "{}", get_last_error());
    assert!(
        get_last_error().contains("'options'"),
        "{}",
        get_last_error()
    );
}
