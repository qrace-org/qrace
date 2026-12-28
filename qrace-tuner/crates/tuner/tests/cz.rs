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
//! A CZ tuned on the twin.

mod utils;

use rfqontrol_tuner::{Session, Status};
use utils::{check_snapshot, start_chip};

/// tergite_v8a's coupler, as Chalmers' papers give it, takes |11> through |20> of q07 and back near
/// 182 MHz: the chain finds a working point whose conditional phase is near 180 degrees, and each
/// qubit's local phase, and the device file plays the CZ.
#[test]
fn a_cz_of_a_chalmers_coupler_is_tuned_and_benchmarked() {
    check_cz("tergite_v8a", 172e6..192e6);
}

/// two_transmons' qubits are closer, so its CZ is near 80 MHz, and its coupler gives them a larger ZZ.
#[test]
fn a_cz_of_closer_qubits_is_tuned_and_benchmarked() {
    check_cz("two_transmons", 70e6..90e6);
}

/// Tunes q06_q07's CZ on a chip through its local phases, and checks it is calibrated: its frequency, near
/// |f01(q06) - f12(q07)|, in `frequencies`.
fn check_cz(name: &str, frequencies: std::ops::Range<f64>) {
    let chip = start_chip(name);
    let mut config = chip.get_session_config(&["q06", "q07"]);
    config.couplers = vec!["q06_q07".into()];
    let mut session = Session::open(config).unwrap();

    let runs = session.tune("cz_rb").unwrap();

    let names: Vec<&str> = runs.iter().map(|(name, _)| name.as_str()).collect();
    assert!(names.ends_with(&[
        "cz_parametrization",
        "cz_chevron",
        "cz_calibration",
        "cz_local_phases",
        "cz_rb"
    ]));
    let state = session.get_state();
    for node in [
        "cz_parametrization",
        "cz_chevron",
        "cz_calibration",
        "cz_local_phases",
        "cz_rb",
    ] {
        assert_eq!(
            state.cs["q06_q07"][node],
            Status::Calibrated,
            "{node}: {runs:?}"
        );
    }
    let coupler = &state.couplers["q06_q07"];
    let number = |field: &str| coupler[field].as_f64().unwrap();
    assert!(
        frequencies.contains(&number("cz_pulse_frequency")),
        "{coupler:?}"
    );
    assert!((number("cz_phase") - 180.0).abs() < 30.0, "{coupler:?}");
    assert!(
        (200e-9..500e-9).contains(&number("cz_pulse_duration")),
        "{coupler:?}"
    );
    for field in ["cz_dynamic_control", "cz_dynamic_target"] {
        assert!(number(field).abs() <= 180.0, "{coupler:?}");
    }
    // A benchmark of one seed of tergite-tuner's 500 shots, to 64 Cliffords: fewer than tergite_v8a's decay
    // of about 120 leave its fit to the draw of the twin's noise.
    assert!((0.7..=1.05).contains(&number("cz_fidelity")), "{coupler:?}");

    let device_file = session.get_device_file().unwrap();
    assert!(
        device_file.contains("defcal cz $1, $0 { set_frequency(c0_cz, "),
        "{device_file}"
    );
    assert!(device_file.contains("shift_phase(q1_01,"), "{device_file}");
    check_snapshot(&format!("cz_{name}"), session.get_state());
}
