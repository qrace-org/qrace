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

//! `n_rabi_oscillations`: the pi pulse's amplitude, finer than `rabi_oscillations` finds it. An even
//! number of pulses, repeated: at the pi amplitude they turn the qubit whole turns, and an error adds up
//! with each.

use super::common::{get_fit_without_error, get_linspace, get_number_or, get_points};
use super::repetitions;
use super::{Element, Node};
use crate::config::DeviceConfig;
use crate::fit::Dataset;
use crate::state::{Record, get_number};
use crate::{Error, Fits};

/// How far the sweep goes either side of `rxy:amp180`, as a part of it: tergite-tuner's ±0.045 at the pi
/// amplitude of its chip, 0.73.
const DEFAULT_SPAN: f64 = 0.06;
/// tergite-tuner's: 30 amplitudes.
const DEFAULT_POINTS: f64 = 30.0;
/// tergite-tuner's: 1, 7, 13 and 19 times two pulses.
const DEFAULT_REPETITIONS: [f64; 4] = [1.0, 7.0, 13.0, 19.0];

pub const NODE: Node = Node {
    name: "n_rabi_oscillations",
    program: include_str!("program.qasm"),
    sweeps: &["X_repetitions", "mw_amplitudes"],
    outer_sweeps: 0,
    outer_fields: &[],
    reads_from: &[],
    depends_on: &["motzoi_parameter"],
    needs: &["clock_freqs:f01", "rxy:duration", "rxy:amp180"],
    repetitions: 1024,
    keeps_shots: false,
    element: Element::Qubit,
    keeps_fields: &[],
    get_inputs: None,
    settings: &["amplitude_span", "amplitude_points", "x_repetitions"],
    get_points: get_sweeps,
    analyse,
    stored: &[("amp180", "rxy:amp180")],
};

/// The repetitions, and amplitudes around the pi amplitude.
fn get_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    get_n_rabi_sweeps(
        qubit,
        record,
        "rxy:amp180",
        DEFAULT_POINTS,
        &DEFAULT_REPETITIONS,
    )
}

/// The repetitions, and `amplitude_points` amplitudes, or `default_points`, within `amplitude_span` of the
/// record's pi amplitude at `pi`.
pub(super) fn get_n_rabi_sweeps(
    qubit: &str,
    record: &Record,
    pi: &str,
    default_points: f64,
    default_repetitions: &[f64],
) -> Result<Vec<Vec<f64>>, Error> {
    let amp180 = get_number(record, qubit, pi)?;
    let span = get_number_or(record, qubit, "amplitude_span", DEFAULT_SPAN)?;
    let points = get_points(record, qubit, "amplitude_points", 5.0, default_points)?;
    let (first, last) = (amp180 * (1.0 - span), amp180 * (1.0 + span));
    if !(span > 0.0 && span < 1.0) || last > 1.0 {
        return Err(Error::invalid_input(format!(
            "{qubit} amplitude_span is {span}: give one above 0 and below 1, which with {pi}, {amp180}, \
             stays within full scale"
        )));
    }
    let repetitions = repetitions::get_repetitions(record, qubit, default_repetitions)?;
    Ok(vec![repetitions, get_linspace(first, last, points)])
}

/// `amp180`: the amplitude at which the readouts after each number of repetitions are nearest the ground
/// state, where the pulses turn whole turns. tergite-tuner takes the point where the readout's magnitude, summed over the
/// repetitions, is least.
pub fn analyse(dataset: &Dataset, qubit: &str) -> Result<Fits, Error> {
    let amp180 = repetitions::get_nearest_ground(dataset, qubit)?;
    Ok([("amp180".to_string(), get_fit_without_error(amp180))].into())
}
