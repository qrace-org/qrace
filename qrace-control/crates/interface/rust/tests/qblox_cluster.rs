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

//! A cluster as a caller sees it. These run against the emulator, or against the cluster
//! `QRACE_CONTROL_TEST_QBLOX_ADDRESS` names: qblox-instruments' own dummy, behind a socket.

mod utils;

use qrace_control::ErrorKind;
use qrace_control::qblox::{SequencerStates, SequencerStatuses, has_acquisitions};
use utils::{
    BIN_COUNT, EMPTY_SLOT, QCM_SLOT, QRM_SLOT, SEQUENCER, TIMEOUT, connect, get_acquiring_sequence,
    get_playing_sequence, get_waveform, start_cluster,
};

#[test]
fn connecting_identifies_the_cluster_and_its_modules() {
    let test_cluster = start_cluster();

    let cluster = connect(&test_cluster);

    let identity = cluster.get_identity();
    assert_eq!(identity.manufacturer.to_lowercase(), "qblox");
    assert_eq!(identity.model, "Cluster MM");
    assert_eq!(identity.scpi_version.major, 1);
    assert!(identity.firmware_version.is_some());
    let modules = cluster.get_modules();
    assert_eq!(modules[&QCM_SLOT].model, "cluster_qcm");
    assert_eq!(modules[&QRM_SLOT].model, "cluster_qrm");
    assert!(!has_acquisitions(&modules[&QCM_SLOT]));
    assert!(has_acquisitions(&modules[&QRM_SLOT]));
    assert!(!modules.contains_key(&EMPTY_SLOT));
}

#[test]
fn the_error_queue_of_an_untouched_cluster_is_empty() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);

    assert_eq!(cluster.check_error_queue(), Ok(()));
}

#[test]
fn a_sequence_runs_from_upload_to_stopped() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);

    cluster
        .upload_sequence(QCM_SLOT, SEQUENCER, &get_playing_sequence())
        .unwrap();
    cluster.arm_sequencer(QCM_SLOT, SEQUENCER).unwrap();
    let armed = cluster.get_sequencer_status(QCM_SLOT, SEQUENCER).unwrap();
    cluster.start_sequencer(QCM_SLOT, SEQUENCER).unwrap();
    let stopped = cluster
        .wait_for_sequencer(QCM_SLOT, SEQUENCER, TIMEOUT)
        .unwrap();

    assert_eq!(armed.state, SequencerStates::Armed);
    assert_eq!(armed.status, SequencerStatuses::Okay);
    assert_eq!(stopped.state, SequencerStates::Stopped);
    assert_eq!(stopped.status, SequencerStatuses::Okay);
    assert!(stopped.err_flags.is_empty());
    assert_eq!(cluster.check_error_queue(), Ok(()));
}

#[test]
fn a_sequence_can_be_uploaded_again() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);

    for _ in 0..2 {
        cluster
            .upload_sequence(QRM_SLOT, SEQUENCER, &get_acquiring_sequence())
            .unwrap();
    }

    let acquisitions = cluster.get_acquisitions(QRM_SLOT, SEQUENCER).unwrap();
    assert_eq!(acquisitions.len(), 2);
}

#[test]
fn a_stopped_sequencer_reports_stopped() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);
    cluster
        .upload_sequence(QCM_SLOT, SEQUENCER, &get_playing_sequence())
        .unwrap();
    cluster.arm_sequencer(QCM_SLOT, SEQUENCER).unwrap();

    cluster.stop_sequencer(QCM_SLOT, SEQUENCER).unwrap();

    let status = cluster.get_sequencer_status(QCM_SLOT, SEQUENCER).unwrap();
    assert_eq!(status.state, SequencerStates::Stopped);
}

#[test]
fn armed_sequencers_start_together_and_stop_together() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);
    let sequencers = [(QCM_SLOT, SEQUENCER), (QRM_SLOT, SEQUENCER)];
    let get_states = |cluster: &mut qrace_control::qblox::Cluster| {
        sequencers.map(|(slot, sequencer)| {
            cluster
                .wait_for_sequencer(slot, sequencer, TIMEOUT)
                .unwrap()
                .state
        })
    };
    for (slot, sequencer) in sequencers {
        cluster
            .upload_sequence(slot, sequencer, &get_playing_sequence())
            .unwrap();
        cluster.arm_sequencer(slot, sequencer).unwrap();
    }
    let armed = get_states(&mut cluster);

    cluster.start_all_sequencers().unwrap();
    let started = get_states(&mut cluster);

    for (slot, sequencer) in sequencers {
        cluster.arm_sequencer(slot, sequencer).unwrap();
    }
    cluster.stop_all_sequencers().unwrap();
    let stopped = get_states(&mut cluster);

    assert_eq!(armed, [SequencerStates::Armed; 2]);
    assert_eq!(started, [SequencerStates::Stopped; 2]);
    assert_eq!(stopped, [SequencerStates::Stopped; 2]);
}

#[test]
fn acquisitions_come_back_by_name_with_their_bins() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);
    cluster
        .upload_sequence(QRM_SLOT, SEQUENCER, &get_acquiring_sequence())
        .unwrap();
    cluster.arm_sequencer(QRM_SLOT, SEQUENCER).unwrap();
    cluster.start_sequencer(QRM_SLOT, SEQUENCER).unwrap();
    cluster
        .wait_for_sequencer(QRM_SLOT, SEQUENCER, TIMEOUT)
        .unwrap();

    let acquisitions = cluster.get_acquisitions(QRM_SLOT, SEQUENCER).unwrap();

    assert_eq!(
        acquisitions.keys().collect::<Vec<_>>(),
        ["averaged", "single"]
    );
    let averaged = &acquisitions["averaged"];
    assert_eq!(averaged.index, 0);
    let bins = &averaged.acquisition.bins;
    assert_eq!(bins.integration.path0.len(), BIN_COUNT as usize);
    assert_eq!(bins.integration.path1.len(), BIN_COUNT as usize);
    assert_eq!(bins.threshold.len(), BIN_COUNT as usize);
    assert_eq!(bins.avg_cnt.len(), BIN_COUNT as usize);
    assert_eq!(acquisitions["single"].index, 1);
    assert_eq!(acquisitions["single"].acquisition.bins.avg_cnt.len(), 1);
}

#[test]
fn a_program_that_does_not_assemble_is_an_instrument_error() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);
    let mut sequence = get_playing_sequence();
    sequence.program = "move 10, R0\nfly R0\nstop".to_owned();

    let error = cluster
        .upload_sequence(QCM_SLOT, SEQUENCER, &sequence)
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::Instrument);
    assert!(error.message.contains("assemble"), "{}", error.message);
    assert!(error.message.contains("fly"), "{}", error.message);
    // The failure must not linger in the queue and fail whatever comes next.
    assert_eq!(cluster.check_error_queue(), Ok(()));
    cluster
        .upload_sequence(QCM_SLOT, SEQUENCER, &get_playing_sequence())
        .unwrap();
}

#[test]
fn two_waveforms_with_one_index_are_an_instrument_error() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);
    let mut sequence = get_playing_sequence();
    sequence
        .waveforms
        .insert("zzz_clash".to_owned(), get_waveform(vec![0.1; 4], 0));

    let error = cluster
        .upload_sequence(QCM_SLOT, SEQUENCER, &sequence)
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::Instrument);
    assert_eq!(cluster.check_error_queue(), Ok(()));
}

#[test]
fn a_slot_without_a_module_is_invalid_input() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);

    let upload = cluster.upload_sequence(EMPTY_SLOT, SEQUENCER, &get_playing_sequence());
    let arm = cluster.arm_sequencer(EMPTY_SLOT, SEQUENCER);
    let status = cluster.get_sequencer_status(EMPTY_SLOT, SEQUENCER);

    assert_eq!(upload.unwrap_err().kind, ErrorKind::InvalidInput);
    assert_eq!(arm.unwrap_err().kind, ErrorKind::InvalidInput);
    assert_eq!(status.unwrap_err().kind, ErrorKind::InvalidInput);
}

#[test]
fn acquiring_on_a_module_that_only_plays_is_invalid_input() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);

    let upload = cluster.upload_sequence(QCM_SLOT, SEQUENCER, &get_acquiring_sequence());
    let fetch = cluster.get_acquisitions(QCM_SLOT, SEQUENCER);

    assert_eq!(upload.unwrap_err().kind, ErrorKind::InvalidInput);
    assert_eq!(fetch.unwrap_err().kind, ErrorKind::InvalidInput);
}

#[test]
fn a_name_with_a_quote_is_invalid_input() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);
    let mut sequence = get_playing_sequence();
    sequence
        .waveforms
        .insert("bad\"name".to_owned(), get_waveform(vec![0.1; 4], 5));

    let error = cluster
        .upload_sequence(QCM_SLOT, SEQUENCER, &sequence)
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
}
