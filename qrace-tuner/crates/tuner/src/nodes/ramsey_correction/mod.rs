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
//! `ramsey_correction`: Ramsey fringes at drive frequencies around the qubit's, whose frequency vanishes at
//! the qubit's.

use super::common::{get_numbers_or, get_projection, get_variable};
use super::{Element, Node};
use crate::config::DeviceConfig;
use crate::fit::Dataset;
use crate::fit::least_squares::{self, Fitted, Parameter};
use crate::fit::models::oscillation;
use crate::state::{Record, get_number};
use crate::{Error, Fits};

/// tergite-tuner's detunings of the drive from the qubit, which hold for any qubit its spectroscopy found.
const DEFAULT_DETUNINGS: [f64; 6] = [-2.1e6, -1.3e6, -0.5e6, 0.3e6, 1.1e6, 1.9e6];
/// tergite-tuner's delays: from 4 ns to 2 µs, every 96 ns.
const FIRST_DELAY: f64 = 4e-9;
const DELAY_STEP: f64 = 96e-9;
const DELAYS: usize = 22;
/// The fewest drive frequencies whose fringes must be fitted.
const MIN_FITTED: usize = 3;
/// The most the qubit frequency's error may be, as a part of the smallest step between drive frequencies.
const MAX_ERROR: f64 = 0.1;

pub const NODE: Node = Node {
    name: "ramsey_correction",
    program: include_str!("program.qasm"),
    sweeps: &["ramsey_frequencies", "ramsey_delays"],
    outer_sweeps: 0,
    outer_fields: &[],
    reads_from: &[],
    depends_on: &["rabi_oscillations"],
    needs: &["clock_freqs:f01", "rxy:duration", "rxy:amp180"],
    repetitions: 1024,
    keeps_shots: false,
    element: Element::Qubit,
    keeps_fields: &[],
    get_inputs: None,
    settings: &["detunings", "delays"],
    get_points: get_sweeps,
    analyse,
    stored: &[("frequency", "clock_freqs:f01")],
};

/// The drive at each of `detunings` from the qubit's `clock_freqs:f01`, and `delays`.
fn get_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    let delays: Vec<f64> = (0..DELAYS)
        .map(|index| FIRST_DELAY + DELAY_STEP * index as f64)
        .collect();
    get_ramsey_sweeps(qubit, record, "clock_freqs:f01", &delays)
}

/// The drive frequencies, the record's `frequency` detuned by each of `detunings`, and the `delays`, or
/// `default_delays`.
pub(super) fn get_ramsey_sweeps(
    qubit: &str,
    record: &Record,
    frequency: &str,
    default_delays: &[f64],
) -> Result<Vec<Vec<f64>>, Error> {
    let frequency = get_number(record, qubit, frequency)?;
    let detunings = get_numbers_or(record, qubit, "detunings", &DEFAULT_DETUNINGS)?;
    let delays = get_numbers_or(record, qubit, "delays", default_delays)?;
    if detunings.len() < MIN_FITTED || !detunings.windows(2).all(|pair| pair[1] > pair[0]) {
        return Err(Error::invalid_input(format!(
            "{qubit} detunings are {detunings:?}: give at least {MIN_FITTED}, each above the one before"
        )));
    }
    if delays.len() < 2 * oscillation::DECAYING_COSINE.len()
        || !delays.windows(2).all(|pair| pair[1] > pair[0])
        || delays[0] < 0.0
    {
        return Err(Error::invalid_input(format!(
            "{qubit} delays are {} values: give at least {}, from 0, each above the one before",
            delays.len(),
            2 * oscillation::DECAYING_COSINE.len()
        )));
    }
    Ok(vec![
        detunings
            .iter()
            .map(|detuning| frequency + detuning)
            .collect(),
        delays,
    ])
}

/// `frequency`: where the fringes' frequency, fitted at each drive frequency, goes to 0. It is the distance
/// of the drive from the qubit, so the drive frequencies on either side of the qubit fall on a V whose
/// slopes are 1 and whose point is the qubit's frequency.
pub fn analyse(dataset: &Dataset, qubit: &str) -> Result<Fits, Error> {
    let (values, axes) = get_variable(dataset, qubit)?;
    let [frequencies, delays] = axes.as_slice() else {
        return Err(Error::invalid_input(format!(
            "y{qubit} is not over a frequency and a delay"
        )));
    };
    let fit = get_frequency(frequencies, delays, values)?;
    Ok([("frequency".to_string(), fit)].into())
}

/// The qubit's frequency, from its fringes at each drive frequency over the delays: `values`, a row of the
/// delays for each drive frequency.
pub(super) fn get_frequency(
    frequencies: &[f64],
    delays: &[f64],
    values: &[num_complex::Complex64],
) -> Result<crate::fit::Fit, Error> {
    let fringes = get_fringes(frequencies, delays, values);
    if fringes.len() < MIN_FITTED {
        return Err(Error::analysis_failed(format!(
            "the fringes of {} drive frequencies were fitted, fewer than {MIN_FITTED}",
            fringes.len()
        )));
    }
    let first = frequencies[0];
    let last = frequencies[frequencies.len() - 1];
    let start = find_start(&fringes, first, last).ok_or_else(|| {
        Error::analysis_failed("the fringes put the qubit outside the drive frequencies")
    })?;
    let parameters = [Parameter::bounded("frequency", start, first, last)];
    let fitted = least_squares::fit(&parameters, |values| {
        (fringes.iter())
            .map(|(drive, fringe, error)| ((drive - values[0]).abs() - fringe) / error)
            .collect()
    })?;
    let fit = fitted.parameters["frequency"];
    check_frequency(fit, frequencies)?;
    Ok(fit)
}

/// A drive frequency, its fringes' frequency and that frequency's error.
type Fringe = (f64, f64, f64);

/// The fringes of each drive frequency that could be fitted.
fn get_fringes(
    frequencies: &[f64],
    delays: &[f64],
    values: &[num_complex::Complex64],
) -> Vec<Fringe> {
    let mut fringes = Vec::new();
    for (&frequency, row) in frequencies.iter().zip(values.chunks(delays.len())) {
        if let Some((value, error)) = get_fringe_frequency(delays, &get_projection(row)) {
            fringes.push((frequency, value, error));
        }
    }
    fringes
}

/// Each drive frequency, less and more its fringes' frequency, is where the qubit may be: the one of these the
/// V fits best, of those within the drive frequencies, to start the fit at.
fn find_start(fringes: &[Fringe], first: f64, last: f64) -> Option<f64> {
    let get_chi = |qubit: f64| -> f64 {
        (fringes.iter())
            .map(|(drive, fringe, error)| (((drive - qubit).abs() - fringe) / error).powi(2))
            .sum()
    };
    let mut candidates = Vec::new();
    for (drive, fringe, _) in fringes {
        candidates.extend([drive - fringe, drive + fringe]);
    }
    (candidates.into_iter())
        .filter(|candidate| (first..=last).contains(candidate))
        .min_by(|a, b| get_chi(*a).total_cmp(&get_chi(*b)))
}

/// That the fit knows the qubit's frequency to a tenth of the smallest step between drive frequencies.
fn check_frequency(fit: crate::fit::Fit, frequencies: &[f64]) -> Result<(), Error> {
    let first = frequencies[0];
    let last = frequencies[frequencies.len() - 1];
    let mut step = f64::INFINITY;
    for pair in frequencies.windows(2) {
        step = step.min(pair[1] - pair[0]);
    }
    // A fit pinned at a bound is not where the V fits best, and its error, through the bound, is no error.
    if [first, last]
        .iter()
        .any(|bound| (fit.value - bound).abs() < MAX_ERROR * step)
    {
        return Err(Error::analysis_failed(format!(
            "the fringes put the qubit at {:.0} Hz, the end of the drive frequencies: its fit does not know it",
            fit.value
        )));
    }
    match fit.error {
        Some(error) if error.is_finite() && error <= MAX_ERROR * step => Ok(()),
        _ => Err(Error::analysis_failed(format!(
            "the fit knows the qubit's frequency to {:?} Hz, more than {} Hz",
            fit.error,
            MAX_ERROR * step
        ))),
    }
}

/// The fringes' frequency and its error: a decaying cosine's, or, where the fringes do not decay over the
/// delays, so that the fit takes their time to no end and cannot give errors, a cosine's.
fn get_fringe_frequency(delays: &[f64], signal: &[f64]) -> Option<(f64, f64)> {
    let guess = oscillation::guess_decaying_cosine(delays, signal).ok()?;
    if let Ok(decaying) = oscillation::fit_decaying_cosine(delays, signal, &guess)
        && let Some(found) = get_known_frequency(&decaying)
    {
        return Some(found);
    }
    let cosine = &guess[..oscillation::COSINE.len()];
    let fitted = oscillation::fit_cosine(delays, signal, cosine).ok()?;
    get_known_frequency(&fitted)
}

/// A fit's frequency and its error, if it has one.
fn get_known_frequency(fitted: &Fitted) -> Option<(f64, f64)> {
    let fit = fitted.parameters["frequency"];
    let error = fit
        .error
        .filter(|error| error.is_finite() && *error > 0.0)?;
    Some((fit.value, error))
}
