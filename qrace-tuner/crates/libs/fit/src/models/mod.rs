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

//! The models of tergite-tuner's analyses: each a function, its parameters' first guess from the data, and
//! its fit.

pub mod decay;
pub mod oscillation;
pub mod resonator;

use crate::Error;

/// Checks that `x` and `y` are as many finite values, more than the parameters, and that `x` rises.
pub(crate) fn check(x: &[f64], y: &[f64], parameters: usize) -> Result<(), Error> {
    if x.len() != y.len() {
        return Err(Error::invalid_input(format!(
            "{} points for {} values",
            x.len(),
            y.len()
        )));
    }
    if x.len() <= parameters {
        return Err(Error::invalid_input(format!(
            "{} points are too few to fit {parameters} parameters",
            x.len()
        )));
    }
    if !x.iter().chain(y).all(|value| value.is_finite()) {
        return Err(Error::invalid_input(
            "the data hold values that are not finite",
        ));
    }
    if !x.windows(2).all(|pair| pair[1] > pair[0]) {
        return Err(Error::invalid_input(
            "the points do not rise: each must be above the one before",
        ));
    }
    Ok(())
}

/// The smallest and the largest of `values`.
pub(crate) fn get_range(values: &[f64]) -> (f64, f64) {
    let (mut min, mut max) = (f64::INFINITY, f64::NEG_INFINITY);
    for &value in values {
        (min, max) = (min.min(value), max.max(value));
    }
    (min, max)
}

/// numpy's median: the mean of the middle two of an even count.
pub(crate) fn get_median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let middle = values.len() / 2;
    if values.len().is_multiple_of(2) {
        (values[middle - 1] + values[middle]) / 2.0
    } else {
        values[middle]
    }
}

/// The differences between `model` at `values` and `y`, one for each point of `x`.
///
/// `values` are the model's `N` parameters; of any other number, every difference is NaN.
// `const N: usize`: the number of parameters is part of the model's type, so one function serves them all.
pub(crate) fn get_residuals<const N: usize>(
    x: &[f64],
    y: &[f64],
    values: &[f64],
    model: fn(f64, &[f64; N]) -> f64,
) -> Vec<f64> {
    let Ok(values) = <&[f64; N]>::try_from(values) else {
        return vec![f64::NAN; y.len()];
    };
    x.iter()
        .zip(y)
        .map(|(&x, y)| model(x, values) - y)
        .collect()
}
