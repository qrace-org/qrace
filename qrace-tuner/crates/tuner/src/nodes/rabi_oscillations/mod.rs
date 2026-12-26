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

//! `rabi_oscillations`: the readout over the amplitude of the qubit's drive, whose first half period is the
//! amplitude of its pi pulse.

use std::f64::consts::PI;

use super::common::{get_linspace, get_number_or, get_points, get_projection, get_variable};
use super::{Element, Node};
use crate::config::DeviceConfig;
use crate::fit::models::oscillation;
use crate::fit::{Dataset, Fit, Fitted};
use crate::state::Record;
use crate::{Error, Fits};

/// tergite-tuner's sweep: 61 amplitudes from 0.002 to 0.9, near the instrument's full scale, so it holds
/// for any chip whose pi pulse the instrument can give.
const DEFAULT_POINTS: f64 = 61.0;
const FIRST_AMPLITUDE: f64 = 0.002;
const DEFAULT_LAST_AMPLITUDE: f64 = 0.9;
/// The most the oscillation's frequency's error may be, as a part of it.
const MAX_FREQUENCY_ERROR: f64 = 0.05;
/// How many times the noise the oscillation must swing.
const MIN_SWING: f64 = 3.0;

pub const NODE: Node = Node {
    name: "rabi_oscillations",
    program: include_str!("program.qasm"),
    sweeps: &["mw_amplitudes"],
    outer_sweeps: 0,
    outer_fields: &[],
    reads_from: &[],
    depends_on: &["qubit_01_spectroscopy"],
    needs: &["clock_freqs:f01", "rxy:duration"],
    repetitions: 1024,
    keeps_shots: false,
    element: Element::Qubit,
    keeps_fields: &[],
    get_inputs: None,
    settings: &["amplitude_points", "amplitude_max"],
    get_points: get_sweeps,
    analyse,
    stored: &[("amp180", "rxy:amp180")],
};

/// The amplitudes of the drive.
fn get_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    get_amplitudes(qubit, record, DEFAULT_LAST_AMPLITUDE)
}

/// `amplitude_points` amplitudes from 0.002 to `amplitude_max`, or `default_last`.
pub(super) fn get_amplitudes(
    qubit: &str,
    record: &Record,
    default_last: f64,
) -> Result<Vec<Vec<f64>>, Error> {
    let points = get_points(record, qubit, "amplitude_points", 5.0, DEFAULT_POINTS)?;
    let last = get_number_or(record, qubit, "amplitude_max", default_last)?;
    if !(FIRST_AMPLITUDE < last && last <= 1.0) {
        return Err(Error::invalid_input(format!(
            "{qubit} amplitude_max is {last}: give one above {FIRST_AMPLITUDE} and at most 1"
        )));
    }
    Ok(vec![get_linspace(FIRST_AMPLITUDE, last, points)])
}

/// `amp180`: half the period of a cosine fitted to the readout, which is at its least with no drive.
pub fn analyse(dataset: &Dataset, qubit: &str) -> Result<Fits, Error> {
    let (values, axes) = get_variable(dataset, qubit)?;
    let [amplitudes] = axes.as_slice() else {
        return Err(Error::invalid_input(format!(
            "y{qubit} is not over one amplitude"
        )));
    };
    let signal = get_projection(values);
    let fitted = fit_rabi(amplitudes, &signal)?;
    let error = check_oscillation(&fitted, signal.len())?;
    add_pi_amplitude(fitted, amplitudes, error)
}

/// The cosine fitted to the readout over the amplitudes.
fn fit_rabi(amplitudes: &[f64], signal: &[f64]) -> Result<Fitted, Error> {
    let mut parameters = oscillation::guess_cosine(amplitudes, signal)?;
    // As tergite-tuner's RabiModel: the readout is at its least with no drive.
    parameters[2].value = PI;
    parameters[2].vary = false;
    Ok(oscillation::fit_cosine(amplitudes, signal, &parameters)?)
}

/// Adds `amp180`, half the cosine's period, to its fits; its error follows from the frequency's `error`.
fn add_pi_amplitude(fitted: Fitted, amplitudes: &[f64], error: f64) -> Result<Fits, Error> {
    let frequency = fitted.parameters["frequency"];
    let amp180 = 1.0 / (2.0 * frequency.value);
    if !(amplitudes[0]..=amplitudes[amplitudes.len() - 1]).contains(&amp180) {
        return Err(Error::analysis_failed(format!(
            "the pi amplitude, {amp180:.3}, is outside the sweep"
        )));
    }
    let mut fits = fitted.parameters;
    let amplitude = Fit {
        value: amp180,
        error: Some(amp180 * error / frequency.value),
    };
    fits.insert("amp180".into(), amplitude);
    Ok(fits)
}

/// That the fit knows the period of the oscillation, and it swings by more than the noise of `count` points:
/// the frequency's error.
fn check_oscillation(fitted: &Fitted, count: usize) -> Result<f64, Error> {
    let fits = &fitted.parameters;
    let (frequency, swing) = (fits["frequency"], fits["amplitude"].value);
    let Some(error) = frequency.error.filter(|error| error.is_finite()) else {
        return Err(Error::analysis_failed(
            "the fit cannot say how well it knows the oscillation's period",
        ));
    };
    if error > MAX_FREQUENCY_ERROR * frequency.value {
        return Err(Error::analysis_failed(format!(
            "the fit knows the oscillation's period to {:.0}%, more than {:.0}%",
            100.0 * error / frequency.value,
            100.0 * MAX_FREQUENCY_ERROR
        )));
    }
    let noise = (fitted.chi_square / count as f64).sqrt();
    if swing < MIN_SWING * noise {
        return Err(Error::analysis_failed(format!(
            "the oscillation swings {swing:.3e}, less than {MIN_SWING} times the noise of {noise:.3e}"
        )));
    }
    Ok(error)
}
