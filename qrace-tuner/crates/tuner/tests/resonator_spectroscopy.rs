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

//! The resonator's dip, found in recorded and made-up sweeps, and the sweeps refused.

use std::fs;
use std::path::{Path, PathBuf};

use num_complex::Complex64;
use rand::SeedableRng;
use rand::rngs::StdRng;
use rand_distr::{Distribution, Normal};
use rfqontrol_tuner::fit::models::resonator;
use rfqontrol_tuner::fit::{Dataset, Values, dataset};
use rfqontrol_tuner::{ErrorKind, nodes};
use serde_json::Value;

const NODE: &str = "resonator_spectroscopy";
/// lmfit stops short of the minimum in a valley this flat, so ours may be lower, and is at most this much
/// higher.
const CHI_SQUARE_MARGIN: f64 = 1.005;
const POINTS: usize = 101;

#[test]
fn the_dips_tergite_tuner_recorded_are_found_where_it_found_them() {
    let mut count = 0;
    for folder in get_recorded_folders() {
        let dataset = dataset::read(&folder).unwrap();
        let expected: Value =
            serde_json::from_str(&fs::read_to_string(folder.join("expected_fits.json")).unwrap())
                .unwrap();
        for (qubit, expected) in expected.as_object().unwrap() {
            let fits = nodes::analyse(NODE, &dataset, qubit).unwrap();
            let theirs = |name: &str| expected["fits"][name]["value"].as_f64().unwrap();
            let fr_error = expected["fits"]["fr"]["error"].as_f64().unwrap();
            assert_eq!(fits["minimum"].value, theirs("minimum"), "{qubit}");
            let ours = get_chi_square(&dataset, qubit, |name| fits[name].value);
            let lmfit = expected["chi_square"].as_f64().unwrap();
            assert!(
                ours <= lmfit * CHI_SQUARE_MARGIN,
                "{qubit}: {ours} against {lmfit}"
            );
            // Where both reach the same floor, the dips agree within both fits' errors. Where ours is lower,
            // lmfit stopped short in the valley of `alpha` and `theta`, which moves the dip a little: within
            // a fiftieth of the linewidth.
            let difference = (fits["frequency"].value - theirs("frequency")).abs();
            let bound = match ours * CHI_SQUARE_MARGIN >= lmfit {
                true => fr_error.hypot(fits["fr"].error.unwrap()),
                false => fits["fr"].value / fits["Ql"].value / 50.0,
            };
            assert!(
                difference < bound,
                "{qubit}: {} against {}, {difference} Hz apart",
                fits["frequency"].value,
                theirs("frequency")
            );
            assert!(fits["Ql"].error.is_some_and(|error| error > 0.0), "{qubit}");
            count += 1;
        }
    }
    assert_eq!(count, 12);
}

/// Dips the twin measured, each with the qubit excited, in `resonator_spectroscopy_1` of `named_qubits` at
/// noise seed 29. The data hardly know the amplitude's slope `alpha`, which the fit leaves on its bound of
/// 1: zeta's so near it that the change of variables had no slope there, and every error was unknown. Each
/// is found within a twentieth of its linewidth of where the twin's chip puts it, as the tuning test
/// checks, and knows its frequency and width.
#[test]
fn the_twins_dips_whose_slope_the_fit_leaves_on_its_bound_are_found() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/resonator_spectroscopy_twin");
    let mut count = 0;
    for entry in fs::read_dir(root).unwrap() {
        let folder = entry.unwrap().path();
        let dataset = dataset::read(&folder).unwrap();
        let expected: Value =
            serde_json::from_str(&fs::read_to_string(folder.join("expected.json")).unwrap())
                .unwrap();
        for (qubit, expected) in expected.as_object().unwrap() {
            let fits = nodes::analyse(NODE, &dataset, qubit)
                .unwrap_or_else(|error| panic!("{qubit}: {error:?}"));
            let dip = expected["dip"].as_f64().unwrap();
            let linewidth = fits["fr"].value / fits["Ql"].value;
            assert!(
                (fits["frequency"].value - dip).abs() < 0.05 * linewidth,
                "{qubit}: {} against {dip}",
                fits["frequency"].value
            );
            for name in ["fr", "Ql", "Qe"] {
                assert!(
                    fits[name].error.is_some_and(|error| error > 0.0),
                    "{qubit} {name}: {:?}",
                    fits[name]
                );
            }
            count += 1;
        }
    }
    assert_eq!(count, 2);
}

#[test]
fn made_up_dips_of_other_widths_depths_and_noise_are_found() {
    let mut random = StdRng::seed_from_u64(7);
    // Ql, Qe over Ql, theta, noise over A, and the resonance.
    let cases = [
        (2_000.0, 1.2, 0.0, 0.002, 4.8e9),
        (2_000.0, 4.0, 0.3, 0.02, 6.1e9),
        (15_000.0, 1.6, -0.2, 0.01, 6.9e9),
        (15_000.0, 3.0, 0.1, 0.05, 7.4e9),
        (60_000.0, 1.3, 0.05, 0.005, 5.5e9),
        (60_000.0, 2.5, -0.4, 0.03, 7.9e9),
    ];
    for (ql, qe_over_ql, theta, noise, fr) in cases {
        let linewidth = fr / ql;
        let frequencies: Vec<f64> = (0..POINTS)
            .map(|index| {
                fr - 0.3 * linewidth + 8.0 * linewidth * index as f64 / POINTS as f64
                    - 3.7 * linewidth
            })
            .collect();
        let parameters = [fr, ql, ql * qe_over_ql, 0.02, theta, -2.0e-7, 1.3, 0.05];
        let normal = Normal::new(0.0, noise * 0.02).unwrap();
        let s21: Vec<Complex64> = (frequencies.iter())
            .map(|&frequency| {
                let noise = Complex64::new(normal.sample(&mut random), normal.sample(&mut random));
                resonator::get_s21(frequency, &parameters) + noise
            })
            .collect();
        let fits = nodes::resonator_spectroscopy::analyse_s21(&frequencies, &s21).unwrap();
        let dip = get_dip_frequency(&frequencies, &parameters);
        assert!(
            (fits["frequency"].value - dip).abs() < 0.05 * linewidth,
            "Ql {ql}: {} against {dip}",
            fits["frequency"].value
        );
        assert!(
            (fits["Ql"].value / ql - 1.0).abs() < 0.1,
            "Ql {ql}: {}",
            fits["Ql"].value
        );
        let error = fits["fr"].error.unwrap();
        assert!(
            (fits["fr"].value - fr).abs() < 4.0 * error,
            "Ql {ql}: fr {} ± {error}",
            fits["fr"].value
        );
    }
}

#[test]
fn a_qubit_with_no_variable_is_invalid_input() {
    let dataset = dataset::read(&get_recorded_folders()[0]).unwrap();

    let error = nodes::analyse(NODE, &dataset, "q99").unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(error.message.contains("yq99"), "{}", error.message);
}

#[test]
fn a_node_that_is_not_analysed_is_invalid_input() {
    let error = nodes::analyse("no_such_node", &Dataset::default(), "q06").unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
}

#[test]
fn too_few_points_are_invalid_input() {
    let frequencies = [7.0e9, 7.1e9, 7.2e9];
    let s21 = [Complex64::new(1.0, 0.0); 3];

    let error = nodes::resonator_spectroscopy::analyse_s21(&frequencies, &s21).unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
}

#[test]
fn values_that_are_not_finite_are_invalid_input() {
    let frequencies: Vec<f64> = (0..20).map(|index| 7.0e9 + 1e5 * index as f64).collect();
    let mut s21 = vec![Complex64::new(1.0, 0.0); 20];
    s21[4] = Complex64::new(f64::NAN, 0.0);

    let error = nodes::resonator_spectroscopy::analyse_s21(&frequencies, &s21).unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
}

#[test]
fn a_real_variable_is_not_taken_for_s21() {
    let mut dataset = dataset::read(&get_recorded_folders()[0]).unwrap();
    let variable = dataset.variables.get_mut("yq06").unwrap();
    variable.values = Values::Real(vec![0.0; variable.values.len()]);

    let error = nodes::analyse(NODE, &dataset, "q06").unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
}

fn get_recorded_folders() -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data")
        .join(NODE);
    let mut folders: Vec<PathBuf> = (fs::read_dir(root).unwrap())
        .map(|entry| entry.unwrap().path())
        .collect();
    folders.sort();
    folders
}

#[test]
fn a_sweep_with_no_dip_is_not_trusted() {
    let mut random = StdRng::seed_from_u64(3);
    let normal = Normal::new(0.0, 0.01).unwrap();
    let frequencies: Vec<f64> = (0..101)
        .map(|index| 6.5e9 + 1e4 * f64::from(index))
        .collect();
    let flat = vec![Complex64::new(1.0, 0.0); 101];
    let zeros = vec![Complex64::new(0.0, 0.0); 101];
    let noise: Vec<Complex64> = (0..101)
        .map(|_| Complex64::new(normal.sample(&mut random), normal.sample(&mut random)))
        .collect();

    for (name, s21) in [("flat", flat), ("zeros", zeros), ("noise", noise)] {
        let error = nodes::resonator_spectroscopy::analyse_s21(&frequencies, &s21).unwrap_err();

        assert_eq!(
            error.kind,
            ErrorKind::AnalysisFailed,
            "{name}: {}",
            error.message
        );
    }
}

#[test]
fn a_falling_sweep_finds_what_the_rising_one_does() {
    let dataset = dataset::read(&get_recorded_folders()[0]).unwrap();
    let variable = &dataset.variables["yq06"];
    let Values::Complex(s21) = &variable.values else {
        panic!("S21 is complex");
    };
    let frequencies = dataset::get_axis(&dataset, variable).unwrap();
    let rising = nodes::resonator_spectroscopy::analyse_s21(frequencies, s21).unwrap();

    let falling: Vec<f64> = frequencies.iter().rev().copied().collect();
    let s21: Vec<Complex64> = s21.iter().rev().copied().collect();
    let fits = nodes::resonator_spectroscopy::analyse_s21(&falling, &s21).unwrap();

    assert_eq!(fits["frequency"].value, rising["frequency"].value);
}

#[test]
fn a_sweep_with_a_frequency_twice_is_invalid_input() {
    let mut frequencies: Vec<f64> = (0..41)
        .map(|index| 6.5e9 + 1e5 * f64::from(index))
        .collect();
    frequencies[20] = frequencies[19];

    let error =
        nodes::resonator_spectroscopy::analyse_s21(&frequencies, &[Complex64::new(1.0, 0.0); 41])
            .unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(error.message.contains("rise"), "{}", error.message);
}

fn get_chi_square(dataset: &Dataset, qubit: &str, get_value: impl Fn(&str) -> f64) -> f64 {
    let variable = &dataset.variables[&format!("y{qubit}")];
    let Values::Complex(s21) = &variable.values else {
        panic!("S21 is complex");
    };
    let parameters = resonator::PARAMETERS.map(get_value);
    (dataset::get_axis(dataset, variable).unwrap().iter())
        .zip(s21)
        .map(|(&frequency, value)| (resonator::get_s21(frequency, &parameters) - value).norm_sqr())
        .sum()
}

/// Where the model's `|S21|` is smallest, found on a grid far finer than the sweep's.
fn get_dip_frequency(frequencies: &[f64], parameters: &[f64; 8]) -> f64 {
    let (first, last) = (frequencies[0], frequencies[frequencies.len() - 1]);
    (0..=200_000)
        .map(|index| first + (last - first) * index as f64 / 200_000.0)
        .min_by(|a, b| {
            let norm = |frequency| resonator::get_s21(frequency, parameters).norm();
            norm(*a).total_cmp(&norm(*b))
        })
        .unwrap()
}
