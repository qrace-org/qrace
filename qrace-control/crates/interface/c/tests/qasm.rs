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

//! OpenQASM 3 programs through the C ABI.

mod common;

use std::ffi::{CStr, CString, c_char};
use std::ptr;

use common::*;
use qrace_control_ffi::*;
use serde_json::Value;

const PROGRAM: &str = include_str!("../../rust/examples/data/program.qasm");
const CALIBRATED: &str = include_str!("../../rust/examples/data/calibrated.qasm");
const DEVICE: &str = include_str!("../../rust/examples/data/device_config.yaml");
const HARDWARE: &str = include_str!("../../rust/examples/data/hardware_config.json");

fn parse(program: &str) -> (QraceControlStatus, *mut c_char) {
    let program = CString::new(program).unwrap();
    let mut json = ptr::null_mut();
    // SAFETY: the string is zero-terminated and `json` can be written to.
    let status = unsafe { qrace_control_qasm_parse(program.as_ptr(), &mut json) };
    (status, json)
}

fn convert(
    program: &str,
    options: Option<&Handle<QraceControlConversionOptions>>,
) -> Outcome<QraceControlSchedule> {
    let program = CString::new(program).unwrap();
    let options = options.map_or(ptr::null(), Handle::get);
    let mut schedule = ptr::dangling_mut();
    // SAFETY: the string is zero-terminated, `options` null or live, and `schedule` can be
    // written to.
    let status =
        unsafe { qrace_control_convert_to_schedule(program.as_ptr(), options, &mut schedule) };
    take(status, schedule)
}

fn compile(
    program: &str,
    device: &str,
    repetitions: u32,
    options: Option<&Handle<QraceControlConversionOptions>>,
) -> Outcome<QraceControlCompiledInstructions> {
    let program = CString::new(program).unwrap();
    let (device, hardware) = (
        common::device(device, YAML),
        common::hardware(HARDWARE, JSON),
    );
    let options = options.map_or(ptr::null(), Handle::get);
    let mut compiled = ptr::dangling_mut();
    // SAFETY: the string is zero-terminated, the handles live, and `compiled` can be written to.
    let status = unsafe {
        qrace_control_compile(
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

fn new_options() -> Handle<QraceControlConversionOptions> {
    let mut options = ptr::dangling_mut();
    // SAFETY: `options` can be written to.
    let status = unsafe { qrace_control_conversion_options_new(&mut options) };
    take(status, options).unwrap()
}

fn get_status(status: QraceControlStatus) -> Result<(), (QraceControlStatus, String)> {
    match status {
        QraceControlStatus::QRACE_CONTROL_OK => Ok(()),
        status => Err((status, get_last_error())),
    }
}

fn add_floats(
    options: &Handle<QraceControlConversionOptions>,
    name: &str,
    values: &[f64],
    dimensions: &[usize],
) -> Result<(), (QraceControlStatus, String)> {
    let name = CString::new(name).unwrap();
    // SAFETY: the handle is live, the name zero-terminated and the arrays have their lengths.
    get_status(unsafe {
        qrace_control_conversion_options_add_floats(
            options.0,
            name.as_ptr(),
            values.as_ptr(),
            values.len(),
            dimensions.as_ptr(),
            dimensions.len(),
        )
    })
}

fn add_integers(
    options: &Handle<QraceControlConversionOptions>,
    name: &str,
    values: &[i64],
    dimensions: &[usize],
) -> Result<(), (QraceControlStatus, String)> {
    let name = CString::new(name).unwrap();
    // SAFETY: as in `add_floats`.
    get_status(unsafe {
        qrace_control_conversion_options_add_integers(
            options.0,
            name.as_ptr(),
            values.as_ptr(),
            values.len(),
            dimensions.as_ptr(),
            dimensions.len(),
        )
    })
}

fn add_bool(options: &Handle<QraceControlConversionOptions>, name: &str, value: bool) {
    let name = CString::new(name).unwrap();
    // SAFETY: as in `add_floats`; a null array of no dimensions is allowed.
    let status = unsafe {
        qrace_control_conversion_options_add_bools(
            options.0,
            name.as_ptr(),
            &value,
            1,
            ptr::null(),
            0,
        )
    };
    get_status(status).unwrap();
}

fn add_include(
    options: &Handle<QraceControlConversionOptions>,
    name: &str,
    text: &str,
) -> Result<(), (QraceControlStatus, String)> {
    let (name, text) = (CString::new(name).unwrap(), CString::new(text).unwrap());
    // SAFETY: the handle is live and both strings are zero-terminated.
    get_status(unsafe {
        qrace_control_conversion_options_add_include(options.0, name.as_ptr(), text.as_ptr())
    })
}

fn with_time_step(time_step: f64) -> Handle<QraceControlConversionOptions> {
    let options = new_options();
    // SAFETY: the handle is live.
    let status = unsafe { qrace_control_conversion_options_set_time_step(options.0, time_step) };
    get_status(status).unwrap();
    options
}

fn get_schedule(program: &str) -> Value {
    convert(program, None).unwrap().to_json()
}

#[test]
fn a_program_is_parsed_to_its_syntax_tree() {
    let (status, json) = parse(PROGRAM);

    assert_eq!(
        status,
        QraceControlStatus::QRACE_CONTROL_OK,
        "{}",
        get_last_error()
    );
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
    let status =
        unsafe { qrace_control_compile_to_device(schedule.get(), device.get(), &mut timed) };
    let timed = take(status, timed).unwrap().to_json();
    assert_eq!(timed["operations"][5]["name"], "ThresholdedIQIntegration");
}

#[test]
fn a_program_with_calibrations_is_converted_to_pulses() {
    let (status, json) = parse(CALIBRATED);
    assert_eq!(
        status,
        QraceControlStatus::QRACE_CONTROL_OK,
        "{}",
        get_last_error()
    );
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
        qrace_control_compiled_instructions_get_cluster(
            compiled.get(),
            name.as_ptr(),
            &mut instructions,
        )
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
    let (mut count, mut generic_count) = (0, usize::MAX);
    let mut first: *const c_char = ptr::null();
    // SAFETY: the handle is live, and each output can be written to.
    unsafe {
        let status = qrace_control_compiled_instructions_get_name_count(compiled.get(), &mut count);
        assert_eq!(status, QraceControlStatus::QRACE_CONTROL_OK);
        let status = qrace_control_compiled_instructions_get_name(compiled.get(), 0, &mut first);
        assert_eq!(status, QraceControlStatus::QRACE_CONTROL_OK);
        assert_eq!(CStr::from_ptr(first).to_str().unwrap(), "cluster0");
        let status = qrace_control_compiled_instructions_get_name(compiled.get(), 1, &mut first);
        assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
        let status = qrace_control_compiled_instructions_get_generic_count(
            compiled.get(),
            &mut generic_count,
        );
        assert_eq!(status, QraceControlStatus::QRACE_CONTROL_OK);
        let mut value = 0.0;
        let status = qrace_control_compiled_instructions_get_generic(
            compiled.get(),
            0,
            &mut first,
            &mut value,
        );
        assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
    }
    assert_eq!((count, generic_count), (1, 0));

    let name = CString::new("cluster9").unwrap();
    let mut instructions = ptr::dangling_mut();
    // SAFETY: as above.
    let status = unsafe {
        qrace_control_compiled_instructions_get_cluster(
            compiled.get(),
            name.as_ptr(),
            &mut instructions,
        )
    };
    let (status, message) = take(status, instructions).err().unwrap();
    assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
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
    assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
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
    assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
    assert!(message.contains("sideways"), "{message}");
}

#[test]
fn a_program_that_is_refused_fails_with_its_status_and_its_place() {
    let (status, json) = parse("qubit q;\nh q");
    assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
    assert!(json.is_null());
    assert!(
        get_last_error().contains("line 2, column 4"),
        "{}",
        get_last_error()
    );
    let cases = [
        (
            "qubit q;\nh q",
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT,
            "line 2, column 4",
        ),
        (
            "qubit q;\nfoo q;",
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT,
            "line 2, column 1",
        ),
        (
            "extern f(int) -> int;",
            QraceControlStatus::QRACE_CONTROL_UNSUPPORTED,
            "'extern f'",
        ),
    ];
    for (program, expected_status, expected_text) in cases {
        let (status, message) = convert(program, None).err().unwrap();

        assert_eq!(status, expected_status, "{message}");
        assert!(message.contains(expected_text), "{message}");
        // The place is in the message, and on its own.
        let place = (
            qrace_control_last_error_line(),
            qrace_control_last_error_column(),
        );
        let shown = format!("line {}, column {}: ", place.0, place.1);
        assert!(message.contains(&shown), "{place:?}");
    }
    let (status, _) = parse("qubit q;\n\n  ¤");
    assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
    assert_eq!(
        (
            qrace_control_last_error_line(),
            qrace_control_last_error_column()
        ),
        (3, 3)
    );

    let cases = [
        (
            "qubit q; output float t;",
            1,
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT,
            "the output 't' is given no value",
        ),
        (
            "qubit[2] q; x q[1];",
            1,
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT,
            "'q1'",
        ),
        (
            PROGRAM,
            0,
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT,
            "repetitions",
        ),
    ];
    for (program, repetitions, expected_status, expected_text) in cases {
        let (status, message) = compile(program, DEVICE, repetitions, None).err().unwrap();

        assert_eq!(status, expected_status, "{message}");
        // A failure after the program is converted has no place in it.
        let has_place = message.contains(": line ");
        let place = (
            qrace_control_last_error_line(),
            qrace_control_last_error_column(),
        );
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
            qrace_control_qasm_parse(ptr::null(), &mut json),
            qrace_control_qasm_parse(text, ptr::null_mut()),
            qrace_control_convert_to_schedule(ptr::null(), ptr::null(), &mut schedule),
            qrace_control_convert_to_schedule(text, ptr::null(), ptr::null_mut()),
            qrace_control_compile(ptr::null(), device, hardware, 1, ptr::null(), &mut compiled),
            qrace_control_compile(text, ptr::null(), hardware, 1, ptr::null(), &mut compiled),
            qrace_control_compile(text, device, ptr::null(), 1, ptr::null(), &mut compiled),
            qrace_control_compile(text, device, hardware, 1, ptr::null(), ptr::null_mut()),
        ]
    };

    assert_eq!(
        statuses,
        [QraceControlStatus::QRACE_CONTROL_INVALID_INPUT; 8]
    );
    assert!(json.is_null());
    assert!(schedule.is_null());
    assert!(compiled.is_null());
}

#[test]
fn dt_is_as_long_as_the_time_step_that_is_given() {
    let program = "qubit q; box[50dt] { x q; } delay[25dt] q; x q;";

    let schedule = convert(program, Some(&with_time_step(4e-9))).unwrap();

    let written = "qubit q; box[200ns] { x q; } delay[100ns] q; x q;";
    let schedule = schedule.to_json();
    assert_eq!(schedule, get_schedule(written));
    assert_eq!(schedule["operations"][0]["schedule"]["duration"], 2e-7);

    let (status, message) = convert(program, None).err().unwrap();
    assert_eq!(status, QraceControlStatus::QRACE_CONTROL_UNSUPPORTED);
    assert!(
        message.contains("the unit 'dt' has no length here"),
        "{message}"
    );
    let zero = with_time_step(0.0);
    let (status, message) = convert(program, Some(&zero)).err().unwrap();
    assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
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
    let given = new_options();
    add_floats(&given, "theta", &[std::f64::consts::FRAC_PI_2], &[]).unwrap();
    add_integers(&given, "n", &[3], &[]).unwrap();
    add_bool(&given, "flip", true);
    add_floats(&given, "wait", &[40e-9], &[]).unwrap();
    add_include(&given, "mygates.inc", "gate turn(a) q { rx(a) q; }").unwrap();

    let schedule = convert(program, Some(&given)).unwrap();

    let written = "qubit[4] q; rx(pi / 2) q[3]; x q[0]; delay[40ns] q[0];";
    assert_eq!(schedule.to_json(), get_schedule(written));

    // The same in one call, down to the instructions.
    let one_qubit = "input float theta; qubit q; bit c; rx(theta) q; c = measure q;";
    let given = new_options();
    add_floats(&given, "theta", &[std::f64::consts::PI], &[]).unwrap();
    let compiled = compile(one_qubit, DEVICE, 100, Some(&given)).unwrap();
    let expected = compile("qubit q; bit c; x q; c = measure q;", DEVICE, 100, None).unwrap();
    assert_eq!(compiled.to_json(), expected.to_json());
}

#[test]
fn an_array_is_given_by_its_values_and_its_dimensions() {
    let program = "input array[int, 2, 2] places; qubit[4] q; x q[places[1, 0]];";
    let given = new_options();
    add_integers(&given, "places", &[0, 1, 3, 2], &[2, 2]).unwrap();

    let schedule = convert(program, Some(&given)).unwrap();

    let expected = get_schedule("qubit[4] q; x q[3];");
    assert_eq!(schedule.to_json(), expected);
}

#[test]
fn what_a_program_is_given_wrongly_fails_with_its_place() {
    let program = "input float theta;\ninclude \"a.inc\";";
    let get_options = |names: &[&str], include: Option<&str>| {
        let options = new_options();
        for name in names {
            add_floats(&options, name, &[1.0], &[]).unwrap();
        }
        if let Some(text) = include {
            add_include(&options, "a.inc", text).unwrap();
        }
        options
    };
    let cases = [
        (
            get_options(&[], None),
            "the input 'theta' is given no value",
            (1, 13),
        ),
        (
            get_options(&["theta", "phi"], Some("")),
            "the program has no input 'phi'",
            (0, 0),
        ),
        (
            get_options(&["theta"], None),
            "the file 'a.inc' is included and was not given",
            (2, 1),
        ),
        (
            get_options(&["theta"], Some("foo $0;")),
            "in 'a.inc', line 1, column 1: there is no gate named 'foo'",
            (2, 1),
        ),
    ];
    for (given, text, place) in cases {
        let (status, message) = convert(program, Some(&given)).err().unwrap();

        assert_eq!(
            status,
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT,
            "{message}"
        );
        assert!(message.contains(text), "{message}");
        assert_eq!(
            (
                qrace_control_last_error_line(),
                qrace_control_last_error_column()
            ),
            place
        );
    }
}

#[test]
fn a_value_that_cannot_be_given_is_refused_as_it_is_given() {
    let options = get_given_options();
    let cases = [
        (
            add_floats(&options, "given", &[1.0], &[]),
            "the input 'given' is given twice",
        ),
        (
            add_include(&options, "a.inc", ""),
            "the file 'a.inc' is given twice",
        ),
        (
            add_floats(&options, "theta", &[f64::NAN], &[]),
            "a value of an input is not a number",
        ),
        (
            add_floats(&options, "theta", &[1.0, 2.0], &[]),
            "has 2 values, which are not an array of the dimensions []",
        ),
        (
            add_integers(&options, "theta", &[1, 2, 3], &[2, 2]),
            "has 3 values, which are not an array of the dimensions [2, 2]",
        ),
        (
            add_integers(&options, "theta", &[], &[0]),
            "each at least 1",
        ),
    ];
    for (result, text) in cases {
        let (status, message) = result.unwrap_err();

        assert_eq!(
            status,
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT,
            "{message}"
        );
        assert!(message.contains(text), "{message}");
    }
    // SAFETY: null pointers are what the calls are given on purpose.
    unsafe {
        let status = qrace_control_conversion_options_new(ptr::null_mut());
        assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
        let status = qrace_control_conversion_options_set_time_step(ptr::null_mut(), 1e-9);
        assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
        let status = qrace_control_conversion_options_add_floats(
            options.0,
            c"x".as_ptr(),
            ptr::null(),
            1,
            ptr::null(),
            0,
        );
        assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
    }
}

fn get_given_options() -> Handle<QraceControlConversionOptions> {
    let options = new_options();
    add_floats(&options, "given", &[1.0], &[]).unwrap();
    add_include(&options, "a.inc", "").unwrap();
    options
}

#[test]
fn outputs_are_worked_out_from_the_bits_of_each_repetition() {
    let program = c"qubit q; bit c; c = measure q; output int[8] sign; sign = 1 - 2 * int(c); \
        output array[bool, 2] flags; flags[0] = bool(c); flags[1] = true;";
    let values = [1.0, 0.0];
    let result = QraceControlAcquisitionResult {
        label: c"c".as_ptr(),
        protocol: QraceControlAcquisitionProtocol::QRACE_CONTROL_THRESHOLDED_IQ_INTEGRATION,
        bin_mode: QraceControlBinMode::QRACE_CONTROL_BIN_MODE_APPEND,
        repetitions: 2,
        kind: QraceControlValuesKind::QRACE_CONTROL_VALUES_THRESHOLDED,
        values: values.as_ptr(),
        imaginary: ptr::null(),
        length: values.len(),
        counts: ptr::null(),
        occurrences: ptr::null(),
        distribution_length: 0,
        trace_ends: ptr::null(),
        trace_count: 0,
    };
    let mut outputs = ptr::null_mut();
    // SAFETY: the program and the result outlive the call, and `outputs` can be written to.
    let status = unsafe {
        qrace_control_compute_outputs(program.as_ptr(), ptr::null(), &result, 1, 2, &mut outputs)
    };
    assert_eq!(
        status,
        QraceControlStatus::QRACE_CONTROL_OK,
        "{}",
        get_last_error()
    );
    let mut count = 0;
    // SAFETY: the handle is live, and `count` can be written to.
    unsafe { qrace_control_outputs_get_count(outputs, &mut count) };
    assert_eq!(count, 2);
    let get = |index| {
        let mut output = std::mem::MaybeUninit::<QraceControlOutput>::uninit();
        // SAFETY: the handle is live, and `output` can be written to.
        let status = unsafe { qrace_control_outputs_get(outputs, index, output.as_mut_ptr()) };
        assert_eq!(
            status,
            QraceControlStatus::QRACE_CONTROL_OK,
            "{}",
            get_last_error()
        );
        // SAFETY: the call succeeded, which wrote it.
        unsafe { output.assume_init() }
    };
    let (flags, sign) = (get(0), get(1));
    assert_eq!(
        flags.output_type,
        QraceControlOutputType::QRACE_CONTROL_OUTPUT_BOOL
    );
    assert_eq!((flags.dimension_count, flags.length), (1, 4));
    assert_eq!(
        sign.output_type,
        QraceControlOutputType::QRACE_CONTROL_OUTPUT_INT
    );
    assert_eq!((sign.width, sign.dimension_count, sign.length), (8, 0, 2));
    assert!(sign.bools.is_null() && sign.floats.is_null());
    // SAFETY: the arrays have the lengths that were written, and the handle is live.
    unsafe {
        let flags = std::slice::from_raw_parts(flags.bools, flags.length);
        assert_eq!(flags, [true, true, false, true]);
        assert_eq!(
            std::slice::from_raw_parts(sign.integers, sign.length),
            [-1, 1]
        );
        qrace_control_outputs_free(outputs);
    }
    // SAFETY: as above, with no results.
    let status = unsafe {
        qrace_control_compute_outputs(
            program.as_ptr(),
            ptr::null(),
            ptr::null(),
            0,
            2,
            &mut outputs,
        )
    };
    assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
    assert!(outputs.is_null());
}

#[test]
fn a_duration_of_a_gate_is_converted_for_a_device() {
    let program = "qubit q; bit c; output int n; delay[durationof({ x q; })] q; n = 1; \
                   c = measure q;";
    let device = common::device(DEVICE, YAML);
    let options = new_options();
    // SAFETY: both handles are live.
    let status = unsafe { qrace_control_conversion_options_set_device(options.0, device.get()) };
    assert_eq!(
        status,
        QraceControlStatus::QRACE_CONTROL_OK,
        "{}",
        get_last_error()
    );
    assert!(convert(program, Some(&options)).is_ok());
    let Err((status, message)) = convert(program, None) else {
        panic!("converted without the device");
    };
    assert_eq!(
        status,
        QraceControlStatus::QRACE_CONTROL_UNSUPPORTED,
        "{message}"
    );

    let text = CString::new(program).unwrap();
    let values = [0.0];
    let result = QraceControlAcquisitionResult {
        label: c"c".as_ptr(),
        protocol: QraceControlAcquisitionProtocol::QRACE_CONTROL_THRESHOLDED_IQ_INTEGRATION,
        bin_mode: QraceControlBinMode::QRACE_CONTROL_BIN_MODE_APPEND,
        repetitions: 1,
        kind: QraceControlValuesKind::QRACE_CONTROL_VALUES_THRESHOLDED,
        values: values.as_ptr(),
        imaginary: ptr::null(),
        length: values.len(),
        counts: ptr::null(),
        occurrences: ptr::null(),
        distribution_length: 0,
        trace_ends: ptr::null(),
        trace_count: 0,
    };
    let compute = |options: *const QraceControlConversionOptions| {
        let mut outputs = ptr::null_mut();
        // SAFETY: the program and the result outlive the call, `options` is null or live, and
        // `outputs` can be written to.
        let status = unsafe {
            qrace_control_compute_outputs(text.as_ptr(), options, &result, 1, 1, &mut outputs)
        };
        // SAFETY: the handle is null or one that was just made.
        unsafe { qrace_control_outputs_free(outputs) };
        status
    };
    assert_eq!(compute(options.get()), QraceControlStatus::QRACE_CONTROL_OK);
    assert_eq!(
        compute(ptr::null()),
        QraceControlStatus::QRACE_CONTROL_UNSUPPORTED
    );

    // SAFETY: the handle is live, and a null device is refused.
    let status = unsafe { qrace_control_conversion_options_set_device(options.0, ptr::null()) };
    assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
}
