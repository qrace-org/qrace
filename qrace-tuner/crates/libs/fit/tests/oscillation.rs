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

//! The fits of an oscillation, from their guesses.

use rand::SeedableRng;
use rand::rngs::StdRng;
use rand_distr::{Distribution, Normal};
use rfqontrol_tuner_fit::ErrorKind;
use rfqontrol_tuner_fit::models::oscillation;

fn get_noisy(x: &[f64], get_value: impl Fn(f64) -> f64, noise: f64) -> Vec<f64> {
    let mut random = StdRng::seed_from_u64(1);
    let normal = Normal::new(0.0, noise).unwrap();
    x.iter()
        .map(|&x| get_value(x) + normal.sample(&mut random))
        .collect()
}

#[test]
fn a_cosine_is_found_from_its_guess_at_a_period_or_at_several() {
    for frequency in [0.75, 3.2, 11.0] {
        let x: Vec<f64> = (0..61)
            .map(|index| 0.002 + 0.898 * f64::from(index) / 60.0)
            .collect();
        let truth = [0.3, frequency, 0.4, 1.2];
        let y = get_noisy(&x, |x| oscillation::get_cosine(x, &truth), 0.01);

        let guess = oscillation::guess_cosine(&x, &y).unwrap();
        let fitted = oscillation::fit_cosine(&x, &y, &guess).unwrap();

        let fit = fitted.parameters["frequency"];
        assert!(
            (fit.value - frequency).abs() < 4.0 * fit.error.unwrap(),
            "{frequency}: {fit:?}"
        );
    }
}

#[test]
fn a_decaying_cosine_gives_its_frequency_and_decay() {
    let x: Vec<f64> = (0..22)
        .map(|index| 4e-9 + 96e-9 * f64::from(index))
        .collect();
    let truth = [0.004, 1.7e6, -0.6, 0.002, 1.5e-6];
    let y = get_noisy(&x, |x| oscillation::get_decaying_cosine(x, &truth), 1e-4);

    let guess = oscillation::guess_decaying_cosine(&x, &y).unwrap();
    let fitted = oscillation::fit_decaying_cosine(&x, &y, &guess).unwrap();

    for (name, value) in [("frequency", 1.7e6), ("tau", 1.5e-6)] {
        let fit = fitted.parameters[name];
        assert!(
            (fit.value - value).abs() < 4.0 * fit.error.unwrap(),
            "{name}: {fit:?}"
        );
    }
}

#[test]
fn points_that_are_too_few_or_do_not_rise_are_invalid_input() {
    let rising: Vec<f64> = (0..10).map(f64::from).collect();
    let falling: Vec<f64> = rising.iter().rev().copied().collect();
    for x in [&rising[..4], &falling[..]] {
        let error = oscillation::guess_cosine(x, &vec![0.0; x.len()]).unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput);
    }
}
