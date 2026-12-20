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
    rfq_qblox_check_error_queue, rfq_qblox_close, rfq_qblox_compile, rfq_qblox_connect,
    rfq_qblox_delete_acquisition_data, rfq_qblox_get_acquisitions, rfq_qblox_get_identity,
    rfq_qblox_get_modules, rfq_qblox_get_results, rfq_qblox_get_sequencer_status,
    rfq_qblox_join_bits, rfq_qblox_prepare, rfq_qblox_start, rfq_qblox_start_all_sequencers,
    rfq_qblox_start_sequencer, rfq_qblox_stop_all_sequencers, rfq_qblox_stop_sequencer,
    rfq_qblox_store_scope_acquisition, rfq_qblox_upload_sequence, rfq_qblox_wait_done,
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

const SCHEDULE: &str = r#"{
    "name": "readout", "repetitions": 4, "clocks": {"q0.01": 5e7, "q0.ro": 3e7},
    "operations": [
        {"time": 0, "name": "DRAGPulse", "amplitude": 0.5, "beta": 1e-10, "duration": 2e-8, "port": "q0:mw", "clock": "q0.01"},
        {"time": 2e-8, "name": "SquarePulse", "amplitude": 0.25, "duration": 3e-7, "port": "q0:res", "clock": "q0.ro"},
        {"time": 1.2e-7, "name": "IQIntegration", "duration": 3e-7, "acq_label": "m0", "port": "q0:res", "clock": "q0.ro"}
    ]
}"#;
const HARDWARE_CONFIG_YAML: &str = "
hardware_description:
  cluster0:
    instrument_type: Cluster
    ref: internal
    modules:
      2: {instrument_type: QCM}
      4: {instrument_type: QRM}
hardware_options: {}
connectivity:
  graph:
    - [cluster0.module2.complex_output_0, 'q0:mw']
    - [cluster0.module4.complex_output_0, 'q0:res']
    - [cluster0.module4.complex_input_0, 'q0:res']
";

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
        // Nothing is connected to the input: the sequencer acquires silence.
        assert_eq!(bins["integration"]["path0"][0], 0.0);

        assert_eq!(
            rfq_qblox_stop_sequencer(cluster, QRM_SLOT, SEQUENCER),
            RfqStatus::RFQ_OK
        );
        assert_eq!(rfq_qblox_check_error_queue(cluster), RfqStatus::RFQ_OK);
        rfq_qblox_close(cluster);
    }
}

#[test]
fn every_sequencer_is_started_and_stopped_and_a_scope_kept_through_the_c_abi() {
    let emulator = start_emulator();
    let cluster = connect(&emulator);
    let sequence = CString::new(SEQUENCE).unwrap();
    let name = CString::new("averaged").unwrap();
    let mut json = ptr::null_mut();

    // SAFETY: `cluster` is open until closed below; every pointer passed is valid for its call.
    unsafe {
        let status = rfq_qblox_upload_sequence(cluster, QRM_SLOT, SEQUENCER, sequence.as_ptr());
        assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
        rfq_qblox_arm_sequencer(cluster, QRM_SLOT, SEQUENCER);
        assert_eq!(rfq_qblox_start_all_sequencers(cluster), RfqStatus::RFQ_OK);
        let status =
            rfq_qblox_wait_for_sequencer(cluster, QRM_SLOT, SEQUENCER, TIMEOUT_MS, &mut json);
        assert_eq!(status, RfqStatus::RFQ_OK);
        assert_eq!(take_json(json)["state"], "STOPPED");

        let status = rfq_qblox_store_scope_acquisition(cluster, QRM_SLOT, SEQUENCER, name.as_ptr());
        assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
        rfq_qblox_get_acquisitions(cluster, QRM_SLOT, SEQUENCER, &mut json);
        let scope = &take_json(json)["averaged"]["acquisition"]["scope"];
        assert_eq!(scope["path0"]["data"].as_array().unwrap().len(), 16384);

        let status = rfq_qblox_delete_acquisition_data(cluster, QRM_SLOT, SEQUENCER);
        assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
        rfq_qblox_get_acquisitions(cluster, QRM_SLOT, SEQUENCER, &mut json);
        let bins = &take_json(json)["averaged"]["acquisition"]["bins"];
        assert!(
            bins["avg_cnt"]
                .as_array()
                .unwrap()
                .iter()
                .all(|count| count == 0)
        );

        rfq_qblox_arm_sequencer(cluster, QRM_SLOT, SEQUENCER);
        assert_eq!(rfq_qblox_stop_all_sequencers(cluster), RfqStatus::RFQ_OK);
        rfq_qblox_get_sequencer_status(cluster, QRM_SLOT, SEQUENCER, &mut json);
        assert_eq!(take_json(json)["state"], "STOPPED");
        assert_eq!(rfq_qblox_check_error_queue(cluster), RfqStatus::RFQ_OK);
        rfq_qblox_close(cluster);
    }
}

#[test]
fn a_schedule_is_compiled_and_run_through_the_c_abi() {
    let emulator = start_emulator();
    let cluster = connect(&emulator);
    let schedule = CString::new(SCHEDULE).unwrap();
    let config = CString::new(HARDWARE_CONFIG_YAML).unwrap();
    let mut json = ptr::null_mut();

    // SAFETY: `cluster` is open until closed below; every pointer passed is valid for its call.
    unsafe {
        let status = rfq_qblox_compile(schedule.as_ptr(), config.as_ptr(), &mut json);
        assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
        let compiled = take_json(json);
        let program =
            &compiled["cluster0"]["modules"]["4"]["sequencers"]["0"]["sequence"]["program"];
        assert!(program.as_str().unwrap().contains("acquire"), "{program}");
        let instructions = CString::new(compiled["cluster0"].to_string()).unwrap();

        let status = rfq_qblox_prepare(cluster, instructions.as_ptr());
        assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
        let status = rfq_qblox_start(cluster, instructions.as_ptr());
        assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
        let status = rfq_qblox_wait_done(cluster, instructions.as_ptr(), TIMEOUT_MS);
        assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());

        assert_eq!(
            rfq_qblox_get_acquisitions(cluster, QRM_SLOT, SEQUENCER, &mut json),
            RfqStatus::RFQ_OK
        );
        let acquisitions = take_json(json);
        assert_eq!(
            acquisitions["0"]["acquisition"]["bins"]["avg_cnt"]
                .as_array()
                .unwrap()
                .len(),
            1
        );

        let status = rfq_qblox_get_results(cluster, instructions.as_ptr(), &mut json);
        assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
        let results = take_json(json);
        assert_eq!(results["m0"]["protocol"], "SSBIntegrationComplex");
        assert_eq!(results["m0"]["bin_mode"], "average");
        assert_eq!(results["m0"]["repetitions"], 1);
        // Nothing is connected to the input: one point, of silence.
        assert_eq!(results["m0"]["values"], serde_json::json!([[0.0, 0.0]]));
        rfq_qblox_close(cluster);
    }
}

#[test]
fn the_bits_of_a_register_are_joined_through_the_c_abi() {
    let get_bit = |values: &str| {
        format!(
            r#"{{"protocol": "ThresholdedIQIntegration", "bin_mode": "append", "repetitions": 3,
                "values": {values}}}"#
        )
    };
    let results = format!(
        r#"{{"c[0]": {}, "c[2]": {}, "c[63]": {}, "d": {},
            "iq": {{"protocol": "SSBIntegrationComplex", "bin_mode": "average", "repetitions": 1,
                    "values": [[0.5, null]]}}}}"#,
        get_bit("[1, 0, 1]"),
        get_bit("[0.0, 1.0, 1.0]"),
        get_bit("[0, 0, 1]"),
        get_bit("[1, null, 1]"),
    );
    let results = CString::new(results).unwrap();
    let join = |register: &str| {
        let register = CString::new(register).unwrap();
        let mut json = ptr::null_mut();
        // SAFETY: both are zero-terminated strings, and `json` is a pointer that can be
        // written to.
        let status = unsafe { rfq_qblox_join_bits(results.as_ptr(), register.as_ptr(), &mut json) };
        if status == RfqStatus::RFQ_OK {
            Ok(take_json(json).to_string())
        } else {
            assert!(json.is_null());
            Err((status, get_last_error()))
        }
    };

    // Bit 63 is past what a float holds: the number is written whole.
    assert_eq!(join("c").unwrap(), "[1,4,9223372036854775813]");
    assert_eq!(
        join("d").unwrap_err(),
        (
            RfqStatus::RFQ_INVALID_INPUT,
            "invalid input: 'd' is NaN in repetition 1, not 0 or 1: was it acquired?".to_owned()
        )
    );
    assert_eq!(
        join("iq").unwrap_err(),
        (
            RfqStatus::RFQ_INVALID_INPUT,
            "invalid input: 'iq' is not a bit: it is measured with the protocol \
             SSBIntegrationComplex, not with ThresholdedIQIntegration"
                .to_owned()
        )
    );
    let (status, message) = join("e").unwrap_err();
    assert_eq!(status, RfqStatus::RFQ_INVALID_INPUT);
    assert!(
        message.starts_with("invalid input: the results have no bit of 'e'"),
        "{message}"
    );

    let not_results = CString::new(r#"{"c": 1}"#).unwrap();
    let register = CString::new("c").unwrap();
    let mut json = ptr::null_mut();
    // SAFETY: as above; null pointers are refused, not read.
    unsafe {
        let status = rfq_qblox_join_bits(not_results.as_ptr(), register.as_ptr(), &mut json);
        assert_eq!(status, RfqStatus::RFQ_INVALID_INPUT);
        assert!(
            get_last_error().starts_with(
                "invalid input: 'results_json' is not what 'rfq_qblox_get_results' returns: "
            ),
            "{}",
            get_last_error()
        );
        for (results, register, json) in [
            (ptr::null(), register.as_ptr(), &raw mut json),
            (results.as_ptr(), ptr::null(), &raw mut json),
            (results.as_ptr(), register.as_ptr(), ptr::null_mut()),
        ] {
            assert_eq!(
                rfq_qblox_join_bits(results, register, json),
                RfqStatus::RFQ_INVALID_INPUT
            );
        }
    }
}

#[test]
fn a_schedule_that_cannot_be_compiled_gives_a_status_and_a_message() {
    let config = CString::new(HARDWARE_CONFIG_YAML).unwrap();
    let cases = [
        ("not json", RfqStatus::RFQ_INVALID_INPUT, "timed schedule"),
        // The port is not in the hardware configuration.
        (
            r#"{"name": "s", "repetitions": 1, "clocks": {"q1.01": 5e7}, "operations": [
                {"time": 0, "name": "SquarePulse", "amplitude": 0.5, "duration": 2e-8, "port": "q1:mw", "clock": "q1.01"}]}"#,
            RfqStatus::RFQ_INVALID_INPUT,
            "q1:mw",
        ),
    ];
    for (schedule, expected_status, expected_text) in cases {
        let schedule = CString::new(schedule).unwrap();
        let mut json = ptr::null_mut();

        // SAFETY: every pointer passed is valid for the call.
        let status = unsafe { rfq_qblox_compile(schedule.as_ptr(), config.as_ptr(), &mut json) };

        assert_eq!(status, expected_status, "{}", get_last_error());
        assert!(
            get_last_error().contains(expected_text),
            "{}",
            get_last_error()
        );
        assert!(json.is_null());
    }
}

#[test]
fn instructions_that_are_not_instructions_are_invalid_input() {
    let emulator = start_emulator();
    let cluster = connect(&emulator);
    let instructions = CString::new(r#"{"modules": 3}"#).unwrap();

    // SAFETY: `cluster` is open until closed below; every pointer passed is valid for its call.
    unsafe {
        for status in [
            rfq_qblox_prepare(cluster, instructions.as_ptr()),
            rfq_qblox_start(cluster, instructions.as_ptr()),
            rfq_qblox_wait_done(cluster, instructions.as_ptr(), TIMEOUT_MS),
            rfq_qblox_prepare(cluster, ptr::null()),
            rfq_qblox_prepare(ptr::null_mut(), instructions.as_ptr()),
        ] {
            assert_eq!(status, RfqStatus::RFQ_INVALID_INPUT, "{}", get_last_error());
        }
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
