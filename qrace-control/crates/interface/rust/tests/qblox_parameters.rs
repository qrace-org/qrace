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

//! Settings of a cluster, its modules and their sequencers. These run against the emulator, or
//! against the cluster `QRACE_CONTROL_TEST_QBLOX_ADDRESS` names.

mod utils;

use qrace_control::ErrorKind;
use qrace_control::qblox::ModuleParameter;
use serde_json::json;
use utils::{EMPTY_SLOT, QCM_SLOT, QRM_SLOT, SEQUENCER, connect, start_cluster};

#[test]
fn a_sequencer_configuration_is_updated_in_part() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);
    let before = cluster.get_sequencer_config(QCM_SLOT, SEQUENCER).unwrap();

    cluster
        .update_sequencer_config(
            QCM_SLOT,
            SEQUENCER,
            &[
                ("/seq_proc/sync_en", json!(true)),
                ("/awg/0/nco/freq_hz", json!(50e6)),
                ("/awg/0/mixer/en", json!(true)),
            ],
        )
        .unwrap();

    let after = cluster.get_sequencer_config(QCM_SLOT, SEQUENCER).unwrap();
    assert_eq!(after["seq_proc"]["sync_en"], json!(true));
    assert_eq!(after["awg"][0]["nco"]["freq_hz"], json!(50e6));
    assert_eq!(after["awg"][0]["mixer"]["en"], json!(true));
    assert_eq!(after["awg"][0]["gain_path"], before["awg"][0]["gain_path"]);
    assert_eq!(after["acq"], before["acq"]);
}

#[test]
fn another_sequencer_keeps_its_configuration() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);
    let other_sequencer = SEQUENCER + 1;
    let before = cluster
        .get_sequencer_config(QCM_SLOT, other_sequencer)
        .unwrap();

    cluster
        .update_sequencer_config(QCM_SLOT, SEQUENCER, &[("/awg/0/nco/po", json!(90.0))])
        .unwrap();

    assert_eq!(
        cluster
            .get_sequencer_config(QCM_SLOT, other_sequencer)
            .unwrap(),
        before
    );
}

#[test]
fn a_setting_a_sequencer_does_not_have_is_invalid_input() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);

    let error = cluster
        .update_sequencer_config(QCM_SLOT, SEQUENCER, &[("/awg/0/nco/frequency", json!(1.0))])
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(
        error.message.contains("/awg/0/nco/frequency"),
        "{}",
        error.message
    );
}

#[test]
fn a_channel_map_is_set_and_read_back() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);
    let map = [vec![0], vec![1]];

    cluster.set_channel_map(QCM_SLOT, SEQUENCER, &map).unwrap();

    assert_eq!(cluster.get_channel_map(QCM_SLOT, SEQUENCER).unwrap(), map);
}

#[test]
fn a_sequencer_is_disconnected_with_an_empty_channel_map() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);
    let map = [vec![], vec![]];

    cluster.set_channel_map(QCM_SLOT, SEQUENCER, &map).unwrap();

    assert_eq!(cluster.get_channel_map(QCM_SLOT, SEQUENCER).unwrap(), map);
}

#[test]
fn an_acquisition_channel_map_is_set_and_read_back() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);
    let map = [vec![1], vec![0]];

    cluster
        .set_acquisition_channel_map(QRM_SLOT, SEQUENCER, &map)
        .unwrap();

    assert_eq!(
        cluster
            .get_acquisition_channel_map(QRM_SLOT, SEQUENCER)
            .unwrap(),
        map
    );
}

#[test]
fn acquisition_settings_of_a_module_that_only_plays_are_invalid_input() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);

    let errors = [
        cluster
            .get_acquisition_channel_map(QCM_SLOT, SEQUENCER)
            .unwrap_err(),
        cluster
            .set_acquisition_channel_map(QCM_SLOT, SEQUENCER, &[vec![0], vec![1]])
            .unwrap_err(),
        cluster.get_scope_config(QCM_SLOT).unwrap_err(),
    ];

    for error in errors {
        assert_eq!(error.kind, ErrorKind::InvalidInput);
    }
}

#[test]
fn a_scope_configuration_is_updated_in_part() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);

    cluster
        .update_scope_config(QRM_SLOT, &[("/avg_en_path/0", json!(true))])
        .unwrap();

    let config = cluster.get_scope_config(QRM_SLOT).unwrap();
    assert_eq!(config["avg_en_path"], json!([true, false]));
}

#[test]
fn a_module_parameter_is_set_and_read_back() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);
    let offset = ModuleParameter::DacOffset(1);
    let gain = ModuleParameter::InputGain(0);

    cluster
        .set_module_parameter(QCM_SLOT, offset, 0.25)
        .unwrap();
    cluster.set_module_parameter(QRM_SLOT, gain, 6.0).unwrap();

    assert_eq!(
        cluster.get_module_parameter(QCM_SLOT, offset).unwrap(),
        0.25
    );
    assert_eq!(cluster.get_module_parameter(QRM_SLOT, gain).unwrap(), 6.0);
}

#[test]
fn a_fraction_for_a_whole_number_parameter_is_invalid_input() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);

    let error = cluster
        .set_module_parameter(QRM_SLOT, ModuleParameter::InputGain(0), 6.5)
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
}

#[test]
fn the_reference_source_is_set() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);

    assert_eq!(cluster.set_reference_source(true), Ok(()));
}

#[test]
fn a_setting_of_an_empty_slot_is_invalid_input() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);

    let errors = [
        cluster
            .get_sequencer_config(EMPTY_SLOT, SEQUENCER)
            .unwrap_err(),
        cluster.get_channel_map(EMPTY_SLOT, SEQUENCER).unwrap_err(),
        cluster.get_scope_config(EMPTY_SLOT).unwrap_err(),
        cluster
            .set_module_parameter(EMPTY_SLOT, ModuleParameter::DacOffset(0), 0.0)
            .unwrap_err(),
    ];

    for error in errors {
        assert_eq!(error.kind, ErrorKind::InvalidInput);
    }
}
