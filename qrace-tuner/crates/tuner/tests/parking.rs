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
//! A coupler's curve, and the current it parks at.

mod utils;

use qrace_tuner::{Session, Status};
use serde_json::{Value, json};
use utils::{start_chip, start_chip_with, start_chip_with_zz};

/// The coupler's curve on each chip with a coupler: its top, the current at it and its period, from the
/// chip's flux line, against what `coupler_dc_spectroscopy` fits through the crossings. two_transmons' sweeps
/// reach the far side of its coupler's top, so that each qubit is crossed on both.
#[test]
fn coupler_dc_spectroscopy_fits_the_coupler_s_curve() {
    std::thread::scope(|scope| {
        for (chip, [top, current, period]) in [
            ("tergite_v8a", [7.3e9, -0.25 / 300.0, 1.0 / 300.0]),
            ("two_transmons", [6.2e9, -0.1 / 150.0, 1.0 / 150.0]),
        ] {
            let sweep = get_sweep(chip);
            scope.spawn(move || {
                let chip_handle = start_chip(chip);
                let mut config = chip_handle.get_session_config(&["q06", "q07"]);
                config.couplers = vec!["q06_q07".into()];
                set_sweep(&mut config, sweep);
                let mut session = Session::open(config).unwrap();

                let runs = session.tune("coupler_dc_spectroscopy").unwrap();

                let state = session.get_state();
                for (node, run) in &runs {
                    if let Some(Err(error)) = run.fits.get("q06_q07") {
                        eprintln!("{chip} {node}: {error}");
                    }
                }
                check_curve(chip, state, [top, current, period]);
            });
        }
    });
}

/// The coupler's curve `coupler_dc_spectroscopy` stored: within twice its errors and the sweep's step of the
/// chip's top, current at it and period, in Hz and A; its errors no larger than the node allows.
fn check_curve(
    chip: &str,
    state: &qrace_tuner::state::DeviceState,
    [top, current, period]: [f64; 3],
) {
    assert_eq!(
        state.cs["q06_q07"].get("coupler_dc_spectroscopy"),
        Some(&Status::Calibrated),
        "{chip}: {:?}",
        state.cs["q06_q07"]
    );
    let coupler = &state.couplers["q06_q07"];
    let get = |field: &str| coupler[field].as_f64().unwrap();
    let found_top = get("fmax") + get("offset");
    eprintln!(
        "{chip}: top {found_top:.4e} against {top:.4e}, Ic {:.4e} against {current:.4e}, I0 {:.4e} \
         against {period:.4e}; {:?}",
        get("Ic"),
        get("I0"),
        coupler
            .iter()
            .filter(|(name, _)| name.contains("crossing"))
            .collect::<Vec<(&String, &Value)>>()
    );
    // Within twice its errors, and the sweep's step; the errors no larger than the node allows.
    let error = |field: &str| coupler[&format!("{field}_error")].as_f64().unwrap();
    assert!(
        (found_top - top).abs() < 2.0 * error("fmax") + 0.02e9,
        "{chip} top {found_top}: {coupler:?}"
    );
    assert!(
        (get("Ic") - current).abs() < 2.0 * error("Ic") + 0.05e-3,
        "{chip}: {coupler:?}"
    );
    assert!(
        (get("I0") - period).abs() < 2.0 * error("I0") + 0.01 * period,
        "{chip}: {coupler:?}"
    );
    assert!(
        error("fmax") < 1e9 && error("I0") < 0.25 * period,
        "{chip}: {coupler:?}"
    );
}

/// tergite_v8a's resonators swept over tergite-tuner's currents, -1 to 0.95 mA, jump at four currents
/// through which two curves fit as well: `coupler_dc_spectroscopy` run on them alone fails. Its qubits'
/// spectroscopy against the current, which the coupler pulls and a tune runs first, tells which.
#[test]
fn the_qubits_pull_tells_the_curve_where_the_crossings_fit_two() {
    let chip = "tergite_v8a";
    let chip_handle = start_chip(chip);
    let mut config = chip_handle.get_session_config(&["q06", "q07"]);
    config.couplers = vec!["q06_q07".into()];
    set_sweep(&mut config, Some([-1e-3, 0.95e-3, 40.0]));
    let mut session = Session::open(config).unwrap();
    session.tune("resonator_spectroscopy_vs_current").unwrap();

    let runs = session.run_nodes(&["coupler_dc_spectroscopy"]).unwrap();
    let error = runs[0].1.fits["q06_q07"]
        .as_ref()
        .expect_err("the crossings alone fit two curves");
    eprintln!("{chip}, the crossings alone: {error}");
    let runs = session.tune("coupler_dc_spectroscopy").unwrap();
    let ran: Vec<&str> = runs.iter().map(|(node, _)| node.as_str()).collect();
    assert!(
        ran.ends_with(&["qubit_spectroscopy_vs_current", "coupler_dc_spectroscopy"]),
        "{ran:?}"
    );
    for (node, run) in &runs {
        if let Some(Err(error)) = run.fits.get("q06_q07") {
            eprintln!("{chip} {node}: {error}");
        }
    }

    check_curve(
        chip,
        session.get_state(),
        [7.3e9, -0.25 / 300.0, 1.0 / 300.0],
    );
}

/// tergite_v8a's coupler of a period of 2.5 mA, its top at 7.8 GHz and -1 mA.
const SHORT_PERIOD: [(&str, &str); 3] = [
    ("max_frequency = 7.3e9", "max_frequency = 7.8e9"),
    ("flux_offset = 0.25", "flux_offset = 0.4"),
    ("flux_per_current = 300.0", "flux_per_current = 400.0"),
];

/// tergite_v8a's coupler with junctions that differ, its SQUID's asymmetry 0.3, and its top at -0.6 mA.
const ASYMMETRIC: [(&str, &str); 3] = [
    (
        "max_frequency = 7.3e9",
        "max_frequency = 7.3e9\nasymmetry = 0.3",
    ),
    ("flux_offset = 0.25", "flux_offset = 0.09"),
    ("flux_per_current = 300.0", "flux_per_current = 150.0"),
];

/// Couplers unlike the test chips', each on tergite_v8a's qubits, its resonators and qubits swept over the
/// DAC's ±3 mA: one of a short period, 2.5 mA, whose top, above the resonators, crosses each twice within
/// a few steps; and one whose SQUID's junctions differ, so that its curve is rounder at its bottom than
/// `sqrt|cos|`, fitted with a `max_asymmetry` that allows it, as for a coupler designed so. Each stores its
/// curve, or none.
#[test]
fn couplers_unlike_the_test_chips_store_their_curve_or_none() {
    std::thread::scope(|scope| {
        for (name, edits, truth, max_asymmetry) in [
            (
                "short period",
                SHORT_PERIOD,
                [7.8e9, -0.4 / 400.0, 1.0 / 400.0],
                None,
            ),
            (
                "asymmetric",
                ASYMMETRIC,
                [7.3e9, -0.09 / 150.0, 1.0 / 150.0],
                Some(0.6),
            ),
        ] {
            scope.spawn(move || {
                let chip_handle = start_chip_with("tergite_v8a", |mut chip| {
                    for (old, new) in edits {
                        assert!(chip.contains(old), "{old}");
                        chip = chip.replacen(old, new, 1);
                    }
                    chip
                });
                let mut config = chip_handle.get_session_config(&["q06", "q07"]);
                config.couplers = vec!["q06_q07".into()];
                for node in [
                    "resonator_spectroscopy_vs_current",
                    "qubit_spectroscopy_vs_current",
                ] {
                    let section = (config.nodes.nodes)
                        .entry(node.into())
                        .or_default()
                        .entry("q06_q07".into())
                        .or_default();
                    section.insert("current_start".into(), json!(-3e-3));
                    section.insert("current_stop".into(), json!(3e-3));
                    section.insert("current_points".into(), json!(61));
                }
                if let Some(max_asymmetry) = max_asymmetry {
                    (config.nodes.nodes)
                        .entry("coupler_dc_spectroscopy".into())
                        .or_default()
                        .entry("q06_q07".into())
                        .or_default()
                        .insert("max_asymmetry".into(), json!(max_asymmetry));
                }
                let mut session = Session::open(config).unwrap();

                let runs = session.tune("coupler_dc_spectroscopy").unwrap();

                for (node, run) in &runs {
                    if let Some(Err(error)) = run.fits.get("q06_q07") {
                        eprintln!("{name} {node}: {error}");
                    }
                }
                let state = session.get_state();
                if state.cs["q06_q07"].get("coupler_dc_spectroscopy") == Some(&Status::Calibrated) {
                    check_curve(name, state, truth);
                } else {
                    eprintln!("{name}: no curve, {:?}", state.couplers["q06_q07"]);
                }
            });
        }
    });
}

/// From a parking current 40 µA off the chip's design value, `cz_parametrization`'s broad sweep around it,
/// finds a current whose CZ benchmarks, once the qubits are calibrated again there; `coupler_dc_spectroscopy`'s
/// curve gives the coupler's frequency there. The CZ's score is about as high over the whole sweep, so which
/// current is the shots' draw.
#[test]
fn a_broad_sweep_from_a_rough_parking_current_finds_one_whose_cz_benchmarks() {
    std::thread::scope(|scope| {
        for chip in ["tergite_v8a", "two_transmons"] {
            scope.spawn(move || check_park(chip));
        }
    });
}
fn check_park(chip: &str) {
    let chip_handle = start_chip(chip);
    let mut config = chip_handle.get_session_config(&["q06", "q07"]);
    config.couplers = vec!["q06_q07".into()];
    set_sweep(&mut config, get_sweep(chip));
    // The design value, rough by 40 µA.
    let start = 40e-6;
    (config.device.couplers.get_mut("q06_q07").unwrap())
        .insert("parking_current".into(), json!(start));
    // tergite-autocalibration's broad sweep, about 90 µA in 14 currents.
    let parametrization = (config.nodes.nodes)
        .entry("cz_parametrization".into())
        .or_default()
        .entry("q06_q07".into())
        .or_default();
    parametrization.insert("current_span".into(), json!(91e-6));
    parametrization.insert("current_points".into(), json!(14));
    // Where the CZ is good, the decay has not ended after the 64 Cliffords of the node's own lengths.
    let benchmarking = (config.nodes.nodes)
        .entry("cz_rb".into())
        .or_default()
        .entry("q06_q07".into())
        .or_default();
    benchmarking.insert(
        "number_of_cliffords".into(),
        json!([0, 1, 2, 4, 8, 16, 32, 64, 128, 192]),
    );
    let mut session = Session::open(config).unwrap();

    let mut runs = Vec::new();
    for target in ["coupler_dc_spectroscopy", "cz_rb"] {
        runs.extend(session.tune(target).unwrap());
    }

    let state = session.get_state();
    for (node, run) in &runs {
        for (element, fit) in &run.fits {
            if let Err(error) = fit {
                eprintln!("{chip} {node} {element}: {error}");
            }
        }
    }
    // No coupler node calibrated while a qubit is not, as one would be at the park it was found at.
    let qubits_calibrated = ["q06", "q07"].iter().all(|qubit| {
        state.cs[*qubit]
            .values()
            .all(|status| *status == Status::Calibrated)
    });
    assert!(qubits_calibrated, "{chip}: {:?}", state.cs);
    let coupler = &state.couplers["q06_q07"];
    for node in ["coupler_dc_spectroscopy", "cz_parametrization", "cz_rb"] {
        assert_eq!(
            state.cs["q06_q07"].get(node),
            Some(&Status::Calibrated),
            "{chip} {node}: {coupler:?}"
        );
    }
    let get = |field: &str| coupler[field].as_f64().unwrap();
    eprintln!(
        "{chip}: parked at {:.1} µA, the coupler at {:.4e} Hz, CZ fidelity {:.3}",
        get("parking_current") * 1e6,
        get("coupler_frequency"),
        get("cz_fidelity")
    );
    // The coupler's frequency there, as the chip's curve has it.
    let [top, charging, offset, per_current] = match chip {
        "tergite_v8a" => [7.3e9, 75e6, 0.25, 300.0],
        _ => [6.2e9, 110e6, 0.1, 150.0],
    };
    let flux = offset + per_current * get("parking_current");
    let frequency = (top + charging) * (std::f64::consts::PI * flux).cos().abs().sqrt() - charging;
    let error = coupler["fmax_error"].as_f64().unwrap();
    assert!(
        (get("coupler_frequency") - frequency).abs() < 2.0 * error + 0.02e9,
        "{chip}: {frequency:.4e} Hz there: {coupler:?}"
    );
    assert!(
        (0.7..=1.05).contains(&get("cz_fidelity")),
        "{chip}: {coupler:?}"
    );
}

/// The resonators' sweep of the chip's coupler, where its own does not tell its curve: two_transmons' then
/// crosses each qubit on both sides of the top, and reaches where a coupler 1.8 GHz higher, through the same
/// crossings, would cross its qubits.
fn get_sweep(chip: &str) -> Option<[f64; 3]> {
    (chip == "two_transmons").then_some([-2.8e-3, 2.8e-3, 57.0])
}

fn set_sweep(config: &mut qrace_tuner::SessionConfig, sweep: Option<[f64; 3]>) {
    let Some([start, stop, points]) = sweep else {
        return;
    };
    let section = (config.nodes.nodes)
        .entry("resonator_spectroscopy_vs_current".into())
        .or_default()
        .entry("q06_q07".into())
        .or_default();
    section.insert("current_start".into(), json!(start));
    section.insert("current_stop".into(), json!(stop));
    section.insert("current_points".into(), json!(points));
}

/// `zz_coupling` finds each chip's ZZ at its park. The qubits are calibrated on the twin without its static
/// ZZ, as both qubits' Ramseys at once beat at it, then the ZZ measured on the twin with it.
#[test]
fn zz_coupling_finds_the_chip_s_zz() {
    std::thread::scope(|scope| {
        for (chip, zz) in [("tergite_v8a", -144e3), ("two_transmons", -410e3)] {
            scope.spawn(move || {
                let calibrated = {
                    let chip_handle = start_chip(chip);
                    let mut config = chip_handle.get_session_config(&["q06", "q07"]);
                    config.couplers = vec!["q06_q07".into()];
                    let mut session = Session::open(config).unwrap();
                    session.tune("n_rabi_oscillations").unwrap();
                    session.get_state().clone()
                };
                let chip_handle = start_chip_with_zz(chip);
                let mut config = chip_handle.get_session_config(&["q06", "q07"]);
                config.couplers = vec!["q06_q07".into()];
                config.start = Some(calibrated);
                // Fewer currents than tergite-autocalibration's 6, as the twin simulates each shot.
                (config.nodes.nodes)
                    .entry("zz_coupling".into())
                    .or_default()
                    .entry("q06_q07".into())
                    .or_default()
                    .insert("current_points".into(), json!(3));
                let mut session = Session::open(config).unwrap();

                let runs = session.tune("zz_coupling").unwrap();

                for (node, run) in &runs {
                    if let Some(Err(error)) = run.fits.get("q06_q07") {
                        eprintln!("{chip} {node}: {error}");
                    }
                }
                let coupler = &session.get_state().couplers["q06_q07"];
                let found = coupler["zz_coupling"].as_f64().unwrap();
                eprintln!(
                    "{chip}: ZZ {:.1} kHz against {:.1} kHz",
                    found * 1e-3,
                    zz * 1e-3
                );
                assert!((found - zz).abs() < 0.2 * zz.abs(), "{chip}: {coupler:?}");
            });
        }
    });
}
