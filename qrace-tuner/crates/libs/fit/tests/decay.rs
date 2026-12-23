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

//! The exponential decay of T1 and T2 echo.

use rand::SeedableRng;
use rand::rngs::StdRng;
use rand_distr::{Distribution, Normal};
use rfqontrol_tuner_fit::ErrorKind;
use rfqontrol_tuner_fit::models::decay;

/// tergite-tuner's T1 delays in microseconds, without the one its float ranges give twice.
const T1_DELAYS: [f64; 29] = [
    0.008, 1.008, 2.008, 3.008, 4.008, 6.008, 8.008, 10.008, 15.008, 20.008, 25.008, 30.008,
    35.008, 40.008, 50.008, 60.008, 70.008, 80.008, 90.008, 100.008, 120.008, 140.008, 160.008,
    180.008, 200.008, 240.008, 280.008, 320.008, 360.008,
];

#[test]
fn a_decay_on_uneven_delays_gives_its_time() {
    for tau in [8.0, 60.0, 150.0] {
        let truth = [-0.8, tau, 1.0];
        let mut random = StdRng::seed_from_u64(2);
        let normal = Normal::new(0.0, 0.01).unwrap();
        let y: Vec<f64> = (T1_DELAYS.iter())
            .map(|&x| decay::get_exponential_decay(x, &truth) + normal.sample(&mut random))
            .collect();

        let guess = decay::guess_exponential_decay(&T1_DELAYS, &y).unwrap();
        let fitted = decay::fit_exponential_decay(&T1_DELAYS, &y, &guess).unwrap();

        let fit = fitted.parameters["tau"];
        let error = fit.error.unwrap();
        assert!((fit.value - tau).abs() < 4.0 * error, "{tau}: {fit:?}");
        assert!(error < 0.1 * tau, "{tau}: {fit:?}");
    }
}

#[test]
fn a_decay_of_too_few_points_is_invalid_input() {
    let error = decay::guess_exponential_decay(&[0.0, 1.0, 2.0], &[1.0, 0.5, 0.2]).unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
}
