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

use super::Node;
use super::common::{get_linspace, get_numbers_or, get_points, get_variable};
use super::resonator_spectroscopy;
use crate::config::DeviceConfig;
use crate::fit::{Dataset, Fit};
use crate::state::{Record, get_number};
use crate::{Error, Fits};

/// tergite-tuner's amplitudes: 7 from 0.004 to 0.1.
const DEFAULT_AMPLITUDES: [f64; 7] = [0.004, 0.02, 0.036, 0.052, 0.068, 0.084, 0.1];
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
    depends_on: &[],
    needs: &[],
    repetitions: 1024,
    keeps_shots: false,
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
    if span <= 0.0 || span / 2.0 >= centre {
        return Err(Error::invalid_input(format!(
            "{qubit} sweeps {span} Hz around {centre} Hz: give a span above 0 that keeps every frequency above 0"
        )));
    }
    let amplitudes = get_numbers_or(record, qubit, "ro_amplitudes", &DEFAULT_AMPLITUDES)?;
    let is_rising = amplitudes.windows(2).all(|pair| pair[1] > pair[0]);
    if amplitudes.len() < 2
        || !is_rising
        || amplitudes[0] <= 0.0
        || amplitudes[amplitudes.len() - 1] > 1.0
    {
        return Err(Error::invalid_input(format!(
            "{qubit} ro_amplitudes are {amplitudes:?}: give at least 2, rising, above 0 and within full scale"
        )));
    }
    let frequencies = get_linspace(centre - span / 2.0, centre + span / 2.0, points);
    Ok(vec![amplitudes, frequencies])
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
    let dips: Vec<(f64, Fits)> = (amplitudes.iter().zip(values.chunks(frequencies.len())))
        .filter_map(|(amplitude, row)| {
            Some((
                *amplitude,
                resonator_spectroscopy::analyse_s21(frequencies, row).ok()?,
            ))
        })
        .collect();
    let [(_, weakest), ..] = dips.as_slice() else {
        return Err(Error::analysis_failed(
            "no amplitude's resonator could be fitted",
        ));
    };
    if dips.len() < 2 {
        return Err(Error::analysis_failed(
            "one amplitude's resonator could be fitted: a shift needs two",
        ));
    }
    let reference = weakest["frequency"].value;
    let linewidth = reference / weakest["Ql"].value;
    let shifts: Vec<f64> = (dips.iter())
        .map(|(_, fits)| (fits["frequency"].value - reference).abs() / linewidth)
        .collect();
    let last = shifts
        .iter()
        .position(|shift| *shift > MAX_SHIFT)
        .unwrap_or(dips.len());
    if last == 0 {
        return Err(Error::analysis_failed("the weakest readout's dip moved"));
    }
    let (amplitude, fits) = &dips[last - 1];
    let shift = shifts.iter().copied().fold(0.0, f64::max);
    let fit = |value| Fit { value, error: None };
    Ok([
        ("amplitude".to_string(), fit(*amplitude)),
        ("frequency".to_string(), fit(fits["frequency"].value)),
        ("shift".to_string(), fit(shift)),
    ]
    .into())
}
