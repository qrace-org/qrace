// This code is part of rfqontrol-tuner.
//
// (C) Copyright 2020, The Quantify consortium.
// (C) Copyright Chalmers Next Labs 2026
//
// Modified from tergite_tuner/lib/utils/fitting_models.py of tergite-tuner, which copied it from
// quantify_core.analysis.fitting_models (quantify-core 0.8.1, https://gitlab.com/quantify-os/quantify-core),
// under its BSD 3-Clause License:
//
// Redistribution and use in source and binary forms, with or without modification,
// are permitted provided that the following conditions are met:
//
//! Oscillations: tergite-tuner's `RabiModel`, a cosine, and its `RamseyModel`, a cosine that decays.

use std::f64::consts::TAU;

use num_complex::Complex64;

use crate::Error;
use crate::least_squares::{self, Fitted, Parameter};

/// The parameters of a cosine, in the order `get_cosine` takes them.
pub const COSINE: [&str; 4] = ["amplitude", "frequency", "phase", "offset"];
/// The parameters of a decaying cosine, in the order `get_decaying_cosine` takes them.
pub const DECAYING_COSINE: [&str; 5] = ["amplitude", "frequency", "phase", "offset", "tau"];

/// `amplitude * cos(2π * frequency * x + phase) + offset`.
pub fn get_cosine(x: f64, parameters: &[f64; 4]) -> f64 {
    let [amplitude, frequency, phase, offset] = parameters;
    amplitude * (TAU * frequency * x + phase).cos() + offset
}

/// The cosine times `exp(-x / tau)`.
pub fn get_decaying_cosine(x: f64, parameters: &[f64; 5]) -> f64 {
    let [amplitude, frequency, phase, offset, tau] = parameters;
    amplitude * (-x / tau).exp() * (TAU * frequency * x + phase).cos() + offset
}

/// A cosine's first guess: its frequency and phase where the data's spectrum is strongest, its amplitude
/// half the data's spread, its offset their mean. The frequency is at most half the sampling rate.
pub fn guess_cosine(x: &[f64], y: &[f64]) -> Result<Vec<Parameter>, Error> {
    check(x, y, COSINE.len())?;
    let (frequency, phase) = guess_frequency(x, y);
    let (min, max) = y
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(min, max), &value| {
            (min.min(value), max.max(value))
        });
    let mean = y.iter().sum::<f64>() / y.len() as f64;
    Ok(vec![
        Parameter::bounded("amplitude", (max - min) / 2.0, 0.0, f64::INFINITY),
        Parameter::bounded("frequency", frequency, 0.0, f64::INFINITY),
        Parameter::new("phase", phase),
        Parameter::new("offset", mean),
    ])
}

/// A decaying cosine's first guess: a cosine's, decaying over the sweep.
pub fn guess_decaying_cosine(x: &[f64], y: &[f64]) -> Result<Vec<Parameter>, Error> {
    check(x, y, DECAYING_COSINE.len())?;
    let mut parameters = guess_cosine(x, y)?;
    let span = x[x.len() - 1] - x[0];
    parameters.push(Parameter::bounded("tau", span, 0.0, f64::INFINITY));
    Ok(parameters)
}

/// A cosine fitted to `y` from `parameters`, in the order of [`COSINE`].
pub fn fit_cosine(x: &[f64], y: &[f64], parameters: &[Parameter]) -> Result<Fitted, Error> {
    check(x, y, COSINE.len())?;
    least_squares::fit(parameters, |values| match <&[f64; 4]>::try_from(values) {
        Ok(values) => x
            .iter()
            .zip(y)
            .map(|(&x, y)| get_cosine(x, values) - y)
            .collect(),
        Err(_) => vec![f64::NAN; y.len()],
    })
}

/// A decaying cosine fitted to `y` from `parameters`, in the order of [`DECAYING_COSINE`].
pub fn fit_decaying_cosine(
    x: &[f64],
    y: &[f64],
    parameters: &[Parameter],
) -> Result<Fitted, Error> {
    check(x, y, DECAYING_COSINE.len())?;
    least_squares::fit(parameters, |values| match <&[f64; 5]>::try_from(values) {
        Ok(values) => x
            .iter()
            .zip(y)
            .map(|(&x, y)| get_decaying_cosine(x, values) - y)
            .collect(),
        Err(_) => vec![f64::NAN; y.len()],
    })
}

/// The frequency, and the phase there, of the strongest line of the data's spectrum, looked for on a grid
/// four times finer than the sweep resolves, from one period over the sweep to half the sampling rate.
fn guess_frequency(x: &[f64], y: &[f64]) -> (f64, f64) {
    let mean = y.iter().sum::<f64>() / y.len() as f64;
    let span = x[x.len() - 1] - x[0];
    let highest = (x.len() - 1) as f64 / span / 2.0;
    let step = 1.0 / span / 4.0;
    let mut best = (0.0, 0.0, f64::NEG_INFINITY);
    let mut frequency = step;
    while frequency <= highest {
        let sum: Complex64 = (x.iter().zip(y))
            .map(|(&x, &y)| (y - mean) * Complex64::from_polar(1.0, -TAU * frequency * x))
            .sum();
        if sum.norm() > best.2 {
            best = (frequency, sum.arg(), sum.norm());
        }
        frequency += step;
    }
    (best.0, best.1)
}

fn check(x: &[f64], y: &[f64], parameters: usize) -> Result<(), Error> {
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
