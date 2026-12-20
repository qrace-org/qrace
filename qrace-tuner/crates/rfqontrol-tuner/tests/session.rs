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
        let truth = chip.get_true_value(&format!("resonators.{qubit}.frequency"));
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
fn a_qubit_the_device_configuration_lacks_is_invalid_input() {
    let chip = start_chip(CHIP);
    let mut session = Session::open(chip.get_session_config(&["q06", "q99"])).unwrap();

    let error = session.run_node(NODE).unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(error.message.contains("q99"), "{}", error.message);
}

#[test]
fn a_node_that_does_not_exist_is_invalid_input() {
    let chip = start_chip(CHIP);
    let mut session = Session::open(chip.get_session_config(&["q06"])).unwrap();

    let error = session.run_node("punchout").unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
}

#[test]
fn a_cluster_with_no_address_is_invalid_input() {
    let chip = start_chip(CHIP);
    let mut config = chip.get_session_config(&["q06"]);
    config.clusters.clear();
    let mut session = Session::open(config).unwrap();

    let error = session.run_node(NODE).unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(error.message.contains("cluster0"), "{}", error.message);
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
