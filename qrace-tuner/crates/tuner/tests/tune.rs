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
//! Tuning each test chip's qubits to a pi pulse on its twin, from what its configurations know.

mod utils;

use qrace_tuner::state::get_number;
use qrace_tuner::{Session, Status};
use serde_json::json;
use utils::{TestChip, check_snapshot, start_chip};

const TARGET: &str = "ramsey_correction";
const NODES: [&str; 4] = [
    "resonator_spectroscopy",
    "qubit_01_spectroscopy",
    "rabi_oscillations",
    TARGET,
];

#[test]
fn the_chip_tergite_tuner_was_tested_on_is_tuned_to_a_pi_pulse() {
    check_tuning("tergite_v8a", &["q06", "q07"]);
}

#[test]
fn two_transmons_are_tuned_to_a_pi_pulse() {
    check_tuning("two_transmons", &["q06", "q07"]);
}

#[test]
fn three_noisier_transmons_of_shorter_coherence_are_tuned_to_a_pi_pulse() {
    check_tuning("three_transmons", &["q1", "q2", "q3"]);
}

#[test]
fn a_chip_whose_qubits_are_named_in_another_way_is_tuned_to_a_pi_pulse() {
    check_tuning("named_qubits", &["zeta", "QB12"]);
}

#[test]
fn a_qubit_whose_transition_is_not_found_is_not_run_for_the_nodes_after() {
    let chip = start_chip("two_transmons");
    let mut config = chip.get_session_config(&["q06", "q07"]);
    let qubit = config.device.qubits.get_mut("q06").unwrap();
    qubit.insert("VNA_f01_frequency".into(), json!(4.83e9));
    let mut session = Session::open(config).unwrap();

    let runs = session.tune(TARGET).unwrap();

    let ran: Vec<&str> = runs.iter().map(|(node, _)| node.as_str()).collect();
    assert_eq!(ran, NODES);
    assert_eq!(runs[2].1.fits.keys().collect::<Vec<_>>(), ["q07"]);
    let state = session.get_state();
    assert_eq!(
        state.cs["q06"]["qubit_01_spectroscopy"],
        Status::NotCalibrated
    );
    assert!(!state.cs["q06"].contains_key("rabi_oscillations"));
    assert_eq!(state.cs["q07"][TARGET], Status::Calibrated);
}

#[test]
fn what_is_calibrated_is_not_run_again() {
    let chip = start_chip("two_transmons");
    let mut session = Session::open(chip.get_session_config(&["q06", "q07"])).unwrap();
    session.tune("rabi_oscillations").unwrap();
    let mut config = chip.get_session_config(&["q06", "q07"]);
    config.start = Some(session.get_state().clone());
    let mut later = Session::open(config).unwrap();

    let runs = later.tune(TARGET).unwrap();

    assert_eq!(
        runs.iter()
            .map(|(node, _)| node.as_str())
            .collect::<Vec<_>>(),
        [TARGET]
    );
    assert!(later.tune(TARGET).unwrap().is_empty());
}

#[test]
fn a_target_that_is_not_a_node_is_invalid_input() {
    let chip = start_chip("two_transmons");
    let mut session = Session::open(chip.get_session_config(&["q06"])).unwrap();

    let error = session.tune("rabi").unwrap_err();

    assert_eq!(error.kind, qrace_tuner::ErrorKind::InvalidInput);
}

/// Tunes `qubits` of `chip` to the target, and checks each value stored against the chip's.
fn check_tuning(name: &str, qubits: &[&str]) {
    let chip = start_chip(name);
    let config = chip.get_session_config(qubits);
    let device = config.device.clone();
    let mut session = Session::open(config).unwrap();

    let runs = session.tune(TARGET).unwrap();

    assert_eq!(
        runs.iter()
            .map(|(node, _)| node.as_str())
            .collect::<Vec<_>>(),
        NODES
    );
    let state = session.get_state();
    for qubit in qubits {
        for node in NODES {
            assert_eq!(
                state.cs[*qubit][node],
                Status::Calibrated,
                "{name} {qubit} {node}: {:?}",
                get_failure(&runs, node, qubit)
            );
        }
        let record = &state.transmons[*qubit];
        let value = |path: &str| get_number(record, qubit, path).unwrap();
        let truth = |path: &str| chip.get_true_value(&path.replace("{q}", qubit));

        let readout = chip.get_dip(qubit, 0, value("measure:pulse_amp"));
        let linewidth = readout / value("Ql");
        assert!(
            (value("clock_freqs:readout") - readout).abs() < 0.05 * linewidth,
            "{name} {qubit}: readout {} against {readout}",
            value("clock_freqs:readout")
        );

        let frequency = truth("transmons.{q}.frequency");
        let found = value("clock_freqs:f01");
        assert!(
            (found - frequency).abs() < 20e3,
            "{name} {qubit}: f01 {found} against {frequency}"
        );

        let duration = get_number(&device.qubits[*qubit], qubit, "rxy:duration").unwrap();
        let amp180 = get_pi_amplitude(&chip, qubit, duration);
        let found = value("rxy:amp180");
        assert!(
            (found / amp180 - 1.0).abs() < 0.03,
            "{name} {qubit}: amp180 {found} against {amp180}"
        );
    }
    check_drag(name, &chip, &mut session, qubits);
    check_excited_readout(name, &chip, &mut session, qubits);
    check_two_state_readout(name, &chip, &mut session, qubits);
    check_second_excited_state(name, &chip, &mut session, qubits);
    let readout_fidelities = check_three_state_readout(name, &chip, &mut session, qubits);
    check_coherence(name, &chip, &mut session, qubits);
    check_benchmarking(name, &chip, &mut session, qubits, &readout_fidelities);
    check_snapshot(&format!("tune_{name}"), session.get_state());
}

/// Calibrates each qubit's DRAG pulse further, and checks it against the chip's: the coefficient that
/// keeps a pulse's phase in a transmon is `1 / (4π α σ)` of its sigma, for an anharmonicity α in Hz.
fn check_drag(name: &str, chip: &TestChip, session: &mut Session, qubits: &[&str]) {
    let runs = session.tune("all_xy").unwrap();

    let ran: Vec<&str> = runs.iter().map(|(node, _)| node.as_str()).collect();
    assert_eq!(ran, ["motzoi_parameter", "n_rabi_oscillations", "all_xy"]);
    let state = session.get_state();
    for qubit in qubits {
        for node in &ran {
            assert_eq!(
                state.cs[*qubit][*node],
                Status::Calibrated,
                "{name} {qubit} {node}: {:?}",
                get_failure(&runs, node, qubit)
            );
        }
        let record = &state.transmons[*qubit];
        let value = |path: &str| get_number(record, qubit, path).unwrap();
        let anharmonicity = chip.get_true_value(&format!("transmons.{qubit}.anharmonicity"));
        let sigma = value("rxy:duration") / 8.0;
        let motzoi = 1.0 / (4.0 * std::f64::consts::PI * anharmonicity * sigma);
        let found = value("rxy:motzoi");
        assert!(
            (found / motzoi - 1.0).abs() < 0.1,
            "{name} {qubit}: motzoi {found} against {motzoi}"
        );
        let amp180 = get_pi_amplitude(chip, qubit, value("rxy:duration"));
        let found = value("rxy:amp180");
        assert!(
            (found / amp180 - 1.0).abs() < 0.03,
            "{name} {qubit}: amp180 {found} against {amp180}"
        );
        // Every pair leaves the excited state's population within a few percent of what it should.
        let error = value("all_xy_error");
        assert!(error < 0.06, "{name} {qubit}: all_xy error {error}");
    }
}

/// Finds each resonator's frequency with its qubit excited, and checks it against the chip's: the twin's
/// dispersive shift is the distance between the two.
fn check_excited_readout(name: &str, chip: &TestChip, session: &mut Session, qubits: &[&str]) {
    let runs = session.tune("resonator_spectroscopy_1").unwrap();

    let ran: Vec<&str> = runs.iter().map(|(node, _)| node.as_str()).collect();
    assert_eq!(ran, ["resonator_spectroscopy_1"]);
    let state = session.get_state();
    for qubit in qubits {
        assert_eq!(
            state.cs[*qubit]["resonator_spectroscopy_1"],
            Status::Calibrated,
            "{name} {qubit}: {:?}",
            get_failure(&runs, "resonator_spectroscopy_1", qubit)
        );
        let record = &state.transmons[*qubit];
        let value = |path: &str| get_number(record, qubit, path).unwrap();
        let excited = chip.get_dip(qubit, 1, value("measure:pulse_amp"));
        let found = value("extended_clock_freqs:readout_1");
        let linewidth = found / value("Ql_1");
        assert!(
            (found - excited).abs() < 0.05 * linewidth,
            "{name} {qubit}: readout_1 {found} against {excited}"
        );
    }
}

/// Finds the readout that tells each qubit's states apart best, and checks it: its frequency between the
/// resonator's with the qubit in each state, and its shots told apart nearly always.
fn check_two_state_readout(name: &str, chip: &TestChip, session: &mut Session, qubits: &[&str]) {
    let runs = session.tune("ro_amplitude_two_state_optimization").unwrap();

    let ran: Vec<&str> = runs.iter().map(|(node, _)| node.as_str()).collect();
    assert_eq!(
        ran,
        [
            "ro_frequency_two_state_optimization",
            "ro_amplitude_two_state_optimization"
        ]
    );
    let state = session.get_state();
    for qubit in qubits {
        for node in ran.iter() {
            assert_eq!(
                state.cs[*qubit][*node],
                Status::Calibrated,
                "{name} {qubit} {node}: {:?}",
                get_failure(&runs, node, qubit)
            );
        }
        let record = &state.transmons[*qubit];
        let value = |path: &str| get_number(record, qubit, path).unwrap();
        let amplitude = value("measure:pulse_amp");
        let (ground, excited) = (
            chip.get_dip(qubit, 0, amplitude),
            chip.get_dip(qubit, 1, amplitude),
        );
        let margin = 0.25 * ground / value("Ql");
        let found = value("extended_clock_freqs:readout_2state_opt");
        assert!(
            found > ground.min(excited) - margin && found < ground.max(excited) + margin,
            "{name} {qubit}: readout_2state_opt {found}, where the dips are {ground} and {excited}"
        );
        let fits = runs[1].1.fits[*qubit].as_ref().unwrap();
        let fidelity = fits["fidelity"].value;
        assert!(fidelity > 0.95, "{name} {qubit}: fidelity {fidelity}");
        for path in [
            "measure_2state_opt:pulse_amp",
            "measure_2state_opt:acq_rotation",
            "measure_2state_opt:acq_threshold",
            "lda_coef_0",
            "lda_coef_1",
            "lda_intercept",
        ] {
            assert!(value(path).is_finite(), "{name} {qubit}: {path}");
        }
    }
}

/// Tunes each qubit's transition from 1 to 2, and checks it against the chip's: its frequency is the qubit's
/// plus its anharmonicity; its pi pulse is `1 / √2` of one from 0 to 1 of the same length, whose matrix
/// element is `1 / √2` of its; its DRAG coefficient keeps it from driving the transition from 0 to 1, at
/// `-α` from it with half its matrix element squared, so is `-1 / (16π α σ)`, a quarter of the one from 0 to
/// 1 and of the other sign; and the resonator's dip with the qubit in 2 is as far again from the one in 1.
fn check_second_excited_state(name: &str, chip: &TestChip, session: &mut Session, qubits: &[&str]) {
    let mut runs = session.tune("n_rabi_12_oscillations").unwrap();
    runs.extend(session.tune("resonator_spectroscopy_2").unwrap());

    let ran: Vec<&str> = runs.iter().map(|(node, _)| node.as_str()).collect();
    assert_eq!(
        ran,
        [
            "qubit_12_spectroscopy",
            "rabi_oscillations_12",
            "ramsey_correction_12",
            "motzoi_12_parameter",
            "n_rabi_12_oscillations",
            "resonator_spectroscopy_2"
        ]
    );
    let state = session.get_state();
    for qubit in qubits {
        for node in ran.iter() {
            assert_eq!(
                state.cs[*qubit][*node],
                Status::Calibrated,
                "{name} {qubit} {node}: {:?}",
                get_failure(&runs, node, qubit)
            );
        }
        let record = &state.transmons[*qubit];
        let value = |path: &str| get_number(record, qubit, path).unwrap();
        let truth = |path: &str| chip.get_true_value(&format!("transmons.{qubit}.{path}"));
        let anharmonicity = truth("anharmonicity");

        let frequency = truth("frequency") + anharmonicity;
        let found = value("clock_freqs:f12");
        assert!(
            (found - frequency).abs() < 20e3,
            "{name} {qubit}: f12 {found} against {frequency}"
        );

        let duration = value("r12:ef_duration");
        let amp180 = get_pi_amplitude(chip, qubit, duration) / 2f64.sqrt();
        let found = value("r12:ef_amp180");
        assert!(
            (found / amp180 - 1.0).abs() < 0.03,
            "{name} {qubit}: ef_amp180 {found} against {amp180}"
        );

        let sigma = duration / 8.0;
        let motzoi = -1.0 / (16.0 * std::f64::consts::PI * anharmonicity * sigma);
        let found = value("r12:ef_motzoi");
        assert!(
            (found - motzoi).abs() < 0.006,
            "{name} {qubit}: ef_motzoi {found} against {motzoi}"
        );

        let dip = chip.get_dip(qubit, 2, value("measure:pulse_amp"));
        let found = value("extended_clock_freqs:readout_2");
        let linewidth = found / value("Ql_2");
        assert!(
            (found - dip).abs() < 0.05 * linewidth,
            "{name} {qubit}: readout_2 {found} against {dip}"
        );
    }
}

/// Finds the readout that tells each qubit's states 0, 1 and 2 apart best, and checks it: its frequency
/// between the resonator's in 0 and in 2, and its shots told apart nearly always.
/// Tunes the three-state readout, and gives each qubit's fidelity of it.
fn check_three_state_readout(
    name: &str,
    chip: &TestChip,
    session: &mut Session,
    qubits: &[&str],
) -> Vec<f64> {
    let runs = session.tune("three_state_discrimination").unwrap();

    let ran: Vec<&str> = runs.iter().map(|(node, _)| node.as_str()).collect();
    assert_eq!(
        ran,
        [
            "ro_frequency_three_state_optimization",
            "ro_amplitude_three_state_optimization",
            "three_state_discrimination"
        ]
    );
    let state = session.get_state();
    let mut fidelities = Vec::new();
    for qubit in qubits {
        for node in ran.iter() {
            assert_eq!(
                state.cs[*qubit][*node],
                Status::Calibrated,
                "{name} {qubit} {node}: {:?}",
                get_failure(&runs, node, qubit)
            );
        }
        let record = &state.transmons[*qubit];
        let value = |path: &str| get_number(record, qubit, path).unwrap();
        let amplitude = value("measure:pulse_amp");
        let (ground, second) = (
            chip.get_dip(qubit, 0, amplitude),
            chip.get_dip(qubit, 2, amplitude),
        );
        let margin = 0.25 * ground / value("Ql");
        let found = value("extended_clock_freqs:readout_3state_opt");
        assert!(
            found > ground.min(second) - margin && found < ground.max(second) + margin,
            "{name} {qubit}: readout_3state_opt {found}, where the dips are {ground} and {second}"
        );
        let fits = runs[2].1.fits[*qubit].as_ref().unwrap();
        let fidelity = fits["fidelity"].value;
        // three_transmons' q1 reaches 0.82: tergite-tuner's weighing of the states reads it out at its dip in
        // 2, where 0 and 1 read alike.
        assert!(fidelity > 0.8, "{name} {qubit}: fidelity {fidelity}");
        fidelities.push(fidelity);
        for omega in ["omega_01", "omega_12", "omega_20"] {
            assert!(
                (0.0..360.0).contains(&value(omega)),
                "{name} {qubit}: {omega}"
            );
        }
        assert!(value("centroid_I").is_finite() && value("centroid_Q").is_finite());
        assert!(value("measure_3state_opt:pulse_amp") > 0.0);
    }
    fidelities
}

/// Benchmarks each qubit's Cliffords, and checks them against the twin's coherence, its only error once the
/// qubit is tuned: a turn of `t` loses `t / (6 T1) + t / (3 T2)` of its average fidelity, `p` of randomized
/// benchmarking is `1 - 2` of that a Clifford, 1.875 turns on average, and the unitarity of incoherent error
/// is `p²`. A qubit whose pulses leak has that error too. Leakage is checked where the three-state readout is
/// faithful: tergite-tuner's leakage is the
/// rise of the share read as 2, and a readout that reads 1 as 2 makes it rise as the qubit depolarizes.
fn check_benchmarking(
    name: &str,
    chip: &TestChip,
    session: &mut Session,
    qubits: &[&str],
    readout_fidelities: &[f64],
) {
    let runs = session.tune("randomized_benchmarking").unwrap();
    let rb = &runs.last().unwrap().1;
    let runs = session.tune("purity_benchmarking").unwrap();
    let purity = &runs.last().unwrap().1;

    for (qubit, readout_fidelity) in qubits.iter().zip(readout_fidelities) {
        let record = &session.get_state().transmons[*qubit];
        let value = |path: &str| get_number(record, qubit, path).unwrap();
        let truth = |path: &str| chip.get_true_value(&format!("transmons.{qubit}.{path}"));
        let duration = value("rxy:duration");
        let turn_error = duration * (1.0 / (6.0 * truth("t1")) + 1.0 / (3.0 * truth("t2")));
        let expected_p = 1.0 - 2.0 * 1.875 * turn_error;
        let fits = rb.fits[*qubit].as_ref().unwrap();
        let p = fits["p"].value;
        eprintln!(
            "{name} {qubit}: p {p} ± {:?} of {expected_p}, y90 {} of {}, leakage {:?}, unitarity {} ± {:?} of {}",
            fits["p"].error,
            value("fidelity"),
            1.0 - turn_error,
            fits.get("leakage").map(|fit| fit.value),
            value("purity_fidelity"),
            purity.fits[*qubit].as_ref().unwrap()["purity_fidelity"].error,
            expected_p * expected_p
        );
        // A pulse short against the anharmonicity leaks, as tergite_v8a's q06's: an error besides the
        // coherence, of a Clifford at most its leakage, and of y90, of a Clifford's 1.875 turns, its share.
        let leakage = fits
            .get("leakage")
            .filter(|_| *readout_fidelity > 0.95)
            .map_or(0.0, |fit| fit.value);
        assert!(leakage < 0.01, "{name} {qubit}: leakage {leakage}");
        // Within 30% of the coherence's error, and three times the fit's own.
        let excess = (1.0 - p) - (1.0 - expected_p);
        let error = 3.0 * fits["p"].error.unwrap_or(0.0);
        assert!(
            excess.abs() < 0.3 * (1.0 - expected_p) + error
                || (excess > 0.0 && excess < leakage + error),
            "{name} {qubit}: p {p} against {expected_p}, leakage {leakage}"
        );
        let fidelity = value("fidelity");
        assert!(
            (fidelity - (1.0 - turn_error)).abs() < turn_error.max(3e-4) + leakage / 1.875,
            "{name} {qubit}: the fidelity of y90 {fidelity} against {}",
            1.0 - turn_error
        );
        // Leakage shortens the qubit's Bloch vector too, and its purity by about twice as much.
        let unitarity = value("purity_fidelity");
        let expected = expected_p * expected_p;
        let excess = (1.0 - unitarity) - (1.0 - expected);
        let error =
            3.0 * (purity.fits[*qubit].as_ref().unwrap()["purity_fidelity"].error).unwrap_or(0.0);
        assert!(
            excess.abs() < 0.4 * (1.0 - expected) + error
                || (excess > 0.0 && excess < 2.0 * leakage + error),
            "{name} {qubit}: unitarity {unitarity} against {expected}, leakage {leakage}"
        );
        assert!(purity.fits[*qubit].is_ok());
    }
}

/// Measures each qubit's coherence, and checks each time against the chip's: the twin's dephasing is
/// Markovian, so an echo undoes none of it, and T2 echo is T2.
fn check_coherence(name: &str, chip: &TestChip, session: &mut Session, qubits: &[&str]) {
    let runs = session.tune("t2_echo").unwrap();

    let ran: Vec<&str> = runs.iter().map(|(node, _)| node.as_str()).collect();
    assert_eq!(ran, ["t1", "t2", "t2_echo"]);
    for (node, field, truth) in [
        ("t1", "t1_time", "t1"),
        ("t2", "t2_time", "t2"),
        ("t2_echo", "t2_echo_time", "t2"),
    ] {
        for qubit in qubits {
            let state = session.get_state();
            assert_eq!(
                state.cs[*qubit][node],
                Status::Calibrated,
                "{name} {qubit} {node}: {:?}",
                get_failure(&runs, node, qubit)
            );
            let record = &state.transmons[*qubit];
            let found = get_number(record, qubit, field).unwrap();
            let error = get_number(record, qubit, &format!("{field}_error")).unwrap();
            let truth = chip.get_true_value(&format!("transmons.{qubit}.{truth}")) * 1e6;
            assert!(
                (found - truth).abs() < 4.0 * error && error < 0.2 * truth,
                "{name} {qubit} {node}: {found} ± {error} us against {truth}"
            );
        }
    }
}

/// The amplitude of a DRAG pulse that turns the qubit half a turn, by its area as qrace-control samples it.
fn get_pi_amplitude(chip: &TestChip, qubit: &str, duration: f64) -> f64 {
    let rabi = chip.get_true_value(&format!("transmons.{qubit}.rabi_frequency"));
    let samples = (duration * 1e9).round() as usize;
    let (sigma, centre) = (samples as f64 / 8.0, samples as f64 / 2.0);
    let gaussian: Vec<f64> = (0..samples)
        .map(|t| (-0.5 * ((t as f64 - centre) / sigma).powi(2)).exp())
        .collect();
    let base = (gaussian[0] + gaussian[samples - 1]) / 2.0;
    let area = gaussian.iter().map(|value| value - base).sum::<f64>() * 1e-9;
    1.0 / (2.0 * rabi * area)
}

fn get_failure(runs: &[(String, qrace_tuner::NodeRun)], node: &str, qubit: &str) -> Option<String> {
    let (_, run) = runs.iter().find(|(name, _)| name == node)?;
    Some(format!("{:?}", run.fits.get(qubit)?.as_ref().err()?))
}

#[test]
fn a_transition_just_outside_the_sweep_is_not_calibrated() {
    let chip = start_chip("two_transmons");
    let mut config = chip.get_session_config(&["q06"]);
    let qubit = config.device.qubits.get_mut("q06").unwrap();
    qubit.insert("VNA_f01_frequency".into(), json!(4.804e9));
    let mut session = Session::open(config).unwrap();

    session.tune("qubit_01_spectroscopy").unwrap();

    let state = session.get_state();
    assert_eq!(
        state.cs["q06"]["qubit_01_spectroscopy"],
        Status::NotCalibrated
    );
    assert_eq!(
        get_number(&state.transmons["q06"], "q06", "clock_freqs:f01").unwrap(),
        4.804e9
    );
}

#[test]
fn a_value_a_gate_needs_is_named_before_anything_runs() {
    let chip = start_chip("two_transmons");
    let mut session = Session::open(chip.get_session_config(&["q06"])).unwrap();

    let error = session.run_node(TARGET).unwrap_err();

    assert_eq!(error.kind, qrace_tuner::ErrorKind::InvalidInput);
    assert!(
        error.message.starts_with("ramsey_correction: "),
        "{}",
        error.message
    );
    assert!(error.message.contains("rxy:amp180"), "{}", error.message);
}

#[test]
fn the_run_folder_holds_the_device_file_of_the_device_as_calibrated() {
    let chip = start_chip("two_transmons");
    let folder = tempfile::tempdir().unwrap();
    let mut config = chip.get_session_config(&["q06"]);
    config.output = Some(folder.path().to_path_buf());
    let mut session = Session::open(config).unwrap();

    session.tune(TARGET).unwrap();

    let text = std::fs::read_to_string(folder.path().join("device.inc")).unwrap();
    let state = session.get_state();
    let frequency = get_number(&state.transmons["q06"], "q06", "clock_freqs:f01").unwrap();
    assert!(
        text.contains(&format!("newframe(q0_mw, {frequency:?}, 0.0)")),
        "{text}"
    );
    assert!(text.contains("defcal x $0"), "{text}");
}

/// A program of the caller's: the qubit measured after nothing, after `x`, and after two `x90`.
const GATES_PROGRAM: &str = r#"OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

qubit[1] q;
bit[6] measured;

reset q[0];
measured[0] = measure q[0];
reset q[0];
x q[0];
measured[1] = measure q[0];
reset q[0];
x90 q[0];
x90 q[0];
measured[2] = measure q[0];
reset q[0];
y q[0];
measured[3] = measure q[0];
reset q[0];
rxy(pi / 2, pi / 2) q[0];
rxy(pi / 2, pi / 2) q[0];
measured[4] = measure q[0];
reset q[0];
x q[0];
y q[0];
measured[5] = measure q[0];
"#;

#[test]
fn a_program_that_includes_the_device_file_runs_the_calibrated_gates() {
    let chip = start_chip("two_transmons");
    let config = chip.get_session_config(&["q06"]);
    let (hardware, timeout) = (config.hardware.clone(), config.timeout);
    let mut session = Session::open(config).unwrap();
    let runs = session.tune("rabi_oscillations").unwrap();
    let rabi = runs[2].1.fits["q06"].as_ref().unwrap();
    let rabi_swing = 2.0 * rabi["amplitude"].value.abs();
    let device_file = session.get_device_file().unwrap();
    drop(session);

    let mut options = qrace_control::schedule::ConversionOptions::default();
    options.includes.insert("device.inc".into(), device_file);
    let device = qrace_control::schedule::QuantumDevice::from_json(r#"{"elements": {}}"#).unwrap();
    let compiled =
        qrace_control::compile_with(GATES_PROGRAM, 400, &device, &hardware, &options).unwrap();
    let (name, instructions) = compiled.clusters.iter().next().unwrap();
    let (address, _) = chip.twin.get_addresses();
    assert_eq!(name, "cluster0");
    let mut cluster = qrace_control::qblox::Cluster::connect(&address, timeout).unwrap();
    cluster.prepare(instructions).unwrap();
    cluster.start(instructions).unwrap();
    cluster.wait_done(instructions, timeout).unwrap();
    let results = cluster.get_results(instructions).unwrap();

    let get_mean = |bit: usize| match &results[&format!("measured[{bit}]")].values {
        qrace_control::qblox::AcquisitionValues::Iq(values) => {
            values.iter().sum::<num_complex::Complex64>() / values.len() as f64
        }
        other => panic!("{other:?}"),
    };
    let [ground, flipped, twice_half, y, twice_half_y, x_then_y] = [0, 1, 2, 3, 4, 5].map(get_mean);
    // The Rabi fit's swing, ground to excited, is what a pi pulse moves the measurement by.
    let swing = (flipped - ground).norm();
    assert!(
        (swing / rabi_swing - 1.0).abs() < 0.05,
        "x moves the measurement {swing}, a pi pulse {rabi_swing}"
    );
    assert!(
        (twice_half - flipped).norm() < 0.05 * swing,
        "x90 twice is x: {twice_half} beside {flipped}, from {ground}"
    );
    for (name, found, expected) in [
        ("y", y, flipped),
        ("rxy(pi / 2, pi / 2) twice", twice_half_y, flipped),
        ("x then y", x_then_y, ground),
    ] {
        assert!(
            (found - expected).norm() < 0.05 * swing,
            "{name}: {found}, where {expected} is expected"
        );
    }
}

/// A qubit whose frequency is known only to within a hundred MHz is found by the bring-up spectroscopy's
/// wide sweep, one run for each of its amplitudes: to within 2 MHz, which `qubit_01_spectroscopy`'s span
/// holds. Its steps are 0.7 MHz, and its strong drive broadens the peak.
const BITS_PROGRAM: &str = r#"OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

qubit[2] q;
bit[4] measured;

reset q[0];
reset q[1];
measured[0] = measure q[0];
measured[1] = measure q[1];
reset q[0];
reset q[1];
x q[0];
x q[1];
measured[2] = measure q[0];
measured[3] = measure q[1];
"#;

#[test]
fn once_the_two_states_are_told_apart_a_measurement_is_a_bit() {
    let chip = start_chip("two_transmons");
    let config = chip.get_session_config(&["q06", "q07"]);
    let (hardware, timeout) = (config.hardware.clone(), config.timeout);
    let mut session = Session::open(config).unwrap();
    session.tune("ro_amplitude_two_state_optimization").unwrap();
    let device_file = session.get_device_file().unwrap();
    drop(session);

    let mut options = qrace_control::schedule::ConversionOptions::default();
    options.includes.insert("device.inc".into(), device_file);
    let device = qrace_control::schedule::QuantumDevice::from_json(r#"{"elements": {}}"#).unwrap();
    let compiled =
        qrace_control::compile_with(BITS_PROGRAM, 1000, &device, &hardware, &options).unwrap();
    let (_, instructions) = compiled.clusters.iter().next().unwrap();
    let (address, _) = chip.twin.get_addresses();
    let mut cluster = qrace_control::qblox::Cluster::connect(&address, timeout).unwrap();
    cluster.prepare(instructions).unwrap();
    cluster.start(instructions).unwrap();
    cluster.wait_done(instructions, timeout).unwrap();
    let results = cluster.get_results(instructions).unwrap();

    let get_ones = |bit: usize| match &results[&format!("measured[{bit}]")].values {
        qrace_control::qblox::AcquisitionValues::Thresholded(values) => {
            values.iter().sum::<f64>() / values.len() as f64
        }
        other => panic!("measured[{bit}] is not a bit: {other:?}"),
    };
    for (bit, prepared) in [(0, 0.0), (1, 0.0), (2, 1.0), (3, 1.0)] {
        let ones = get_ones(bit);
        assert!(
            (ones - prepared).abs() < 0.03,
            "measured[{bit}], prepared in {prepared}, is 1 in {ones} of the shots"
        );
    }
}

#[test]
fn a_qubit_known_only_roughly_is_found_by_its_bring_up_spectroscopy() {
    for name in ["two_transmons", "three_transmons"] {
        let chip = start_chip(name);
        let qubits: Vec<&str> = if name == "two_transmons" {
            vec!["q06", "q07"]
        } else {
            vec!["q1", "q2", "q3"]
        };
        let mut config = chip.get_session_config(&qubits);
        for (index, qubit) in qubits.iter().enumerate() {
            let record = config.device.qubits.get_mut(*qubit).unwrap();
            let guess = record["VNA_f01_frequency"].as_f64().unwrap();
            let offset = [80e6, -120e6, 40e6][index];
            record.insert("VNA_f01_frequency".into(), json!(guess + offset));
        }
        let mut session = Session::open(config).unwrap();

        let runs = session.tune("qubit_bring_up_spectroscopy").unwrap();

        let (node, run) = runs.last().unwrap();
        assert_eq!(node, "qubit_bring_up_spectroscopy");
        assert_eq!(
            run.dataset.axes[&format!("spec_amplitudes{}", qubits[0])].values,
            [0.008, 0.08]
        );
        for qubit in &qubits {
            let state = session.get_state();
            assert_eq!(
                state.cs[*qubit]["qubit_bring_up_spectroscopy"],
                Status::Calibrated,
                "{name} {qubit}: {:?}",
                get_failure(&runs, "qubit_bring_up_spectroscopy", qubit)
            );
            let found = get_number(&state.transmons[*qubit], qubit, "clock_freqs:f01").unwrap();
            let truth = chip.get_true_value(&format!("transmons.{qubit}.frequency"));
            assert!(
                (found - truth).abs() < 2e6,
                "{name} {qubit}: f01 {found} against {truth}"
            );
        }
    }
}
