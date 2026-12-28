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
//! The discriminant of two states' shots, against scikit-learn's of the same shots.

use num_complex::Complex64;
use rfqontrol_tuner_fit::ErrorKind;
use rfqontrol_tuner_fit::discriminant;
use serde_json::Value;

/// Shots of states, and scikit-learn's discriminant of them, made by `data/lda/make_<name>.py`.
fn read_fixture(name: &str) -> (Vec<Complex64>, Vec<u8>, Value) {
    let path = format!("{}/tests/data/lda/{name}.json", env!("CARGO_MANIFEST_DIR"));
    let fixture: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let numbers = |name: &str| -> Vec<f64> {
        fixture[name]
            .as_array()
            .unwrap()
            .iter()
            .map(|value| value.as_f64().unwrap())
            .collect()
    };
    let shots = (numbers("i").into_iter().zip(numbers("q")))
        .map(|(i, q)| Complex64::new(i, q))
        .collect();
    let states = numbers("states")
        .into_iter()
        .map(|state| state as u8)
        .collect();
    (shots, states, fixture)
}

#[test]
fn the_discriminant_of_two_states_is_scikit_learns() {
    let (shots, states, expected) = read_fixture("two_states");

    let found = discriminant::fit(&shots, &states).unwrap();

    let close = |a: f64, b: f64| (a - b).abs() <= 1e-9 * b.abs().max(1.0);
    for (index, coefficient) in found.coefficients.iter().enumerate() {
        let expected = expected["coef"][index].as_f64().unwrap();
        assert!(
            close(*coefficient, expected),
            "{coefficient} against {expected}"
        );
    }
    let intercept = expected["intercept"].as_f64().unwrap();
    assert!(
        close(found.intercept, intercept),
        "{} against {intercept}",
        found.intercept
    );
    for (state, mean) in found.means.iter().enumerate() {
        let expected = Complex64::new(
            expected["means"][state][0].as_f64().unwrap(),
            expected["means"][state][1].as_f64().unwrap(),
        );
        assert!(
            (mean - expected).norm() < 1e-15,
            "{mean} against {expected}"
        );
    }
    let predicted: Vec<u8> = shots.iter().map(|shot| found.get_state(*shot)).collect();
    let expected_predicted: Vec<u8> = (expected["predicted"].as_array().unwrap().iter())
        .map(|state| state.as_u64().unwrap() as u8)
        .collect();
    assert_eq!(predicted, expected_predicted);
    let confusion = found.get_confusion(&shots, &states).unwrap();
    for (row, expected_row) in confusion
        .iter()
        .zip(expected["confusion"].as_array().unwrap())
    {
        for (share, expected) in row.iter().zip(expected_row.as_array().unwrap()) {
            assert!(close(*share, expected.as_f64().unwrap()), "{confusion:?}");
        }
    }
    let fidelity = expected["fidelity"].as_f64().unwrap();
    assert!(close(
        found.get_fidelity(&shots, &states).unwrap(),
        fidelity
    ));

    // Shots of any magnitude give the same predictions.
    for scale in [1e-200, 1e200] {
        let scaled: Vec<Complex64> = shots.iter().map(|shot| shot * scale).collect();
        let found = discriminant::fit(&scaled, &states).unwrap();
        let predicted: Vec<u8> = scaled.iter().map(|shot| found.get_state(*shot)).collect();
        assert_eq!(predicted, expected_predicted, "{scale}");
    }
    let error = found.get_fidelity(&shots[1..], &states).unwrap_err();
    assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
}

#[test]
fn shots_that_cannot_be_told_apart_are_invalid_input() {
    let shot = Complex64::new(1e-4, 2e-4);
    let cases: [(Vec<Complex64>, Vec<u8>); 5] = [
        (vec![shot; 3], vec![0, 1]),
        (vec![shot; 3], vec![0, 1, 2]),
        (vec![shot, shot * 2.0, shot * 3.0], vec![0, 0, 1]),
        (
            vec![shot, shot * 2.0, shot * 3.0, shot * 4.0],
            vec![0, 0, 1, 1],
        ),
        (
            vec![shot, Complex64::new(f64::NAN, 0.0), shot, shot],
            vec![0, 0, 1, 1],
        ),
    ];
    for (shots, states) in cases {
        let error = discriminant::fit(&shots, &states).unwrap_err();
        assert_eq!(error.kind, ErrorKind::InvalidInput, "{states:?}: {error}");
    }
}

#[test]
fn the_discriminant_of_three_states_is_scikit_learns_and_its_sectors_read_shots_as_it_does() {
    let (shots, states, expected) = read_fixture("three_states");

    let found = discriminant::fit_three(&shots, &states).unwrap();

    let close = |a: f64, b: f64| (a - b).abs() <= 1e-9 * b.abs().max(1.0);
    for state in 0..3 {
        for axis in 0..2 {
            let (value, expected) = (
                found.coefficients[state][axis],
                expected["coef"][state][axis].as_f64().unwrap(),
            );
            assert!(
                close(value, expected),
                "{state} {axis}: {value} against {expected}"
            );
        }
        let (value, expected) = (
            found.intercepts[state],
            expected["intercept"][state].as_f64().unwrap(),
        );
        assert!(
            close(value, expected),
            "{state}: {value} against {expected}"
        );
    }
    let predicted: Vec<u8> = shots.iter().map(|shot| found.get_state(*shot)).collect();
    let expected_predicted: Vec<u8> = (expected["predicted"].as_array().unwrap().iter())
        .map(|state| state.as_u64().unwrap() as u8)
        .collect();
    assert_eq!(predicted, expected_predicted);
    let fidelity = expected["fidelity"].as_f64().unwrap();
    assert!(close(
        found.get_fidelity(&shots, &states).unwrap(),
        fidelity
    ));

    // The sectors from where the boundaries meet read every shot as the discriminant does.
    let sectors = found.get_sectors().unwrap();
    let by_sector: Vec<u8> = shots.iter().map(|shot| sectors.get_state(*shot)).collect();
    assert_eq!(by_sector, expected_predicted, "{sectors:?}");

    assert_eq!(sectors.get_state(Complex64::new(f64::NAN, 0.0)), 0);
    assert_eq!(found.get_state(Complex64::new(f64::NAN, 0.0)), 0);

    // Shots of any magnitude give the same sectors, scaled.
    for scale in [1e-200, 1e200] {
        let scaled: Vec<Complex64> = shots.iter().map(|shot| shot * scale).collect();
        let sectors_scaled = discriminant::fit_three(&scaled, &states)
            .unwrap()
            .get_sectors()
            .unwrap();
        let centroid = sectors_scaled.centroid / scale;
        assert!(
            (centroid - sectors.centroid).norm() < 1e-9 * sectors.centroid.norm(),
            "{scale}"
        );
        for (omega, expected) in sectors_scaled.omegas.iter().zip(sectors.omegas) {
            assert!(
                (omega - expected).abs() < 1e-6,
                "{scale}: {omega} against {expected}"
            );
        }
    }

    let error = discriminant::fit_three(&shots, &vec![0; shots.len()]).unwrap_err();
    assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
    let error = discriminant::fit(&shots, &states).unwrap_err();
    assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
}
