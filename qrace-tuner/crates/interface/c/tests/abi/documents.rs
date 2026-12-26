// This code is part of rfqontrol-tuner.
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

//! Documents, configurations and arguments, read, checked and refused.

use std::ffi::CString;
use std::ptr;

use crate::utils::{
    Documents, get_device_state, read, read_document, start_twin, take, try_open, try_read,
};
use rfqontrol_tuner_ffi::*;
use serde_json::Value;
use serde_json::json;

#[test]
fn a_document_is_checked_as_it_is_read_and_written_back_as_json() {
    let device = read_document(
        rfq_tuner_device_config_read,
        &read("device_config.toml"),
        RfqFormat::RFQ_FORMAT_TOML,
    );
    let mut text = ptr::null_mut();
    // SAFETY: `device` is live, and `text` can be written to.
    let status = unsafe { rfq_tuner_device_config_to_json(device, &mut text) };
    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK);
    let json = take(text);
    let again = read_document(
        rfq_tuner_device_config_read,
        &json,
        RfqFormat::RFQ_FORMAT_JSON,
    );
    // SAFETY: each is live, and freed once.
    unsafe {
        rfq_tuner_device_config_free(device);
        rfq_tuner_device_config_free(again);
    }
    let spi = read_document(
        rfq_tuner_spi_config_read,
        &read("spi_config.toml"),
        RfqFormat::RFQ_FORMAT_TOML,
    );
    // SAFETY: `spi` is live, and `text` can be written to.
    let status = unsafe { rfq_tuner_spi_config_to_json(spi, &mut text) };
    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_OK);
    let written: Value = serde_json::from_str(&take(text)).unwrap();
    assert_eq!(written["q06_q07"]["ramp_rate"], json!(10e-3), "{written}");
    // SAFETY: `spi` is live, and freed once.
    unsafe { rfq_tuner_spi_config_free(spi) };

    let refused = [
        try_read(
            rfq_tuner_device_config_read,
            "[device.resonators]",
            RfqFormat::RFQ_FORMAT_TOML,
        )
        .err(),
        try_read(
            rfq_tuner_device_config_read,
            "device: {}",
            RfqFormat::RFQ_FORMAT_YAML,
        )
        .err(),
        try_read(
            rfq_tuner_node_config_read,
            "t1 = 5",
            RfqFormat::RFQ_FORMAT_TOML,
        )
        .err(),
        try_read(
            rfq_tuner_spi_config_read,
            "[c]\nspi_module_number = 16\ndac_name = \"dac0\"",
            RfqFormat::RFQ_FORMAT_TOML,
        )
        .err(),
        try_read(
            rfq_tuner_hardware_config_read,
            "{}",
            RfqFormat::RFQ_FORMAT_TOML,
        )
        .err(),
        try_read(
            rfq_tuner_hardware_config_read,
            "{\"bad\": 1}",
            RfqFormat::RFQ_FORMAT_JSON,
        )
        .err(),
        try_read(
            rfq_tuner_device_state_read,
            "{\"cs\": {\"q0\": {\"t1\": \"done\"}}}",
            RfqFormat::RFQ_FORMAT_JSON,
        )
        .err(),
    ];
    for refused in refused {
        let (status, message) = refused.expect("the document is refused");
        assert_eq!(status, RfqTunerStatus::RFQ_TUNER_INVALID_INPUT, "{message}");
    }
}

#[test]
fn a_session_is_opened_with_each_field_of_its_configuration() {
    let (_twin, address) = start_twin();
    let documents = Documents::new(&["q06"], &address);
    let folder = tempfile::tempdir().unwrap();
    let output = CString::new(folder.path().join("run").to_str().unwrap()).unwrap();
    let start = read_document(
        rfq_tuner_device_state_read,
        r#"{"transmons": {"q06": {"rxy": {"amp180": 0.25}}}}"#,
        RfqFormat::RFQ_FORMAT_JSON,
    );
    let names = ["t1", "rabi_oscillations"].map(|name| CString::new(name).unwrap());
    let after = [names[1].as_ptr()];
    let depends_on = [RfqTunerDependency {
        node: names[0].as_ptr(),
        nodes: after.as_ptr(),
        node_count: 1,
    }];
    let config = RfqTunerSessionConfig {
        start,
        output: output.as_ptr(),
        timeout_ms: 5_000,
        depends_on: depends_on.as_ptr(),
        depends_on_count: 1,
        ..documents.get_config()
    };

    let session = try_open(&config).unwrap_or_else(|(_, message)| panic!("{message}"));
    // SAFETY: `start` is live, and freed once: the session holds a copy.
    unsafe { rfq_tuner_device_state_free(start) };

    assert_eq!(
        get_device_state(session)["transmons"]["q06"]["rxy"]["amp180"],
        json!(0.25)
    );
    assert!(folder.path().join("run/results.json").exists());
    // SAFETY: the session is open and not in use.
    unsafe { rfq_tuner_close(session) };
}

#[test]
fn a_configuration_that_cannot_be_used_is_refused() {
    let (_twin, address) = start_twin();
    let documents = Documents::new(&["q06"], &address);
    let empty = CString::new("").unwrap();
    let twice = [documents.clusters[0], documents.clusters[0]];
    let spi = read_document(
        rfq_tuner_spi_config_read,
        &read("spi_config.toml"),
        RfqFormat::RFQ_FORMAT_TOML,
    );
    let configs = [
        RfqTunerSessionConfig {
            device_config: ptr::null(),
            ..documents.get_config()
        },
        RfqTunerSessionConfig {
            hardware_config: ptr::null(),
            ..documents.get_config()
        },
        RfqTunerSessionConfig {
            qubit_count: 0,
            ..documents.get_config()
        },
        RfqTunerSessionConfig {
            qubits: ptr::null(),
            ..documents.get_config()
        },
        RfqTunerSessionConfig {
            cluster_count: 0,
            ..documents.get_config()
        },
        RfqTunerSessionConfig {
            clusters: twice.as_ptr(),
            cluster_count: 2,
            ..documents.get_config()
        },
        RfqTunerSessionConfig {
            output: empty.as_ptr(),
            ..documents.get_config()
        },
        RfqTunerSessionConfig {
            spi_config: spi,
            ..documents.get_config()
        },
    ];
    for config in configs {
        let (status, message) = try_open(&config).expect_err("the configuration is refused");
        assert_eq!(status, RfqTunerStatus::RFQ_TUNER_INVALID_INPUT, "{message}");
    }
    // SAFETY: `spi` is live and freed once.
    unsafe { rfq_tuner_spi_config_free(spi) };
}

#[test]
fn null_is_invalid_input_and_an_output_is_null_after_a_call_that_fails() {
    let mut session = ptr::dangling_mut();
    let mut dataset = ptr::dangling_mut();
    let mut fits = ptr::dangling_mut();
    let text = CString::new("t1").unwrap();
    let path = CString::new("/nonexistent").unwrap();
    // SAFETY: null and zero-terminated strings are what the functions take, and the outputs can be written to.
    let statuses = unsafe {
        [
            rfq_tuner_open(ptr::null(), &mut session),
            rfq_tuner_tune(ptr::null(), text.as_ptr(), None, ptr::null_mut()),
            rfq_tuner_get_device_state(ptr::null(), ptr::null_mut()),
            rfq_tuner_analyse(text.as_ptr(), ptr::null(), text.as_ptr(), &mut fits),
            rfq_tuner_run_get_count(ptr::null(), ptr::null_mut()),
        ]
    };

    for status in statuses {
        assert_eq!(status, RfqTunerStatus::RFQ_TUNER_INVALID_INPUT);
    }
    // SAFETY: `path` is a zero-terminated string, and `dataset` can be written to.
    let status = unsafe { rfq_tuner_dataset_read(path.as_ptr(), &mut dataset) };
    assert_eq!(status, RfqTunerStatus::RFQ_TUNER_IO_ERROR);
    assert!(session.is_null() && dataset.is_null() && fits.is_null());
    // SAFETY: null is ignored.
    unsafe {
        rfq_tuner_close(ptr::null_mut());
        rfq_tuner_stop(ptr::null());
        rfq_tuner_free_string(ptr::null_mut());
        rfq_tuner_run_free(ptr::null_mut());
        rfq_tuner_dataset_free(ptr::null_mut());
        rfq_tuner_device_config_free(ptr::null_mut());
    }
}
