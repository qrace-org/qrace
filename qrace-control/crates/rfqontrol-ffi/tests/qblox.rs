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

//! The C ABI as a C caller uses it, against an emulated cluster.

use std::collections::BTreeMap;
use std::ffi::{CStr, CString, c_char};
use std::ptr;

use rfqontrol_emulator::qblox::{ClusterConfig, ClusterEmulator, ModuleType};
use rfqontrol_ffi::{
    RfqQbloxCluster, RfqStatus, rfq_free_string, rfq_last_error_message, rfq_qblox_arm_sequencer,
    rfq_qblox_check_error_queue, rfq_qblox_close, rfq_qblox_connect, rfq_qblox_get_acquisitions,
    rfq_qblox_get_identity, rfq_qblox_get_modules, rfq_qblox_get_sequencer_status,
    rfq_qblox_start_sequencer, rfq_qblox_stop_sequencer, rfq_qblox_upload_sequence,
    rfq_qblox_wait_for_sequencer,
};
use serde_json::Value;

const TIMEOUT_MS: u32 = 5000;
const QCM_SLOT: u32 = 2;
const QRM_SLOT: u32 = 4;
const SEQUENCER: u32 = 0;
const SEQUENCE: &str = r#"{
    "program": "move 0, R0\nacquire 0, R0, 100\nstop",
    "waveforms": {"block": {"data": [0.5, 0.5, 0.5, 0.5], "index": 0}},
    "weights": {},
    "acquisitions": {"averaged": {"num_bins": 3, "index": 0}}
}"#;

fn start_emulator() -> ClusterEmulator {
    ClusterEmulator::start(&ClusterConfig {
        modules: BTreeMap::from([(QCM_SLOT, ModuleType::Qcm), (QRM_SLOT, ModuleType::Qrm)]),
        ..ClusterConfig::default()
    })
    .unwrap()
}

fn connect(emulator: &ClusterEmulator) -> *mut RfqQbloxCluster {
    let address = CString::new(emulator.get_address()).unwrap();
    let mut cluster = ptr::null_mut();
    // SAFETY: `address` is a C string and `cluster` is a local the callee may write to.
    let status = unsafe { rfq_qblox_connect(address.as_ptr(), TIMEOUT_MS, &mut cluster) };
    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    assert!(!cluster.is_null());
    cluster
}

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

#[test]
fn a_sequence_runs_through_the_c_abi() {
    let emulator = start_emulator();
    let cluster = connect(&emulator);
    let sequence = CString::new(SEQUENCE).unwrap();
    let mut json = ptr::null_mut();

    // SAFETY: `cluster` is open until closed below; every pointer passed is valid for its call.
    unsafe {
        assert_eq!(
            rfq_qblox_get_identity(cluster, &mut json),
            RfqStatus::RFQ_OK
        );
        let identity = take_json(json);
        assert_eq!(identity["manufacturer"], "Qblox");
        assert_eq!(identity["scpi_version"]["major"], 1);

        assert_eq!(rfq_qblox_get_modules(cluster, &mut json), RfqStatus::RFQ_OK);
        let modules = take_json(json);
        assert_eq!(modules["2"]["model"], "cluster_qcm");
        assert_eq!(modules["4"]["model"], "cluster_qrm");

        let status = rfq_qblox_upload_sequence(cluster, QRM_SLOT, SEQUENCER, sequence.as_ptr());
        assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
        assert_eq!(
            rfq_qblox_arm_sequencer(cluster, QRM_SLOT, SEQUENCER),
            RfqStatus::RFQ_OK
        );
        assert_eq!(
            rfq_qblox_get_sequencer_status(cluster, QRM_SLOT, SEQUENCER, &mut json),
            RfqStatus::RFQ_OK
        );
        assert_eq!(take_json(json)["state"], "ARMED");

        assert_eq!(
            rfq_qblox_start_sequencer(cluster, QRM_SLOT, SEQUENCER),
            RfqStatus::RFQ_OK
        );
        assert_eq!(
            rfq_qblox_wait_for_sequencer(cluster, QRM_SLOT, SEQUENCER, TIMEOUT_MS, &mut json),
            RfqStatus::RFQ_OK
        );
        let stopped = take_json(json);
        assert_eq!(stopped["state"], "STOPPED");
        assert_eq!(stopped["status"], "OKAY");

        assert_eq!(
            rfq_qblox_get_acquisitions(cluster, QRM_SLOT, SEQUENCER, &mut json),
            RfqStatus::RFQ_OK
        );
        let acquisitions = take_json(json);
        let bins = &acquisitions["averaged"]["acquisition"]["bins"];
        assert_eq!(bins["avg_cnt"].as_array().unwrap().len(), 3);
        assert!(bins["integration"]["path0"][0].is_null());

        assert_eq!(
            rfq_qblox_stop_sequencer(cluster, QRM_SLOT, SEQUENCER),
            RfqStatus::RFQ_OK
        );
        assert_eq!(rfq_qblox_check_error_queue(cluster), RfqStatus::RFQ_OK);
        rfq_qblox_close(cluster);
    }
}

#[test]
fn a_failure_gives_a_status_and_a_message() {
    let emulator = start_emulator();
    let cluster = connect(&emulator);
    let bad_program = CString::new(r#"{"program": "fly R0"}"#).unwrap();
    let not_json = CString::new("{").unwrap();

    // SAFETY: `cluster` is open until closed below; every pointer passed is valid for its call.
    unsafe {
        let status = rfq_qblox_upload_sequence(cluster, QCM_SLOT, SEQUENCER, bad_program.as_ptr());
        assert_eq!(status, RfqStatus::RFQ_INSTRUMENT_ERROR);
        assert!(get_last_error().contains("fly"), "{}", get_last_error());

        let status = rfq_qblox_upload_sequence(cluster, QCM_SLOT, SEQUENCER, not_json.as_ptr());
        assert_eq!(status, RfqStatus::RFQ_INVALID_INPUT);
        assert!(get_last_error().contains("sequence_json"));

        assert_eq!(
            rfq_qblox_arm_sequencer(cluster, 7, SEQUENCER),
            RfqStatus::RFQ_INVALID_INPUT
        );
        assert!(get_last_error().contains("slot 7"));
        emulator.push_error("Something broke.");
        assert_eq!(
            rfq_qblox_check_error_queue(cluster),
            RfqStatus::RFQ_INSTRUMENT_ERROR
        );
        assert_eq!(get_last_error(), "instrument error: Something broke.");
        rfq_qblox_close(cluster);
    }
}

#[test]
fn a_failed_connection_leaves_a_null_handle() {
    let unsupported = ClusterEmulator::start(&ClusterConfig {
        idn: "Acme,Cluster MM,1,swVersion=1.0.0".to_owned(),
        ..ClusterConfig::default()
    })
    .unwrap();
    let address = CString::new(unsupported.get_address()).unwrap();
    let mut cluster = ptr::dangling_mut();

    // SAFETY: `address` is a C string and `cluster` is a local the callee may write to.
    let status = unsafe { rfq_qblox_connect(address.as_ptr(), TIMEOUT_MS, &mut cluster) };

    assert_eq!(status, RfqStatus::RFQ_UNSUPPORTED);
    assert!(cluster.is_null());
    assert!(get_last_error().starts_with("unsupported: "));
}

#[test]
fn null_pointers_are_invalid_input_not_a_crash() {
    let emulator = start_emulator();
    let cluster = connect(&emulator);
    let mut json = ptr::null_mut();
    let mut handle = ptr::null_mut();

    // SAFETY: null is what these calls are documented to reject; `cluster` is open until closed.
    unsafe {
        assert_eq!(
            rfq_qblox_connect(ptr::null(), TIMEOUT_MS, &mut handle),
            RfqStatus::RFQ_INVALID_INPUT
        );
        assert!(get_last_error().contains("'address' is null"));
        assert_eq!(
            rfq_qblox_get_identity(ptr::null(), &mut json),
            RfqStatus::RFQ_INVALID_INPUT
        );
        assert_eq!(
            rfq_qblox_get_identity(cluster, ptr::null_mut()),
            RfqStatus::RFQ_INVALID_INPUT
        );
        assert_eq!(
            rfq_qblox_upload_sequence(cluster, QCM_SLOT, SEQUENCER, ptr::null()),
            RfqStatus::RFQ_INVALID_INPUT
        );
        assert_eq!(
            rfq_qblox_arm_sequencer(ptr::null_mut(), QCM_SLOT, SEQUENCER),
            RfqStatus::RFQ_INVALID_INPUT
        );
        rfq_free_string(ptr::null_mut());
        rfq_qblox_close(ptr::null_mut());
        rfq_qblox_close(cluster);
    }
}

#[test]
fn the_last_error_message_is_empty_before_any_failure() {
    assert_eq!(get_last_error(), "");
}
