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

//! `cz_calibration`: the working point whose conditional phase is nearest 180 degrees.

use serde_json::Value;

use super::super::common::{
    get_attributes, get_coupler_attribute, get_fit_without_error, get_numbers,
};
use super::super::coupler_spectroscopy::get_roles;
use super::super::randomized_benchmarking::SECTORS;
use super::super::{Element, Node};
use super::ramsey::{RAMSEY_SHOTS, get_fringe_phase, get_ones, get_phases, get_pulse_inputs};
use super::{NEEDS, READS_FROM, get_parking_current};
use crate::config::DeviceConfig;
use crate::fit::Dataset;
use crate::state::Record;
use crate::{Error, Fits};

/// tergite-tuner's Ramsey phases of the calibration, in degrees: 30 over more than a turn.
const RAMSEY_PHASES: [f64; 3] = [0.0, 420.0, 30.0];

pub const CZ_CALIBRATION: Node = Node {
    name: "cz_calibration",
    program: include_str!("calibration.qasm"),
    sweeps: &["cz_working_indices", "control_ons", "ramsey_phases"],
    // A run of each working point, at its frequency and duration.
    outer_sweeps: 1,
    outer_fields: &[],
    reads_from: &READS_FROM,
    depends_on: &["cz_chevron"],
    needs: &NEEDS,
    repetitions: RAMSEY_SHOTS,
    keeps_shots: true,
    element: Element::Coupler {
        get_currents: get_parking_current,
        search: None,
    },
    keeps_fields: &SECTORS,
    get_inputs: Some(get_working_point),
    settings: &["phase_points"],
    get_points: get_calibration_sweeps,
    analyse: analyse_calibration,
    stored: &[
        ("cz_pulse_frequency", "cz_pulse_frequency"),
        ("cz_pulse_duration", "cz_pulse_duration"),
        ("cz_phase", "cz_phase"),
    ],
};

/// The working point whose conditional phase is nearest 180 degrees, and that phase.
pub fn analyse_calibration(dataset: &Dataset, coupler: &str) -> Result<Fits, Error> {
    let [_, target] = get_roles(dataset, coupler)?;
    let ramseys = get_ramseys(dataset, &target)?;
    let frequencies = get_attribute_list(dataset, &target, "cz_working_frequencies")?;
    let durations = get_attribute_list(dataset, &target, "cz_working_durations")?;
    let Some((index, conditional)) = find_nearest_180(&ramseys.ones, &ramseys.phases) else {
        return Err(Error::analysis_failed(format!(
            "{coupler}: no working point's Ramsey of {target} shows a fringe with the control in 0 and in 1"
        )));
    };
    let point = ramseys.points[index] as usize;
    let (Some(frequency), Some(duration)) = (frequencies.get(point), durations.get(point)) else {
        return Err(Error::invalid_input(format!(
            "y{target} keeps no working point {point}"
        )));
    };
    Ok([
        (
            "cz_pulse_frequency".to_string(),
            get_fit_without_error(*frequency),
        ),
        (
            "cz_pulse_duration".to_string(),
            get_fit_without_error(*duration),
        ),
        ("cz_phase".to_string(), get_fit_without_error(conditional)),
    ]
    .into())
}

/// The target's Ramseys: the working points measured, the phases, and its share of 1 at each working point,
/// state of the control and phase.
struct Ramseys {
    points: Vec<f64>,
    phases: Vec<f64>,
    ones: Vec<f64>,
}

/// The target's Ramseys in the dataset.
fn get_ramseys(dataset: &Dataset, target: &str) -> Result<Ramseys, Error> {
    let (sweeps, ones) = get_ones(dataset, target)?;
    let [currents, points, ons, phases] = sweeps.as_slice() else {
        return Err(Error::invalid_input(format!(
            "y{target} is not over a current, working points, the control's states and phases"
        )));
    };
    if currents.len() != 1 || ons.len() != 2 || phases.len() < 4 {
        return Err(Error::invalid_input(format!(
            "y{target} is over {} currents, {} states of the control and {} phases: give 1, 2 and at least 4",
            currents.len(),
            ons.len(),
            phases.len()
        )));
    }
    Ok(Ramseys {
        points: points.clone(),
        phases: phases.clone(),
        ones,
    })
}

/// The coupler's working points from `cz_chevron`, as many frequencies as durations.
fn get_working_points(qubit: &str, record: &Record) -> Result<(Vec<f64>, Vec<f64>), Error> {
    let frequencies = get_numbers(record, qubit, "coupler:cz_working_frequencies")?;
    let durations = get_numbers(record, qubit, "coupler:cz_working_durations")?;
    if frequencies.is_empty() || frequencies.len() != durations.len() {
        return Err(Error::invalid_input(format!(
            "{qubit}'s coupler has {} cz_working_frequencies and {} cz_working_durations: give as many of \
             each, at least one",
            frequencies.len(),
            durations.len()
        )));
    }
    Ok((frequencies, durations))
}

/// Each working point, by its place in the coupler's lists; the control in 0, then in 1; and tergite-tuner's
/// Ramsey phases.
fn get_calibration_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    let (frequencies, _) = get_working_points(qubit, record)?;
    let indices = (0..frequencies.len()).map(|index| index as f64).collect();
    Ok(vec![
        indices,
        vec![0.0, 1.0],
        get_phases(qubit, record, RAMSEY_PHASES)?,
    ])
}

/// The run's working point: the frequency and duration of its place in the coupler's lists.
fn get_working_point(
    qubit: &str,
    record: &Record,
    sweeps: &[Vec<f64>],
) -> Result<Vec<(&'static str, Vec<f64>)>, Error> {
    let (frequencies, durations) = get_working_points(qubit, record)?;
    let index = match sweeps.first() {
        Some(points) if !points.is_empty() => points[0],
        _ => -1.0,
    };
    if !(index >= 0.0 && index.fract() == 0.0 && (index as usize) < frequencies.len()) {
        return Err(Error::invalid_input(format!(
            "{qubit}'s run is of working point {index}, which its coupler does not have"
        )));
    }
    let index = index as usize;
    get_pulse_inputs(qubit, record, frequencies[index], durations[index])
}

/// A list of the coupler's record, which the dataset keeps in each of its qubits' attributes.
fn get_attribute_list(dataset: &Dataset, element: &str, field: &str) -> Result<Vec<f64>, Error> {
    let attributes = get_attributes(dataset, element);
    let missing = || Error::invalid_input(format!("y{element} keeps no list {field}"));
    let Some(Value::Array(values)) = get_coupler_attribute(attributes, field) else {
        return Err(missing());
    };
    let numbers: Option<Vec<f64>> = values.iter().map(Value::as_f64).collect();
    numbers.ok_or_else(missing)
}

/// The place of the working point whose conditional phase is nearest 180 degrees, and that phase; `ones` holds
/// each point's Ramsey with the control in 0, then in 1.
fn find_nearest_180(ones: &[f64], phases: &[f64]) -> Option<(usize, f64)> {
    let mut best: Option<(f64, usize, f64)> = None;
    for (index, rows) in ones.chunks(2 * phases.len()).enumerate() {
        let (off, on) = rows.split_at(phases.len());
        let (Ok(off), Ok(on)) = (get_fringe_phase(phases, off), get_fringe_phase(phases, on))
        else {
            continue;
        };
        let conditional = (on - off).rem_euclid(360.0);
        let distance = (conditional - 180.0).abs();
        if best.is_none_or(|(least, ..)| distance < least) {
            best = Some((distance, index, conditional));
        }
    }
    best.map(|(_, index, conditional)| (index, conditional))
}
