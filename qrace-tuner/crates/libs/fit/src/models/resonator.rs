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
// 1. Redistributions of source code must retain the above copyright notice, this
//    list of conditions and the following disclaimer.
// 2. Redistributions in binary form must reproduce the above copyright notice, this
//    list of conditions and the following disclaimer in the documentation and/or
//    other materials provided with the distribution.
// 3. Neither the name of the copyright holder nor the names of its contributors may
//    be used to endorse or promote products derived from this software without
//    specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND
// ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
// WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED.
// IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT,
// INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT
// NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR
// PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY,
// WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE)
// ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
// POSSIBILITY OF SUCH DAMAGE.

//! A hanger resonator's S21: its dip, as quantify-core's `ResonatorModel`.

use std::collections::BTreeMap;
use std::f64::consts::FRAC_PI_2;

use num_complex::Complex64;

use crate::Error;
use crate::least_squares::{self, Fit, Fitted, Parameter};

/// The model's parameters, in the order `get_s21` takes them.
pub const PARAMETERS: [&str; 8] = ["fr", "Ql", "Qe", "A", "theta", "phi_v", "phi_0", "alpha"];

/// The S21 of a hanger (λ/4) resonator at `frequency`: eq. S4 of Bruno et al. (2015), arXiv:1502.04082.
///
/// `parameters` are, in order: the resonance `fr`, the loaded and the external quality factors `Ql` and
/// `Qe`, the amplitude `A`, the impedance mismatch `theta`, the phase's slope `phi_v` and offset `phi_0`
/// that the cables add, and the amplitude's slope `alpha`.
pub fn get_s21(frequency: f64, parameters: &[f64; 8]) -> Complex64 {
    let [fr, ql, qe, a, theta, phi_v, phi_0, alpha] = parameters;
    let detuning = (frequency - fr) / fr;
    let slope = 1.0 + alpha * detuning;
    let hanger = 1.0
        - ql / qe * Complex64::from_polar(1.0, *theta) / Complex64::new(1.0, 2.0 * ql * detuning);
    let delay = Complex64::from_polar(1.0, phi_v * frequency + phi_0);
    a * slope * hanger * delay
}

/// The first guess of each parameter, and its bounds, from a sweep that spans the whole dip and samples it
/// finely enough.
pub fn guess(frequencies: &[f64], s21: &[Complex64]) -> Result<Vec<Parameter>, Error> {
    check_sweep(frequencies, s21)?;
    let (f_min, f_max) = get_range(frequencies);
    let fr = frequencies[get_minimum_index(s21)];
    let q_min = 0.1 * fr / (f_max - f_min);
    let smallest_step = (frequencies.windows(2))
        .map(|pair| pair[1] - pair[0])
        .fold(f64::INFINITY, f64::min);
    let q_max = fr / smallest_step;
    let q = (q_min * q_max).sqrt();
    let (phi_0, phi_v) = guess_phase(frequencies, s21);
    let amplitude = s21.iter().map(|value| value.norm()).sum::<f64>() / s21.len() as f64;
    Ok(vec![
        Parameter::bounded("fr", fr, f_min, f_max),
        Parameter::bounded("Ql", q * 1.01, q_min, q_max),
        Parameter::bounded("Qe", q * 0.99, 0.0, f64::INFINITY),
        Parameter::bounded("A", amplitude, 0.0, f64::INFINITY),
        Parameter::bounded("theta", 0.0, -FRAC_PI_2, FRAC_PI_2),
        Parameter::new("phi_v", phi_v),
        Parameter::new("phi_0", phi_0),
        Parameter::bounded("alpha", 0.0, -1.0, 1.0),
    ])
}

/// The model fitted to `s21` from its first guess.
///
/// `phi_0` is thousands of radians that `phi_v f` takes back, and the two move together so closely that a
/// fit of them can stop in the flat valley of `alpha` and `theta` short of its floor, by a few percent of
/// chi-square, where rounding decides. So the fit goes on from there with the phase about the sweep's
/// middle, `phi_v (f - f_c) + phi_c`, which moves along the valley further; the lower of the two is kept,
/// the second fitted again as the model is from where it ended, for the errors of `phi_0`.
pub fn fit(frequencies: &[f64], s21: &[Complex64]) -> Result<Fitted, Error> {
    let parameters = guess(frequencies, s21)?;
    let residuals = |values: &[f64]| get_residuals(frequencies, s21, values);
    let direct = least_squares::fit(&parameters, residuals)?;
    let (f_min, f_max) = get_range(frequencies);
    let middle = (f_min + f_max) / 2.0;
    let (phi_v, phi_0) = (5, 6);
    debug_assert_eq!((PARAMETERS[phi_v], PARAMETERS[phi_0]), ("phi_v", "phi_0"));
    // The same fit with `phi_0` replaced by the phase at the middle, from where the direct fit ended.
    let start = move_phase(&parameters, &direct.parameters, middle);
    let centred = least_squares::fit(&start, |values| {
        let mut values = values.to_vec();
        values[phi_0] -= values[phi_v] * middle;
        residuals(&values)
    });
    let Ok(centred) = centred else {
        return Ok(direct);
    };
    if centred.chi_square >= direct.chi_square {
        return Ok(direct);
    }
    let start = move_phase(&parameters, &centred.parameters, -middle);
    let mut fitted = least_squares::fit(&start, residuals)?;
    fitted.evaluations += direct.evaluations + centred.evaluations;
    Ok(fitted)
}

/// The differences between the model at `values` and `s21`: the real and imaginary part of each point.
fn get_residuals(frequencies: &[f64], s21: &[Complex64], values: &[f64]) -> Vec<f64> {
    // The fit gives as many values as there are parameters, as an array of that length.
    let Ok(values) = <&[f64; 8]>::try_from(values) else {
        return vec![f64::NAN; 2 * s21.len()];
    };
    // The fit's inner loop: `flat_map` turns each point into its two residuals.
    (frequencies.iter().zip(s21))
        .flat_map(|(&frequency, measured)| {
            let difference = get_s21(frequency, values) - measured;
            [difference.re, difference.im]
        })
        .collect()
}

/// The `parameters` starting at the fitted `values`, `phi_0` moved by `phi_v` times `by`.
fn move_phase(parameters: &[Parameter], values: &BTreeMap<String, Fit>, by: f64) -> Vec<Parameter> {
    let get_value = |parameter: &Parameter| match values.get(&parameter.name) {
        Some(fit) => fit.value,
        None => parameter.value,
    };
    let mut phi_v = 0.0;
    for parameter in parameters {
        if parameter.name == "phi_v" {
            phi_v = get_value(parameter);
        }
    }
    let mut moved = Vec::new();
    for parameter in parameters {
        let mut value = get_value(parameter);
        if parameter.name == "phi_0" {
            value += phi_v * by;
        }
        moved.push(Parameter {
            value,
            ..parameter.clone()
        });
    }
    moved
}

/// The index of the smallest `|s21|`.
pub fn get_minimum_index(s21: &[Complex64]) -> usize {
    (0..s21.len())
        .min_by(|&a, &b| s21[a].norm().total_cmp(&s21[b].norm()))
        .unwrap_or_default()
}

fn check_sweep(frequencies: &[f64], s21: &[Complex64]) -> Result<(), Error> {
    if frequencies.len() != s21.len() {
        return Err(Error::invalid_input(format!(
            "{} frequencies for {} values of S21",
            frequencies.len(),
            s21.len()
        )));
    }
    if frequencies.len() < PARAMETERS.len() {
        return Err(Error::invalid_input(format!(
            "{} frequencies are too few to fit a resonator",
            frequencies.len()
        )));
    }
    let is_finite = |value: &Complex64| value.is_finite();
    if !frequencies.iter().all(|f| f.is_finite()) || !s21.iter().all(is_finite) {
        return Err(Error::invalid_input(
            "the sweep holds values that are not finite",
        ));
    }
    if !frequencies.windows(2).all(|pair| pair[1] > pair[0]) {
        return Err(Error::invalid_input(
            "the frequencies do not rise: each must be above the one before",
        ));
    }
    if frequencies[0] <= 0.0 {
        return Err(Error::invalid_input(
            "the frequencies are not all above zero",
        ));
    }
    Ok(())
}

fn get_range(frequencies: &[f64]) -> (f64, f64) {
    let (mut min, mut max) = (f64::INFINITY, f64::NEG_INFINITY);
    for &frequency in frequencies {
        (min, max) = (min.min(frequency), max.max(frequency));
    }
    (min, max)
}

/// The phase's offset and slope, from the median step between phases.
fn guess_phase(frequencies: &[f64], s21: &[Complex64]) -> (f64, f64) {
    let phases: Vec<f64> = s21.iter().map(|value| value.arg()).collect();
    let get_steps = |values: &[f64]| values.windows(2).map(|pair| pair[1] - pair[0]).collect();
    let phi_v = get_median(get_steps(&phases)) / get_median(get_steps(frequencies));
    let phi_0 = phases[0] - phi_v * frequencies[0];
    (phi_0, phi_v)
}

/// numpy's median: the mean of the middle two of an even count.
fn get_median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let middle = values.len() / 2;
    if values.len().is_multiple_of(2) {
        (values[middle - 1] + values[middle]) / 2.0
    } else {
        values[middle]
    }
}
