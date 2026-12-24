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
//! `qubit_01_spectroscopy`: the readout over the drive's frequency and amplitude, whose peak is the qubit's
//! frequency from 0 to 1.

use num_complex::Complex64;

use super::common::{get_linspace, get_median, get_numbers, get_points, get_variable, get_vertex};
use super::{Element, Node};
use crate::config::DeviceConfig;
use crate::fit::{Dataset, Fit};
use crate::state::{Record, get_number};
use crate::{Error, Fits};

/// tergite-tuner's number of frequencies, which holds for any chip.
const DEFAULT_POINTS: f64 = 71.0;
/// How many times the noise a peak must stand above the rest of its sweep.
const MIN_PEAK: f64 = 6.0;
/// How many times the median absolute deviation the standard deviation of normal noise is.
const DEVIATIONS_PER_MAD: f64 = 1.4826;

pub const NODE: Node = Node {
    name: "qubit_01_spectroscopy",
    program: include_str!("program.qasm"),
    sweeps: &["spec_amplitudes", "spec_frequencies"],
    outer_sweeps: 0,
    outer_fields: &[],
    reads_from: &[],
    depends_on: &["resonator_spectroscopy"],
    needs: &["clock_freqs:f01", "spec:spec_duration"],
    repetitions: 1024,
    keeps_shots: false,
    element: Element::Qubit,
    keeps_fields: &[],
    get_inputs: None,
    settings: &["frequency_span", "frequency_points", "spec_amplitudes"],
    get_points: get_sweeps,
    analyse,
    stored: &[
        ("frequency", "clock_freqs:f01"),
        ("amplitude", "spec:spec_ampl_optimal"),
    ],
};

/// `spec_amplitudes`, which are one chip's, and `frequency_points` frequencies over `frequency_span`
/// around the qubit's `clock_freqs:f01`: its `VNA_f01_frequency` until a run finds it.
fn get_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    get_spectroscopy_sweeps(qubit, record, "clock_freqs:f01")
}

/// The sweeps of a spectroscopy around the record's `centre`: `spec_amplitudes`, and `frequency_points`
/// frequencies over `frequency_span`.
pub(super) fn get_spectroscopy_sweeps(
    qubit: &str,
    record: &Record,
    centre: &str,
) -> Result<Vec<Vec<f64>>, Error> {
    let centre = get_number(record, qubit, centre)?;
    let span = get_number(record, qubit, "frequency_span")?;
    let points = get_points(record, qubit, "frequency_points", 3.0, DEFAULT_POINTS)?;
    if span <= 0.0 || span / 2.0 >= centre {
        return Err(Error::invalid_input(format!(
            "{qubit} sweeps {span} Hz around {centre} Hz: give a span above 0 that keeps every frequency above 0"
        )));
    }
    let amplitudes = get_numbers(record, qubit, "spec_amplitudes")?;
    if let Some(amplitude) = amplitudes
        .iter()
        .find(|amplitude| !(-1.0..=1.0).contains(*amplitude))
    {
        return Err(Error::invalid_input(format!(
            "{qubit} spec_amplitudes has {amplitude}, beyond full scale"
        )));
    }
    let frequencies = get_linspace(centre - span / 2.0, centre + span / 2.0, points);
    Ok(vec![amplitudes, frequencies])
}

/// The `frequency` of the clearest peak over all amplitudes, and the spectroscopy `amplitude` it is at.
pub fn analyse(dataset: &Dataset, qubit: &str) -> Result<Fits, Error> {
    let (values, axes) = get_variable(dataset, qubit)?;
    let [amplitudes, frequencies] = axes.as_slice() else {
        return Err(Error::invalid_input(format!(
            "y{qubit} is not over an amplitude and a frequency"
        )));
    };
    if frequencies.len() < 3 {
        return Err(Error::invalid_input(
            "3 frequencies are the fewest a peak is found in",
        ));
    }
    let peaks = (values.chunks(frequencies.len()))
        .map(get_peak)
        .collect::<Vec<_>>();
    let Some((strongest, (index, height))) =
        (peaks.iter().copied().enumerate()).max_by(|(_, (_, a)), (_, (_, b))| a.total_cmp(b))
    else {
        return Err(Error::invalid_input("the dataset has no amplitudes"));
    };
    if height.is_nan() || height < MIN_PEAK {
        return Err(Error::analysis_failed(format!(
            "the clearest peak is {height:.1} times the noise, less than {MIN_PEAK}: no transition is in the sweep"
        )));
    }
    let row = &values[strongest * frequencies.len()..][..frequencies.len()];
    let deviations = get_deviations(row);
    check_falls(&deviations, index)?;
    let frequency = get_vertex(
        &frequencies[index - 1..=index + 1],
        &deviations[index - 1..=index + 1],
    );
    let fits = [
        ("frequency", frequency),
        ("amplitude", amplitudes[strongest]),
    ];
    Ok(fits
        .into_iter()
        .map(|(name, value)| (name.to_string(), Fit { value, error: None }))
        .collect())
}

/// Each point's distance from the sweep's median in the IQ plane.
fn get_deviations(row: &[Complex64]) -> Vec<f64> {
    let centre = Complex64::new(
        get_median(&row.iter().map(|value| value.re).collect::<Vec<_>>()),
        get_median(&row.iter().map(|value| value.im).collect::<Vec<_>>()),
    );
    row.iter().map(|value| (value - centre).norm()).collect()
}

/// The point furthest from the rest, and how many times the noise its distance is above theirs.
pub(super) fn get_peak(row: &[Complex64]) -> (usize, f64) {
    let deviations = get_deviations(row);
    let median = get_median(&deviations);
    let spread: Vec<f64> = deviations
        .iter()
        .map(|deviation| (deviation - median).abs())
        .collect();
    let noise = DEVIATIONS_PER_MAD * get_median(&spread);
    let (index, peak) = (deviations.iter().copied().enumerate())
        .max_by(|(_, a), (_, b)| a.total_cmp(b))
        .unwrap_or((0, 0.0));
    (index, (peak - median) / noise)
}

/// A transition outside the sweep shows as the side of a peak: it does not fall to half its height on both
/// sides within the sweep.
fn check_falls(deviations: &[f64], index: usize) -> Result<(), Error> {
    let median = get_median(deviations);
    let half = median + (deviations[index] - median) / 2.0;
    let falls = |side: &[f64]| side.iter().any(|deviation| *deviation < half);
    if !falls(&deviations[..index]) || !falls(&deviations[index + 1..]) {
        return Err(Error::analysis_failed(
            "the clearest peak does not fall to half its height on both sides within the sweep: the \
             transition may be outside it",
        ));
    }
    Ok(())
}
