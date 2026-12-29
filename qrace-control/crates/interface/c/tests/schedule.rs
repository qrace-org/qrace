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

//! Documents, and schedules of gates, through the C ABI.

mod common;

use std::ptr;

use common::*;
use qrace_control_ffi::*;
use serde_json::Value;

const GATES: &str = include_str!("../../rust/examples/data/gates.json");
const DEVICE: &str = include_str!("../../rust/examples/data/device_config.yaml");
const HARDWARE: &str = include_str!("../../rust/examples/data/hardware_config.json");

fn compile_to_device(
    schedule: &Handle<QraceControlSchedule>,
    device: &Handle<QraceControlDeviceConfig>,
) -> Outcome<QraceControlTimedSchedule> {
    let mut timed = ptr::dangling_mut();
    // SAFETY: both handles are live, and `timed` can be written to.
    let status =
        unsafe { qrace_control_compile_to_device(schedule.get(), device.get(), &mut timed) };
    take(status, timed)
}

#[test]
fn gates_compile_to_a_timed_schedule_the_qblox_compiler_takes() {
    let timed = compile_to_device(&schedule(GATES), &device(DEVICE, YAML)).unwrap();

    let written = timed.to_json();
    assert_eq!(written["repetitions"], 1024);
    assert_eq!(written["clocks"]["q0.ro"], 7.2e9);
    let operations = written["operations"].as_array().unwrap();
    assert_eq!(operations.len(), 8);
    assert_eq!(operations[2]["name"], "DRAGPulse");
    assert_eq!(operations[2]["amplitude"], 0.125);
    assert_eq!(operations[7]["acq_label"], "q0");

    let hardware = hardware(HARDWARE, JSON);
    let mut compiled = ptr::dangling_mut();
    // SAFETY: both handles are live, and `compiled` can be written to.
    let status = unsafe { qrace_control_qblox_compile(timed.get(), hardware.get(), &mut compiled) };
    let compiled = take(status, compiled).unwrap().to_json();
    let program = &compiled["cluster0"]["modules"]["4"]["sequencers"]["0"]["sequence"]["program"];
    assert!(program.as_str().unwrap().contains("acquire"), "{program}");
}

fn repeat(
    schedule: &Handle<QraceControlSchedule>,
    repetitions: u32,
) -> Outcome<QraceControlSchedule> {
    let mut repeated = ptr::dangling_mut();
    // SAFETY: the handle is live, and `repeated` can be written to.
    let status = unsafe {
        qrace_control_schedule_with_repetitions(schedule.get(), repetitions, &mut repeated)
    };
    take(status, repeated)
}

#[test]
fn a_copy_of_a_schedule_is_run_as_many_times_as_it_is_told() {
    let schedule = schedule(GATES);

    let repeated = repeat(&schedule, 7).unwrap();

    assert_eq!(repeated.to_json()["repetitions"], 7);
    assert_eq!(
        repeated.to_json()["operations"],
        schedule.to_json()["operations"]
    );
    assert_eq!(schedule.to_json()["repetitions"], 1024);
    let timed = compile_to_device(&repeated, &device(DEVICE, YAML)).unwrap();
    assert_eq!(timed.to_json()["repetitions"], 7);
}

#[test]
fn a_copy_that_is_never_run_or_of_no_schedule_is_refused() {
    let schedule = schedule(GATES);
    let (status, message) = repeat(&schedule, 0).err().unwrap();
    assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
    assert!(message.contains("repetitions"), "{message}");

    let mut repeated = ptr::dangling_mut();
    // SAFETY: null pointers are what the calls are given on purpose.
    unsafe {
        assert_eq!(
            qrace_control_schedule_with_repetitions(ptr::null(), 2, &mut repeated),
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT
        );
        assert!(repeated.is_null());
        assert_eq!(
            qrace_control_schedule_with_repetitions(schedule.get(), 2, ptr::null_mut()),
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT
        );
    }
}

#[test]
fn what_cannot_be_compiled_fails_with_its_status_and_leaves_no_handle() {
    let cases = [
        (
            GATES.replace("\"qubit\": \"q0\"", "\"qubit\": \"q9\""),
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT,
            "'q9'",
        ),
        (
            GATES.replace(
                "\"acq_label\"",
                "\"acq_protocol\": \"LongTimeTrace\", \"acq_label\"",
            ),
            QraceControlStatus::QRACE_CONTROL_UNSUPPORTED,
            "LongTimeTrace",
        ),
    ];
    let device = device(DEVICE, YAML);
    for (gates, expected_status, expected_text) in cases {
        let (status, message) = compile_to_device(&schedule(&gates), &device).err().unwrap();

        assert_eq!(status, expected_status, "{message}");
        assert!(message.contains(expected_text), "{message}");
    }
}

#[test]
fn a_null_pointer_is_invalid_input_and_an_output_is_nulled() {
    let gates = schedule(GATES);
    let mut timed = ptr::dangling_mut();

    // SAFETY: a null pointer is what the call is given on purpose; the others are valid.
    let status = unsafe { qrace_control_compile_to_device(gates.get(), ptr::null(), &mut timed) };

    assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
    assert!(timed.is_null());
    assert!(
        get_last_error().contains("'device' is null"),
        "{}",
        get_last_error()
    );
    let device = device(DEVICE, YAML);
    // SAFETY: as above.
    let status =
        unsafe { qrace_control_compile_to_device(gates.get(), device.get(), ptr::null_mut()) };
    assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
}

#[test]
fn a_document_is_read_from_either_format_and_written_back_as_json() {
    let from_yaml = hardware(&yaml_of(HARDWARE), YAML).to_json();
    assert_eq!(from_yaml, hardware(HARDWARE, JSON).to_json());
    assert!(from_yaml["connectivity"].is_object());
    let device_json = device(DEVICE, YAML).to_json();
    assert_eq!(
        device(&device_json.to_string(), JSON).to_json(),
        device_json
    );

    let gates = schedule(GATES);
    assert_eq!(
        schedule(&gates.to_json().to_string()).to_json(),
        gates.to_json()
    );
    let compiled = compile_to_device(&gates, &device(DEVICE, YAML)).unwrap();
    assert_eq!(
        timed(&compiled.to_json().to_string()).to_json(),
        compiled.to_json()
    );
}

fn yaml_of(json: &str) -> String {
    // JSON is YAML too, as long as it is not read as JSON.
    format!("# a hardware configuration\n{json}")
}

#[test]
fn a_document_that_is_wrong_is_refused_and_leaves_no_handle() {
    let unknown = GATES.replace("X90", "X91");
    let cases = [
        (
            read(qrace_control_schedule_read, &unknown, JSON).err(),
            "no operation named 'X91'",
        ),
        (
            read(
                qrace_control_schedule_read,
                r#"{"name": "s", "repetitions": 1, "colocks": {}}"#,
                JSON,
            )
            .err(),
            "colocks",
        ),
        (
            read(qrace_control_timed_schedule_read, "[1]", JSON).err(),
            "timed schedule",
        ),
        (
            read(
                qrace_control_hardware_config_read,
                r#"{"hardware_description": 3}"#,
                JSON,
            )
            .err(),
            "hardware",
        ),
        (
            read(qrace_control_device_config_read, "elements: 3", YAML).err(),
            "device",
        ),
        (
            read(
                qrace_control_hardware_config_read,
                HARDWARE,
                QraceControlFormat::QRACE_CONTROL_FORMAT_TOML,
            )
            .err(),
            "a hardware configuration is read from JSON or YAML, not from TOML",
        ),
        (
            read(qrace_control_schedule_read, GATES, YAML).err(),
            "a schedule is read from JSON, not from YAML",
        ),
    ];
    for (failure, message) in cases {
        let (status, text) = failure.expect("the document was read");

        assert_eq!(
            status,
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT,
            "{text}"
        );
        assert!(text.contains(message), "{text}");
    }
    let mut config = ptr::dangling_mut();
    // SAFETY: null pointers are what the calls are given on purpose.
    unsafe {
        assert_eq!(
            qrace_control_hardware_config_read(ptr::null(), JSON, &mut config),
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT
        );
        assert!(config.is_null());
        let text = c"{}".as_ptr();
        assert_eq!(
            qrace_control_schedule_read(text, JSON, ptr::null_mut()),
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT
        );
        let mut json = ptr::null_mut();
        assert_eq!(
            qrace_control_schedule_to_json(ptr::null(), &mut json),
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT
        );
        qrace_control_schedule_free(ptr::null_mut());
        qrace_control_hardware_config_free(ptr::null_mut());
    }
}

#[test]
fn a_document_is_checked_for_its_ranges_when_it_is_read() {
    let mut config: Value = serde_json::from_str(HARDWARE).unwrap();
    let modules = &mut config["hardware_description"]["cluster0"]["modules"];
    let module = modules.as_object_mut().unwrap().remove("4").unwrap();
    modules["99"] = module;
    let (status, message) = read(
        qrace_control_hardware_config_read,
        &config.to_string(),
        JSON,
    )
    .err()
    .unwrap();
    assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
    assert!(message.contains("slot 99"), "{message}");

    let never = GATES.replace("\"repetitions\": 1024", "\"repetitions\": 0");
    assert_ne!(never, GATES);
    let (status, message) = read(qrace_control_schedule_read, &never, JSON)
        .err()
        .unwrap();
    assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
    assert!(message.contains("repetitions"), "{message}");
}
