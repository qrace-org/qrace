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

//! `cz_chevron`: the frequencies and durations that take |11> there and back.

use super::super::common::{get_linspace_around, get_points};
use super::super::coupler_spectroscopy::add_list_fits;
use super::super::randomized_benchmarking::SECTORS;
use super::super::{Element, Node};
use super::leads::get_leads;
use super::{
    DURATION_STEP, NEEDS, READS_FROM, SHOTS, get_amplitudes, get_coupler_number,
    get_coupler_number_or, get_durations, get_parking_current,
};
use crate::config::DeviceConfig;
use crate::fit::Dataset;
use crate::fit::models::oscillation;
use crate::state::Record;
use crate::{Error, Fits};

/// tergite-tuner's chevron: 30 frequencies over 6 MHz around the CZ's, and durations from 24 ns, 8 ns apart,
/// to 40 ns past twice the half duration.
const CHEVRON_SPAN: f64 = 6e6;
const CHEVRON_POINTS: f64 = 30.0;
const FIRST_DURATION: f64 = 24e-9;
const DURATION_SLACK: f64 = 40e-9;
/// tergite-tuner's least swing of a chevron's column, of the sum of the two qubits' leads, which swings by 2
/// at most each way.
const MIN_SWING: f64 = 0.3;
/// The most a column's period may be unknown by, as a part of it.
const MAX_PERIOD_ERROR: f64 = 0.1;
/// A CZ's duration is a whole number of these, in ns, as tergite-tuner's.
const DURATION_GRID: f64 = 4.0;

pub const CZ_CHEVRON: Node = Node {
    name: "cz_chevron",
    program: include_str!("chevron.qasm"),
    sweeps: &["cz_frequencies", "cz_durations"],
    // A run of each frequency, as tergite-tuner's: a run holds the pulses of one frequency's durations.
    outer_sweeps: 1,
    outer_fields: &[],
    reads_from: &READS_FROM,
    depends_on: &["cz_parametrization"],
    needs: &NEEDS,
    repetitions: SHOTS,
    keeps_shots: true,
    element: Element::Coupler {
        get_currents: get_parking_current,
        search: None,
    },
    keeps_fields: &SECTORS,
    get_inputs: Some(get_amplitudes),
    settings: &[
        "frequency_span",
        "frequency_points",
        "duration_start",
        "duration_stop",
        "duration_step",
    ],
    get_points: get_chevron_sweeps,
    analyse: analyse_chevron,
    stored: &[
        ("cz_working_frequencies", "cz_working_frequencies"),
        ("cz_working_durations", "cz_working_durations"),
    ],
};

/// Each frequency that takes |11> there and back, and the duration it takes.
pub fn analyse_chevron(dataset: &Dataset, coupler: &str) -> Result<Fits, Error> {
    let (sweeps, leads) = get_leads(dataset, coupler)?;
    let [currents, frequencies, durations] = sweeps.as_slice() else {
        return Err(Error::invalid_input(format!(
            "{coupler}'s qubits are not over a current, frequencies and durations"
        )));
    };
    if currents.len() != 1 || durations.len() < 4 {
        return Err(Error::invalid_input(format!(
            "{coupler}'s qubits are over {} currents and {} durations: give one current and at least 4 \
             durations",
            currents.len(),
            durations.len()
        )));
    }
    let mut working_frequencies = Vec::new();
    let mut working_durations = Vec::new();
    for (frequency, column) in frequencies.iter().zip(leads.chunks(durations.len())) {
        if let Some(duration) = find_working_duration(durations, column) {
            working_frequencies.push(*frequency);
            working_durations.push(duration);
        }
    }
    if working_frequencies.is_empty() {
        return Err(Error::analysis_failed(format!(
            "{coupler}: no frequency takes |11> there and back within the durations, by a swing of at least \
             {MIN_SWING} of the qubits' leads"
        )));
    }
    let mut fits = Fits::new();
    add_list_fits(&mut fits, "cz_working_frequencies", &working_frequencies);
    add_list_fits(&mut fits, "cz_working_durations", &working_durations);
    Ok(fits)
}

/// tergite-tuner's chevron: frequencies around the coupler's `cz_pulse_frequency`, and durations up to 40 ns
/// past twice its `cz_half_duration`, the time to take |11> to the other state.
fn get_chevron_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    let centre = get_coupler_number(record, qubit, "cz_pulse_frequency")?;
    let span = get_coupler_number_or(record, qubit, "frequency_span", CHEVRON_SPAN)?;
    let points = get_points(
        record,
        qubit,
        "coupler:frequency_points",
        2.0,
        CHEVRON_POINTS,
    )?;
    if !(span > 0.0 && span / 2.0 < centre.abs()) {
        return Err(Error::invalid_input(format!(
            "{qubit}'s coupler sweeps {span} Hz around {centre} Hz: give a span above 0 that keeps every \
             frequency on one side of 0"
        )));
    }
    let durations = get_chevron_durations(qubit, record)?;
    let frequencies = get_linspace_around(centre, span, points);
    Ok(vec![frequencies, durations])
}

/// The chevron's durations: from the coupler's `duration_start` to its `duration_stop`, `duration_step`
/// apart, or tergite-tuner's.
fn get_chevron_durations(qubit: &str, record: &Record) -> Result<Vec<f64>, Error> {
    let half = get_coupler_number(record, qubit, "cz_half_duration")?;
    // tergite-tuner's last duration: twice the half, in whole nanoseconds of 4, and 40 ns.
    let last = ((2.0 * half * 1e9).round() / DURATION_GRID).floor() * DURATION_GRID * 1e-9
        + DURATION_SLACK;
    get_durations(
        qubit,
        get_coupler_number_or(record, qubit, "duration_start", FIRST_DURATION)?,
        get_coupler_number_or(record, qubit, "duration_stop", last)?,
        get_coupler_number_or(record, qubit, "duration_step", DURATION_STEP)?,
    )
}

/// The CZ's duration at one frequency: the period of the leads over the durations, in whole nanoseconds of 4;
/// none where they do not oscillate enough, or the period is not known or not within the durations.
fn find_working_duration(durations: &[f64], column: &[f64]) -> Option<f64> {
    let (first, last) = (durations[0], durations[durations.len() - 1]);
    let parameters = oscillation::guess_cosine(durations, column).ok()?;
    let fitted = oscillation::fit_cosine(durations, column, &parameters).ok()?;
    let rate = fitted.parameters["frequency"];
    let swing = fitted.parameters["amplitude"].value.abs();
    let is_known = rate
        .error
        .is_some_and(|error| error < MAX_PERIOD_ERROR * rate.value);
    let period = 1.0 / rate.value;
    let is_working =
        swing >= MIN_SWING && is_known && rate.value > 0.0 && (first..=last).contains(&period);
    if !is_working {
        return None;
    }
    Some((period * 1e9 / DURATION_GRID).round() * DURATION_GRID * 1e-9)
}
