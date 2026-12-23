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
//! tergite-tuner's `ExpDecayModel`, with which T1 and T2 echo are measured.

use super::check;
use crate::least_squares::{self, Fitted, Parameter};
use crate::{Error, ErrorKind};

/// The parameters of an exponential decay, in the order `get_exponential_decay` takes them.
pub const EXPONENTIAL_DECAY: [&str; 3] = ["amplitude", "tau", "offset"];

/// `amplitude * exp(-x / tau) + offset`.
pub fn get_exponential_decay(x: f64, parameters: &[f64; 3]) -> f64 {
    let [amplitude, tau, offset] = parameters;
    amplitude * (-x / tau).exp() + offset
}

/// An exponential decay's first guess, as tergite-tuner's: its offset the last value, its amplitude the first
/// less the last, and `tau` the median of `x`.
pub fn guess_exponential_decay(x: &[f64], y: &[f64]) -> Result<Vec<Parameter>, Error> {
    check(x, y, EXPONENTIAL_DECAY.len())?;
    let last = y[y.len() - 1];
    let median = if x.len() % 2 == 1 {
        x[x.len() / 2]
    } else {
        (x[x.len() / 2 - 1] + x[x.len() / 2]) / 2.0
    };
    Ok(vec![
        Parameter::new("amplitude", y[0] - last),
        Parameter::bounded("tau", median, 0.0, f64::INFINITY),
        Parameter::new("offset", last),
    ])
}

/// An exponential decay fitted to `y` from `parameters`, in the order of [`EXPONENTIAL_DECAY`].
pub fn fit_exponential_decay(
    x: &[f64],
    y: &[f64],
    parameters: &[Parameter],
) -> Result<Fitted, Error> {
    check(x, y, EXPONENTIAL_DECAY.len())?;
    least_squares::fit(parameters, |values| match <&[f64; 3]>::try_from(values) {
        Ok(values) => x
            .iter()
            .zip(y)
            .map(|(&x, y)| get_exponential_decay(x, values) - y)
            .collect(),
        Err(_) => vec![f64::NAN; y.len()],
    })
}

/// The parameters of a decay per step, in the order `get_power_decay` takes them.
pub const POWER_DECAY: [&str; 3] = ["amplitude", "p", "offset"];

/// `amplitude * p^m + offset`: tergite-tuner's `ExpDecayModel` of randomized benchmarking, over the number
/// of steps `m`.
pub fn get_power_decay(m: f64, parameters: &[f64; 3]) -> f64 {
    let [amplitude, p, offset] = parameters;
    amplitude * p.powf(m) + offset
}

/// A decay per step's first guess, as tergite-tuner's: `amplitude` and `p` as given, its offset the last value
/// unless given. The offset is at least 0, as tergite-tuner's, and `p` from 0 to 1, where tergite-tuner's
/// has no upper bound: no decay grows.
pub fn guess_power_decay(
    m: &[f64],
    y: &[f64],
    amplitude: f64,
    p: f64,
    offset: Option<f64>,
) -> Result<Vec<Parameter>, Error> {
    check(m, y, POWER_DECAY.len())?;
    Ok(vec![
        Parameter::new("amplitude", amplitude),
        Parameter::bounded("p", p, 0.0, 1.0),
        Parameter::bounded(
            "offset",
            offset.unwrap_or(y[y.len() - 1]).max(0.0),
            0.0,
            f64::INFINITY,
        ),
    ])
}

/// A decay per step fitted from the first guess of [`guess_power_decay`], and again from each `p` that decays
/// by a quarter to four over the longest step: the fit of the least chi-square. A fit from a `p` that decays
/// over the first few steps finds nothing of longer ones.
pub fn fit_power_decay_from(
    m: &[f64],
    y: &[f64],
    amplitude: f64,
    p: f64,
    offset: Option<f64>,
) -> Result<Fitted, Error> {
    let longest = m.iter().copied().fold(0.0, f64::max);
    let mut guesses = vec![p];
    if longest > 0.0 {
        guesses.extend([0.25, 0.5, 1.0, 2.0, 4.0].map(|decay: f64| (-decay / longest).exp()));
    }
    let mut best: Option<Fitted> = None;
    let mut failure = None;
    for p in guesses {
        let guess = guess_power_decay(m, y, amplitude, p, offset)?;
        match fit_power_decay(m, y, &guess) {
            Ok(fitted) if fitted.parameters["p"].value.is_finite() => {
                if best
                    .as_ref()
                    .is_none_or(|best| fitted.chi_square < best.chi_square)
                {
                    best = Some(fitted);
                }
            }
            Ok(_) => {
                failure = Some(Error::new(
                    ErrorKind::NotConverged,
                    "the fitted decay is not finite",
                ))
            }
            Err(error) => failure = Some(error),
        }
    }
    best.ok_or_else(|| {
        failure.unwrap_or_else(|| Error::new(ErrorKind::NotConverged, "no decay was fitted"))
    })
}

/// A decay per step fitted to `y` from `parameters`, in the order of [`POWER_DECAY`].
pub fn fit_power_decay(m: &[f64], y: &[f64], parameters: &[Parameter]) -> Result<Fitted, Error> {
    check(m, y, POWER_DECAY.len())?;
    least_squares::fit(parameters, |values| match <&[f64; 3]>::try_from(values) {
        Ok(values) => m
            .iter()
            .zip(y)
            .map(|(&m, y)| get_power_decay(m, values) - y)
            .collect(),
        Err(_) => vec![f64::NAN; y.len()],
    })
}
