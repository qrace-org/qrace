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

//! `punchout`: the strongest readout that leaves the resonator dispersive. A readout too strong for the
//! transmon to shift the resonator moves its dip to its bare frequency. Each amplitude is a run of its own,
//! whose device file reads out at it.

use num_complex::Complex64;

use super::common::{
    check_span, get_fit_without_error, get_linspace_around, get_numbers, get_points, get_variable,
    is_rising,
};
use super::resonator_spectroscopy;
use super::{Element, Node};
use crate::config::DeviceConfig;
use crate::fit::Dataset;
use crate::state::{Record, get_number};
use crate::{Error, Fits};

/// tergite-tuner's number of frequencies.
const DEFAULT_POINTS: f64 = 91.0;
/// How far the dip may move from the weakest readout's, in its linewidths: tergite-tuner's 0.1 MHz, from
/// one amplitude to the next, at its chip's linewidth of 0.27 MHz.
const MAX_SHIFT: f64 = 0.4;

pub const NODE: Node = Node {
    name: "punchout",
    program: include_str!("program.qasm"),
    sweeps: &["ro_amplitudes", "ro_frequencies"],
    outer_sweeps: 1,
    outer_fields: &[("ro_amplitudes", "measure:pulse_amp")],
    reads_from: &[],
    depends_on: &[],
    needs: &[],
    repetitions: 1024,
    keeps_shots: false,
    element: Element::Qubit,
    keeps_fields: &[],
    get_inputs: None,
    settings: &["frequency_span", "frequency_points", "ro_amplitudes"],
    get_points: get_sweeps,
    analyse,
    stored: &[("amplitude", "measure:pulse_amp")],
};

/// `ro_amplitudes`, each above 0 and within full scale, rising, and `frequency_points` frequencies over
/// `frequency_span`, one chip's, around `clock_freqs:readout`.
fn get_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    let centre = get_number(record, qubit, "clock_freqs:readout")?;
    let span = get_number(record, qubit, "frequency_span")?;
    let points = get_points(record, qubit, "frequency_points", 8.0, DEFAULT_POINTS)?;
    check_span(qubit, span, centre)?;
    let amplitudes = get_amplitude_sweep(qubit, record)?;
    let frequencies = get_linspace_around(centre, span, points);
    Ok(vec![amplitudes, frequencies])
}

/// `ro_amplitudes`: at least 2, rising, above 0 and within full scale.
fn get_amplitude_sweep(qubit: &str, record: &Record) -> Result<Vec<f64>, Error> {
    let amplitudes = get_numbers(record, qubit, "ro_amplitudes")?;
    if amplitudes.len() < 2
        || !is_rising(&amplitudes)
        || amplitudes[0] <= 0.0
        || amplitudes[amplitudes.len() - 1] > 1.0
    {
        return Err(Error::invalid_input(format!(
            "{qubit} ro_amplitudes are {amplitudes:?}: give at least 2, rising, above 0 and within full scale"
        )));
    }
    Ok(amplitudes)
}

/// `amplitude`: the strongest readout before the first whose dip has moved more than 0.4 of a linewidth
/// from the weakest's, or the strongest swept if none has. tergite-tuner compares each dip with the one
/// before it, so that what it finds depends on the sweep's step. An amplitude whose resonator cannot be
/// fitted is left out, as in tergite-tuner. `frequency` is the dip at that amplitude, and `shift` the
/// furthest a dip moved, in linewidths.
pub fn analyse(dataset: &Dataset, qubit: &str) -> Result<Fits, Error> {
    let (values, axes) = get_variable(dataset, qubit)?;
    let [amplitudes, frequencies] = axes.as_slice() else {
        return Err(Error::invalid_input(format!(
            "y{qubit} is not over an amplitude and a frequency"
        )));
    };
    let dips = fit_dips(amplitudes, frequencies, values);
    if dips.is_empty() {
        return Err(Error::analysis_failed(
            "no amplitude's resonator could be fitted",
        ));
    }
    if dips.len() < 2 {
        return Err(Error::analysis_failed(
            "one amplitude's resonator could be fitted: a shift needs two",
        ));
    }
    let shifts = get_shifts(&dips);
    let last = shifts
        .iter()
        .position(|shift| *shift > MAX_SHIFT)
        .unwrap_or(dips.len());
    if last == 0 {
        return Err(Error::analysis_failed("the weakest readout's dip moved"));
    }
    let dip = &dips[last - 1];
    let mut furthest: f64 = 0.0;
    for shift in shifts {
        furthest = furthest.max(shift);
    }
    Ok([
        (
            "amplitude".to_string(),
            get_fit_without_error(dip.amplitude),
        ),
        (
            "frequency".to_string(),
            get_fit_without_error(dip.fits["frequency"].value),
        ),
        ("shift".to_string(), get_fit_without_error(furthest)),
    ]
    .into())
}

/// The fit of the resonator's dip at one readout amplitude.
struct Dip {
    amplitude: f64,
    fits: Fits,
}

/// The dip of each amplitude whose resonator can be fitted, weakest readout first.
fn fit_dips(amplitudes: &[f64], frequencies: &[f64], values: &[Complex64]) -> Vec<Dip> {
    let mut dips = Vec::new();
    for (amplitude, row) in amplitudes.iter().zip(values.chunks(frequencies.len())) {
        if let Ok(fits) = resonator_spectroscopy::analyse_s21(frequencies, row) {
            dips.push(Dip {
                amplitude: *amplitude,
                fits,
            });
        }
    }
    dips
}

/// How far each dip is from the first, in the first's linewidths.
fn get_shifts(dips: &[Dip]) -> Vec<f64> {
    let reference = dips[0].fits["frequency"].value;
    let linewidth = reference / dips[0].fits["Ql"].value;
    (dips.iter())
        .map(|dip| (dip.fits["frequency"].value - reference).abs() / linewidth)
        .collect()
}
