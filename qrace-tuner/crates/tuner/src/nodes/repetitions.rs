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

//! What `motzoi_parameter` and `n_rabi_oscillations` share: pulses repeated in groups that leave the qubit
//! in its ground state when the swept value is right, and only there, however many groups are played.

use num_complex::Complex64;

use super::common::{get_numbers_or, get_variable, get_vertex, is_rising};
use crate::Error;
use crate::fit::Dataset;
use crate::state::Record;

/// The most a sweep's least distance from the ground state may be, as a part of its greatest: more, and
/// the readout does not tell the right value from the rest.
const MAX_DISTANCE_RATIO: f64 = 0.5;
/// How many times the noise the readouts must move over the sweep.
const MIN_SWING: f64 = 3.0;
/// The most times a pair is repeated.
const MAX_REPETITIONS: f64 = 50.0;

/// The record's `x_repetitions`, or `default`: at least two, each a whole number from 1 to 50, rising;
/// after 0, a row with no pulses, which measures the ground state.
pub fn get_repetitions(record: &Record, qubit: &str, default: &[f64]) -> Result<Vec<f64>, Error> {
    let repetitions = get_numbers_or(record, qubit, "x_repetitions", default)?;
    let is_whole = |count: &f64| count.fract() == 0.0 && (1.0..=MAX_REPETITIONS).contains(count);
    if repetitions.len() < 2 || !repetitions.iter().all(is_whole) || !is_rising(&repetitions) {
        return Err(Error::invalid_input(format!(
            "{qubit} x_repetitions are {repetitions:?}: give at least 2, each a whole number from 1 to \
             {MAX_REPETITIONS}, rising"
        )));
    }
    let mut with_ground = vec![0.0];
    with_ground.extend(repetitions);
    Ok(with_ground)
}

/// The swept value at which the readouts after each number of repetitions are nearest the ground state,
/// the mean of the row with none: their distances from it summed, at the sweep's point where the sum is
/// least, refined between that point's neighbours. Where the readouts only agree with each other, the
/// qubit is turned by whole turns between them, not back to its ground state.
pub fn get_nearest_ground(dataset: &Dataset, qubit: &str) -> Result<f64, Error> {
    let (values, axes) = get_variable(dataset, qubit)?;
    let [repetitions, sweep] = axes.as_slice() else {
        return Err(Error::invalid_input(format!(
            "y{qubit} is not over repetitions and a sweep"
        )));
    };
    if repetitions.first() != Some(&0.0) || repetitions.len() < 2 || sweep.len() < 3 {
        return Err(Error::invalid_input(format!(
            "y{qubit} is over repetitions {repetitions:?}: give 0 first, for the ground state, and \
             others after it, over at least 3 points"
        )));
    }
    let ground_row = &values[..sweep.len()];
    let ground = ground_row.iter().sum::<Complex64>() / sweep.len() as f64;
    let distances = get_distances(values, ground, sweep.len(), repetitions.len());
    let (index, least) = (distances.iter().copied().enumerate())
        .min_by(|(_, a), (_, b)| a.total_cmp(b))
        .unwrap_or((0, 0.0));
    let noise = get_noise(ground_row, ground, repetitions.len());
    check_returns(&distances, least, noise)?;
    if index == 0 || index == sweep.len() - 1 {
        return Err(Error::analysis_failed(format!(
            "the readouts are nearest the ground state at the sweep's end, {}: the value may be beyond \
             it",
            sweep[index]
        )));
    }
    Ok(get_vertex(
        &sweep[index - 1..=index + 1],
        &distances[index - 1..=index + 1],
    ))
}

/// At each of the sweep's `points`, the distances from the ground state of the rows after the first, summed.
fn get_distances(values: &[Complex64], ground: Complex64, points: usize, rows: usize) -> Vec<f64> {
    (0..points)
        .map(|point| {
            (1..rows)
                .map(|row| (values[row * points + point] - ground).norm())
                .sum()
        })
        .collect()
}

/// The noise of a sum of distances: the ground state's readouts spread about their mean by the noise, and
/// each of the `rows` after theirs adds its own.
fn get_noise(ground_row: &[Complex64], ground: Complex64, rows: usize) -> f64 {
    let spread = (ground_row.iter())
        .map(|value| (value - ground).norm_sqr())
        .sum::<f64>()
        / ground_row.len() as f64;
    spread.sqrt() * (rows - 1) as f64
}

/// That the sweep brings the readouts back to the ground state: their distances differ by more than the
/// noise, and the least is well below the greatest.
fn check_returns(distances: &[f64], least: f64, noise: f64) -> Result<(), Error> {
    let mut greatest: f64 = 0.0;
    for distance in distances {
        greatest = greatest.max(*distance);
    }
    if greatest - least < MIN_SWING * noise || least > MAX_DISTANCE_RATIO * greatest {
        return Err(Error::analysis_failed(format!(
            "the readouts are {least:.3e} from the ground state at the nearest and {greatest:.3e} at \
             the furthest: the sweep does not bring them back to it"
        )));
    }
    Ok(())
}
