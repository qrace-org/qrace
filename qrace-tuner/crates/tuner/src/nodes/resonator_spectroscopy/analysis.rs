// This code is part of rfqontrol-tuner.
//
// (C) Copyright Eleftherios Moschandreou 2023
// (C) Copyright Michele Faucci Giannelli 2024
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.
//
// Modified from tergite_tuner/lib/nodes/readout/resonator_spectroscopy/analysis.py of tergite-tuner.

//! The fit of a resonator's dip, and whether to trust it.

use num_complex::Complex64;

use crate::fit::least_squares::Fitted;
use crate::fit::models::resonator;
use crate::fit::{Dataset, dataset};
use crate::nodes::common::{get_complex_variable, get_fit_without_error};
use crate::{Error, Fits};

/// The most the resonance's error may be, as a part of the linewidth.
const MAX_FREQUENCY_ERROR: f64 = 0.1;
/// The most the loaded quality factor's error may be, as a part of it.
const MAX_QUALITY_ERROR: f64 = 0.25;
/// How many times the noise the dip must be deep.
const MIN_DEPTH: f64 = 3.0;

/// `qubit`'s resonator in `dataset`: its variable `y<qubit>`, complex S21 over one axis of frequencies.
pub fn analyse(dataset: &Dataset, qubit: &str) -> Result<Fits, Error> {
    let (variable, s21) = get_complex_variable(dataset, qubit)?;
    analyse_s21(dataset::get_axis(dataset, variable)?, s21)
}

/// The resonator's model fitted to `s21` over `frequencies`: each of its parameters, the dip's `frequency`
/// worked out from them, and the `minimum`, the swept frequency with the smallest `|s21|`.
pub fn analyse_s21(frequencies: &[f64], s21: &[Complex64]) -> Result<Fits, Error> {
    // A sweep may fall: the model takes it rising.
    if frequencies.len() > 1 && frequencies.windows(2).all(|pair| pair[1] < pair[0]) {
        let frequencies: Vec<f64> = frequencies.iter().rev().copied().collect();
        let s21: Vec<Complex64> = s21.iter().rev().copied().collect();
        return analyse_s21(&frequencies, &s21);
    }
    let fitted = resonator::fit(frequencies, s21)?;
    let frequency = get_dip_frequency(&fitted.parameters);
    check_fit(frequencies, s21, &fitted, frequency)?;
    let mut fits = fitted.parameters;
    fits.insert("frequency".into(), get_fit_without_error(frequency));
    let minimum = frequencies[resonator::get_minimum_index(s21)];
    fits.insert("minimum".into(), get_fit_without_error(minimum));
    Ok(fits)
}

/// Refuses a fit that does not know the dip: one that cannot say how well it knows its frequency and width,
/// knows them poorly, puts the dip outside the sweep, or finds one no deeper than the noise. The recorded
/// dips know their frequency to a hundredth of their linewidth and their width to 3%.
fn check_fit(
    frequencies: &[f64],
    s21: &[Complex64],
    fitted: &Fitted,
    frequency: f64,
) -> Result<(), Error> {
    let fits = &fitted.parameters;
    check_errors(fits)?;
    let [fr, ql, qe, amplitude] = ["fr", "Ql", "Qe", "A"].map(|name| fits[name].value);
    let linewidth = fr / ql;
    let (first, last) = (frequencies[0], frequencies[frequencies.len() - 1]);
    if !(first..=last).contains(&frequency) {
        return Err(Error::analysis_failed(format!(
            "the fitted dip, at {frequency:.0} Hz, is outside the sweep"
        )));
    }
    if let Some(bound) = find_bound_reached(frequencies, s21, ql)? {
        return Err(Error::analysis_failed(format!(
            "the fitted Ql, {ql:.0}, is at its bound of {bound:.0}: the sweep is too coarse or too narrow for the dip"
        )));
    }
    if linewidth > last - first {
        return Err(Error::analysis_failed(format!(
            "the fitted dip, {linewidth:.0} Hz wide, is wider than the sweep"
        )));
    }
    let noise = (fitted.chi_square / frequencies.len() as f64).sqrt();
    let depth = amplitude * ql / qe.abs();
    if depth < MIN_DEPTH * noise {
        return Err(Error::analysis_failed(format!(
            "the fitted dip is {depth:.3e} deep, less than {MIN_DEPTH} times the noise of {noise:.3e}"
        )));
    }
    Ok(())
}

/// That the fit says how well it knows the dip, and knows its frequency and width well enough.
fn check_errors(fits: &Fits) -> Result<(), Error> {
    for name in ["fr", "Ql", "Qe"] {
        if !fits[name].error.is_some_and(f64::is_finite) {
            return Err(Error::analysis_failed(format!(
                "the fit cannot say how well it knows {name}: the data may hold no dip"
            )));
        }
    }
    let error = |name: &str| fits[name].error.unwrap_or(f64::INFINITY);
    let [fr, ql] = ["fr", "Ql"].map(|name| fits[name].value);
    let linewidth = fr / ql;
    if error("fr") > MAX_FREQUENCY_ERROR * linewidth {
        return Err(Error::analysis_failed(format!(
            "the fit knows the resonance to {:.0} Hz, more than {MAX_FREQUENCY_ERROR} of its linewidth \
             of {linewidth:.0} Hz",
            error("fr")
        )));
    }
    if error("Ql") > MAX_QUALITY_ERROR * ql {
        return Err(Error::analysis_failed(format!(
            "the fit knows Ql to {:.0}%, more than {:.0}%",
            100.0 * error("Ql") / ql,
            100.0 * MAX_QUALITY_ERROR
        )));
    }
    Ok(())
}

/// The bound of the fit's `Ql` that the fitted one is within a hundredth of, if it is at one.
fn find_bound_reached(
    frequencies: &[f64],
    s21: &[Complex64],
    ql: f64,
) -> Result<Option<f64>, Error> {
    let bounds = resonator::guess(frequencies, s21)?;
    let Some(parameter) = bounds.iter().find(|parameter| parameter.name == "Ql") else {
        return Ok(None);
    };
    Ok([parameter.min, parameter.max]
        .into_iter()
        .find(|bound| (ql / bound - 1.0).abs() < 0.01))
}

/// The frequency at the bottom of the fitted dip, which its asymmetry, `theta`, moves from `fr`.
fn get_dip_frequency(fits: &Fits) -> f64 {
    let [fr, ql, qe, theta] = ["fr", "Ql", "Qe", "theta"].map(|name| fits[name].value);
    if theta == 0.0 {
        return fr;
    }
    let (sin, cos) = theta.sin_cos();
    fr / (4.0 * qe * ql * sin)
        * (4.0 * qe * ql * sin - 2.0 * qe * cos
            + ql
            + (4.0 * qe * qe - 4.0 * qe * ql * cos + ql * ql).sqrt())
}
