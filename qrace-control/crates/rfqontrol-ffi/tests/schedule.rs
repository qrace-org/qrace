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

//! Schedules of gates through the C ABI.

use std::ffi::{CStr, CString, c_char};
use std::ptr;

use rfqontrol_ffi::{
    RfqStatus, rfq_compile_to_device, rfq_free_string, rfq_last_error_message, rfq_qblox_compile,
    rfq_read_device_config, rfq_read_hardware_config, rfq_read_schedule, rfq_read_timed_schedule,
};
use serde_json::Value;

const GATES: &str = include_str!("../../rfqontrol/examples/data/gates.json");
const DEVICE: &str = include_str!("../../rfqontrol/examples/data/device_config.yaml");
const HARDWARE: &str = include_str!("../../rfqontrol/examples/data/hardware_config.json");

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

fn compile_to_device(schedule: &str, device: &str) -> (RfqStatus, *mut c_char) {
    let schedule = CString::new(schedule).unwrap();
    let device = CString::new(device).unwrap();
    let mut json = ptr::null_mut();
    // SAFETY: both strings are zero-terminated and `json` can be written to.
    let status = unsafe { rfq_compile_to_device(schedule.as_ptr(), device.as_ptr(), &mut json) };
    (status, json)
}

#[test]
fn gates_compile_to_a_timed_schedule_the_qblox_compiler_takes() {
    let (status, json) = compile_to_device(GATES, DEVICE);

    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    let timed = take_json(json);
    assert_eq!(timed["repetitions"], 1024);
    assert_eq!(timed["clocks"]["q0.ro"], 7.2e9);
    let operations = timed["operations"].as_array().unwrap();
    assert_eq!(operations.len(), 8);
    assert_eq!(operations[2]["name"], "DRAGPulse");
    assert_eq!(operations[2]["amplitude"], 0.125);
    assert_eq!(operations[7]["acq_label"], "q0");

    let timed = CString::new(timed.to_string()).unwrap();
    let hardware = CString::new(HARDWARE).unwrap();
    let mut json = ptr::null_mut();
    // SAFETY: both strings are zero-terminated and `json` can be written to.
    let status = unsafe { rfq_qblox_compile(timed.as_ptr(), hardware.as_ptr(), &mut json) };
    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    let compiled = take_json(json);
    let program = &compiled["cluster0"]["modules"]["4"]["sequencers"]["0"]["sequence"]["program"];
    assert!(program.as_str().unwrap().contains("acquire"), "{program}");
}

#[test]
fn what_cannot_be_compiled_fails_with_its_status_and_leaves_no_string() {
    let cases = [
        (
            GATES.replace("\"qubit\": \"q0\"", "\"qubit\": \"q9\""),
            DEVICE.to_owned(),
            RfqStatus::RFQ_INVALID_INPUT,
            "'q9'",
        ),
        (
            GATES.replace("X90", "X91"),
            DEVICE.to_owned(),
            RfqStatus::RFQ_INVALID_INPUT,
            "X91",
        ),
        (
            GATES.replace(
                "\"acq_label\"",
                "\"acq_protocol\": \"LongTimeTrace\", \"acq_label\"",
            ),
            DEVICE.to_owned(),
            RfqStatus::RFQ_UNSUPPORTED,
            "LongTimeTrace",
        ),
        (
            GATES.to_owned(),
            "elements: [".to_owned(),
            RfqStatus::RFQ_INVALID_INPUT,
            "device configuration",
        ),
    ];
    for (schedule, device, expected_status, expected_text) in cases {
        let (status, json) = compile_to_device(&schedule, &device);

        assert_eq!(status, expected_status, "{}", get_last_error());
        assert!(json.is_null());
        assert!(
            get_last_error().contains(expected_text),
            "{}",
            get_last_error()
        );
    }
}

#[test]
fn a_null_pointer_is_invalid_input() {
    let schedule = CString::new(GATES).unwrap();
    let mut json = ptr::null_mut();

    // SAFETY: a null pointer is what the call is given on purpose; the others are valid.
    let status = unsafe { rfq_compile_to_device(schedule.as_ptr(), ptr::null(), &mut json) };

    assert_eq!(status, RfqStatus::RFQ_INVALID_INPUT);
    assert!(
        get_last_error().contains("device_config"),
        "{}",
        get_last_error()
    );
    // SAFETY: as above.
    let status =
        unsafe { rfq_compile_to_device(schedule.as_ptr(), schedule.as_ptr(), ptr::null_mut()) };
    assert_eq!(status, RfqStatus::RFQ_INVALID_INPUT);
}

type Reader = unsafe extern "C" fn(*const c_char, *mut *mut c_char) -> RfqStatus;

fn read(reader: Reader, text: &str) -> (RfqStatus, *mut c_char) {
    let text = CString::new(text).unwrap();
    let mut json = ptr::null_mut();
    // SAFETY: the string is zero-terminated and `json` can be written to.
    let status = unsafe { reader(text.as_ptr(), &mut json) };
    (status, json)
}

#[test]
fn a_document_that_is_read_is_written_back_as_the_json_the_compile_functions_take() {
    let (status, json) = read(rfq_read_schedule, GATES);
    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    let gates = take_json(json).to_string();
    let (status, json) = read(rfq_read_device_config, DEVICE);
    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    let device = take_json(json).to_string();
    let (status, json) = compile_to_device(&gates, &device);
    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    let timed = take_json(json).to_string();

    let (status, json) = read(rfq_read_timed_schedule, &timed);
    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    assert_eq!(
        take_json(json),
        serde_json::from_str::<Value>(&timed).unwrap()
    );
    let (status, json) = read(rfq_read_hardware_config, HARDWARE);
    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    assert!(take_json(json)["connectivity"].is_object());
}

#[test]
fn a_document_that_is_wrong_is_refused_and_leaves_no_string() {
    let readers: [(Reader, &str, &str); 4] = [
        (
            rfq_read_schedule,
            r#"{"name": "s", "repetitions": 1, "colocks": {}}"#,
            "colocks",
        ),
        (rfq_read_timed_schedule, "[1]", "timed schedule"),
        (
            rfq_read_hardware_config,
            r#"{"hardware_description": 3}"#,
            "hardware",
        ),
        (rfq_read_device_config, "elements: 3", "device"),
    ];
    for (reader, text, message) in readers {
        let (status, json) = read(reader, text);

        assert_eq!(status, RfqStatus::RFQ_INVALID_INPUT, "{text}");
        assert!(json.is_null());
        assert!(get_last_error().contains(message), "{}", get_last_error());
    }
    for reader in [rfq_read_schedule, rfq_read_hardware_config] {
        // SAFETY: a null pointer is what the call is given on purpose.
        let status = unsafe { reader(ptr::null(), ptr::null_mut()) };
        assert_eq!(status, RfqStatus::RFQ_INVALID_INPUT);
    }
}
