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

//! The least-squares fit, its errors, and what it refuses.

use qrace_tuner::fit::ErrorKind;
use qrace_tuner::fit::least_squares::{self, Parameter};
use rand::SeedableRng;
use rand::rngs::StdRng;
use rand_distr::{Distribution, Normal};

#[test]
fn a_line_is_fitted_with_the_errors_of_linear_regression() {
    let (x, y) = get_noisy_line(50);
    let parameters = [Parameter::new("a", 0.0), Parameter::new("b", 0.0)];

    let fitted = least_squares::fit(&parameters, |p| get_line_residuals(p, &x, &y)).unwrap();

    let (a, b, a_error, b_error) = get_linear_regression(&x, &y);
    let fit = |name: &str| fitted.parameters[name];
    assert!((fit("a").value - a).abs() < 1e-9 && (fit("b").value - b).abs() < 1e-9);
    assert!((fit("a").error.unwrap() / a_error - 1.0).abs() < 1e-5);
    assert!((fit("b").error.unwrap() / b_error - 1.0).abs() < 1e-5);
    let chi_square: f64 = get_line_residuals(&[a, b], &x, &y)
        .iter()
        .map(|r| r * r)
        .sum();
    assert!((fitted.chi_square / chi_square - 1.0).abs() < 1e-9);
    assert!((fitted.reduced_chi_square - chi_square / 48.0).abs() < 1e-12);
}

#[test]
fn an_exact_fit_keeps_its_errors_before_they_are_scaled() {
    let x = [0.0, 1.0, 2.0, 3.0];
    let parameters = [Parameter::new("a", 0.0), Parameter::new("b", 0.0)];

    let fitted = least_squares::fit(&parameters, |p| get_line_residuals(p, &x, &[0.0; 4])).unwrap();

    assert_eq!(fitted.chi_square, 0.0);
    assert_eq!(fitted.parameters["b"].error, Some(0.0));
    // A slope's variance is that of a point over the sum of the squares of the points' distances from their mean.
    assert!((fitted.unscaled_errors["b"] - 1.0 / 5f64.sqrt()).abs() < 1e-6);
}

#[test]
fn a_bound_holds_the_fit_and_the_error_is_carried_out_of_it() {
    let (x, y) = get_noisy_line(50);
    let (_, b, _, _) = get_linear_regression(&x, &y);
    let parameters = [
        Parameter::new("a", 0.0),
        Parameter::bounded("b", 0.5, 0.0, b + 1.0),
    ];

    let fitted = least_squares::fit(&parameters, |p| get_line_residuals(p, &x, &y)).unwrap();

    let (_, _, _, b_error) = get_linear_regression(&x, &y);
    assert!((fitted.parameters["b"].value - b).abs() < 1e-6);
    assert!((fitted.parameters["b"].error.unwrap() / b_error - 1.0).abs() < 1e-3);

    let held = [
        Parameter::new("a", 0.0),
        Parameter::bounded("b", 0.2, 0.0, 0.5),
    ];
    let fitted = least_squares::fit(&held, |p| get_line_residuals(p, &x, &y)).unwrap();
    assert!(fitted.parameters["b"].value <= 0.5 && fitted.parameters["b"].value > 0.499);
}

#[test]
fn a_fixed_parameter_keeps_its_value_and_has_no_error() {
    let (x, y) = get_noisy_line(50);
    let mut b = Parameter::new("b", 2.0);
    b.vary = false;

    let fitted = least_squares::fit(&[Parameter::new("a", 0.0), b], |p| {
        get_line_residuals(p, &x, &y)
    })
    .unwrap();

    assert_eq!(fitted.parameters["b"].value, 2.0);
    assert_eq!(fitted.parameters["b"].error, None);
    assert!(fitted.parameters["a"].error.is_some());
}

#[test]
fn a_decay_is_fitted_from_a_rough_guess() {
    let times: Vec<f64> = (0..60).map(|index| index as f64 * 1e-6).collect();
    let decay = |p: &[f64], t: f64| p[0] * (-t / p[1]).exp() + p[2];
    let truth = [0.8, 12e-6, 0.1];
    let values: Vec<f64> = times.iter().map(|&t| decay(&truth, t)).collect();
    let parameters = [
        Parameter::new("amplitude", 0.5),
        Parameter::bounded("tau", 30e-6, 0.0, f64::INFINITY),
        Parameter::new("offset", 0.0),
    ];

    let fitted = least_squares::fit(&parameters, |p| {
        times
            .iter()
            .zip(&values)
            .map(|(&t, value)| decay(p, t) - value)
            .collect()
    })
    .unwrap();

    assert!((fitted.parameters["tau"].value / 12e-6 - 1.0).abs() < 1e-6);
    assert!((fitted.parameters["amplitude"].value - 0.8).abs() < 1e-6);
}

#[test]
fn fewer_residuals_than_parameters_is_invalid_input() {
    let parameters = [Parameter::new("a", 0.0), Parameter::new("b", 0.0)];

    let error = least_squares::fit(&parameters, |p| vec![p[0] - 1.0]).unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
}

#[test]
fn two_parameters_of_one_name_are_invalid_input() {
    let parameters = [Parameter::new("a", 0.0), Parameter::new("a", 0.0)];

    let error = least_squares::fit(&parameters, |p| vec![p[0]; 5]).unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
}

#[test]
fn a_start_outside_crossed_bounds_is_invalid_input() {
    for parameter in [
        Parameter::bounded("a", 0.0, 1.0, -1.0),
        Parameter::new("a", f64::NAN),
    ] {
        let error = least_squares::fit(&[parameter], |p| vec![p[0]; 5]).unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput);
    }
}

#[test]
fn residuals_that_are_not_finite_at_the_start_are_invalid_input() {
    let times: Vec<f64> = (0..20).map(f64::from).collect();
    let parameters = [Parameter::bounded("tau", 0.0, 0.0, f64::INFINITY)];
    let mut fixed = parameters[0].clone();
    fixed.vary = false;

    let error = least_squares::fit(&[fixed], |p| {
        times.iter().map(|t| (-t / p[0]).exp()).collect()
    })
    .unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(error.message.contains("start"), "{}", error.message);
}

#[test]
fn a_start_on_an_upper_bound_does_not_hold_the_fit_there() {
    let times: Vec<f64> = (0..40).map(|index| f64::from(index) / 4.0).collect();
    let values: Vec<f64> = times.iter().map(|t| (-t / 2.4).exp()).collect();
    for start in [5.0, 9.0] {
        let parameters = [Parameter::bounded("tau", start, 1.0, 5.0)];

        let fitted = least_squares::fit(&parameters, |p| {
            times
                .iter()
                .zip(&values)
                .map(|(t, value)| (-t / p[0]).exp() - value)
                .collect()
        })
        .unwrap();

        assert!(
            (fitted.parameters["tau"].value - 2.4).abs() < 1e-6,
            "{start}"
        );
    }
}

fn get_noisy_line(count: usize) -> (Vec<f64>, Vec<f64>) {
    let mut random = StdRng::seed_from_u64(3);
    let normal = Normal::new(0.0, 0.3).unwrap();
    let x: Vec<f64> = (0..count).map(|index| index as f64 / 5.0).collect();
    let y = x
        .iter()
        .map(|x| 1.5 + 0.7 * x + normal.sample(&mut random))
        .collect();
    (x, y)
}

fn get_line_residuals(parameters: &[f64], x: &[f64], y: &[f64]) -> Vec<f64> {
    x.iter()
        .zip(y)
        .map(|(x, y)| parameters[0] + parameters[1] * x - y)
        .collect()
}

/// Intercept, slope and their standard errors, in closed form.
fn get_linear_regression(x: &[f64], y: &[f64]) -> (f64, f64, f64, f64) {
    let n = x.len() as f64;
    let (mean_x, mean_y) = (x.iter().sum::<f64>() / n, y.iter().sum::<f64>() / n);
    let sxx: f64 = x.iter().map(|x| (x - mean_x).powi(2)).sum();
    let sxy: f64 = x
        .iter()
        .zip(y)
        .map(|(x, y)| (x - mean_x) * (y - mean_y))
        .sum();
    let b = sxy / sxx;
    let a = mean_y - b * mean_x;
    let variance = get_line_residuals(&[a, b], x, y)
        .iter()
        .map(|r| r * r)
        .sum::<f64>()
        / (n - 2.0);
    let b_error = (variance / sxx).sqrt();
    let a_error = (variance * (1.0 / n + mean_x * mean_x / sxx)).sqrt();
    (a, b, a_error, b_error)
}
