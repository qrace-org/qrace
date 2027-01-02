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

//! Limits of a session: what is beyond one fails before it is played or set.

mod utils;

use std::collections::BTreeMap;
use std::time::Duration;

use qrace_control::qblox::HardwareConfig;
use qrace_control::spirack::{ModuleType, SpiRack};
use qrace_tuner::fit::{Dataset, Fit};
use qrace_tuner::limits::{FrameKind, Limits};
use qrace_tuner::nodes::coupler_dc_spectroscopy::NODE as COUPLER_DC_SPECTROSCOPY;
use qrace_tuner::nodes::{Graph, Node};
use qrace_tuner::{DeviceState, ErrorKind, Session, SessionConfig};
use serde_json::{Value, json};
use utils::{CLUSTER, Gate, TestChip, start_chip};

const CHIP: &str = "two_transmons";
const COUPLER: &str = "q06_q07";
/// The coupler's module and DAC of the SPI rack.
const DAC: (u8, u8) = (4, 1);

/// A session of `qubits`, and of the chip's coupler if they are both of its, with the chip's limits changed.
fn get_config(chip: &TestChip, qubits: &[&str], change: impl FnOnce(&mut Limits)) -> SessionConfig {
    let mut config = chip.get_session_config(qubits);
    if qubits.len() == 2 {
        config.couplers = vec![COUPLER.into()];
    }
    let mut limits = chip.get_limits();
    change(&mut limits);
    config.limits = Some(limits);
    config
}

/// The current of the coupler's DAC, read from the rack once no session holds it.
fn get_current(chip: &TestChip) -> f64 {
    connect(chip).get_current(DAC.0, DAC.1).unwrap()
}

fn connect(chip: &TestChip) -> SpiRack {
    let (_, racks) = chip.twin.get_addresses();
    let mut rack = SpiRack::connect(&racks["spi"], Duration::from_secs(10)).unwrap();
    rack.add_spi_module(DAC.0, ModuleType::S4g).unwrap();
    rack
}

/// That `error` is a refusal that names each of `parts`.
fn check_refusal(error: &qrace_tuner::Error, parts: &[&str]) {
    assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
    for part in parts {
        assert!(error.message.contains(part), "{part}: {error}");
    }
}

/// Runs `node` on a session whose connections are closed once it is open: the node fails with another error
/// once it plays or sets anything, so that a refusal came before.
fn refuse(node: &str, qubits: &[&str], change: impl FnOnce(&mut Limits)) -> qrace_tuner::Error {
    let chip = start_chip(CHIP);
    let (cluster, racks) = chip.twin.get_addresses();
    let cluster = Gate::open(&cluster);
    let rack = Gate::open(racks["spi"].trim_start_matches("socket://"));
    let mut config = get_config(&chip, qubits, change);
    config.clusters = BTreeMap::from([(CLUSTER.to_string(), cluster.address.clone())]);
    config.spi_port = Some(format!("socket://{}", rack.address));
    let mut session = Session::open(config).unwrap();
    cluster.close();
    rack.close();
    session.run_node(node).unwrap_err()
}

#[test]
fn a_node_within_its_limits_measures_as_without_any() {
    let mut datasets: Vec<Dataset> = Vec::new();
    for is_limited in [true, false] {
        let chip = start_chip(CHIP);
        let mut config = get_config(&chip, &["q06"], |_| ());
        if !is_limited {
            config.limits = None;
        }
        let mut session = Session::open(config).unwrap();

        let run = session.run_node("resonator_spectroscopy").unwrap();

        assert!(run.fits["q06"].is_ok(), "{:?}", run.fits["q06"]);
        datasets.push(run.dataset);
    }
    assert_eq!(datasets[0], datasets[1]);
}

/// What the other tests rely on: a node that is not refused does reach for the instruments.
#[test]
fn a_node_within_its_limits_fails_on_closed_connections() {
    for (node, qubits) in [
        ("resonator_spectroscopy", &["q06"][..]),
        ("resonator_spectroscopy_vs_current", &["q06", "q07"]),
    ] {
        let error = refuse(node, qubits, |_| ());

        assert_ne!(error.kind, ErrorKind::InvalidInput, "{error}");
    }
}

#[test]
fn a_program_beyond_a_limit_fails_its_node_before_anything_is_played() {
    type Change = fn(&mut Limits);
    let cases: [(Change, [&str; 3]); 10] = [
        (
            |limits| {
                limits.max_amplitude.insert(FrameKind::Readout, 0.05);
            },
            ["max_amplitude", "q06:res", "0.1"],
        ),
        (
            |limits| {
                limits.max_energy_per_shot.insert(FrameKind::Readout, 1e-9);
            },
            ["max_energy_per_shot", "q06:res", " s"],
        ),
        (
            |limits| {
                limits.max_energy_per_run.insert(FrameKind::Readout, 1e-6);
            },
            ["max_energy_per_run", "q06:res", " s"],
        ),
        (
            |limits| {
                limits.frequencies.insert("q06:res-q06.ro".into(), 6.4e9);
                limits.max_frequency_offset = 50e6;
            },
            ["max_frequency_offset", "q06:res-q06.ro", "Hz"],
        ),
        (
            |limits| limits.max_samples_per_waveform = 1000,
            ["max_samples_per_waveform", "q06:res", "2000"],
        ),
        (
            |limits| limits.max_pulse_duration = 1e-4,
            ["max_pulse_duration", "resonator_spectroscopy", "0.0001 s"],
        ),
        (
            |limits| limits.max_capture_duration = 1e-6,
            ["max_capture_duration", "q06:res", "0.0000015 s"],
        ),
        (
            |limits| limits.max_repetitions = 10,
            ["max_repetitions", "resonator_spectroscopy", "10"],
        ),
        (|limits| limits.max_points = 10, ["max_points", "q06", "10"]),
        (
            |limits| limits.max_run_duration = 1e-3,
            ["max_run_duration", "resonator_spectroscopy", "0.001 s"],
        ),
    ];
    for (change, parts) in cases {
        let error = refuse("resonator_spectroscopy", &["q06"], change);

        check_refusal(&error, &parts);
    }
}

/// The qubits a coupler joins are measured one after the other, and only the second has no frequency.
#[test]
fn a_qubit_beyond_a_limit_keeps_those_before_it_from_being_played() {
    let error = refuse("resonator_spectroscopy", &["q06", "q07"], |limits| {
        limits.frequencies.remove("q07:res-q07.ro");
    });

    check_refusal(&error, &["q07:res-q07.ro", "may not be used"]);
}

#[test]
fn a_swept_current_beyond_the_limit_fails_its_node_before_it_is_set() {
    let error = refuse(
        "resonator_spectroscopy_vs_current",
        &["q06", "q07"],
        |limits| limits.max_current = 2.1e-3,
    );

    check_refusal(&error, &["max_current", COUPLER, "0.0022 A"]);
}

#[test]
fn a_program_of_a_coupler_s_node_beyond_a_limit_fails_it_before_a_current_is_set() {
    let error = refuse(
        "resonator_spectroscopy_vs_current",
        &["q06", "q07"],
        |limits| {
            limits.max_amplitude.insert(FrameKind::Readout, 0.05);
        },
    );

    check_refusal(&error, &["max_amplitude", ":res", "0.1"]);
}

/// A DAC rounds a current down, so that one at the lower limit is a part of a step beyond it.
#[test]
fn a_coupler_parked_at_the_lower_limit_is_measured_and_put_back() {
    let chip = start_chip(CHIP);
    let mut config = get_config(&chip, &["q06", "q07"], |limits| limits.max_current = 2.2e-3);
    let parked = json!({"parking_current": -2.2e-3});
    let mut state = DeviceState::default();
    (state.couplers).insert(COUPLER.into(), parked.as_object().unwrap().clone());
    config.start = Some(state);
    let mut session = Session::open(config).unwrap();

    session
        .run_node("resonator_spectroscopy_vs_current")
        .unwrap();

    drop(session);
    let current = get_current(&chip);
    assert!((-2.2004e-3..=-2.2e-3).contains(&current), "{current}");
}

/// They are made after a program is checked.
#[test]
fn corrections_that_change_what_is_played_are_refused_with_limits() {
    let chip = start_chip(CHIP);
    let frame = "q06:res-q06.ro";
    let cases = [
        ("crosstalk", json!({frame: {frame: 0.5}})),
        (
            "distortion_corrections",
            json!({frame: {"filter_func": "scipy.signal.lfilter", "input_var_name": "x",
                "kwargs": {"b": [3.0], "a": [1.0]}}}),
        ),
        (
            "sequencer_options",
            json!({frame: {"init_offset_awg_path_I": 0.5}}),
        ),
        ("latency_corrections", json!({"q06:mw-q06.12": 20e-9})),
    ];
    for (option, value) in cases {
        let mut hardware: Value = serde_json::from_str(&chip.read("hardware.json")).unwrap();
        hardware["hardware_options"][option] = value;
        let hardware = HardwareConfig::from_json(&hardware.to_string()).unwrap();
        let mut config = get_config(&chip, &["q06"], |_| ());
        config.hardware = hardware.clone();

        let error = Session::open(config).err().unwrap();

        check_refusal(&error, &["a session with limits may not have"]);
        let mut without = get_config(&chip, &["q06"], |_| ());
        without.hardware = hardware;
        without.limits = None;
        assert!(Session::open(without).is_ok(), "{option}");
    }
}

/// The points of a coupler are those of its qubits at each of its currents.
#[test]
fn a_coupler_s_points_count_its_currents() {
    let error = refuse(
        "resonator_spectroscopy_vs_current",
        &["q06", "q07"],
        |limits| limits.max_points = 41 * 42,
    );

    check_refusal(&error, &["max_points", COUPLER, "1763"]);
}

/// Neither who opens the session nor what it starts from moves the current or the frequency that a limit
/// is measured from.
#[test]
fn what_a_session_starts_from_is_held_to_its_limits() {
    let chip = start_chip(CHIP);
    let start = |element: &str, record: Value| {
        let mut state = DeviceState::default();
        let records = if element == COUPLER {
            &mut state.couplers
        } else {
            &mut state.transmons
        };
        records.insert(element.into(), record.as_object().unwrap().clone());
        Some(state)
    };
    let mut config = get_config(&chip, &["q06", "q07"], |limits| limits.max_current = 1e-3);
    config.start = start(COUPLER, json!({"parking_current": -1.5e-3}));

    let error = Session::open(config).err().unwrap();

    check_refusal(&error, &["max_current", COUPLER, "0.0015 A"]);
    assert_eq!(get_current(&chip), 0.0);

    let mut config = get_config(&chip, &["q06"], |limits| limits.max_frequency_offset = 50e6);
    config.start = start("q06", json!({"clock_freqs": {"readout": 6.6e9}}));
    let mut session = Session::open(config).unwrap();

    let error = session.run_node("resonator_spectroscopy").unwrap_err();

    check_refusal(&error, &["max_frequency_offset", "q06:res-q06.ro"]);
}

/// A node that measures nothing, and parks its coupler at 50 µA.
const PARK: Node = Node {
    name: "park",
    depends_on: &[],
    needs: &[],
    keeps_fields: &[],
    settings: &[],
    analyse: |_, _| {
        let current = Fit {
            value: 50e-6,
            error: None,
        };
        Ok(BTreeMap::from([("current".to_string(), current)]))
    },
    stored: &[("current", "parking_current")],
    ..COUPLER_DC_SPECTROSCOPY
};

#[test]
fn a_parking_current_that_a_node_finds_beyond_the_limit_is_not_set() {
    let chip = start_chip(CHIP);
    let config = get_config(&chip, &["q06", "q07"], |limits| limits.max_current = 40e-6);
    let mut graph = Graph::default();
    graph.add_node(&PARK).unwrap();
    let mut session = Session::open_with(config, graph).unwrap();

    let error = session.run_node("park").unwrap_err();

    check_refusal(&error, &["max_current", COUPLER, "0.00005 A"]);
    let state = session.get_state();
    assert_eq!(state.couplers[COUPLER]["parking_current"], 0);
    let is_kept = (state.cs.get(COUPLER)).is_some_and(|statuses| statuses.contains_key("park"));
    assert!(!is_kept, "{:?}", state.cs);
    drop(session);
    assert_eq!(get_current(&chip), 0.0);
}

/// A search measures a part of its grid, so that it is stopped once what it has played is too much.
#[test]
fn a_search_ends_where_its_run_comes_to_more_than_a_limit_and_puts_the_current_back() {
    let chip = start_chip(CHIP);
    let node = "resonator_spectroscopy_vs_current";
    let run = |max_run_duration: f64| {
        let config = get_config(&chip, &["q06", "q07"], |limits| {
            limits.max_run_duration = max_run_duration;
        });
        let mut session = Session::open(config).unwrap();
        session.run_node("resonator_spectroscopy").unwrap();
        session.run_node(node)
    };

    // A program lasts 41 points of some 22 µs, 100 times over: 0.09 s, at each of up to 43 currents.
    let error = run(0.5).unwrap_err();

    check_refusal(&error, &["max_run_duration", node, "0.5 s"]);
    assert_eq!(get_current(&chip), 0.0);
    assert_eq!(run(4.0).unwrap().fits.len(), 1);
}

/// A current that the session did not set is no reason to set it again.
#[test]
fn a_coupler_found_beyond_the_limit_is_not_put_back_there() {
    let chip = start_chip(CHIP);
    let mut config = get_config(&chip, &["q06", "q07"], |limits| limits.max_current = 2.2e-3);
    config
        .device
        .couplers
        .get_mut(COUPLER)
        .unwrap()
        .remove("parking_current");
    connect(&chip).set_current(DAC.0, DAC.1, 2.5e-3).unwrap();
    let mut session = Session::open(config).unwrap();

    let error = session
        .run_node("resonator_spectroscopy_vs_current")
        .unwrap_err();

    check_refusal(&error, &["max_current", COUPLER, "0.0024997"]);
}
