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

//! `motzoi_parameter`: the DRAG coefficient that keeps a pi pulse's phase. Pairs of pi pulses about
//! opposite axes, x then -x and y then -y, repeated: they undo each other but for the phase errors that the
//! qubit's second excited state gives a pulse whose coefficient is wrong, which add up.

use super::common::{get_fit_without_error, get_linspace, get_number_or, get_points};
use super::repetitions;
use super::{Element, Node};
use crate::config::DeviceConfig;
use crate::fit::Dataset;
use crate::state::Record;
use crate::{Error, Fits};

/// tergite-tuner's sweep: 40 coefficients from -0.4 to 0.1. A coefficient is a beta over the pulse's sigma,
/// `-1 / (4π α σ)` for an anharmonicity α: from -0.02 to -0.25 for a transmon's α and the σ of a pulse of
/// tens of nanoseconds, so it holds for any chip.
const DEFAULT_FIRST: f64 = -0.4;
const DEFAULT_LAST: f64 = 0.1;
const DEFAULT_POINTS: f64 = 40.0;
/// tergite-tuner's: 1, 7 and 13 times the four pulses.
const DEFAULT_REPETITIONS: [f64; 3] = [1.0, 7.0, 13.0];

pub const NODE: Node = Node {
    name: "motzoi_parameter",
    program: include_str!("program.qasm"),
    sweeps: &["X_repetitions", "mw_motzois"],
    outer_sweeps: 0,
    outer_fields: &[],
    reads_from: &[],
    depends_on: &["ramsey_correction"],
    needs: &["clock_freqs:f01", "rxy:duration", "rxy:amp180"],
    repetitions: 1024,
    keeps_shots: false,
    element: Element::Qubit,
    keeps_fields: &[],
    get_inputs: None,
    settings: &["motzoi_min", "motzoi_max", "motzoi_points", "x_repetitions"],
    get_points: get_sweeps,
    analyse,
    stored: &[("motzoi", "rxy:motzoi")],
};

/// The repetitions and coefficients of the pi pulse.
fn get_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    get_motzoi_sweeps(
        qubit,
        record,
        [DEFAULT_FIRST, DEFAULT_LAST, DEFAULT_POINTS],
        &DEFAULT_REPETITIONS,
    )
}

/// The repetitions, and `motzoi_points` coefficients from `motzoi_min` to `motzoi_max`, or `defaults`: the
/// first, the last and how many.
pub(super) fn get_motzoi_sweeps(
    qubit: &str,
    record: &Record,
    defaults: [f64; 3],
    default_repetitions: &[f64],
) -> Result<Vec<Vec<f64>>, Error> {
    let first = get_number_or(record, qubit, "motzoi_min", defaults[0])?;
    let last = get_number_or(record, qubit, "motzoi_max", defaults[1])?;
    let points = get_points(record, qubit, "motzoi_points", 5.0, defaults[2])?;
    if first.is_nan() || last.is_nan() || first >= last || first.abs().max(last.abs()) > 10.0 {
        return Err(Error::invalid_input(format!(
            "{qubit} motzoi_min and motzoi_max are {first} and {last}: give the first below the last, \
             each within 10"
        )));
    }
    let repetitions = repetitions::get_repetitions(record, qubit, default_repetitions)?;
    Ok(vec![repetitions, get_linspace(first, last, points)])
}

/// `motzoi`: the coefficient at which the readouts after each number of repetitions are nearest the
/// ground state, where the pairs undo each other. tergite-tuner takes the point where the readout's magnitude, summed over the
/// repetitions, is least.
pub fn analyse(dataset: &Dataset, qubit: &str) -> Result<Fits, Error> {
    let motzoi = repetitions::get_nearest_ground(dataset, qubit)?;
    Ok([("motzoi".to_string(), get_fit_without_error(motzoi))].into())
}
