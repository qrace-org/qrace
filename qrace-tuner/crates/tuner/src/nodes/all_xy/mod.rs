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

//! `all_xy`: how far the qubit's gates are from right. Pairs of pi and pi-half turns about x and y, 21 of
//! them, which leave the qubit in its ground state, on the equator or in its excited state: a pulse's
//! amplitude, its DRAG coefficient or its frequency wrong each moves a different set of them.

use num_complex::Complex64;

use super::common::get_variable;
use super::{Element, Node};
use crate::config::DeviceConfig;
use crate::fit::{Dataset, Fit};
use crate::state::Record;
use crate::{Error, Fits};

/// The pairs, as tergite-tuner's, then the ground and the excited state, to scale the rest by.
const POINTS: usize = 23;
/// The excited state's population each pair leaves: five none, twelve half, four all.
const IDEAL: [f64; 21] = [
    0.0, 0.0, 0.0, 0.0, 0.0, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 1.0, 1.0,
    1.0, 1.0,
];

pub const NODE: Node = Node {
    name: "all_xy",
    program: include_str!("program.qasm"),
    sweeps: &["XY_pairs"],
    outer_sweeps: 0,
    outer_fields: &[],
    reads_from: &[],
    depends_on: &["n_rabi_oscillations"],
    needs: &["clock_freqs:f01", "rxy:duration", "rxy:amp180"],
    repetitions: 1024,
    keeps_shots: false,
    element: Element::Qubit,
    keeps_fields: &[],
    get_inputs: None,
    settings: &[],
    get_points: get_sweeps,
    analyse,
    stored: &[("all_xy_error", "all_xy_error")],
};

/// The place of each pair, and of the two states.
fn get_sweeps(
    _qubit: &str,
    _record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    Ok(vec![(0..POINTS).map(|index| index as f64).collect()])
}

/// `all_xy_error`: how far the excited state's population after each pair is from what it should be, on
/// average; its error is their spread. The population is the readout's place between the ground state's
/// and the excited state's.
pub fn analyse(dataset: &Dataset, qubit: &str) -> Result<Fits, Error> {
    let (values, axes) = get_variable(dataset, qubit)?;
    if axes.len() != 1 || values.len() != POINTS {
        return Err(Error::invalid_input(format!(
            "y{qubit} has {} values: give the {POINTS} of the pairs and the two states",
            values.len()
        )));
    }
    let (ground, excited) = (values[POINTS - 2], values[POINTS - 1]);
    if (excited - ground).norm() == 0.0 {
        return Err(Error::analysis_failed(
            "the ground and the excited state read out the same",
        ));
    }
    let deviations = get_deviations(values, ground, excited);
    let error = get_mean_and_spread(&deviations);
    Ok([("all_xy_error".to_string(), error)].into())
}

/// How far the population after each pair is from its ideal. The population is the readout's place on the
/// line from the ground state's to the excited state's: 0 at one, 1 at the other.
fn get_deviations(values: &[Complex64], ground: Complex64, excited: Complex64) -> Vec<f64> {
    (values.iter().zip(IDEAL))
        .map(|(value, ideal)| (((value - ground) / (excited - ground)).re - ideal).abs())
        .collect()
}

/// The mean of the deviations, with their spread as its error.
fn get_mean_and_spread(deviations: &[f64]) -> Fit {
    let count = deviations.len() as f64;
    let mean = deviations.iter().sum::<f64>() / count;
    let spread = (deviations
        .iter()
        .map(|deviation| (deviation - mean).powi(2))
        .sum::<f64>()
        / count)
        .sqrt();
    Fit {
        value: mean,
        error: Some(spread),
    }
}
