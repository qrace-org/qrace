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

//! Documents, configurations and arguments, read, checked and refused.

use std::ffi::CString;
use std::ptr;

use crate::utils::{
    Documents, get_device_state, get_message, read, read_document, start_twin, take, try_open,
    try_read,
};
use qrace_tuner_ffi::*;
use serde_json::Value;
use serde_json::json;

#[test]
fn a_document_is_checked_as_it_is_read_and_written_back_as_json() {
    let device = read_document(
        qrace_tuner_device_config_read,
        &read("device_config.toml"),
        QraceControlFormat::QRACE_CONTROL_FORMAT_TOML,
    );
    let mut text = ptr::null_mut();
    // SAFETY: `device` is live, and `text` can be written to.
    let status = unsafe { qrace_tuner_device_config_to_json(device, &mut text) };
    assert_eq!(status, QraceTunerStatus::QRACE_TUNER_OK);
    let json = take(text);
    let again = read_document(
        qrace_tuner_device_config_read,
        &json,
        QraceControlFormat::QRACE_CONTROL_FORMAT_JSON,
    );
    // SAFETY: each is live, and freed once.
    unsafe {
        qrace_tuner_device_config_free(device);
        qrace_tuner_device_config_free(again);
    }
    let spi = read_document(
        qrace_tuner_spi_config_read,
        &read("spi_config.toml"),
        QraceControlFormat::QRACE_CONTROL_FORMAT_TOML,
    );
    // SAFETY: `spi` is live, and `text` can be written to.
    let status = unsafe { qrace_tuner_spi_config_to_json(spi, &mut text) };
    assert_eq!(status, QraceTunerStatus::QRACE_TUNER_OK);
    let written: Value = serde_json::from_str(&take(text)).unwrap();
    assert_eq!(written["q06_q07"]["ramp_rate"], json!(10e-3), "{written}");
    // SAFETY: `spi` is live, and freed once.
    unsafe { qrace_tuner_spi_config_free(spi) };

    let refused = [
        try_read(
            qrace_tuner_device_config_read,
            "[device.resonators]",
            QraceControlFormat::QRACE_CONTROL_FORMAT_TOML,
        )
        .err(),
        try_read(
            qrace_tuner_device_config_read,
            "device: {}",
            QraceControlFormat::QRACE_CONTROL_FORMAT_YAML,
        )
        .err(),
        try_read(
            qrace_tuner_node_config_read,
            "t1 = 5",
            QraceControlFormat::QRACE_CONTROL_FORMAT_TOML,
        )
        .err(),
        try_read(
            qrace_tuner_limits_read,
            "max_current = 1e-3",
            QraceControlFormat::QRACE_CONTROL_FORMAT_TOML,
        )
        .err(),
        try_read(
            qrace_tuner_spi_config_read,
            "[c]\nspi_module_number = 16\ndac_name = \"dac0\"",
            QraceControlFormat::QRACE_CONTROL_FORMAT_TOML,
        )
        .err(),
        try_read(
            qrace_tuner_hardware_config_read,
            "{}",
            QraceControlFormat::QRACE_CONTROL_FORMAT_TOML,
        )
        .err(),
        try_read(
            qrace_tuner_hardware_config_read,
            "{\"bad\": 1}",
            QraceControlFormat::QRACE_CONTROL_FORMAT_JSON,
        )
        .err(),
        try_read(
            qrace_tuner_device_state_read,
            "{\"cs\": {\"q0\": {\"t1\": \"done\"}}}",
            QraceControlFormat::QRACE_CONTROL_FORMAT_JSON,
        )
        .err(),
    ];
    for refused in refused {
        let (status, message) = refused.expect("the document is refused");
        assert_eq!(
            status,
            QraceTunerStatus::QRACE_TUNER_INVALID_INPUT,
            "{message}"
        );
    }
}

#[test]
fn a_device_state_is_written_as_a_seed_file_or_refused() {
    let read = |text| {
        read_document(
            qrace_tuner_device_state_read,
            text,
            QraceControlFormat::QRACE_CONTROL_FORMAT_JSON,
        )
    };
    let named = read(r#"{"transmons": {"q12": {"clock_freqs": {"f01": 5e9}}}}"#);
    let unnamed = read(r#"{"transmons": {"left": {}}}"#);
    let mut text = ptr::null_mut();

    // SAFETY: both states are live, and `text` can be written to.
    let status = unsafe { qrace_tuner_device_state_to_calibration_seed(named, &mut text) };
    assert_eq!(status, QraceTunerStatus::QRACE_TUNER_OK);
    let seed = take(text);
    assert!(
        seed.contains("name = \"q12\"\nfrequency = 5000000000.0"),
        "{seed}"
    );
    // SAFETY: as above.
    let status = unsafe { qrace_tuner_device_state_to_calibration_seed(unnamed, &mut text) };
    assert_eq!(status, QraceTunerStatus::QRACE_TUNER_INVALID_INPUT);
    assert!(text.is_null());

    // SAFETY: each state is freed once.
    unsafe {
        qrace_tuner_device_state_free(named);
        qrace_tuner_device_state_free(unnamed);
    }
}

#[test]
fn a_session_is_opened_with_each_field_of_its_configuration() {
    let (_twin, address) = start_twin();
    let documents = Documents::new(&["q06"], &address);
    let folder = tempfile::tempdir().unwrap();
    let output = CString::new(folder.path().join("run").to_str().unwrap()).unwrap();
    let start = read_document(
        qrace_tuner_device_state_read,
        r#"{"transmons": {"q06": {"rxy": {"amp180": 0.25}}}}"#,
        QraceControlFormat::QRACE_CONTROL_FORMAT_JSON,
    );
    let names = ["t1", "rabi_oscillations"].map(|name| CString::new(name).unwrap());
    let after = [names[1].as_ptr()];
    let config = documents.make_config();
    // SAFETY: `config` and `start` are live, and each text is a string.
    let statuses = unsafe {
        [
            qrace_tuner_session_config_set_start(config, start),
            qrace_tuner_session_config_set_output(config, output.as_ptr()),
            qrace_tuner_session_config_set_timeout(config, 5_000),
            qrace_tuner_session_config_add_dependency(config, names[0].as_ptr(), after.as_ptr(), 1),
        ]
    };
    assert_eq!(statuses, [QraceTunerStatus::QRACE_TUNER_OK; 4]);
    // SAFETY: `start` is live, and freed once: the configuration holds a copy.
    unsafe { qrace_tuner_device_state_free(start) };
    let session = try_open(config).unwrap_or_else(|(_, message)| panic!("{message}"));

    assert_eq!(
        get_device_state(session)["transmons"]["q06"]["rxy"]["amp180"],
        json!(0.25)
    );
    assert!(folder.path().join("run/results.json").exists());
    // SAFETY: the session is open and not in use.
    unsafe { qrace_tuner_close(session) };
}

#[test]
fn a_session_is_held_to_the_limits_of_its_configuration() {
    let (_twin, address) = start_twin();
    let documents = Documents::new(&["q06"], &address);
    let limits = read_document(
        qrace_tuner_limits_read,
        &read("limits.toml").replace("readout = 1.0", "readout = 0.01"),
        QraceControlFormat::QRACE_CONTROL_FORMAT_TOML,
    );
    let config = documents.make_config();
    let mut text = ptr::null_mut();
    // SAFETY: `config` and `limits` are live, and `text` can be written to.
    unsafe {
        let status = qrace_tuner_session_config_set_limits(config, limits);
        assert_eq!(status, QraceTunerStatus::QRACE_TUNER_OK);
        let status = qrace_tuner_limits_to_json(limits, &mut text);
        assert_eq!(status, QraceTunerStatus::QRACE_TUNER_OK);
    }
    let written: Value = serde_json::from_str(&take(text)).unwrap();
    assert_eq!(
        written["max_amplitude"]["readout"],
        json!(0.01),
        "{written}"
    );
    // SAFETY: `limits` is live, and freed once: the configuration holds a copy.
    unsafe { qrace_tuner_limits_free(limits) };
    let session = try_open(config).unwrap_or_else(|(_, message)| panic!("{message}"));
    let node = CString::new("resonator_spectroscopy").unwrap();
    let mut run = ptr::null_mut();

    // SAFETY: the session is open, `node` is a string, and `run` can be written to.
    let status = unsafe { qrace_tuner_run_node(session, node.as_ptr(), &mut run) };

    let message = get_message();
    assert_eq!(
        status,
        QraceTunerStatus::QRACE_TUNER_INVALID_INPUT,
        "{message}"
    );
    assert!(message.contains("max_amplitude"), "{message}");
    assert!(run.is_null());
    // SAFETY: the session is open and not in use.
    unsafe { qrace_tuner_close(session) };
}

#[test]
fn a_configuration_that_cannot_be_used_is_refused() {
    let (_twin, address) = start_twin();
    let documents = Documents::new(&["q06"], &address);
    let no_qubits = Documents::new(&[], &address);
    let empty = CString::new("").unwrap();
    let no_output = documents.make_config();
    let no_rack = documents.make_config();
    let coupler = CString::new("q06_q07").unwrap();
    // SAFETY: each configuration is live, and each text a string.
    let statuses = unsafe {
        [
            qrace_tuner_session_config_set_output(no_output, empty.as_ptr()),
            qrace_tuner_session_config_set_couplers(no_rack, [coupler.as_ptr()].as_ptr(), 1),
        ]
    };
    assert_eq!(statuses, [QraceTunerStatus::QRACE_TUNER_OK; 2]);

    let configs = [
        documents.make_config_without_cluster(),
        no_qubits.make_config(),
        no_output,
        no_rack,
    ];

    for config in configs {
        let (status, message) = try_open(config).expect_err("the configuration is refused");
        assert_eq!(
            status,
            QraceTunerStatus::QRACE_TUNER_INVALID_INPUT,
            "{message}"
        );
    }
}

#[test]
fn a_cluster_given_twice_keeps_its_first_address() {
    let (_twin, address) = start_twin();
    let documents = Documents::new(&["q06"], &address);
    let config = documents.make_config();
    let (cluster, nowhere) = (c"cluster0", c"127.0.0.1:1");

    // SAFETY: `config` is live, and each text is a string.
    let status = unsafe {
        qrace_tuner_session_config_add_cluster(config, cluster.as_ptr(), nowhere.as_ptr())
    };

    assert_eq!(status, QraceTunerStatus::QRACE_TUNER_INVALID_INPUT);
    let session = try_open(config).unwrap_or_else(|(_, message)| panic!("{message}"));
    // SAFETY: the session is open and not in use.
    unsafe { qrace_tuner_close(session) };
}

#[test]
fn what_a_configuration_cannot_take_is_refused_as_it_is_set() {
    let documents = Documents::new(&["q06"], "127.0.0.1");
    let config = documents.make_config();
    let node = CString::new("t1").unwrap();
    let mut other = ptr::dangling_mut();

    // SAFETY: `config` is live, null is refused, each text is a string, and `other` can be written to.
    let statuses = unsafe {
        [
            documents.add_cluster(config),
            qrace_tuner_session_config_set_timeout(config, 0),
            qrace_tuner_session_config_set_spi(config, ptr::null(), ptr::null()),
            qrace_tuner_session_config_set_couplers(config, ptr::null(), 1),
            qrace_tuner_session_config_set_timeout(ptr::null_mut(), 1),
            qrace_tuner_session_config_new(
                [node.as_ptr()].as_ptr(),
                1,
                ptr::null(),
                documents.hardware,
                &mut other,
            ),
            qrace_tuner_session_config_new(
                ptr::null(),
                1,
                documents.device,
                documents.hardware,
                &mut other,
            ),
        ]
    };

    assert_eq!(statuses, [QraceTunerStatus::QRACE_TUNER_INVALID_INPUT; 7]);
    assert!(other.is_null());
    // SAFETY: `config` is live, and is freed once.
    unsafe {
        let add =
            || qrace_tuner_session_config_add_dependency(config, node.as_ptr(), ptr::null(), 0);
        assert_eq!(add(), QraceTunerStatus::QRACE_TUNER_OK);
        assert_eq!(add(), QraceTunerStatus::QRACE_TUNER_INVALID_INPUT);
        qrace_tuner_session_config_free(config);
    }
}

#[test]
fn null_is_invalid_input_and_an_output_is_null_after_a_call_that_fails() {
    let mut session = ptr::dangling_mut();
    let mut dataset = ptr::dangling_mut();
    let mut fits = ptr::dangling_mut();
    let mut tune = ptr::dangling_mut();
    let text = CString::new("t1").unwrap();
    let path = CString::new("/nonexistent").unwrap();
    // SAFETY: null and zero-terminated strings are what the functions take, and the outputs can be written to.
    let statuses = unsafe {
        [
            qrace_tuner_open(ptr::null(), &mut session),
            qrace_tuner_start_tune(ptr::null(), text.as_ptr(), &mut tune),
            qrace_tuner_tune_advance(ptr::null_mut(), &mut false),
            qrace_tuner_get_device_state(ptr::null(), ptr::null_mut()),
            qrace_tuner_analyse(text.as_ptr(), ptr::null(), text.as_ptr(), &mut fits),
            qrace_tuner_run_get_count(ptr::null(), ptr::null_mut()),
        ]
    };

    for status in statuses {
        assert_eq!(status, QraceTunerStatus::QRACE_TUNER_INVALID_INPUT);
    }
    // SAFETY: `path` is a zero-terminated string, and `dataset` can be written to.
    let status = unsafe { qrace_tuner_dataset_read(path.as_ptr(), &mut dataset) };
    assert_eq!(status, QraceTunerStatus::QRACE_TUNER_IO_ERROR);
    assert!(session.is_null() && dataset.is_null() && fits.is_null() && tune.is_null());
    // SAFETY: null is ignored.
    unsafe {
        qrace_tuner_close(ptr::null_mut());
        qrace_tuner_stop(ptr::null());
        qrace_tuner_free_string(ptr::null_mut());
        qrace_tuner_session_config_free(ptr::null_mut());
        qrace_tuner_tune_free(ptr::null_mut());
        qrace_tuner_run_free(ptr::null_mut());
        qrace_tuner_dataset_free(ptr::null_mut());
        qrace_tuner_device_config_free(ptr::null_mut());
    }
}
