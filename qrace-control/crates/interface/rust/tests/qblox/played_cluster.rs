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

//! A cluster that plays: what a sequencer sends out of an output comes back into an input
//! through a cable, and is acquired.

use std::collections::BTreeMap;

use crate::utils::{
    QCM_SLOT, QRM_SLOT, SEQUENCER, TIMEOUT, compile_for, get_cluster_config, get_waveform,
    start_emulator,
};
use qrace_control::qblox::{
    AcquisitionSpec, AcquisitionValues, Cluster, HardwareConfig, Sequence, SequencerStatuses,
    compile,
};
use qrace_control::schedule::{QuantumDevice, Schedule, compile_to_device};
use qrace_control_emulator::qblox::{
    Cable, Cables, ClusterConfig, ClusterEmulator, ModuleType, Port,
};
use serde_json::json;

const GATES: &str = include_str!("../../examples/data/gates.json");
const DEVICE: &str = include_str!("../../examples/data/device_config.yaml");
const HARDWARE: &str = include_str!("../../examples/data/hardware_config.json");
const INTEGRATION_LENGTH: u32 = 100;
const INTEGRATION_LENGTH_SETTING: &str = "/acq/0/th_acq/non_weighed_integration_len";
/// A raw sample is one of 4096 steps.
const SAMPLE_STEP: f64 = 1.0 / 2048.0;

fn get_cable(slot: u32, index: u32, delay: i64) -> Cable {
    let port = Port {
        cluster: 0,
        slot,
        index,
    };
    Cable {
        output: port,
        input: port,
        gain: 1.0,
        delay,
    }
}

/// A QRM whose two outputs are cabled to its two inputs.
fn start_looped_emulator() -> ClusterEmulator {
    let emulator = start_emulator(&get_cluster_config());
    let cables = vec![get_cable(QRM_SLOT, 0, 0), get_cable(QRM_SLOT, 1, 0)];
    emulator.set_link(Box::new(Cables(cables)));
    emulator
}

fn get_sequence(program: &str) -> Sequence {
    Sequence {
        program: program.to_owned(),
        waveforms: BTreeMap::from([
            ("high".to_owned(), get_waveform(vec![0.5; 200], 0)),
            ("low".to_owned(), get_waveform(vec![-0.25; 200], 1)),
        ]),
        acquisitions: BTreeMap::from([(
            "pulse".to_owned(),
            AcquisitionSpec {
                num_bins: 2,
                index: Some(0),
            },
        )]),
        ..Sequence::default()
    }
}

fn run(cluster: &mut Cluster, program: &str) -> qrace_control::qblox::SequencerStatus {
    cluster
        .upload_sequence(QRM_SLOT, SEQUENCER, &get_sequence(program))
        .unwrap();
    let length = [(INTEGRATION_LENGTH_SETTING, json!(INTEGRATION_LENGTH))];
    cluster
        .update_sequencer_config(QRM_SLOT, SEQUENCER, &length)
        .unwrap();
    cluster.arm_sequencer(QRM_SLOT, SEQUENCER).unwrap();
    cluster.start_sequencer(QRM_SLOT, SEQUENCER).unwrap();
    cluster
        .wait_for_sequencer(QRM_SLOT, SEQUENCER, TIMEOUT)
        .unwrap()
}

#[test]
fn a_played_pulse_is_acquired_through_a_cable() {
    let emulator = start_looped_emulator();
    let mut cluster = Cluster::connect(&emulator.get_address(), TIMEOUT).unwrap();

    let status = run(
        &mut cluster,
        "move 4,R0\nshot: play 0,1,20\nacquire 0,0,180\nwait 800\nloop R0,@shot\nstop\n",
    );

    let acquisitions = cluster.get_acquisitions(QRM_SLOT, SEQUENCER).unwrap();
    let bins = &acquisitions["pulse"].acquisition.bins;
    assert_eq!(status.status, SequencerStatuses::Okay);
    assert!(status.info_flags.contains(&"ACQ_BINNING_DONE".to_owned()));
    // Half of full scale on path 0 and a quarter below on path 1, over 100 ns, four times.
    assert_eq!(bins.avg_cnt, [4, 0]);
    assert_eq!(bins.integration.path0[0], 50.0);
    assert_eq!(bins.integration.path1[0], -25.0);
    assert!(bins.integration.path0[1].is_nan());
}

/// A link that cannot play what reaches its inputs.
struct Failing;

impl qrace_control_emulator::qblox::Link for Failing {
    fn get_arriving(
        &mut self,
        _outputs: &dyn qrace_control_emulator::qblox::Outputs,
        _input: Port,
        _start: i64,
        _stop: i64,
    ) -> Vec<qrace_control_emulator::qblox::Tone> {
        Vec::new()
    }

    fn take_errors(&mut self) -> Vec<String> {
        vec!["the link cannot play this".to_owned()]
    }
}

#[test]
fn what_a_link_cannot_play_is_in_the_error_queue() {
    let emulator = start_emulator(&get_cluster_config());
    emulator.set_link(Box::new(Failing));
    let mut cluster = Cluster::connect(&emulator.get_address(), TIMEOUT).unwrap();

    let sequence = get_sequence("acquire 0,0,180\nstop\n");
    cluster
        .upload_sequence(QRM_SLOT, SEQUENCER, &sequence)
        .unwrap();
    cluster.arm_sequencer(QRM_SLOT, SEQUENCER).unwrap();
    cluster.start_sequencer(QRM_SLOT, SEQUENCER).unwrap();

    let waited = cluster.wait_for_sequencer(QRM_SLOT, SEQUENCER, TIMEOUT);
    let error = waited.unwrap_err();
    assert!(
        error.to_string().contains("the link cannot play this"),
        "{error}"
    );
    cluster.check_error_queue().unwrap();
}

#[test]
fn sequencers_started_one_by_one_are_played_from_one_start() {
    let emulator = start_emulator(&get_cluster_config());
    let cable = Cable {
        output: Port {
            cluster: 0,
            slot: QCM_SLOT,
            index: 0,
        },
        input: Port {
            cluster: 0,
            slot: QRM_SLOT,
            index: 0,
        },
        gain: 1.0,
        delay: 0,
    };
    emulator.set_link(Box::new(Cables(vec![cable])));
    let mut cluster = Cluster::connect(&emulator.get_address(), TIMEOUT).unwrap();
    let playing = Sequence {
        acquisitions: BTreeMap::new(),
        ..get_sequence("play 0,1,100\nwait 300\nstop\n")
    };
    cluster
        .upload_sequence(QCM_SLOT, SEQUENCER, &playing)
        .unwrap();
    let acquiring = get_sequence("acquire 0,0,400\nstop\n");
    cluster
        .upload_sequence(QRM_SLOT, SEQUENCER, &acquiring)
        .unwrap();
    let length = [(INTEGRATION_LENGTH_SETTING, json!(INTEGRATION_LENGTH))];
    cluster
        .update_sequencer_config(QRM_SLOT, SEQUENCER, &length)
        .unwrap();

    for slot in [QCM_SLOT, QRM_SLOT] {
        cluster.arm_sequencer(slot, SEQUENCER).unwrap();
    }
    for slot in [QCM_SLOT, QRM_SLOT] {
        cluster.start_sequencer(slot, SEQUENCER).unwrap();
    }
    cluster
        .wait_for_sequencer(QRM_SLOT, SEQUENCER, TIMEOUT)
        .unwrap();

    let acquisitions = cluster.get_acquisitions(QRM_SLOT, SEQUENCER).unwrap();
    // Output 0 plays path 0, half of full scale, into input 0, over 100 ns.
    assert_eq!(
        acquisitions["pulse"].acquisition.bins.integration.path0[0],
        50.0
    );
}

#[test]
fn a_modulated_pulse_is_demodulated_to_what_was_played() {
    let emulator = start_looped_emulator();
    let mut cluster = Cluster::connect(&emulator.get_address(), TIMEOUT).unwrap();
    let modulation = [
        ("/awg/0/nco/freq_hz", json!(87.5e6)),
        ("/awg/0/mixer/en", json!(true)),
        ("/acq/0/demod/en", json!(true)),
    ];
    cluster
        .update_sequencer_config(QRM_SLOT, SEQUENCER, &modulation)
        .unwrap();

    // The phase that is set turns what is played, and what it is demodulated by, alike.
    run(
        &mut cluster,
        "wait 123\nset_ph 250000000\nplay 0,1,20\nacquire 0,0,180\nstop\n",
    );

    let acquisitions = cluster.get_acquisitions(QRM_SLOT, SEQUENCER).unwrap();
    let integration = &acquisitions["pulse"].acquisition.bins.integration;
    assert!(
        (integration.path0[0] - 50.0).abs() < 1e-6,
        "{integration:?}"
    );
    assert!(
        (integration.path1[0] + 25.0).abs() < 1e-6,
        "{integration:?}"
    );
}

#[test]
fn the_scope_holds_what_reached_the_inputs() {
    let emulator = start_looped_emulator();
    let mut cluster = Cluster::connect(&emulator.get_address(), TIMEOUT).unwrap();

    run(&mut cluster, "acquire 0,0,40\nplay 0,1,400\nstop\n");
    cluster
        .store_scope_acquisition(QRM_SLOT, SEQUENCER, "pulse")
        .unwrap();

    let acquisitions = cluster.get_acquisitions(QRM_SLOT, SEQUENCER).unwrap();
    let scope = &acquisitions["pulse"].acquisition.scope;
    // The waveforms start 40 ns after the acquisition, and last 200 ns.
    assert_eq!(scope.path0.data.len(), 16384);
    assert_eq!(scope.path0.data[39..41], [0.0, 0.5]);
    assert_eq!(scope.path1.data[239..241], [-0.25, 0.0]);
    assert!(!scope.path0.is_out_of_range);
    assert!((scope.path0.data[100] - 0.5).abs() < SAMPLE_STEP);
}

#[test]
fn a_run_that_goes_wrong_stops_in_error_with_the_flag_of_the_cluster() {
    let emulator = start_looped_emulator();
    let mut cluster = Cluster::connect(&emulator.get_address(), TIMEOUT).unwrap();

    let unknown_waveform = run(&mut cluster, "play 5,1,20\nstop\n");
    let short_wait = run(&mut cluster, "play 0,1,20\nwait 3\nstop\n");
    let unknown_bin = run(&mut cluster, "acquire 0,2,100\nstop\n");
    let good = run(&mut cluster, "play 0,1,20\nstop\n");

    assert_eq!(unknown_waveform.status, SequencerStatuses::Error);
    assert_eq!(
        unknown_waveform.err_flags,
        ["AWG_WAVE_PLAYBACK_INDEX_INVALID_PATH_0"]
    );
    assert_eq!(
        short_wait.err_flags,
        ["SEQUENCE_PROCESSOR_RT_EXEC_ILLEGAL_INSTRUCTION"]
    );
    assert!(short_wait.log.contains("line 2"), "{}", short_wait.log);
    assert_eq!(unknown_bin.err_flags, ["ACQ_BIN_INDEX_INVALID"]);
    assert_eq!(good.status, SequencerStatuses::Okay);
    assert!(good.err_flags.is_empty());
}

#[test]
fn a_compiled_schedule_measures_the_pulse_it_sends_down_a_cable() {
    let schedule = Schedule::from_json(GATES).unwrap();
    let device = QuantumDevice::from_json_or_yaml(DEVICE).unwrap();
    let hardware = HardwareConfig::from_json_or_yaml(HARDWARE).unwrap();
    let timed = compile_to_device(&schedule, &device).unwrap();
    let compiled = compile(&timed, &hardware).unwrap();
    let instructions = &compiled.clusters["cluster0"];
    let emulator = start_emulator(&ClusterConfig {
        modules: BTreeMap::from([(QCM_SLOT, ModuleType::QcmRf), (QRM_SLOT, ModuleType::QrmRf)]),
        ..ClusterConfig::default()
    });
    // The device acquires 100 ns after its readout pulse starts: the cable is that long. The
    // 7.2 GHz of the readout makes a whole number of turns in it.
    emulator.set_link(Box::new(Cables(vec![get_cable(QRM_SLOT, 0, 100)])));
    let mut cluster = Cluster::connect(&emulator.get_address(), TIMEOUT).unwrap();

    cluster.prepare(instructions).unwrap();
    cluster.start(instructions).unwrap();
    cluster.wait_done(instructions, TIMEOUT).unwrap();
    let results = cluster.get_results(instructions).unwrap();

    let AcquisitionValues::Iq(points) = &results["q0"].values else {
        panic!("{:?}", results["q0"]);
    };
    // A pulse of 0.1, attenuated by 20 dB going out and by 4 dB coming in.
    let expected = 0.1 * 0.1 * 10.0_f64.powf(-4.0 / 20.0);
    assert!((points[0].re - expected).abs() < 1e-6, "{points:?}");
    assert!(points[0].im.abs() < 1e-6, "{points:?}");
}

/// Measures a readout pulse of an amplitude and plays a pulse on the result, which a second
/// acquisition hears down a cable: the thresholded results, and the sizes of what the second
/// acquired.
fn play_on_a_readout(amplitude: f64) -> (Vec<f64>, Vec<f64>) {
    let operations = format!(
        r#"{{"time": 0, "name": "SquarePulse", "amplitude": {amplitude}, "duration": 3e-7, "port": "q0:res", "clock": "q0.ro"}},
        {{"time": 0, "name": "ThresholdedIQIntegration", "duration": 3e-7, "acq_label": "q0", "port": "q0:res",
         "clock": "q0.ro", "acq_threshold": 0.1, "acq_rotation": 0, "feedback_trigger_label": "q0"}},
        {{"time": 1e-6, "name": "ConditionalOperation", "feedback_trigger_label": "q0", "duration": 2.4e-8,
         "operations": [{{"time": 1e-6, "name": "SquarePulse", "amplitude": 0.25, "duration": 2e-8,
                         "port": "q0:mw", "clock": "q0.01"}}]}},
        {{"time": 1e-6, "name": "IQIntegration", "duration": 1e-7, "acq_label": "after", "port": "q0:res", "clock": "q0.01"}}"#
    );
    let instructions = compile_for(&operations, QCM_SLOT, "{}");
    let emulator = start_emulator(&get_cluster_config());
    let mut cables = vec![get_cable(QRM_SLOT, 0, 0), get_cable(QRM_SLOT, 1, 0)];
    for index in 0..2 {
        cables.push(Cable {
            output: Port {
                cluster: 0,
                slot: QCM_SLOT,
                index: index + 2,
            },
            input: Port {
                cluster: 0,
                slot: QRM_SLOT,
                index,
            },
            gain: 1.0,
            delay: 0,
        });
    }
    emulator.set_link(Box::new(Cables(cables)));
    let mut cluster = Cluster::connect(&emulator.get_address(), TIMEOUT).unwrap();

    cluster.prepare(&instructions).unwrap();
    cluster.start(&instructions).unwrap();
    cluster.wait_done(&instructions, TIMEOUT).unwrap();
    let results = cluster.get_results(&instructions).unwrap();

    let AcquisitionValues::Thresholded(states) = &results["q0"].values else {
        panic!("{:?}", results["q0"]);
    };
    let AcquisitionValues::Iq(points) = &results["after"].values else {
        panic!("{:?}", results["after"]);
    };
    (
        states.clone(),
        points.iter().map(|point| point.norm()).collect(),
    )
}

#[test]
fn a_compiled_conditional_plays_only_on_a_result_above_the_threshold() {
    let (states, points) = play_on_a_readout(0.25);
    assert!(states.iter().all(|state| *state == 1.0), "{states:?}");
    // A pulse of 0.25 for 20 of the 100 ns integrated.
    assert!(
        points.iter().all(|point| (point - 0.05).abs() < 1e-3),
        "{points:?}"
    );

    let (states, points) = play_on_a_readout(0.05);
    assert!(states.iter().all(|state| *state == 0.0), "{states:?}");
    assert!(points.iter().all(|point| *point == 0.0), "{points:?}");
}
