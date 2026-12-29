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

//! What only an emulated cluster can show: odd instruments, queued errors, chosen results.

mod utils;

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::thread;
use std::time::{Duration, Instant};

use qrace_control::ErrorKind;
use qrace_control::qblox::{AcquisitionValues, Cluster, HardwareConfig, ModuleParameter, compile};
use qrace_control::schedule::TimedSchedule;
use qrace_control_emulator::qblox::{
    ClusterConfig, DEFAULT_IDN, MixerCalibration, ModuleType, RawBin,
};
use serde_json::json;
use utils::{
    EMPTY_SLOT, QCM_SLOT, QRM_SLOT, READOUT, SEQUENCER, TIMEOUT, compile_for,
    get_acquiring_sequence, get_cluster_config, start_emulator,
};

const LEGACY_IDN: &str = "Qblox,Cluster MM,00000_000_000,fwVersion=0.4.0 swVersion=0.4.0";
const SHORT_TIMEOUT: Duration = Duration::from_millis(200);
/// A full-scale integration: a full-scale input against a weight of ones is 2048 * 2048 a sample.
const FULL_SCALE_SUM: i64 = 2048 * 2048;

fn connect_with_idn(idn: &str) -> qrace_control::Result<Cluster> {
    let emulator = start_emulator(&ClusterConfig {
        idn: idn.to_owned(),
        ..get_cluster_config()
    });
    Cluster::connect(&emulator.get_address(), TIMEOUT)
}

#[test]
fn an_instrument_of_another_manufacturer_is_refused() {
    let error = connect_with_idn("Acme,Cluster MM,1,swVersion=1.0.0 swSCPIVersion=1.2")
        .err()
        .unwrap();

    assert_eq!(error.kind, ErrorKind::Unsupported);
    assert!(error.message.contains("Acme"), "{}", error.message);
}

#[test]
fn a_qblox_instrument_that_is_not_a_cluster_is_refused() {
    let error = connect_with_idn("Qblox,Pulsar QRM,1,swVersion=1.0.0 swSCPIVersion=1.2")
        .err()
        .unwrap();

    assert_eq!(error.kind, ErrorKind::Unsupported);
}

#[test]
fn a_cluster_on_an_unknown_scpi_version_is_refused() {
    let error = connect_with_idn("Qblox,Cluster MM,1,swVersion=3.0.0 swSCPIVersion=2.0")
        .err()
        .unwrap();

    assert_eq!(error.kind, ErrorKind::Unsupported);
    assert!(error.message.contains("2.0"), "{}", error.message);
}

#[test]
fn an_answer_that_is_no_identity_is_a_protocol_error() {
    let error = connect_with_idn("hello").err().unwrap();

    assert_eq!(error.kind, ErrorKind::Protocol);
}

#[test]
fn a_cluster_on_legacy_firmware_is_accepted() {
    let cluster = connect_with_idn(LEGACY_IDN).unwrap();

    assert_eq!(cluster.get_identity().scpi_version.major, 0);
    assert_eq!(
        cluster.get_identity().firmware_version.as_deref(),
        Some("0.4.0")
    );
}

#[test]
fn nothing_listening_is_a_connection_error() {
    let free_port = {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.local_addr().unwrap().port()
    };

    let error = Cluster::connect(&format!("127.0.0.1:{free_port}"), TIMEOUT)
        .err()
        .unwrap();

    assert_eq!(error.kind, ErrorKind::Connection);
}

#[test]
fn an_address_that_is_none_is_a_connection_error() {
    let error = Cluster::connect("not an address", TIMEOUT).err().unwrap();

    assert_eq!(error.kind, ErrorKind::Connection);
}

#[test]
fn an_instrument_that_never_answers_times_out() {
    // Accepts connections, as the operating system does for a bound port, and says nothing.
    let silent = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = silent.local_addr().unwrap().to_string();
    let started = Instant::now();

    let error = Cluster::connect(&address, SHORT_TIMEOUT).err().unwrap();

    assert_eq!(error.kind, ErrorKind::Timeout);
    assert!(started.elapsed() < TIMEOUT);
}

#[test]
fn queued_errors_are_reported_once_and_together() {
    let emulator = start_emulator(&get_cluster_config());
    let mut cluster = Cluster::connect(&emulator.get_address(), TIMEOUT).unwrap();
    emulator.push_error("First thing.");
    emulator.push_error("Second thing.");

    let error = cluster.check_error_queue().unwrap_err();

    assert_eq!(error.kind, ErrorKind::Instrument);
    assert_eq!(error.message, "First thing.\nSecond thing.");
    assert_eq!(cluster.check_error_queue(), Ok(()));
}

#[test]
fn acquired_bins_are_averaged_and_scaled() {
    let emulator = start_emulator(&get_cluster_config());
    let mut cluster = Cluster::connect(&emulator.get_address(), TIMEOUT).unwrap();
    cluster
        .upload_sequence(QRM_SLOT, SEQUENCER, &get_acquiring_sequence())
        .unwrap();
    emulator.set_next_bins(
        QRM_SLOT,
        SEQUENCER as usize,
        "single",
        vec![RawBin {
            is_valid: true,
            path0: 4 * FULL_SCALE_SUM / 2,
            path1: -4 * FULL_SCALE_SUM,
            threshold: 1,
            avg_cnt: 4,
        }],
    );

    cluster.arm_sequencer(QRM_SLOT, SEQUENCER).unwrap();
    let before = cluster.get_acquisitions(QRM_SLOT, SEQUENCER).unwrap();
    cluster.start_sequencer(QRM_SLOT, SEQUENCER).unwrap();
    cluster
        .wait_for_sequencer(QRM_SLOT, SEQUENCER, TIMEOUT)
        .unwrap();
    let after = cluster.get_acquisitions(QRM_SLOT, SEQUENCER).unwrap();

    let empty = &before["single"].acquisition.bins;
    assert!(empty.integration.path0[0].is_nan());
    assert_eq!(empty.avg_cnt, [0]);
    let bins = &after["single"].acquisition.bins;
    assert_eq!(bins.integration.path0, [0.5]);
    assert_eq!(bins.integration.path1, [-1.0]);
    assert_eq!(bins.threshold, [0.25]);
    assert_eq!(bins.avg_cnt, [4]);
    // Nothing was set aside for the other acquisition: it holds the silence that was played.
    let played = &after["averaged"].acquisition.bins;
    assert_eq!(played.integration.path0[0], 0.0);
    assert_eq!(played.threshold[0], 0.0);
    assert_eq!(played.avg_cnt[0], 1);
}

#[test]
fn acquired_data_is_cleared_and_the_acquisitions_are_kept() {
    let emulator = start_emulator(&get_cluster_config());
    let mut cluster = Cluster::connect(&emulator.get_address(), TIMEOUT).unwrap();
    cluster
        .upload_sequence(QRM_SLOT, SEQUENCER, &get_acquiring_sequence())
        .unwrap();
    let bin = RawBin {
        is_valid: true,
        path0: FULL_SCALE_SUM,
        path1: 0,
        threshold: 0,
        avg_cnt: 1,
    };
    emulator.set_next_bins(QRM_SLOT, SEQUENCER as usize, "single", vec![bin]);
    cluster.arm_sequencer(QRM_SLOT, SEQUENCER).unwrap();
    cluster.start_sequencer(QRM_SLOT, SEQUENCER).unwrap();
    let acquired = cluster.get_acquisitions(QRM_SLOT, SEQUENCER).unwrap();

    cluster
        .delete_acquisition_data(QRM_SLOT, SEQUENCER)
        .unwrap();

    let cleared = cluster.get_acquisitions(QRM_SLOT, SEQUENCER).unwrap();
    assert_eq!(acquired["single"].acquisition.bins.avg_cnt, [1]);
    assert_eq!(cleared.keys().collect::<Vec<_>>(), ["averaged", "single"]);
    assert_eq!(cleared["single"].acquisition.bins.avg_cnt, [0]);
    assert!(cleared["single"].acquisition.bins.integration.path0[0].is_nan());
}

#[test]
fn a_sequencer_that_is_not_armed_does_not_start_with_the_others() {
    let emulator = start_emulator(&get_cluster_config());
    let mut cluster = Cluster::connect(&emulator.get_address(), TIMEOUT).unwrap();
    let other_sequencer = SEQUENCER + 1;
    let bin = RawBin {
        is_valid: true,
        path0: FULL_SCALE_SUM,
        path1: 0,
        threshold: 0,
        avg_cnt: 1,
    };
    for sequencer in [SEQUENCER, other_sequencer] {
        cluster
            .upload_sequence(QRM_SLOT, sequencer, &get_acquiring_sequence())
            .unwrap();
        emulator.set_next_bins(QRM_SLOT, sequencer as usize, "single", vec![bin]);
    }
    cluster.arm_sequencer(QRM_SLOT, SEQUENCER).unwrap();

    cluster.start_all_sequencers().unwrap();

    let get_count = |cluster: &mut Cluster, sequencer| {
        cluster.get_acquisitions(QRM_SLOT, sequencer).unwrap()["single"]
            .acquisition
            .bins
            .avg_cnt
            .clone()
    };
    assert_eq!(get_count(&mut cluster, SEQUENCER), [1]);
    assert_eq!(get_count(&mut cluster, other_sequencer), [0]);
}

#[test]
fn a_result_is_the_integration_averaged_over_its_length() {
    let emulator = start_emulator(&get_cluster_config());
    let mut cluster = Cluster::connect(&emulator.get_address(), TIMEOUT).unwrap();
    let instructions = compile_for(READOUT, QCM_SLOT, "{}");
    cluster.prepare(&instructions).unwrap();
    // Half of full scale on path 0 and minus a quarter on path 1, for each of the 300 ns the
    // schedule integrates over, in each of 8 repetitions.
    let bin = RawBin {
        is_valid: true,
        path0: 8 * 300 * FULL_SCALE_SUM / 2,
        path1: -8 * 300 * FULL_SCALE_SUM / 4,
        threshold: 0,
        avg_cnt: 8,
    };
    emulator.set_next_bins(QRM_SLOT, SEQUENCER as usize, "0", vec![bin]);

    cluster.start(&instructions).unwrap();
    cluster.wait_done(&instructions, TIMEOUT).unwrap();
    let results = cluster.get_results(&instructions).unwrap();

    let AcquisitionValues::Iq(points) = &results["m0"].values else {
        panic!("{:?}", results["m0"]);
    };
    assert!((points[0].re - 0.5).abs() < 1e-12, "{points:?}");
    assert!((points[0].im + 0.25).abs() < 1e-12, "{points:?}");
}

#[test]
fn triggers_are_counted_on_a_real_input_and_come_back_as_counts() {
    let emulator = start_emulator(&get_cluster_config());
    let mut cluster = Cluster::connect(&emulator.get_address(), TIMEOUT).unwrap();
    let schedule = TimedSchedule::from_json(
        r#"{"name": "counts", "repetitions": 8, "clocks": {"q0.ro": 3e7}, "operations": [
            {"time": 0, "name": "TriggerCount", "duration": 1e-6, "acq_label": "all", "port": "q0:opt", "clock": "q0.ro"},
            {"time": 2e-6, "name": "ThresholdedTriggerCount", "duration": 1e-6, "acq_label": "many", "threshold": 20,
             "port": "q0:opt", "clock": "q0.ro"},
            {"time": 0, "name": "TriggerCountDistribution", "duration": 1e-6, "acq_label": "spread", "port": "q1:opt",
             "clock": "digital"}
        ]}"#,
    )
    .unwrap();
    let config = HardwareConfig::from_json(&format!(
        r#"{{
            "hardware_description": {{"cluster0": {{"instrument_type": "Cluster", "ref": "internal", "modules": {{
                "{QRM_SLOT}": {{"instrument_type": "QRM"}}
            }}}}}},
            "hardware_options": {{"sequencer_options": {{"q0:opt-q0.ro": {{"ttl_acq_threshold": 0.4}}}}}},
            "connectivity": {{"graph": [
                ["cluster0.module{QRM_SLOT}.real_input_1", "q0:opt"],
                ["cluster0.module{QRM_SLOT}.real_input_0", "q1:opt"]
            ]}}
        }}"#
    ))
    .unwrap();
    let instructions = &compile(&schedule, &config).unwrap().clusters["cluster0"];
    cluster.prepare(instructions).unwrap();
    // A QRM keeps a count where an integration has how many times it was averaged.
    let get_bin = |avg_cnt| RawBin {
        is_valid: true,
        path0: 0,
        path1: 0,
        threshold: 0,
        avg_cnt,
    };
    emulator.set_next_bins(QRM_SLOT, 0, "0", vec![get_bin(17), get_bin(31)]);
    // Of 8 repetitions, 5 counted one trigger and 3 counted two.
    emulator.set_next_bins(QRM_SLOT, 1, "0", vec![get_bin(8), get_bin(3)]);

    cluster.start(instructions).unwrap();
    cluster.wait_done(instructions, TIMEOUT).unwrap();
    let results = cluster.get_results(instructions).unwrap();

    let counting = cluster.get_sequencer_config(QRM_SLOT, 0).unwrap();
    assert_eq!(
        counting["acq"][0]["ttl"],
        json!({"auto_bin_incr_en": false, "in": 1, "threshold": 0.4})
    );
    let spreading = cluster.get_sequencer_config(QRM_SLOT, 1).unwrap();
    assert_eq!(spreading["acq"][0]["ttl"]["auto_bin_incr_en"], json!(true));
    assert_eq!(spreading["acq"][0]["ttl"]["in"], json!(0));
    assert_eq!(results["all"].values, AcquisitionValues::Counts(vec![17.0]));
    assert_eq!(
        results["many"].values,
        AcquisitionValues::Thresholded(vec![1.0])
    );
    assert_eq!(
        results["spread"].values,
        AcquisitionValues::Distribution {
            counts: vec![1, 2],
            occurrences: vec![5, 3],
        }
    );
}

#[test]
fn a_sequencer_that_only_plays_has_no_acquired_data_to_clear() {
    let emulator = start_emulator(&get_cluster_config());
    let mut cluster = Cluster::connect(&emulator.get_address(), TIMEOUT).unwrap();

    let error = cluster
        .delete_acquisition_data(QCM_SLOT, SEQUENCER)
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
}

#[test]
fn rf_module_parameters_are_set_and_read_back() {
    let emulator = start_emulator(&ClusterConfig {
        modules: [(QCM_SLOT, ModuleType::QcmRf), (QRM_SLOT, ModuleType::QrmRf)].into(),
        ..ClusterConfig::default()
    });
    let mut cluster = Cluster::connect(&emulator.get_address(), TIMEOUT).unwrap();
    let values = [
        (QCM_SLOT, ModuleParameter::LoFrequency(1), 5.02e9),
        (QCM_SLOT, ModuleParameter::LoEnabled(1), 1.0),
        (QCM_SLOT, ModuleParameter::OutputAttenuation(0), 12.0),
        (QCM_SLOT, ModuleParameter::OutputAmplifierOffset(3), -5.4),
        (QRM_SLOT, ModuleParameter::InputAttenuation(0), 10.0),
        (QRM_SLOT, ModuleParameter::InputOffset(1), 0.03),
    ];

    for (slot, parameter, value) in values {
        cluster
            .set_module_parameter(slot, parameter, value)
            .unwrap();
    }

    for (slot, parameter, value) in values {
        assert_eq!(
            cluster.get_module_parameter(slot, parameter).unwrap(),
            value
        );
    }
    assert_eq!(
        cluster
            .get_module_parameter(QCM_SLOT, ModuleParameter::LoFrequency(0))
            .unwrap(),
        0.0
    );
}

#[test]
fn mixers_are_calibrated_when_a_frequency_of_theirs_is_set_to_another() {
    let emulator = start_emulator(&ClusterConfig {
        modules: [(QCM_SLOT, ModuleType::QcmRf), (QRM_SLOT, ModuleType::QrmRf)].into(),
        ..ClusterConfig::default()
    });
    let mut cluster = Cluster::connect(&emulator.get_address(), TIMEOUT).unwrap();
    let schedule = TimedSchedule::from_json(
        r#"{"name": "calibrated", "repetitions": 2, "clocks": {"q0.01": 5.1e9, "q0.ro": 7.2e9}, "operations": [
            {"time": 0, "name": "SquarePulse", "amplitude": 0.25, "duration": 2e-8, "port": "q0:mw", "clock": "q0.01"},
            {"time": 1e-7, "name": "SquarePulse", "amplitude": 0.1, "duration": 3e-7, "port": "q0:res", "clock": "q0.ro"},
            {"time": 1e-7, "name": "IQIntegration", "duration": 3e-7, "acq_label": "m", "port": "q0:res", "clock": "q0.ro"}
        ]}"#,
    )
    .unwrap();
    let get_instructions = |interm_freq: f64| {
        let config = HardwareConfig::from_json(&format!(
            r#"{{
                "hardware_description": {{"cluster0": {{"instrument_type": "Cluster", "ref": "internal", "modules": {{
                    "{QCM_SLOT}": {{"instrument_type": "QCM_RF"}}, "{QRM_SLOT}": {{"instrument_type": "QRM_RF"}}
                }}}}}},
                "hardware_options": {{
                    "modulation_frequencies": {{
                        "q0:mw-q0.01": {{"interm_freq": {interm_freq}}}, "q0:res-q0.ro": {{"lo_freq": 7.1e9}}
                    }},
                    "mixer_corrections": {{
                        "q0:mw-q0.01": {{"auto_lo_cal": "on_lo_interm_freq_change",
                                        "auto_sideband_cal": "on_interm_freq_change"}},
                        "q0:res-q0.ro": {{"auto_lo_cal": "on_lo_freq_change"}}
                    }}
                }},
                "connectivity": {{"graph": [
                    ["cluster0.module{QCM_SLOT}.complex_output_0", "q0:mw"],
                    ["cluster0.module{QRM_SLOT}.complex_output_0", "q0:res"],
                    ["cluster0.module{QRM_SLOT}.complex_input_0", "q0:res"]
                ]}}
            }}"#
        ))
        .unwrap();
        compile(&schedule, &config).unwrap().clusters["cluster0"].clone()
    };
    let control = [MixerCalibration::Lo(0), MixerCalibration::Sidebands(0)];

    // Nothing was set on this connection before: every mixer that is asked for is calibrated.
    cluster.prepare(&get_instructions(5e7)).unwrap();
    assert_eq!(emulator.get_mixer_calibrations(QCM_SLOT), control);
    assert_eq!(
        emulator.get_mixer_calibrations(QRM_SLOT),
        [MixerCalibration::Lo(1)]
    );

    // The same frequencies again call for none.
    cluster.prepare(&get_instructions(5e7)).unwrap();
    assert_eq!(emulator.get_mixer_calibrations(QCM_SLOT), control);

    // Another intermediate frequency is another local oscillator frequency for its clock.
    cluster.prepare(&get_instructions(6e7)).unwrap();
    assert_eq!(
        emulator.get_mixer_calibrations(QCM_SLOT),
        [control, control].concat()
    );
    assert_eq!(emulator.get_mixer_calibrations(QRM_SLOT).len(), 1);
}

#[test]
fn a_module_without_a_mixer_does_not_calibrate_one() {
    let emulator = start_emulator(&get_cluster_config());
    let mut cluster = Cluster::connect(&emulator.get_address(), TIMEOUT).unwrap();

    let lo = cluster.calibrate_lo(QCM_SLOT, 0).unwrap_err();
    let sidebands = cluster.calibrate_sidebands(QRM_SLOT, 0).unwrap_err();
    let no_module = cluster.calibrate_lo(EMPTY_SLOT, 0).unwrap_err();

    for error in [&lo, &sidebands] {
        assert_eq!(error.kind, ErrorKind::Instrument, "{error}");
        assert!(error.message.contains("no mixer to calibrate"), "{error}");
    }
    assert_eq!(no_module.kind, ErrorKind::InvalidInput, "{no_module}");
    assert!(emulator.get_mixer_calibrations(QCM_SLOT).is_empty());
}

#[test]
fn a_cluster_that_hangs_up_is_a_connection_error() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let server = thread::spawn(move || answer_then_hang_up(&listener));
    let mut cluster = Cluster::connect(&address, TIMEOUT).unwrap();
    server.join().unwrap();

    let error = cluster.check_error_queue().unwrap_err();

    assert_eq!(error.kind, ErrorKind::Connection);
}

/// Answers the two questions a connection opens with, then closes it.
fn answer_then_hang_up(listener: &TcpListener) {
    let (mut stream, _) = listener.accept().unwrap();
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    stream
        .write_all(format!("{DEFAULT_IDN}\r\n").as_bytes())
        .unwrap();
    reader.read_line(&mut line).unwrap();
    stream.write_all(b"#12{}\r\n").unwrap();
}
