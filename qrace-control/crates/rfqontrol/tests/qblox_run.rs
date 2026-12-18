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

//! Compiling a schedule and running it. These run against the emulator, or against the cluster
//! `RFQONTROL_TEST_QBLOX_ADDRESS` names.

mod utils;

use std::fs;
use std::path::PathBuf;

use rfqontrol::ErrorKind;
use rfqontrol::qblox::{
    ClusterInstructions, HardwareConfig, SequencerStates, compile, prepare, start, wait_done,
};
use rfqontrol::schedule::TimedSchedule;
use serde_json::{Value, json};
use utils::{QCM_SLOT, QRM_SLOT, SEQUENCER, TIMEOUT, connect, start_cluster};

const CLUSTER_NAME: &str = "cluster0";
const READOUT: &str = r#"
    {"time": 0, "name": "IdlePulse", "duration": 1e-6},
    {"time": 1e-6, "name": "DRAGPulse", "amplitude": 0.5, "beta": 1e-10, "duration": 2e-8, "port": "q0:mw", "clock": "q0.01"},
    {"time": 1.02e-6, "name": "SquarePulse", "amplitude": 0.25, "duration": 3e-7, "port": "q0:res", "clock": "q0.ro"},
    {"time": 1.12e-6, "name": "IQIntegration", "duration": 3e-7, "acq_label": "m0", "port": "q0:res", "clock": "q0.ro"}
"#;

/// Compiles operations, as JSON, for a control module in `control_slot` and a readout module.
fn compile_for(operations: &str, control_slot: u32, options: &str) -> ClusterInstructions {
    let schedule = TimedSchedule::from_json(&format!(
        r#"{{"name": "test", "repetitions": 8, "clocks": {{"q0.01": 5e7, "q0.ro": 3e7}}, "operations": [{operations}]}}"#
    ))
    .unwrap();
    let config = HardwareConfig::from_json(&format!(
        r#"{{
            "hardware_description": {{"{CLUSTER_NAME}": {{"instrument_type": "Cluster", "ref": "internal", "modules": {{
                "{control_slot}": {{"instrument_type": "QCM"}}, "{QRM_SLOT}": {{"instrument_type": "QRM"}}
            }}}}}},
            "hardware_options": {options},
            "connectivity": {{"graph": [
                ["{CLUSTER_NAME}.module{control_slot}.complex_output_1", "q0:mw"],
                ["{CLUSTER_NAME}.module{QRM_SLOT}.complex_output_0", "q0:res"],
                ["{CLUSTER_NAME}.module{QRM_SLOT}.complex_input_0", "q0:res"]
            ]}}
        }}"#
    ))
    .unwrap();
    compile(&schedule, &config)
        .unwrap()
        .clusters
        .remove(CLUSTER_NAME)
        .unwrap()
}

#[test]
fn a_compiled_schedule_is_prepared_started_and_acquired() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);
    let instructions = compile_for(READOUT, QCM_SLOT, "{}");

    prepare(&mut cluster, &instructions).unwrap();
    start(&mut cluster, &instructions).unwrap();
    wait_done(&mut cluster, &instructions, TIMEOUT).unwrap();

    for slot in [QCM_SLOT, QRM_SLOT] {
        let status = cluster.get_sequencer_status(slot, SEQUENCER).unwrap();
        assert_eq!(
            status.state,
            SequencerStates::Stopped,
            "slot {slot}: {status:?}"
        );
    }
    let acquisitions = cluster.get_acquisitions(QRM_SLOT, SEQUENCER).unwrap();
    assert_eq!(acquisitions.keys().collect::<Vec<_>>(), ["0"]);
    assert_eq!(acquisitions["0"].acquisition.bins.avg_cnt.len(), 1);
}

#[test]
fn preparing_sets_what_was_compiled_on_the_modules_and_sequencers() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);
    let options = r#"{
        "mixer_corrections": {"q0:mw-q0.01": {"dc_offset_i": 0.01, "dc_offset_q": -0.02, "amp_ratio": 1.01, "phase_error": 2.5}},
        "input_gain": {"q0:res-q0.ro": {"gain_I": 2, "gain_Q": 3}},
        "sequencer_options": {"q0:res-q0.ro": {"init_gain_awg_path_I": 0.5}}
    }"#;
    let instructions = compile_for(READOUT, QCM_SLOT, options);

    prepare(&mut cluster, &instructions).unwrap();

    let control = cluster.get_sequencer_config(QCM_SLOT, SEQUENCER).unwrap();
    assert_eq!(control["seq_proc"]["sync_en"], json!(true));
    assert_eq!(control["awg"][0]["mixer"]["en"], json!(true));
    assert_eq!(control["awg"][0]["nco"]["freq_hz"].as_f64(), Some(5e7));
    assert_eq!(
        control["awg"][0]["mixer"]["corr_gain_ratio"].as_f64(),
        Some(1.01)
    );
    assert_eq!(
        control["awg"][0]["mixer"]["corr_phase_offset_degree"].as_f64(),
        Some(2.5)
    );
    // The port is wired to the module's second complex output.
    assert_eq!(
        cluster.get_channel_map(QCM_SLOT, SEQUENCER).unwrap(),
        [vec![2], vec![3]]
    );
    let get_offset = |cluster: &mut rfqontrol::qblox::Cluster, index| {
        cluster
            .get_module_parameter(
                QCM_SLOT,
                rfqontrol::qblox::ModuleParameter::DacOffset(index),
            )
            .unwrap()
    };
    assert!((get_offset(&mut cluster, 2) - 0.01).abs() < 1e-6);
    assert!((get_offset(&mut cluster, 3) + 0.02).abs() < 1e-6);

    let readout = cluster.get_sequencer_config(QRM_SLOT, SEQUENCER).unwrap();
    assert_eq!(readout["acq"][0]["demod"]["en"], json!(true));
    assert_eq!(
        readout["acq"][0]["th_acq"]["non_weighed_integration_len"].as_f64(),
        Some(300.0)
    );
    assert_eq!(readout["awg"][0]["gain_path"][0].as_f64(), Some(0.5));
    assert_eq!(
        cluster.get_channel_map(QRM_SLOT, SEQUENCER).unwrap(),
        [vec![0], vec![1]]
    );
    assert_eq!(
        cluster
            .get_acquisition_channel_map(QRM_SLOT, SEQUENCER)
            .unwrap(),
        [vec![0], vec![1]]
    );
    let gain = cluster
        .get_module_parameter(QRM_SLOT, rfqontrol::qblox::ModuleParameter::InputGain(1))
        .unwrap();
    assert!((gain - 3.0).abs() < 1e-9, "{gain}");
}

#[test]
fn sequencers_that_were_not_compiled_for_do_not_start_with_the_others() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);
    let other_sequencer = SEQUENCER + 1;
    cluster
        .update_sequencer_config(
            QCM_SLOT,
            other_sequencer,
            &[("/seq_proc/sync_en", json!(true))],
        )
        .unwrap();

    prepare(&mut cluster, &compile_for(READOUT, QCM_SLOT, "{}")).unwrap();

    let config = cluster
        .get_sequencer_config(QCM_SLOT, other_sequencer)
        .unwrap();
    assert_eq!(config["seq_proc"]["sync_en"], json!(false));
}

#[test]
fn a_thresholded_acquisition_sets_the_threshold_and_rotation() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);
    let operations = r#"{"time": 0, "name": "ThresholdedIQIntegration", "duration": 8e-7, "acq_label": "state",
        "acq_rotation": 90, "acq_threshold": 0.012, "port": "q0:res", "clock": "q0.ro"}"#;

    prepare(&mut cluster, &compile_for(operations, QCM_SLOT, "{}")).unwrap();

    let threshold = &cluster.get_sequencer_config(QRM_SLOT, SEQUENCER).unwrap()["acq"][0]["th_acq"];
    assert!(
        (threshold["discr_threshold"].as_f64().unwrap() - 9.6).abs() < 1e-9,
        "{threshold}"
    );
    assert!(
        threshold["rotation_matrix_a11"].as_f64().unwrap().abs() < 1e-9,
        "{threshold}"
    );
    assert!(
        (threshold["rotation_matrix_a12"].as_f64().unwrap() + 1.0).abs() < 1e-9,
        "{threshold}"
    );
}

#[test]
fn a_trace_is_recorded_by_the_sequencer_that_takes_it() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);
    let operations = r#"{"time": 0, "name": "Trace", "duration": 1e-6, "acq_label": "raw", "port": "q0:res", "clock": "q0.ro"}"#;
    let instructions = compile_for(operations, QCM_SLOT, "{}");

    prepare(&mut cluster, &instructions).unwrap();
    start(&mut cluster, &instructions).unwrap();
    wait_done(&mut cluster, &instructions, TIMEOUT).unwrap();

    let scope = cluster.get_scope_config(QRM_SLOT).unwrap();
    assert_eq!(scope["sel_acq"].as_u64(), Some(u64::from(SEQUENCER)));
    assert_eq!(scope["avg_en_path"], json!([true, true]));
    let acquisitions = cluster.get_acquisitions(QRM_SLOT, SEQUENCER).unwrap();
    assert_eq!(acquisitions.keys().collect::<Vec<_>>(), ["0"]);
}

#[test]
fn instructions_for_modules_the_cluster_does_not_have_are_invalid_input() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);
    let pulse = r#"{"time": 0, "name": "GaussPulse", "amplitude": 0.5, "duration": 2e-8, "port": "q0:mw", "clock": "q0.01"}"#;
    let empty_slot = QCM_SLOT + 1;
    let for_empty_slot = compile_for(pulse, empty_slot, "{}");
    // What was compiled for a control module, in the slot of the readout module.
    let mut for_other_module = compile_for(pulse, QCM_SLOT, "{}");
    let control = for_other_module.modules.remove(&QCM_SLOT).unwrap();
    for_other_module.modules.insert(QRM_SLOT, control);

    for (slot, instructions) in [(empty_slot, for_empty_slot), (QRM_SLOT, for_other_module)] {
        let error = prepare(&mut cluster, &instructions).unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput, "slot {slot}: {error}");
        assert!(error.message.contains(&format!("slot {slot}")), "{error}");
    }
}

/// Every program the compiler is compared with qblox-scheduler on is one the cluster assembles.
#[test]
fn compiled_programs_are_assembled_by_the_cluster() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);
    let folder =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../rfqontrol-qblox/tests/fixtures");
    let mut uploaded = 0;
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        let fixture: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        let schedule = TimedSchedule::from_json(&fixture["timed_schedule"].to_string());
        let config = HardwareConfig::from_json(&fixture["hardware_config"].to_string());
        let (Ok(schedule), Ok(config)) = (schedule, config) else {
            continue;
        };
        let Ok(compiled) = compile(&schedule, &config) else {
            continue;
        };
        for module in compiled
            .clusters
            .values()
            .flat_map(|cluster| cluster.modules.values())
        {
            for (index, sequencer) in &module.sequencers {
                // The test cluster's modules are baseband ones; a program does not differ for RF.
                let acquires = !sequencer.sequence.acquisitions.is_empty();
                let slot = if acquires { QRM_SLOT } else { QCM_SLOT };

                let result = cluster.upload_sequence(slot, *index, &sequencer.sequence);

                assert!(
                    result.is_ok(),
                    "{}: {result:?}\n{}",
                    path.display(),
                    sequencer.sequence.program
                );
                uploaded += 1;
            }
        }
    }
    assert!(uploaded >= 30, "only {uploaded} programs were uploaded");
}
