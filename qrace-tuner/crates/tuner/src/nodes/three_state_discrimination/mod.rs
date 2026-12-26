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

//! `three_state_discrimination`: the boundaries that tell each qubit's shots in 0, 1 and 2 apart, at its
//! three-state readout.

use num_complex::Complex64;

use super::common::{get_analysis_error, get_fit_without_error, get_labels, get_variable};
use super::{Element, Node};
use crate::config::DeviceConfig;
use crate::fit::Dataset;
use crate::fit::discriminant::{self, ThreeStates};
use crate::state::Record;
use crate::{Error, Fits};

/// tergite-tuner's shots of each state.
const SHOTS: u32 = 1000;
/// The fewest shots of each state a discriminant is fitted to: of fewer, it tells them apart by chance.
const MIN_SHOTS: usize = 10;
/// The lowest fidelity of a discriminant that tells the states apart: chance is a third.
const MIN_FIDELITY: f64 = 0.5;

pub const NODE: Node = Node {
    name: "three_state_discrimination",
    program: include_str!("program.qasm"),
    sweeps: &["qubit_states"],
    outer_sweeps: 0,
    outer_fields: &[],
    reads_from: &[
        (
            "clock_freqs:readout",
            "extended_clock_freqs:readout_3state_opt",
        ),
        ("measure:pulse_amp", "measure_3state_opt:pulse_amp"),
    ],
    depends_on: &["ro_amplitude_three_state_optimization"],
    needs: &[
        "clock_freqs:f01",
        "rxy:duration",
        "rxy:amp180",
        "clock_freqs:f12",
        "r12:ef_duration",
        "r12:ef_amp180",
        "extended_clock_freqs:readout_3state_opt",
        "measure_3state_opt:pulse_amp",
    ],
    repetitions: SHOTS,
    keeps_shots: true,
    element: Element::Qubit,
    keeps_fields: &[],
    get_inputs: None,
    settings: &[],
    get_points: get_sweeps,
    analyse,
    stored: &STORED,
};

/// What tergite-tuner stores of three states' boundaries.
pub(super) const STORED: [(&str, &str); 5] = [
    ("centroid_I", "centroid_I"),
    ("centroid_Q", "centroid_Q"),
    ("omega_01", "omega_01"),
    ("omega_12", "omega_12"),
    ("omega_20", "omega_20"),
];

/// The three states.
fn get_sweeps(
    _qubit: &str,
    _record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    Ok(vec![vec![0.0, 1.0, 2.0]])
}

/// The discriminant of the shots, and its boundaries as rays from where they meet: `centroid_I`,
/// `centroid_Q`, and `omega_01`, `omega_12` and `omega_20` in degrees; and `fidelity`.
pub fn analyse(dataset: &Dataset, qubit: &str) -> Result<Fits, Error> {
    let (values, axes) = get_variable(dataset, qubit)?;
    let [states, shots] = axes.as_slice() else {
        return Err(Error::invalid_input(format!(
            "y{qubit} is not over states and shots"
        )));
    };
    check_states(states, qubit)?;
    let (found, fidelity) = get_discriminant(values, shots.len())?;
    get_fits(&found, fidelity)
}

/// That the dataset's states are 0, 1 and 2.
pub(super) fn check_states(states: &[f64], qubit: &str) -> Result<(), Error> {
    if states != [0.0, 1.0, 2.0] {
        return Err(Error::invalid_input(format!(
            "y{qubit} is over states {states:?}: give 0, 1 and 2"
        )));
    }
    Ok(())
}

/// The discriminant of the shots of states 0, 1 and 2, `count` of each in turn, and its fidelity. Fewer than
/// 10 shots of each are `InvalidInput`; a fidelity of 0.5 or below, where chance is a third, is
/// `AnalysisFailed`.
pub(super) fn get_discriminant(
    values: &[Complex64],
    count: usize,
) -> Result<(ThreeStates, f64), Error> {
    if count < MIN_SHOTS {
        return Err(Error::invalid_input(format!(
            "{count} shots of each state are too few to tell them apart: give at least {MIN_SHOTS}"
        )));
    }
    let labels = get_labels(3, count);
    let found = discriminant::fit_three(values, &labels).map_err(get_analysis_error)?;
    let fidelity = found
        .get_fidelity(values, &labels)
        .map_err(get_analysis_error)?;
    if fidelity <= MIN_FIDELITY {
        return Err(Error::analysis_failed(format!(
            "the shots are read as their states {fidelity} of the time, little better than chance, a third"
        )));
    }
    Ok((found, fidelity))
}

/// The fits of a discriminant of three states: its boundaries and its fidelity.
pub(super) fn get_fits(found: &ThreeStates, fidelity: f64) -> Result<Fits, Error> {
    let sectors = found.get_sectors().map_err(get_analysis_error)?;
    let [omega_01, omega_12, omega_20] = sectors.omegas;
    Ok([
        (
            "centroid_I".to_string(),
            get_fit_without_error(sectors.centroid.re),
        ),
        (
            "centroid_Q".to_string(),
            get_fit_without_error(sectors.centroid.im),
        ),
        ("omega_01".to_string(), get_fit_without_error(omega_01)),
        ("omega_12".to_string(), get_fit_without_error(omega_12)),
        ("omega_20".to_string(), get_fit_without_error(omega_20)),
        ("fidelity".to_string(), get_fit_without_error(fidelity)),
    ]
    .into())
}
