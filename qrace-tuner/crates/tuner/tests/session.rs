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

//! A session on the twin: a run, what it writes, and what it refuses.

mod utils;

use rfqontrol_tuner::fit::{Values, dataset};
use rfqontrol_tuner::state::get_value;
use rfqontrol_tuner::{DeviceState, ErrorKind, Session, Status};
use serde_json::json;
use utils::start_chip;

const NODE: &str = "resonator_spectroscopy";
const CHIP: &str = "two_transmons";

#[test]
fn resonator_spectroscopy_finds_each_resonator_of_the_twin() {
    let chip = start_chip(CHIP);
    let mut session = Session::open(chip.get_session_config(&["q06", "q07"])).unwrap();

    let run = session.run_node(NODE).unwrap();

    for qubit in ["q06", "q07"] {
        let fits = run.fits[qubit].as_ref().unwrap();
        let amplitude = get_value(&session.get_state().transmons[qubit], "measure:pulse_amp");
        let truth = chip.get_dip(
            qubit,
            0,
            amplitude.and_then(|value| value.as_f64()).unwrap(),
        );
        let linewidth = truth / fits["Ql"].value;
        assert!(
            (fits["frequency"].value - truth).abs() < 0.01 * linewidth,
            "{qubit}: {} against {truth}",
            fits["frequency"].value
        );
        let [internal, coupling] = ["internal_quality", "coupling_quality"]
            .map(|name| chip.get_true_value(&format!("resonators.{qubit}.{name}")));
        let quality = 1.0 / (1.0 / internal + 1.0 / coupling);
        assert!(
            (fits["Ql"].value / quality - 1.0).abs() < 0.05,
            "{qubit}: Ql {}",
            fits["Ql"].value
        );
        let state = session.get_state();
        assert_eq!(state.cs[qubit][NODE], Status::Calibrated);
        let record = &state.transmons[qubit];
        assert_eq!(
            get_value(record, "clock_freqs:readout"),
            Some(&json!(fits["frequency"].value))
        );
        assert_eq!(get_value(record, "Ql"), Some(&json!(fits["Ql"].value)));
        assert!(get_value(record, "Ql_error").is_some());
        assert!(get_value(record, "resonator_minimum").is_some());
    }
    let Values::Complex(s21) = &run.dataset.variables["yq06"].values else {
        panic!("S21 is complex");
    };
    assert_eq!(s21.len(), 41);
    assert_eq!(run.dataset.axes["ro_frequenciesq06"].values.len(), 41);
}

#[test]
fn a_run_writes_its_folder_and_its_results_start_a_later_session() {
    let chip = start_chip(CHIP);
    let folder = tempfile::tempdir().unwrap();
    let mut config = chip.get_session_config(&["q06"]);
    config.output = Some(folder.path().join("run"));
    let mut session = Session::open(config).unwrap();

    session.run_node(NODE).unwrap();

    let run = folder.path().join("run");
    let results =
        DeviceState::from_json(&std::fs::read_to_string(run.join("results.json")).unwrap())
            .unwrap();
    assert_eq!(&results, session.get_state());
    let recorded = dataset::read(&run.join(NODE)).unwrap();
    assert_eq!(recorded.attributes["name"], json!(NODE));
    let device_file = std::fs::read_to_string(run.join(NODE).join("device.inc")).unwrap();
    assert!(
        device_file.contains("@rfqontrol.port q06:res"),
        "{device_file}"
    );

    let mut later = chip.get_session_config(&["q06"]);
    later.start = Some(results.clone());
    let later = Session::open(later).unwrap();
    assert_eq!(
        later.get_state().transmons["q06"]["clock_freqs"],
        results.transmons["q06"]["clock_freqs"]
    );
    assert_eq!(later.get_state().cs["q06"][NODE], Status::Calibrated);
}

#[test]
fn a_node_with_no_span_of_one_chip_is_invalid_input_before_anything_runs() {
    let chip = start_chip(CHIP);
    let mut config = chip.get_session_config(&["q06"]);
    config.nodes.nodes.clear();
    let mut session = Session::open(config).unwrap();

    let error = session.run_node(NODE).unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(
        error.message.contains("frequency_span"),
        "{}",
        error.message
    );
    assert!(session.get_state().cs.is_empty());
}

#[test]
fn a_qubit_the_device_configuration_lacks_is_invalid_input_at_open() {
    let chip = start_chip(CHIP);

    let error = Session::open(chip.get_session_config(&["q06", "q99"]))
        .err()
        .unwrap();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(error.message.contains("q99"), "{}", error.message);
}

#[test]
fn a_node_that_does_not_exist_is_invalid_input() {
    let chip = start_chip(CHIP);
    let mut session = Session::open(chip.get_session_config(&["q06"])).unwrap();

    let error = session.run_node("no_such_node").unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
}

#[test]
fn a_cluster_with_no_address_or_a_timeout_of_0_is_invalid_input_at_open() {
    let chip = start_chip(CHIP);
    let mut config = chip.get_session_config(&["q06"]);
    config.clusters.clear();

    let error = Session::open(config).err().unwrap();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(error.message.contains("cluster0"), "{}", error.message);
    let mut config = chip.get_session_config(&["q06"]);
    config.timeout = std::time::Duration::ZERO;
    let error = Session::open(config).err().unwrap();
    assert_eq!(error.kind, ErrorKind::InvalidInput);
}

#[test]
fn a_cluster_that_cannot_be_reached_is_a_connection_error() {
    let chip = start_chip(CHIP);
    let mut config = chip.get_session_config(&["q06"]);
    config
        .clusters
        .insert("cluster0".into(), "127.0.0.1:1".into());

    let error = Session::open(config).err().unwrap();

    assert_eq!(error.kind, ErrorKind::Connection);
}

#[test]
fn qubits_named_twice_or_not_at_all_are_refused() {
    let chip = start_chip(CHIP);
    for qubits in [vec![], vec!["q06", "q06"], vec!["q-6"]] {
        let error = Session::open(chip.get_session_config(&qubits))
            .err()
            .unwrap();

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{qubits:?}");
    }
}

#[test]
fn a_resonator_outside_the_sweep_is_not_calibrated_and_keeps_its_frequency() {
    let chip = start_chip(CHIP);
    let mut config = chip.get_session_config(&["q06", "q07"]);
    let resonator = config.device.resonators.get_mut("q06").unwrap();
    resonator.insert("VNA_frequency".into(), json!(6.51e9));
    let mut session = Session::open(config).unwrap();

    let run = session.run_node(NODE).unwrap();

    let error = run.fits["q06"].as_ref().unwrap_err();
    assert_eq!(error.kind, ErrorKind::AnalysisFailed, "{}", error.message);
    let state = session.get_state();
    assert_eq!(state.cs["q06"][NODE], Status::NotCalibrated);
    assert_eq!(
        get_value(&state.transmons["q06"], "clock_freqs:readout"),
        Some(&json!(6.51e9))
    );
    assert!(get_value(&state.transmons["q06"], "Ql").is_none());
    assert_eq!(state.cs["q07"][NODE], Status::Calibrated);
}

#[test]
fn a_sweep_centres_on_the_readout_frequency_a_run_found() {
    let chip = start_chip(CHIP);
    let mut config = chip.get_session_config(&["q06"]);
    let mut start = DeviceState::default();
    start.transmons.insert(
        "q06".into(),
        json!({"clock_freqs": {"readout": 6.5e9}})
            .as_object()
            .unwrap()
            .clone(),
    );
    config.start = Some(start);
    let mut session = Session::open(config).unwrap();

    let run = session.run_node(NODE).unwrap();

    let frequencies = &run.dataset.axes["ro_frequenciesq06"].values;
    assert_eq!(
        (frequencies[0] + frequencies[frequencies.len() - 1]) / 2.0,
        6.5e9
    );
}

/// A node that keeps its shots has a bin for each, and a module holds 3,000,000: two states of 2,000,000
/// shots are refused; one that keeps their mean
/// has a bin a point, which the instrument averages the shots into, and is not limited so.
#[test]
fn shots_kept_beyond_what_a_module_holds_are_refused_before_anything_runs() {
    let chip = start_chip(CHIP);
    let mut config = chip.get_session_config(&["q06"]);
    let node = "ro_amplitude_two_state_optimization";
    let sections = config.nodes.nodes.entry(node.into()).or_default();
    sections
        .entry("all".into())
        .or_default()
        .insert("repetitions".into(), json!(2_000_000));
    // What the node needs of a qubit calibrated up to it, roughly: it is refused before it runs.
    sections.entry("q06".into()).or_default().extend([
        ("clock_freqs".to_string(), json!({"f01": 4.8e9})),
        (
            "rxy".to_string(),
            json!({"duration": 5.6e-8, "amp180": 0.3}),
        ),
        (
            "extended_clock_freqs".to_string(),
            json!({"readout_2state_opt": 6.5e9}),
        ),
    ]);
    let mut session = Session::open(config).unwrap();

    let error = session.run_node(node).unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput, "{}", error.message);
    assert!(error.message.contains("acquisitions"), "{}", error.message);
}

#[test]
fn a_node_configuration_that_cannot_be_used_is_invalid_input_before_anything_runs() {
    let chip = start_chip(CHIP);
    let cases: [(&str, &str, serde_json::Value, &str); 5] = [
        ("all", "frequency_spam", json!(4e6), "frequency_spam"),
        ("q07", "repetitions", json!(10), "all section"),
        ("all", "frequency_points", json!(4), "frequency_points"),
        ("all", "frequency_points", json!(1e12), "frequency_points"),
        ("all", "frequency_span", json!(1.4e10), "above 0"),
    ];
    for (section, name, value, expected) in cases {
        let mut config = chip.get_session_config(&["q06", "q07"]);
        let sections = config.nodes.nodes.get_mut(NODE).unwrap();
        sections
            .entry(section.into())
            .or_default()
            .insert(name.into(), value);
        let mut session = Session::open(config).unwrap();

        let error = session.run_node(NODE).unwrap_err();

        assert_eq!(
            error.kind,
            ErrorKind::InvalidInput,
            "{name}: {}",
            error.message
        );
        assert!(
            error.message.contains(expected),
            "{name}: {}",
            error.message
        );
        assert!(session.get_state().cs.is_empty());
    }
}

#[test]
fn a_node_configuration_section_that_is_not_a_node_is_refused() {
    let chip = start_chip(CHIP);
    let mut config = chip.get_session_config(&["q06"]);
    config
        .nodes
        .nodes
        .insert("resonator_spectroscopie".into(), Default::default());

    let error = Session::open(config).err().unwrap();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
}

#[test]
fn a_run_into_a_folder_replaces_what_an_earlier_one_wrote() {
    let chip = start_chip(CHIP);
    let folder = tempfile::tempdir().unwrap();
    for qubits in [&["q06", "q07"][..], &["q06"]] {
        let mut config = chip.get_session_config(qubits);
        config.output = Some(folder.path().to_path_buf());
        Session::open(config).unwrap().run_node(NODE).unwrap();
    }

    let node_folder = folder.path().join(NODE);
    assert!(node_folder.join("yq06.npy").exists());
    assert!(!node_folder.join("yq07.npy").exists());
    assert_eq!(dataset::read(&node_folder).unwrap().variables.len(), 1);
}

#[test]
fn an_output_that_cannot_be_written_is_refused_when_the_session_opens() {
    let chip = start_chip(CHIP);
    let file = tempfile::NamedTempFile::new().unwrap();
    let mut config = chip.get_session_config(&["q06"]);
    config.output = Some(file.path().join("run"));

    let error = Session::open(config).err().unwrap();

    assert_eq!(error.kind, ErrorKind::Io, "{error}");
}

#[test]
fn a_folder_of_the_nodes_name_that_a_run_did_not_write_is_not_replaced() {
    let chip = start_chip(CHIP);
    let folder = tempfile::tempdir().unwrap();
    let theirs = folder.path().join(NODE);
    std::fs::create_dir(&theirs).unwrap();
    std::fs::write(theirs.join("notes.txt"), "mine").unwrap();
    let mut config = chip.get_session_config(&["q06"]);
    config.output = Some(folder.path().to_path_buf());

    let error = Session::open(config).unwrap().run_node(NODE).unwrap_err();

    assert_eq!(error.kind, ErrorKind::Io);
    assert!(theirs.join("notes.txt").exists());
}

/// Each amplitude of punchout is a run whose readout is at it: the strongest before a dip has moved 0.4 of a
/// linewidth, as the twin's pull gives it, is stored as the readout's.
#[test]
fn punchout_finds_the_strongest_readout_that_leaves_the_resonator_dispersive() {
    let chip = start_chip(CHIP);
    let mut session = Session::open(chip.get_session_config(&["q06", "q07"])).unwrap();

    let run = session.run_node("punchout").unwrap();

    let amplitudes = &run.dataset.axes["ro_amplitudesq06"].values;
    for qubit in ["q06", "q07"] {
        let value = |name: &str| chip.get_true_value(&format!("resonators.{qubit}.{name}"));
        let loaded = 1.0 / (1.0 / value("internal_quality") + 1.0 / value("coupling_quality"));
        let weakest = chip.get_dip(qubit, 0, amplitudes[0]);
        let linewidth = weakest / loaded;
        let expected = (amplitudes.iter().copied())
            .take_while(|amplitude| {
                (chip.get_dip(qubit, 0, *amplitude) - weakest).abs() < 0.4 * linewidth
            })
            .last()
            .unwrap();
        let fits = run.fits[qubit].as_ref().unwrap();
        assert_eq!(fits["amplitude"].value, expected, "{qubit}: {fits:?}");
        let stored = get_value(&session.get_state().transmons[qubit], "measure:pulse_amp");
        assert_eq!(stored, Some(&json!(expected)));
    }
}

/// `run_nodes` runs the nodes given, in their order, calibrated or not: a node named twice runs twice.
#[test]
fn run_nodes_runs_the_nodes_given_in_their_order() {
    let chip = start_chip(CHIP);
    let mut session = Session::open(chip.get_session_config(&["q06"])).unwrap();
    let nodes = [NODE, "qubit_01_spectroscopy", NODE];

    let runs = session.run_nodes(&nodes).unwrap();

    let ran: Vec<&str> = runs.iter().map(|(node, _)| node.as_str()).collect();
    assert_eq!(ran, nodes);
    let state = session.get_state();
    assert_eq!(state.cs["q06"][NODE], Status::Calibrated);
    assert_eq!(state.cs["q06"]["qubit_01_spectroscopy"], Status::Calibrated);
}

/// A qubit that fails a node of `run_nodes` is not run for the nodes after it; a node left with no qubit
/// is skipped.
#[test]
fn run_nodes_leaves_out_a_qubit_that_failed_an_earlier_node() {
    let chip = start_chip(CHIP);
    let mut config = chip.get_session_config(&["q06", "q07"]);
    let resonator = config.device.resonators.get_mut("q06").unwrap();
    resonator.insert("VNA_frequency".into(), json!(6.51e9));
    let mut session = Session::open(config).unwrap();

    let runs = session.run_nodes(&[NODE, "qubit_01_spectroscopy"]).unwrap();

    assert!(runs[0].1.fits["q06"].is_err());
    let (node, run) = &runs[1];
    assert_eq!(node, "qubit_01_spectroscopy");
    assert_eq!(run.fits.keys().collect::<Vec<_>>(), ["q07"]);
    assert!(!session.get_state().cs["q06"].contains_key("qubit_01_spectroscopy"));
}

/// A name that is not a node, no name, or a coupler's node in a session with no coupler is `InvalidInput`
/// before anything runs.
#[test]
fn run_nodes_checks_every_name_before_anything_runs() {
    let chip = start_chip(CHIP);
    let mut session = Session::open(chip.get_session_config(&["q06"])).unwrap();

    for nodes in [
        &[NODE, "no_such_node"][..],
        &[],
        &[NODE, "coupler_dc_spectroscopy"],
    ] {
        let error = session.run_nodes(nodes).unwrap_err();
        assert_eq!(error.kind, ErrorKind::InvalidInput, "{nodes:?}: {error}");
    }
    assert!(
        session
            .get_state()
            .cs
            .get("q06")
            .is_none_or(|statuses| statuses.is_empty())
    );
}
