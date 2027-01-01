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

//! Compiling a schedule and running it. These run against the emulator, or against the cluster
//! `QRACE_CONTROL_TEST_QBLOX_ADDRESS` names.

use std::fs;
use std::path::PathBuf;

use crate::utils::{
    QCM_SLOT, QRM_SLOT, QTM_SLOT, READOUT, SEQUENCER, TIMEOUT, compile_for, connect, start_cluster,
};
use qrace_control::ErrorKind;
use qrace_control::qblox::{
    AcquisitionValues, HardwareConfig, ModuleType, SequencerStates, compile,
};
use qrace_control::schedule::TimedSchedule;
use serde_json::{Value, json};
use std::thread;
use std::time::Duration;

#[test]
fn a_compiled_schedule_is_prepared_started_and_acquired() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);
    let instructions = compile_for(READOUT, QCM_SLOT, "{}");

    cluster.prepare(&instructions).unwrap();
    cluster.start(&instructions).unwrap();
    cluster.wait_done(&instructions, TIMEOUT).unwrap();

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
fn a_run_is_stopped_while_it_is_waited_for() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);
    let instructions = compile_for(READOUT, QCM_SLOT, "{}");
    cluster.prepare(&instructions).unwrap();
    cluster.arm(&instructions).unwrap();
    // It runs until the sequencer of the other module, which it synchronizes with, is started.
    cluster.start_sequencer(QCM_SLOT, SEQUENCER).unwrap();
    let run_control = cluster.get_run_control();

    let stopping = thread::spawn(move || {
        thread::sleep(Duration::from_millis(50));
        run_control.stop();
    });
    let error = cluster.wait_done(&instructions, TIMEOUT).unwrap_err();
    stopping.join().unwrap();

    assert_eq!(error.kind, ErrorKind::Stopped, "{error}");
    for slot in [QCM_SLOT, QRM_SLOT] {
        let status = cluster.get_sequencer_status(slot, SEQUENCER).unwrap();
        assert_eq!(status.state, SequencerStates::Stopped, "slot {slot}");
    }
    cluster.start(&instructions).unwrap();
    cluster.wait_done(&instructions, TIMEOUT).unwrap();
}

#[test]
fn a_sequencer_that_is_armed_after_a_stop_runs_to_its_end() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);
    let instructions = compile_for(READOUT, QCM_SLOT, "{}");
    cluster.prepare(&instructions).unwrap();
    cluster.get_run_control().stop();

    for slot in [QCM_SLOT, QRM_SLOT] {
        cluster.arm_sequencer(slot, SEQUENCER).unwrap();
    }
    cluster.start_all_sequencers().unwrap();

    let status = cluster.wait_for_sequencer(QRM_SLOT, SEQUENCER, TIMEOUT);
    assert_eq!(status.unwrap().state, SequencerStates::Stopped);
}

#[test]
fn results_come_back_by_acquisition_label() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);
    let instructions = compile_for(READOUT, QCM_SLOT, "{}");
    cluster.prepare(&instructions).unwrap();
    cluster.start(&instructions).unwrap();
    cluster.wait_done(&instructions, TIMEOUT).unwrap();

    let results = cluster.get_results(&instructions).unwrap();

    assert_eq!(results.keys().collect::<Vec<_>>(), ["m0"]);
    assert_eq!(results["m0"].repetitions, 1);
    assert!(
        matches!(&results["m0"].values, AcquisitionValues::Iq(points) if points.len() == 1),
        "{:?}",
        results["m0"]
    );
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

    cluster.prepare(&instructions).unwrap();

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
    let get_offset = |cluster: &mut qrace_control::qblox::Cluster, index| {
        cluster
            .get_module_parameter(
                QCM_SLOT,
                qrace_control::qblox::ModuleParameter::DacOffset(index),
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
        .get_module_parameter(
            QRM_SLOT,
            qrace_control::qblox::ModuleParameter::InputGain(1),
        )
        .unwrap();
    assert!((gain - 3.0).abs() < 1e-9, "{gain}");
}

#[test]
fn a_port_on_real_channels_is_played_in_real_mode_and_acquired_on_its_input() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);
    let schedule = TimedSchedule::from_json(
        r#"{"name": "real", "repetitions": 4, "clocks": {"q0.ro": 3e7}, "operations": [
            {"time": 0, "name": "GaussPulse", "amplitude": 0.25, "duration": 3e-7, "port": "q0:res", "clock": "q0.ro"},
            {"time": 1e-7, "name": "IQIntegration", "duration": 3e-7, "acq_label": "m0", "port": "q0:res", "clock": "q0.ro"}
        ]}"#,
    )
    .unwrap();
    let config = HardwareConfig::from_json(&format!(
        r#"{{
            "hardware_description": {{"cluster0": {{"instrument_type": "Cluster", "ref": "internal", "modules": {{
                "{QRM_SLOT}": {{"instrument_type": "QRM"}}
            }}}}}},
            "hardware_options": {{"input_gain": {{"q0:res-q0.ro": 6}}}},
            "connectivity": {{"graph": [
                ["cluster0.module{QRM_SLOT}.real_output_1", "q0:res"],
                ["cluster0.module{QRM_SLOT}.real_input_1", "q0:res"]
            ]}}
        }}"#
    ))
    .unwrap();
    let instructions = &compile(&schedule, &config).unwrap().clusters["cluster0"];

    cluster.prepare(instructions).unwrap();
    cluster.start(instructions).unwrap();
    cluster.wait_done(instructions, TIMEOUT).unwrap();
    let results = cluster.get_results(instructions).unwrap();

    let readout = cluster.get_sequencer_config(QRM_SLOT, SEQUENCER).unwrap();
    assert_eq!(readout["awg"][0]["real_mode_en"], json!(true));
    // Output 1 plays path I, and input 1 is acquired on path Q.
    assert_eq!(
        cluster.get_channel_map(QRM_SLOT, SEQUENCER).unwrap(),
        [vec![1], vec![]]
    );
    assert_eq!(
        cluster
            .get_acquisition_channel_map(QRM_SLOT, SEQUENCER)
            .unwrap(),
        [vec![], vec![1]]
    );
    let gain = cluster
        .get_module_parameter(
            QRM_SLOT,
            qrace_control::qblox::ModuleParameter::InputGain(1),
        )
        .unwrap();
    assert!((gain - 6.0).abs() < 1e-9, "{gain}");
    assert_eq!(results.keys().collect::<Vec<_>>(), ["m0"]);
}

#[test]
fn a_count_of_triggers_is_played_on_and_a_conditional_acquires() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);
    let schedule = TimedSchedule::from_json(
        r#"{"name": "counted", "repetitions": 4, "clocks": {"q0.01": 5e7, "q0.ro": 3e7}, "operations": [
            {"time": 0, "name": "ThresholdedTriggerCount", "duration": 1e-6, "acq_label": "few", "threshold": 3,
             "feedback_trigger_condition": "less_than", "feedback_trigger_label": "dark", "port": "q0:opt",
             "clock": "digital"},
            {"time": 1.5e-6, "name": "ConditionalOperation", "feedback_trigger_label": "dark", "duration": 4.04e-7,
             "operations": [
                {"time": 1.5e-6, "name": "SquarePulse", "amplitude": 0.25, "duration": 2e-8, "port": "q0:mw",
                 "clock": "q0.01"},
                {"time": 1.5e-6, "name": "IQIntegration", "duration": 3e-7, "acq_label": "then",
                 "average_segment_repetitions": false, "port": "q0:res", "clock": "q0.ro"}
             ]}
        ]}"#,
    )
    .unwrap();
    let config = HardwareConfig::from_json(&format!(
        r#"{{
            "hardware_description": {{"cluster0": {{"instrument_type": "Cluster", "ref": "internal", "modules": {{
                "{QCM_SLOT}": {{"instrument_type": "QCM"}}, "{QRM_SLOT}": {{"instrument_type": "QRM"}}
            }}}}}},
            "hardware_options": {{}},
            "connectivity": {{"graph": [
                ["cluster0.module{QCM_SLOT}.complex_output_0", "q0:mw"],
                ["cluster0.module{QRM_SLOT}.real_input_0", "q0:opt"],
                ["cluster0.module{QRM_SLOT}.real_input_1", "q0:res"]
            ]}}
        }}"#
    ))
    .unwrap();
    let instructions = &compile(&schedule, &config).unwrap().clusters["cluster0"];
    let get_sequencer = |slot: u32, port: &str| {
        instructions.modules[&slot]
            .sequencers
            .iter()
            .find(|(_, sequencer)| sequencer.settings.port == port)
            .map(|(index, _)| *index)
            .unwrap()
    };

    cluster.prepare(instructions).unwrap();
    cluster.start(instructions).unwrap();
    cluster.wait_done(instructions, TIMEOUT).unwrap();
    let results = cluster.get_results(instructions).unwrap();

    // The counting sequencer sends each trigger, and those that play take fewer than three
    // of them as the result to play on.
    let counting = cluster
        .get_sequencer_config(QRM_SLOT, get_sequencer(QRM_SLOT, "q0:opt"))
        .unwrap();
    assert_eq!(counting["acq"][0]["th_acq_trg_map"]["en"], true);
    assert_eq!(counting["acq"][0]["th_acq_trg_map"]["addr"], 1);
    for (slot, port) in [(QCM_SLOT, "q0:mw"), (QRM_SLOT, "q0:res")] {
        let playing = cluster
            .get_sequencer_config(slot, get_sequencer(slot, port))
            .unwrap();
        assert_eq!(
            playing["seq_proc"]["trg"][0]["count_threshold"], 3,
            "{port}"
        );
        assert_eq!(
            playing["seq_proc"]["trg"][0]["threshold_invert"], true,
            "{port}"
        );
    }
    // The emulator does not count triggers on an input, so none are sent: fewer than three,
    // and the conditional acquires silence each time.
    assert_eq!(
        results["few"].values,
        AcquisitionValues::Thresholded(vec![1.0])
    );
    let AcquisitionValues::Iq(points) = &results["then"].values else {
        panic!("{:?}", results["then"]);
    };
    assert_eq!(points.len(), 4);
    assert!(points.iter().all(|point| point.norm() == 0.0), "{points:?}");
}

#[test]
fn a_loop_that_measures_and_plays_on_the_result_is_run() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);
    let instructions = compile_for(
        r#"{"time": 0, "name": "LoopOperation", "repetitions": 3, "pass_duration": 2e-6, "operations": [
            {"time": 0, "name": "ThresholdedIQIntegration", "duration": 3e-7, "acq_label": "q0", "port": "q0:res",
             "clock": "q0.ro", "feedback_trigger_label": "q0", "average_segment_repetitions": false},
            {"time": 8e-7, "name": "ConditionalOperation", "feedback_trigger_label": "q0", "duration": 2.4e-8,
             "operations": [{"time": 8e-7, "name": "SquarePulse", "amplitude": 0.25, "duration": 2e-8,
                             "port": "q0:mw", "clock": "q0.01"}]}
        ]}"#,
        QCM_SLOT,
        "{}",
    );

    cluster.prepare(&instructions).unwrap();
    cluster.start(&instructions).unwrap();
    cluster.wait_done(&instructions, TIMEOUT).unwrap();
    let results = cluster.get_results(&instructions).unwrap();

    // The cluster assembles a count that is set back and played on in a loop.
    let program = &instructions.modules[&QCM_SLOT].sequencers[&0]
        .sequence
        .program;
    let latched = program.find(" latch_rst ").unwrap();
    assert!(program[..latched].contains("\nloop"), "{program}");
    assert!(
        program[latched..].contains(" set_cond 1,1,0,4 "),
        "{program}"
    );
    let playing = cluster.get_sequencer_config(QCM_SLOT, 0).unwrap();
    assert_eq!(playing["seq_proc"]["trg"][0]["count_threshold"], 1);
    // A value for each pass of each of the 8 repetitions.
    let AcquisitionValues::Thresholded(values) = &results["q0"].values else {
        panic!("{:?}", results["q0"]);
    };
    assert_eq!(values.len(), 24);
}

#[test]
fn a_marker_pulse_is_run_by_a_sequencer_that_no_output_plays() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);
    let schedule = TimedSchedule::from_json(
        r#"{"name": "markers", "repetitions": 4, "clocks": {"q0.01": 5e7}, "operations": [
            {"time": 0, "name": "MarkerPulse", "duration": 1e-6, "port": "q0:switch"},
            {"time": 2e-7, "name": "SquarePulse", "amplitude": 0.25, "duration": 2e-8, "port": "q0:mw", "clock": "q0.01"}
        ]}"#,
    )
    .unwrap();
    let config = HardwareConfig::from_json(&format!(
        r#"{{
            "hardware_description": {{"cluster0": {{"instrument_type": "Cluster", "ref": "internal", "modules": {{
                "{QCM_SLOT}": {{"instrument_type": "QCM"}}
            }}}}}},
            "hardware_options": {{}},
            "connectivity": {{"graph": [
                ["cluster0.module{QCM_SLOT}.digital_output_3", "q0:switch"],
                ["cluster0.module{QCM_SLOT}.complex_output_1", "q0:mw"]
            ]}}
        }}"#
    ))
    .unwrap();
    let instructions = &compile(&schedule, &config).unwrap().clusters["cluster0"];
    let sequencers = &instructions.modules[&QCM_SLOT].sequencers;
    let marker = sequencers
        .iter()
        .find(|(_, sequencer)| sequencer.settings.channel_name == "digital_output_3")
        .map(|(index, _)| *index)
        .unwrap();
    let pulse = 1 - marker;

    cluster.prepare(instructions).unwrap();
    cluster.start(instructions).unwrap();
    cluster.wait_done(instructions, TIMEOUT).unwrap();

    let program = &sequencers[&marker].sequence.program;
    assert!(
        program.contains(" set_mrk 8 # set markers to 8 (marker pulse)\n upd_param 1000 \n"),
        "{program}"
    );
    // The marker is the program's: the sequencer is on none of the module's outputs.
    assert_eq!(
        cluster.get_channel_map(QCM_SLOT, marker).unwrap(),
        [Vec::<u32>::new(), vec![]]
    );
    assert_eq!(
        cluster.get_channel_map(QCM_SLOT, pulse).unwrap(),
        [vec![2], vec![3]]
    );
    for sequencer in [marker, pulse] {
        let status = cluster.get_sequencer_status(QCM_SLOT, sequencer).unwrap();
        assert_eq!(status.state, SequencerStates::Stopped, "{status:?}");
    }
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

    cluster
        .prepare(&compile_for(READOUT, QCM_SLOT, "{}"))
        .unwrap();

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

    cluster
        .prepare(&compile_for(operations, QCM_SLOT, "{}"))
        .unwrap();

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

    cluster.prepare(&instructions).unwrap();
    cluster.start(&instructions).unwrap();
    cluster.wait_done(&instructions, TIMEOUT).unwrap();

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
        let error = cluster.prepare(&instructions).unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput, "slot {slot}: {error}");
        assert!(error.message.contains(&format!("slot {slot}")), "{error}");
        // Module types are named as a hardware configuration names them.
        assert!(error.message.contains("for a QCM in"), "{error}");
    }
}

/// Every program the compiler is compared with qblox-scheduler on is one the cluster assembles.
#[test]
fn compiled_programs_are_assembled_by_the_cluster() {
    let test_cluster = start_cluster();
    let mut cluster = connect(&test_cluster);
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/qblox/fixtures");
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
                let slot = match (module.instrument_type, acquires) {
                    (ModuleType::Qtm, _) => QTM_SLOT,
                    (_, true) => QRM_SLOT,
                    (_, false) => QCM_SLOT,
                };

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
