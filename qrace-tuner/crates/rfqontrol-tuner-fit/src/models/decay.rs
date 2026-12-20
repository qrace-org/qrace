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
use crate::Error;
use crate::least_squares::{self, Fitted, Parameter};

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
