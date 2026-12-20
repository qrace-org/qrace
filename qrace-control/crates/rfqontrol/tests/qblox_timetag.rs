// Copyright 2026 Chalmers Next Labs AB
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Tests of running on a QTM: its channels are set up one by one, and what it acquires is
//! counts and times.

mod utils;

use rfqontrol::ErrorKind;
use rfqontrol::qblox::{AcquisitionValues, Cluster, ClusterInstructions, HardwareConfig, compile};
use rfqontrol::schedule::TimedSchedule;
use rfqontrol_emulator::qblox::{ClusterEmulator, RawBin};
use serde_json::json;
use utils::{QCM_SLOT, QRM_SLOT, QTM_SLOT, TIMEOUT, get_cluster_config, start_emulator};

const SWITCH_CHANNEL: u32 = 0;
const INPUT_CHANNEL: u32 = 4;
const REFERENCE_CHANNEL: u32 = 6;
/// A time of a QTM is a whole number of these in a nanosecond.
const TIME_STEPS: i64 = 2048;

/// Compiles operations, as JSON, for a QTM with a switch on an output and a detector and a
/// reference on inputs, and a QCM that plays on the qubit.
fn compile_for(operations: &str, repetitions: u32, options: &str) -> ClusterInstructions {
    let schedule = TimedSchedule::from_json(&format!(
        r#"{{"name": "timed", "repetitions": {repetitions}, "clocks": {{"q0.01": 5e7}},
            "operations": [{operations}]}}"#
    ))
    .unwrap();
    let config = HardwareConfig::from_json(&format!(
        r#"{{
            "hardware_description": {{"cluster0": {{"instrument_type": "Cluster", "ref": "internal", "modules": {{
                "{QCM_SLOT}": {{"instrument_type": "QCM"}}, "{QTM_SLOT}": {{"instrument_type": "QTM"}}
            }}}}}},
            "hardware_options": {options},
            "connectivity": {{"graph": [
                ["cluster0.module{QCM_SLOT}.complex_output_0", "q0:mw"],
                ["cluster0.module{QTM_SLOT}.digital_output_{SWITCH_CHANNEL}", "qe0:switch"],
                ["cluster0.module{QTM_SLOT}.digital_input_{INPUT_CHANNEL}", "qe0:in"],
                ["cluster0.module{QTM_SLOT}.digital_input_{REFERENCE_CHANNEL}", "qe0:ref"]
            ]}}
        }}"#
    ))
    .unwrap();
    compile(&schedule, &config)
        .unwrap()
        .clusters
        .remove("cluster0")
        .unwrap()
}

fn connect(emulator: &ClusterEmulator) -> Cluster {
    Cluster::connect(&emulator.get_address(), TIMEOUT).unwrap()
}

/// What a window of a QTM leaves in a bin: how many triggers it counted and the time of its
/// time tag, each summed over `avg_cnt` repetitions.
fn get_bin(count: i64, time: i64, avg_cnt: u32) -> RawBin {
    RawBin {
        is_valid: true,
        path0: count,
        path1: time,
        threshold: 0,
        avg_cnt,
    }
}

fn run(cluster: &mut Cluster, instructions: &ClusterInstructions) {
    cluster.prepare(instructions).unwrap();
    cluster.start(instructions).unwrap();
    cluster.wait_done(instructions, TIMEOUT).unwrap();
}

#[test]
fn a_qtm_is_set_up_channel_by_channel() {
    let emulator = start_emulator(&get_cluster_config());
    let mut cluster = connect(&emulator);
    let instructions = compile_for(
        r#"{"time": 0, "name": "MarkerPulse", "duration": 1e-7, "port": "qe0:switch"},
           {"time": 2e-7, "name": "Timetag", "duration": 1e-6, "port": "qe0:in", "acq_label": "arrival",
            "time_source": "last", "time_ref": "port", "time_ref_port": "qe0:ref"},
           {"time": 2e-7, "name": "TriggerCount", "duration": 1e-6, "port": "qe0:ref", "clock": "digital",
            "acq_label": "reference"}"#,
        4,
        r#"{"digitization_thresholds": {"qe0:in-digital": {"analog_threshold": 0.5}}}"#,
    );

    cluster.prepare(&instructions).unwrap();

    let switch = cluster
        .get_io_channel_config(QTM_SLOT, SWITCH_CHANNEL)
        .unwrap();
    assert_eq!(switch["out_mode"], "sequencer");
    let input = cluster
        .get_io_channel_config(QTM_SLOT, INPUT_CHANNEL)
        .unwrap();
    assert_eq!(input["out_mode"], "disabled");
    assert_eq!(input["in_threshold_primary"], 0.5);
    assert_eq!(input["in_trigger_en"], false);
    assert_eq!(input["binned_acq_on_invalid_time_delta"], "record_0");
    assert_eq!(input["binned_acq_time_source"], "last");
    assert_eq!(
        input["binned_acq_time_ref"],
        format!("first{REFERENCE_CHANNEL}")
    );
    assert_eq!(input["thresholded_acq_trigger_en"], false);
    // Only the sequencers of the channels in use start with the others.
    for channel in 0..8 {
        let config = cluster.get_sequencer_config(QTM_SLOT, channel).unwrap();
        let is_used = [SWITCH_CHANNEL, INPUT_CHANNEL, REFERENCE_CHANNEL].contains(&channel);
        assert_eq!(config["seq_proc"]["sync_en"], is_used, "channel {channel}");
    }
}

#[test]
fn a_time_tag_comes_back_in_nanoseconds() {
    let emulator = start_emulator(&get_cluster_config());
    let mut cluster = connect(&emulator);
    let appended = compile_for(
        r#"{"time": 0, "name": "Timestamp", "port": "qe0:in"},
           {"time": 1e-7, "name": "Timetag", "duration": 1e-6, "port": "qe0:in", "acq_label": "arrival",
            "average_segment_repetitions": false, "time_ref": "timestamp"}"#,
        2,
        "{}",
    );
    let name = appended.modules[&QTM_SLOT].sequencers[&INPUT_CHANNEL]
        .sequence
        .acquisitions
        .keys()
        .next()
        .unwrap()
        .clone();
    let bins = vec![
        get_bin(1, 100 * TIME_STEPS + 512, 1),
        get_bin(1, -3 * TIME_STEPS, 1),
    ];
    emulator.set_next_bins(QTM_SLOT, INPUT_CHANNEL as usize, &name, bins);

    run(&mut cluster, &appended);
    let results = cluster.get_results(&appended).unwrap();

    assert_eq!(
        results["arrival"].values,
        AcquisitionValues::Times(vec![100.25, -3.0])
    );
    assert_eq!(results["arrival"].repetitions, 2);
    let input = cluster
        .get_io_channel_config(QTM_SLOT, INPUT_CHANNEL)
        .unwrap();
    assert_eq!(input["binned_acq_time_ref"], "sequencer");

    // Averaged, a time is the mean of those of the repetitions.
    let averaged = compile_for(
        r#"{"time": 0, "name": "Timetag", "duration": 1e-6, "port": "qe0:in", "acq_label": "arrival",
            "time_source": "second", "time_ref": "end"}"#,
        4,
        "{}",
    );
    let bins = vec![get_bin(4, 4 * 10 * TIME_STEPS, 4)];
    emulator.set_next_bins(QTM_SLOT, INPUT_CHANNEL as usize, &name, bins);

    run(&mut cluster, &averaged);
    let results = cluster.get_results(&averaged).unwrap();

    assert_eq!(
        results["arrival"].values,
        AcquisitionValues::Times(vec![10.0])
    );
    assert_eq!(results["arrival"].repetitions, 1);
}

#[test]
fn a_window_nothing_was_acquired_in_has_no_time() {
    let emulator = start_emulator(&get_cluster_config());
    let mut cluster = connect(&emulator);
    let instructions = compile_for(
        r#"{"time": 0, "name": "Timetag", "duration": 1e-6, "port": "qe0:in", "acq_label": "arrival"}"#,
        1,
        "{}",
    );

    run(&mut cluster, &instructions);
    let results = cluster.get_results(&instructions).unwrap();

    let AcquisitionValues::Times(times) = &results["arrival"].values else {
        panic!("{:?}", results["arrival"]);
    };
    assert!(times.len() == 1 && times[0].is_nan(), "{times:?}");
}

#[test]
fn triggers_are_counted_and_a_count_is_played_on() {
    let emulator = start_emulator(&get_cluster_config());
    let mut cluster = connect(&emulator);
    let instructions = compile_for(
        r#"{"time": 0, "name": "TriggerCount", "duration": 1e-6, "port": "qe0:ref", "clock": "digital",
            "acq_label": "all"},
           {"time": 0, "name": "ThresholdedTriggerCount", "duration": 1e-6, "port": "qe0:in", "clock": "digital",
            "acq_label": "bright", "feedback_trigger_label": "many", "threshold": 5,
            "average_segment_repetitions": false},
           {"time": 1.5e-6, "name": "ConditionalOperation", "feedback_trigger_label": "many", "duration": 2.4e-8,
            "operations": [{"time": 1.5e-6, "name": "SquarePulse", "amplitude": 0.3, "duration": 2e-8,
                            "port": "q0:mw", "clock": "q0.01"}]}"#,
        3,
        r#"{"modulation_frequencies": {"q0:mw-q0.01": {"interm_freq": 5e7}}}"#,
    );
    let get_name = |channel: u32| {
        let sequencer = &instructions.modules[&QTM_SLOT].sequencers[&channel];
        sequencer
            .sequence
            .acquisitions
            .keys()
            .next()
            .unwrap()
            .clone()
    };
    // Each repetition counted 7, 2 and 5 triggers on the input; 4 a repetition on the other.
    let counted = vec![get_bin(7, 0, 1), get_bin(2, 0, 1), get_bin(5, 0, 1)];
    emulator.set_next_bins(
        QTM_SLOT,
        INPUT_CHANNEL as usize,
        &get_name(INPUT_CHANNEL),
        counted,
    );
    emulator.set_next_bins(
        QTM_SLOT,
        REFERENCE_CHANNEL as usize,
        &get_name(REFERENCE_CHANNEL),
        vec![get_bin(12, 0, 3)],
    );

    run(&mut cluster, &instructions);
    let results = cluster.get_results(&instructions).unwrap();

    assert_eq!(
        results["bright"].values,
        AcquisitionValues::Thresholded(vec![1.0, 0.0, 1.0])
    );
    // Averaged, a count is what all repetitions counted together.
    assert_eq!(results["all"].values, AcquisitionValues::Counts(vec![12.0]));
    // The channel sends a trigger when it counts five or more, and the sequencer that plays
    // takes one such trigger as the result to play on.
    let input = cluster
        .get_io_channel_config(QTM_SLOT, INPUT_CHANNEL)
        .unwrap();
    assert_eq!(input["thresholded_acq_trigger_en"], true);
    assert_eq!(input["thresholded_acq_trigger_address_high"], 1);
    assert_eq!(input["thresholded_acq_trigger_address_low"], 0);
    let playing = cluster.get_sequencer_config(QCM_SLOT, 0).unwrap();
    assert_eq!(playing["seq_proc"]["trg"][0]["count_threshold"], 1);
    assert_eq!(playing["seq_proc"]["trg"][0]["threshold_invert"], false);
    // A channel that sends nothing is told so, whatever an earlier run left there.
    let reference = cluster
        .get_io_channel_config(QTM_SLOT, REFERENCE_CHANNEL)
        .unwrap();
    assert_eq!(reference["thresholded_acq_trigger_en"], false);
}

#[test]
fn a_trace_is_the_level_of_the_input_each_nanosecond() {
    let emulator = start_emulator(&get_cluster_config());
    let mut cluster = connect(&emulator);
    let instructions = compile_for(
        r#"{"time": 0, "name": "Trace", "duration": 1e-6, "port": "qe0:in", "clock": "digital",
            "acq_label": "levels"}"#,
        1,
        "{}",
    );
    // The scope records longer than the window.
    let mut levels = vec![0; 1200];
    levels[10..20].fill(1);
    emulator.set_next_scope_data(QTM_SLOT, INPUT_CHANNEL as usize, json!(levels));

    run(&mut cluster, &instructions);
    let results = cluster.get_results(&instructions).unwrap();

    let AcquisitionValues::Iq(points) = &results["levels"].values else {
        panic!("{:?}", results["levels"]);
    };
    assert_eq!(points.len(), 1000);
    let high: Vec<usize> = (0..points.len()).filter(|i| points[*i].re == 1.0).collect();
    assert_eq!(high, (10..20).collect::<Vec<_>>());
    assert!(points.iter().all(|point| point.im == 0.0));
    let input = cluster
        .get_io_channel_config(QTM_SLOT, INPUT_CHANNEL)
        .unwrap();
    assert_eq!(input["scope_mode"], "scope");
    assert_eq!(input["scope_trigger_mode"], "sequencer");
}

#[test]
fn a_trace_of_times_has_every_trigger_of_each_window() {
    let emulator = start_emulator(&get_cluster_config());
    let mut cluster = connect(&emulator);
    let instructions = compile_for(
        r#"{"time": 0, "name": "TimetagTrace", "duration": 1e-6, "port": "qe0:in", "acq_label": "clicks",
            "time_ref": "start"}"#,
        3,
        "{}",
    );
    let name = instructions.modules[&QTM_SLOT].sequencers[&INPUT_CHANNEL]
        .sequence
        .acquisitions
        .keys()
        .next()
        .unwrap()
        .clone();
    // The bin of a window has the time of its first trigger since the window opened; the scope
    // has all its triggers, on a clock of its own.
    let bins = vec![
        get_bin(2, 20 * TIME_STEPS, 1),
        get_bin(0, 0, 1),
        get_bin(1, 5 * TIME_STEPS, 1),
    ];
    emulator.set_next_bins(QTM_SLOT, INPUT_CHANNEL as usize, &name, bins);
    let events = json!([
        ["OPEN", 1000],
        ["RISE", 1000 + 20 * TIME_STEPS],
        ["RISE", 1000 + 50 * TIME_STEPS + 1024],
        ["CLOSE", 3_000_000],
        ["OPEN", 5_000_000],
        ["CLOSE", 8_000_000],
        ["OPEN", 9_000_000],
        ["RISE", 9_000_700],
        ["CLOSE", 12_000_000],
    ]);
    emulator.set_next_scope_data(QTM_SLOT, INPUT_CHANNEL as usize, events);

    run(&mut cluster, &instructions);
    let results = cluster.get_results(&instructions).unwrap();

    assert_eq!(
        results["clicks"].values,
        AcquisitionValues::TimeTraces(vec![vec![20.0, 50.5], vec![], vec![5.0]])
    );
    assert_eq!(results["clicks"].repetitions, 3);
    let input = cluster
        .get_io_channel_config(QTM_SLOT, INPUT_CHANNEL)
        .unwrap();
    assert_eq!(input["scope_mode"], "timetags-windowed");
}

#[test]
fn results_of_a_qtm_are_written_and_read_as_json() {
    let emulator = start_emulator(&get_cluster_config());
    let mut cluster = connect(&emulator);
    let instructions = compile_for(
        r#"{"time": 0, "name": "TimetagTrace", "duration": 1e-6, "port": "qe0:in", "acq_label": "clicks"},
           {"time": 0, "name": "Timetag", "duration": 1e-6, "port": "qe0:ref", "acq_label": "arrival"}"#,
        1,
        "{}",
    );
    let events = json!([["OPEN", 0], ["RISE", 2048], ["CLOSE", 4096]]);
    emulator.set_next_scope_data(QTM_SLOT, INPUT_CHANNEL as usize, events);
    let name = instructions.modules[&QTM_SLOT].sequencers[&INPUT_CHANNEL]
        .sequence
        .acquisitions
        .keys()
        .next()
        .unwrap()
        .clone();
    let bins = vec![get_bin(1, TIME_STEPS, 1)];
    emulator.set_next_bins(QTM_SLOT, INPUT_CHANNEL as usize, &name, bins);

    run(&mut cluster, &instructions);
    let results = cluster.get_results(&instructions).unwrap();

    let text = serde_json::to_string(&results).unwrap();
    let read: std::collections::BTreeMap<String, rfqontrol::qblox::AcquisitionResult> =
        serde_json::from_str(&text).unwrap();
    assert_eq!(read["clicks"], results["clicks"]);
    assert_eq!(
        read["clicks"].values,
        AcquisitionValues::TimeTraces(vec![vec![1.0]])
    );
    // A time that was not acquired is NaN, which JSON has as null.
    assert_eq!(text.matches("null").count(), 1, "{text}");
    assert!(
        matches!(&read["arrival"].values, AcquisitionValues::Times(times) if times[0].is_nan())
    );
}

#[test]
fn instructions_for_a_qtm_do_not_fit_another_module() {
    let emulator = start_emulator(&get_cluster_config());
    let mut cluster = connect(&emulator);
    let mut instructions = compile_for(
        r#"{"time": 0, "name": "TriggerCount", "duration": 1e-6, "port": "qe0:in", "clock": "digital",
            "acq_label": "all"}"#,
        1,
        "{}",
    );
    let module = instructions.modules.remove(&QTM_SLOT).unwrap();
    instructions.modules.insert(QRM_SLOT, module);

    let error = cluster.prepare(&instructions).unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput, "{error:?}");

    let error = cluster.get_io_channel_config(QCM_SLOT, 0).unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput, "{error:?}");

    // A channel that is not there is refused with nothing to set, too.
    for (slot, channel) in [(QCM_SLOT, 0), (QTM_SLOT, 8)] {
        let error = cluster
            .update_io_channel_config(slot, channel, &[])
            .unwrap_err();
        assert_eq!(error.kind, ErrorKind::InvalidInput, "{error:?}");
    }
}
