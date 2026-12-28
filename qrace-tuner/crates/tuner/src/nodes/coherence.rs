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

//! What `t1`, `t2` and `t2_echo` share: their delays, and a decay time fitted to what was measured.

use super::common::{get_linspace, get_numbers_or, get_projection, get_variable, is_rising};
use crate::fit::models::{decay, oscillation};
use crate::fit::{Dataset, Fit, Fitted};
use crate::state::{Record, get_number};
use crate::{Error, Fits};

/// Seconds in a microsecond: decay times are fitted and stored in microseconds, as tergite-tuner's.
const MICROSECOND: f64 = 1e-6;
/// The most a decay time's error may be, as a part of it.
const MAX_TIME_ERROR: f64 = 0.25;
/// How many times the noise the signal must decay by.
const MIN_SWING: f64 = 3.0;
/// How many delays a sweep from T1 has.
const DELAYS: usize = 60;
/// The first delay of a sweep from T1, as tergite-tuner's first.
const FIRST_DELAY: f64 = 8e-9;
/// How many times T1 a sweep from it spans: a dephasing time is at most twice T1.
const SPAN_IN_T1: f64 = 3.0;
/// The grid a sweep from T1 is rounded to, whose halves are whole nanoseconds too, as an echo's are.
const DELAY_GRID: f64 = 4e-9;
/// The longest delay: 5 ms, beyond any transmon's coherence.
const MAX_DELAY: f64 = 5e-3;
/// How far a delay may be from a whole number of the step, as a part of the step.
const STEP_TOLERANCE: f64 = 1e-3;
/// A nanosecond, the time rfqontrol schedules to.
pub const NANOSECOND: f64 = 1e-9;

/// The model a decay time is fitted with.
#[derive(Debug, Clone, Copy)]
pub enum Decay {
    /// `amplitude * exp(-t / tau) + offset`.
    Exponential,
    /// A cosine that decays as `exp(-t / tau)`: Ramsey's fringes, expected to have `periods` over the
    /// delays.
    Oscillating { periods: f64 },
}

/// The delays of the record's `delays`, in seconds, or `default`: at least twice the model's parameters,
/// from 0 to 5 ms, each above the one before, and each a whole number of `step`.
pub fn get_delays(
    record: &Record,
    qubit: &str,
    default: &[f64],
    step: f64,
) -> Result<Vec<f64>, Error> {
    let delays = get_numbers_or(record, qubit, "delays", default)?;
    check_delays(qubit, &delays, step)?;
    Ok(delays)
}

/// 60 delays from 8 ns to three times the qubit's `t1_time`, which a dephasing time is within, on a 4 ns
/// grid; or the record's `delays`, each a whole number of `step`.
pub fn get_delays_from_t1(record: &Record, qubit: &str, step: f64) -> Result<Vec<f64>, Error> {
    let t1 = get_number(record, qubit, "t1_time")? * MICROSECOND;
    if t1.is_nan() || t1 <= 0.0 {
        return Err(Error::invalid_input(format!(
            "{qubit} t1_time is {t1}: give one above 0"
        )));
    }
    let default: Vec<f64> = get_linspace(FIRST_DELAY, (SPAN_IN_T1 * t1).min(MAX_DELAY), DELAYS)
        .into_iter()
        .map(|delay| (delay / DELAY_GRID).round() * DELAY_GRID)
        .collect();
    if default.windows(2).any(|pair| pair[1] <= pair[0]) {
        return Err(Error::invalid_input(format!(
            "{qubit} t1_time is {} µs, too short for {DELAYS} delays on a {} ns grid: give delays, or a \
             longer t1_time",
            t1 / MICROSECOND,
            DELAY_GRID / NANOSECOND
        )));
    }
    get_delays(record, qubit, &default, step)
}

/// The fits of the `model` to the qubit's readout over its delays, and `time`, the decay's, in microseconds.
pub fn analyse(dataset: &Dataset, qubit: &str, model: Decay) -> Result<Fits, Error> {
    let (values, axes) = get_variable(dataset, qubit)?;
    let delays = get_delay_axis(qubit, &axes)?;
    let signal = get_projection(values);
    let fitted = fit_model(&delays, &signal, model)?;
    let time = check_decay(&fitted, &delays, &signal)?;
    let mut fits = fitted.parameters;
    fits.insert("time".into(), time);
    Ok(fits)
}

/// That the delays are at least twice the model's parameters, from 0 to 5 ms, rising, each a whole number of
/// `step`.
fn check_delays(qubit: &str, delays: &[f64], step: f64) -> Result<(), Error> {
    let least = 2 * oscillation::DECAYING_COSINE.len();
    if delays.len() < least
        || !is_rising(delays)
        || delays[0] < 0.0
        || delays[delays.len() - 1] > MAX_DELAY
    {
        return Err(Error::invalid_input(format!(
            "{qubit} delays are {} values: give at least {least}, from 0 to {MAX_DELAY} s, each above the \
             one before",
            delays.len()
        )));
    }
    for delay in delays {
        if ((delay / step).round() * step - delay).abs() > STEP_TOLERANCE * step {
            return Err(Error::invalid_input(format!(
                "{qubit} has a delay of {delay} s: give each a whole number of {} ns",
                step / NANOSECOND
            )));
        }
    }
    Ok(())
}

/// The delays in microseconds: the last axis. A node may sweep other things at one point each before it,
/// such as t2 its drive's frequency.
fn get_delay_axis(qubit: &str, axes: &[&[f64]]) -> Result<Vec<f64>, Error> {
    if let Some((delays, others)) = axes.split_last()
        && others.iter().all(|axis| axis.len() == 1)
    {
        return Ok(delays.iter().map(|delay| delay / MICROSECOND).collect());
    }
    Err(Error::invalid_input(format!(
        "y{qubit} is not over one delay"
    )))
}

/// The least-squares fit of the model to the signal over the delays.
fn fit_model(delays: &[f64], signal: &[f64], model: Decay) -> Result<Fitted, Error> {
    match model {
        Decay::Exponential => {
            let guess = decay::guess_exponential_decay(delays, signal)?;
            Ok(decay::fit_exponential_decay(delays, signal, &guess)?)
        }
        Decay::Oscillating { periods } => {
            // From the spectrum's strongest line, and from the frequency the fringes were set to: noise can
            // make the first the wrong one, and a fit from it a poor one.
            let guess = oscillation::guess_decaying_cosine(delays, signal)?;
            let mut expected = guess.clone();
            expected[1].value = periods / (delays[delays.len() - 1] - delays[0]);
            let first = oscillation::fit_decaying_cosine(delays, signal, &guess);
            let second = oscillation::fit_decaying_cosine(delays, signal, &expected);
            Ok(match (first, second) {
                (Ok(first), Ok(second)) if second.chi_square < first.chi_square => second,
                (Ok(first), _) => first,
                (Err(_), second) => second?,
            })
        }
    }
}

/// The decay's time: known to a quarter, within the sweep, and of a signal that decays by more than the noise.
fn check_decay(fitted: &Fitted, delays: &[f64], signal: &[f64]) -> Result<Fit, Error> {
    let tau = fitted.parameters["tau"];
    let Some(error) = tau.error.filter(|error| error.is_finite()) else {
        return Err(Error::analysis_failed(
            "the fit cannot say how well it knows the decay's time",
        ));
    };
    if error > MAX_TIME_ERROR * tau.value {
        return Err(Error::analysis_failed(format!(
            "the fit knows the decay's time to {:.0}%, more than {:.0}%",
            100.0 * error / tau.value,
            100.0 * MAX_TIME_ERROR
        )));
    }
    let last = delays[delays.len() - 1];
    if tau.value > last {
        return Err(Error::analysis_failed(format!(
            "the decay's time, {:.3} us, is beyond the last delay, {last:.3} us",
            tau.value
        )));
    }
    let swing = fitted.parameters["amplitude"].value.abs();
    let noise = (fitted.chi_square / signal.len() as f64).sqrt();
    if swing < MIN_SWING * noise {
        return Err(Error::analysis_failed(format!(
            "the signal decays by {swing:.3e}, less than {MIN_SWING} times the noise of {noise:.3e}"
        )));
    }
    Ok(Fit {
        value: tau.value,
        error: Some(error),
    })
}
