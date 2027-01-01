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
//! Couplers: their currents through the SPI rack, and where they cross their qubits.

mod utils;

use std::f64::consts::PI;
use std::time::Duration;

use qrace_control::spirack::{ModuleType, SpiRack};
use qrace_tuner::fit::{Dataset, Fit, Values};
use qrace_tuner::nodes::coupler_dc_spectroscopy::NODE as COUPLER_DC_SPECTROSCOPY;
use qrace_tuner::nodes::{Graph, Node};
use qrace_tuner::state::get_value;
use qrace_tuner::{DeviceState, ErrorKind, Session, SessionConfig, Status};
use serde_json::Value;
use utils::{TestChip, start_chip};

/// The coupler's frequency from 0 to 1 at a current, from the chip's true parameters.
fn get_coupler_frequency(chip: &TestChip, coupler: &str, current: f64) -> f64 {
    let value = |name: &str| {
        let path = format!("couplers.{coupler}.{name}");
        let chip_toml: toml::Value = toml::from_str(&chip.read("chip.toml")).unwrap();
        let found = path
            .split('.')
            .try_fold(&chip_toml, |value, segment| value.get(segment));
        found.and_then(toml::Value::as_float).unwrap_or(0.0)
    };
    let phase = PI * (value("flux_offset") + value("flux_per_current") * current);
    let squares = phase.cos().powi(2) + value("asymmetry").powi(2) * phase.sin().powi(2);
    let charging = -value("anharmonicity");
    (value("max_frequency") + charging) * squares.powf(0.25) - charging
}

/// The currents from `start` to `stop` at which the coupler's frequency crosses the qubit's.
fn get_true_crossings(chip: &TestChip, coupler: &str, qubit: &str, range: [f64; 2]) -> Vec<f64> {
    get_crossings_of(
        chip,
        coupler,
        &format!("transmons.{qubit}.frequency"),
        range,
    )
}

/// The currents from `start` to `stop` at which the coupler's frequency crosses the chip's value `path`.
fn get_crossings_of(chip: &TestChip, coupler: &str, path: &str, range: [f64; 2]) -> Vec<f64> {
    let frequency = chip.get_true_value(path);
    let step = 1e-6;
    let count = ((range[1] - range[0]) / step) as usize;
    let get = |index: usize| {
        get_coupler_frequency(chip, coupler, range[0] + step * index as f64) - frequency
    };
    (1..=count)
        .filter(|index| (get(*index) > 0.0) != (get(index - 1) > 0.0))
        .map(|index| range[0] + step * index as f64)
        .collect()
}

fn get_session_config(chip: &TestChip, qubits: &[&str], couplers: &[&str]) -> SessionConfig {
    let mut config = chip.get_session_config(qubits);
    config.couplers = couplers.iter().map(|coupler| coupler.to_string()).collect();
    config
}

/// The current of a coupler's DAC, read from the rack once no session holds it.
fn get_current(chip: &TestChip, module: u8, dac: u8) -> f64 {
    let (_, racks) = chip.twin.get_addresses();
    let mut rack = SpiRack::connect(&racks["spi"], Duration::from_secs(10)).unwrap();
    rack.add_spi_module(module, ModuleType::S4g).unwrap();
    rack.get_current(module, dac).unwrap()
}

/// Each current of an element's sweep, with the lowest and the highest frequency measured at it.
fn get_measured_ends(dataset: &Dataset, element: &str) -> Vec<(f64, [f64; 2])> {
    let variable = &dataset.variables[&format!("y{element}")];
    let Values::Complex(values) = &variable.values else {
        panic!("{element} has no complex values");
    };
    let currents = &dataset.axes[&variable.axes[0]].values;
    let frequencies = &dataset.axes[&variable.axes[variable.axes.len() - 1]].values;
    let mut ends = Vec::new();
    for (current, row) in currents.iter().zip(values.chunks(frequencies.len())) {
        let first = row.iter().position(|value| !value.is_nan()).unwrap();
        let last = row.iter().rposition(|value| !value.is_nan()).unwrap();
        ends.push((*current, [frequencies[first], frequencies[last]]));
    }
    ends
}

/// Each found crossing is within `tolerance` of a true one, and each true one is found.
fn check_crossings(found: &Value, expected: &[f64], tolerance: f64, what: &str) {
    let found: Vec<f64> = (found.as_array().unwrap().iter())
        .map(|value| value.as_f64().unwrap())
        .collect();
    assert_eq!(
        found.len(),
        expected.len(),
        "{what}: {found:?} against {expected:?}"
    );
    for (found, expected) in found.iter().zip(expected) {
        assert!(
            (found - expected).abs() < tolerance,
            "{what}: {found} against {expected}"
        );
    }
}

/// The resonators of a strongly coupled pair jump where the coupler crosses their qubits, and the current is
/// put back after.
#[test]
fn a_resonator_sweep_finds_where_the_coupler_crosses_each_qubit_and_puts_the_current_back() {
    let chip = start_chip("two_transmons");
    let mut session =
        Session::open(get_session_config(&chip, &["q06", "q07"], &["q06_q07"])).unwrap();

    let runs = session.tune("resonator_spectroscopy_vs_current").unwrap();

    let ran: Vec<&str> = runs.iter().map(|(node, _)| node.as_str()).collect();
    assert_eq!(
        ran,
        [
            "resonator_spectroscopy",
            "resonator_spectroscopy_vs_current"
        ]
    );
    let state = session.get_state();
    assert_eq!(
        state.cs["q06_q07"]["resonator_spectroscopy_vs_current"],
        Status::Calibrated
    );
    let record = &state.couplers["q06_q07"];
    // The sweep's 43 currents from -2.2 mA to 2 mA, 0.1 mA apart.
    let range = [-2.2e-3, 2.0e-3];
    for (role, qubit) in [("control", "q07"), ("target", "q06")] {
        check_crossings(
            &record[&format!("{role}_resonator_crossing_points")],
            &get_true_crossings(&chip, "q06_q07", qubit, range),
            0.2e-3,
            qubit,
        );
    }
    drop(session);
    assert_eq!(get_current(&chip, 4, 1), 0.0);
}

/// A Chalmers coupler, its top above the resonators, crosses them as well as its qubits: each resonator
/// jumps at both, as on tergite-tuner's chip.
#[test]
fn a_resonator_sweep_finds_the_qubits_crossings_of_a_coupler_above_the_resonators() {
    let chip = start_chip("tergite_v8a");
    let mut session =
        Session::open(get_session_config(&chip, &["q06", "q07"], &["q06_q07"])).unwrap();

    session.tune("resonator_spectroscopy_vs_current").unwrap();

    let state = session.get_state();
    assert_eq!(
        state.cs["q06_q07"]["resonator_spectroscopy_vs_current"],
        Status::Calibrated
    );
    let record = &state.couplers["q06_q07"];
    // The sweep's 43 currents from -1.5 mA to 0.6 mA, 0.05 mA apart.
    let range = [-1.5e-3, 0.6e-3];
    for (role, qubit) in [("control", "q07"), ("target", "q06")] {
        let mut expected = get_true_crossings(&chip, "q06_q07", qubit, range);
        let resonator = format!("resonators.{qubit}.frequency");
        expected.extend(get_crossings_of(&chip, "q06_q07", &resonator, range));
        expected.sort_by(f64::total_cmp);
        check_crossings(
            &record[&format!("{role}_resonator_crossing_points")],
            &expected,
            0.1e-3,
            qubit,
        );
    }
}

/// A qubit spectroscopy of a weakly coupled chain finds each crossing, the couplers that share q2 measured
/// one after the other.
#[test]
fn coupler_anticrossing_finds_each_crossing_of_a_weakly_coupled_chain() {
    let chip = start_chip("three_transmons");
    let config = get_session_config(&chip, &["q1", "q2", "q3"], &["q1_q2", "q2_q3"]);
    let mut session = Session::open(config).unwrap();

    session.tune("coupler_anticrossing").unwrap();

    let state = session.get_state();
    for (coupler, range, roles) in [
        (
            "q1_q2",
            [1.0e-3, 1.8e-3],
            [("control", "q1"), ("target", "q2")],
        ),
        (
            "q2_q3",
            [-1.92e-3, -1.36e-3],
            [("control", "q3"), ("target", "q2")],
        ),
    ] {
        assert_eq!(
            state.cs[coupler]["coupler_anticrossing"],
            Status::Calibrated
        );
        for (role, qubit) in roles {
            check_crossings(
                &state.couplers[coupler][&format!("{role}_qubit_crossing_points")],
                &get_true_crossings(&chip, coupler, qubit, range),
                0.1e-3,
                &format!("{coupler} {qubit}"),
            );
        }
    }
}

/// A coupling wider than the span pushes the qubit out of it before the crossing: no crossing is stored, and
/// the qubit's frequencies where it was found are.
#[test]
fn coupler_anticrossing_keeps_the_peaks_of_a_qubit_the_coupling_pushes_out_of_its_span() {
    let chip = start_chip("two_transmons");
    let mut config = get_session_config(&chip, &["q06", "q07"], &["q06_q07"]);
    let section = config
        .nodes
        .nodes
        .entry("coupler_anticrossing".into())
        .or_default();
    section.insert(
        "q06_q07".into(),
        toml::from_str::<qrace_tuner::state::Record>(
            "current_start = 0.07e-3\ncurrent_stop = 1.02e-3\ncurrent_points = 11",
        )
        .unwrap(),
    );
    section.insert(
        "all".into(),
        toml::from_str("frequency_points = 21\nrepetitions = 200").unwrap(),
    );
    let mut session = Session::open(config).unwrap();

    let runs = session.tune("coupler_anticrossing").unwrap();

    let (_, run) = runs.last().unwrap();
    assert!(run.fits["q06_q07"].is_ok(), "{:?}", run.fits["q06_q07"]);
    let state = session.get_state();
    assert_eq!(
        state.cs["q06_q07"]["coupler_anticrossing"],
        Status::Calibrated
    );
    let coupler = &state.couplers["q06_q07"];
    eprintln!("{coupler:?}");
    let get = |field: &str| coupler[field].as_array().unwrap().len();
    assert!(
        get("control_qubit_currents") + get("target_qubit_currents") > 0,
        "{coupler:?}"
    );
    for role in ["control", "target"] {
        assert_eq!(
            get(&format!("{role}_qubit_currents")),
            get(&format!("{role}_qubit_frequencies"))
        );
    }
}

/// The same coupling, and frequencies that follow the qubits: they are found further away than half the span, which
/// is where `coupler_anticrossing` loses them. None is taken at an end of its frequencies, where the tail of a qubit
/// outside them shows.
#[test]
fn qubit_spectroscopy_vs_current_follows_the_qubits_out_of_its_span() {
    let chip = start_chip("two_transmons");
    let mut config = get_session_config(&chip, &["q06", "q07"], &["q06_q07"]);
    let sections = [
        ("all", "frequency_points = 31\nrepetitions = 200"),
        (
            "q06_q07",
            "current_start = 0.07e-3\ncurrent_stop = 1.02e-3\ncurrent_points = 20",
        ),
    ];
    let node = (config.nodes.nodes)
        .entry("qubit_spectroscopy_vs_current".into())
        .or_default();
    for (name, text) in sections {
        node.insert(name.into(), toml::from_str(text).unwrap());
    }
    let mut session = Session::open(config).unwrap();
    session.tune("qubit_01_spectroscopy").unwrap();

    let run = session.run_node("qubit_spectroscopy_vs_current").unwrap();

    let state = session.get_state();
    let coupler = &state.couplers["q06_q07"];
    for (qubit, role) in [("q06", "target"), ("q07", "control")] {
        let f01 = get_value(&state.transmons[qubit], "clock_freqs:f01").and_then(Value::as_f64);
        let found = coupler[&format!("{role}_qubit_frequencies")]
            .as_array()
            .unwrap();
        let furthest = (found.iter())
            .map(|frequency| (frequency.as_f64().unwrap() - f01.unwrap()).abs())
            .fold(0.0, f64::max);
        assert!(
            furthest > 3e6,
            "{qubit} was found within {furthest} Hz: {found:?}"
        );
        let currents = coupler[&format!("{role}_qubit_currents")]
            .as_array()
            .unwrap();
        let ends = get_measured_ends(&run.dataset, &format!("q06_q07_{qubit}"));
        for (current, frequency) in currents.iter().zip(found) {
            let (_, ends) = (ends.iter())
                .find(|(other, _)| Some(*other) == current.as_f64())
                .unwrap();
            assert!(
                !ends.contains(&frequency.as_f64().unwrap()),
                "{qubit} at {current} A is taken at an end of {ends:?}"
            );
        }
    }
}

/// A stop during a coupler's node, in a tune or alone, ends it before its next current, and puts the
/// current back.
#[test]
fn a_stop_ends_a_coupler_sweep_and_puts_the_current_back() {
    let chip = start_chip("two_transmons");
    let mut session =
        Session::open(get_session_config(&chip, &["q06", "q07"], &["q06_q07"])).unwrap();
    session.tune("resonator_spectroscopy").unwrap();
    let stopper = session.get_stopper();

    let error = std::thread::scope(|scope| {
        let tune = scope.spawn(|| session.tune("resonator_spectroscopy_vs_current"));
        std::thread::sleep(Duration::from_secs(5));
        stopper.stop();
        tune.join().unwrap().unwrap_err()
    });

    assert_eq!(error.kind, ErrorKind::Stopped, "{error}");
    // As does a stop during `run_node`.
    let error = std::thread::scope(|scope| {
        let run = scope.spawn(|| session.run_node("resonator_spectroscopy_vs_current"));
        std::thread::sleep(Duration::from_secs(5));
        stopper.stop();
        run.join().unwrap().unwrap_err()
    });
    assert_eq!(error.kind, ErrorKind::Stopped, "{error}");
    drop(session);
    assert_eq!(get_current(&chip, 4, 1), 0.0);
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
        Ok([("current".to_string(), current)].into())
    },
    stored: &[("current", "parking_current")],
    ..COUPLER_DC_SPECTROSCOPY
};

/// A tune stopped while it ramps to a new park is gone on from: its results say that the qubits are to be
/// calibrated again there.
#[test]
fn the_results_of_a_node_that_parks_say_its_qubits_are_not_calibrated() {
    let chip = start_chip("two_transmons");
    let folder = tempfile::tempdir().unwrap();
    let mut config = get_session_config(&chip, &["q06", "q07"], &["q06_q07"]);
    config.output = Some(folder.path().to_path_buf());
    let mut calibrated = DeviceState::default();
    let statuses = [("resonator_spectroscopy".to_string(), Status::Calibrated)];
    calibrated.cs.insert("q06".into(), statuses.into());
    config.start = Some(calibrated);
    let mut graph = Graph::default();
    graph.add_node(&PARK).unwrap();
    let mut session = Session::open_with(config, graph).unwrap();

    session.run_node("park").unwrap();

    let results = DeviceState::read(&folder.path().join("results.json")).unwrap();
    assert_eq!(&results, session.get_state());
    assert_eq!(results.couplers["q06_q07"]["parking_current"], 50e-6);
    assert_eq!(results.cs["q06_q07"]["park"], Status::Calibrated);
    assert_eq!(
        results.cs["q06"]["resonator_spectroscopy"],
        Status::NotCalibrated
    );
}

/// What a session refuses of couplers before anything runs.
#[test]
fn couplers_that_cannot_be_used_are_invalid_input() {
    let chip = start_chip("two_transmons");
    let open = |change: &dyn Fn(&mut SessionConfig)| {
        let mut config = get_session_config(&chip, &["q06", "q07"], &["q06_q07"]);
        change(&mut config);
        Session::open(config).err().unwrap()
    };
    let errors = [
        open(&|config| config.couplers = vec!["q06_q08".into()]),
        open(&|config| config.couplers = vec!["q06_q07".into(), "q06_q07".into()]),
        open(&|config| config.qubits = vec!["q06".into()]),
        open(&|config| config.spi = None),
        open(&|config| {
            config.spi.as_mut().unwrap().dacs.clear();
        }),
        // A parking current beyond the DAC's max_current, which open would ramp to.
        open(&|config| {
            let coupler = config.device.couplers.get_mut("q06_q07").unwrap();
            coupler.insert("parking_current".into(), Value::from(5e-3));
        }),
    ];
    for error in errors {
        assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
    }
    // Roles that `start` gives are checked as the device configuration's.
    let start_roles = |control: Value, target: Value| {
        open(&|config| {
            let record = [("control_qubit", &control), ("target_qubit", &target)]
                .into_iter()
                .map(|(name, value)| (name.to_string(), value.clone()))
                .collect();
            let mut start = DeviceState::default();
            start.couplers.insert("q06_q07".into(), record);
            config.start = Some(start);
        })
    };
    for (control, target, message) in [
        (
            "q99",
            "q06",
            "q99, which is not a qubit of the session (q06, q07)",
        ),
        ("q06", "q06", "are both q06"),
    ] {
        let error = start_roles(Value::from(control), Value::from(target));
        assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
        assert!(error.message.contains(message), "{error}");
    }
    let error = start_roles(Value::from(7), Value::from("q06"));
    assert!(error.message.contains("control_qubit is 7"), "{error}");
    // A current beyond the DAC's limit, before anything runs.
    let mut config = get_session_config(&chip, &["q06", "q07"], &["q06_q07"]);
    config
        .spi
        .as_mut()
        .unwrap()
        .dacs
        .get_mut("q06_q07")
        .unwrap()
        .max_current = 1e-3;
    let mut session = Session::open(config).unwrap();
    session.tune("resonator_spectroscopy").unwrap();
    let error = session
        .run_node("resonator_spectroscopy_vs_current")
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
    assert!(error.message.contains("max_current"), "{error}");
    drop(session);
    // A search that is not one, and a stride below 1, when the session opens.
    for (setting, value, message) in [
        (
            "search",
            Value::from("bisect"),
            "give one of grid, coarse, adaptive, fit",
        ),
        ("coarse_stride", Value::from(0), "coarse_stride is 0"),
    ] {
        let mut config = get_session_config(&chip, &["q06", "q07"], &["q06_q07"]);
        (config.nodes.nodes)
            .get_mut("resonator_spectroscopy_vs_current")
            .unwrap()
            .get_mut("q06_q07")
            .unwrap()
            .insert(setting.into(), value);
        let Err(error) = Session::open(config) else {
            panic!("{setting} opens a session");
        };
        assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
        assert!(error.message.contains(message), "{error}");
    }
}
