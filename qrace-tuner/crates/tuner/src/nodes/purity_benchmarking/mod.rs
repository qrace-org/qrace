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

//! `purity_benchmarking`: how much of a qubit's Cliffords' error is incoherent, from how fast random
//! sequences of them lose the purity of its state.

use num_complex::Complex64;

use super::common::{check_finite, get_analysis_error, get_variable};
use super::randomized_benchmarking::{
    check_lengths, get_known_p, get_lengths, get_seeds, get_sequence_inputs,
};
use super::{Element, Node};
use crate::config::DeviceConfig;
use crate::fit::Dataset;
use crate::fit::models::decay;
use crate::state::Record;
use crate::{Error, Fits};

/// tergite-tuner's seeds, lengths and repetitions.
const DEFAULT_SEEDS: f64 = 4.0;
const DEFAULT_LENGTHS: [f64; 8] = [0.0, 2.0, 4.0, 8.0, 16.0, 128.0, 256.0, 512.0];
const REPETITIONS: u32 = 500;
/// The sequence measured along x, y and z, and the qubit in 0 and in 1.
const BASES: [f64; 5] = [0.0, 1.0, 2.0, 3.0, 4.0];
/// The bases of the qubit in 0 and in 1.
const GROUND_BASIS: usize = 3;
const EXCITED_BASIS: usize = 4;
/// Where the fit of the purity's decay starts its `p`, and which of its points, from the last, it takes for
/// its offset.
const P_GUESS: f64 = 0.95;
const OFFSET_GUESS: usize = 4;

pub const NODE: Node = Node {
    name: "purity_benchmarking",
    program: include_str!("program.qasm"),
    sweeps: &["seeds", "bases", "number_of_cliffords"],
    // A run of each length: a program holds the turns of one sequence, not of all.
    outer_sweeps: 3,
    outer_fields: &[],
    reads_from: &[],
    depends_on: &["t2_echo"],
    needs: &["clock_freqs:f01", "rxy:duration", "rxy:amp180"],
    repetitions: REPETITIONS,
    keeps_shots: false,
    element: Element::Qubit,
    keeps_fields: &[],
    get_inputs: Some(get_inputs),
    settings: &["seeds", "number_of_cliffords"],
    get_points: get_sweeps,
    analyse,
    stored: &[("purity_fidelity", "purity_fidelity")],
};

/// `seeds` seeds from 0, tergite-tuner's 4 unless given; the bases; and the lengths `number_of_cliffords`.
fn get_sweeps(
    qubit: &str,
    record: &Record,
    _device: &DeviceConfig,
) -> Result<Vec<Vec<f64>>, Error> {
    Ok(vec![
        get_seeds(qubit, record, DEFAULT_SEEDS)?,
        BASES.to_vec(),
        get_lengths(qubit, record, &DEFAULT_LENGTHS)?,
    ])
}

/// The turns of a run's sequence, with no element that inverts it: of its length, of those drawn one after
/// another from the run's seed, one of each length, as tergite-tuner's.
fn get_inputs(
    qubit: &str,
    record: &Record,
    points: &[Vec<f64>],
) -> Result<Vec<(&'static str, Vec<f64>)>, Error> {
    let lengths = get_lengths(qubit, record, &DEFAULT_LENGTHS)?;
    Ok(get_sequence_inputs(
        points[0][0],
        None,
        false,
        &lengths,
        &points[2],
    ))
}

/// The purity of the qubit's state after each length, `x² + y² + z²` of its Bloch vector, averaged over the
/// seeds; then `A p^m + B` fitted to it over the lengths `m`, as tergite-tuner's. `purity_fidelity` is `p`,
/// the unitarity of a Clifford: 1 for an error that is wholly coherent.
///
/// Each seed's S21 is turned into the share in 1 by where the qubit in 0 and in 1 reads, averaged over the
/// lengths: tergite-tuner measures each once a run.
pub fn analyse(dataset: &Dataset, qubit: &str) -> Result<Fits, Error> {
    let (values, axes) = get_variable(dataset, qubit)?;
    let [seeds, bases, lengths] = axes.as_slice() else {
        return Err(Error::invalid_input(format!(
            "y{qubit} is not over seeds, bases and lengths"
        )));
    };
    if *bases != BASES {
        return Err(Error::invalid_input(format!(
            "y{qubit} is over bases {bases:?}: give {BASES:?}"
        )));
    }
    check_lengths(lengths, qubit)?;
    check_finite(values, qubit, "value")?;
    let mut purities = vec![0.0; lengths.len()];
    for seed in values.chunks(lengths.len() * BASES.len()) {
        add_purities(&mut purities, seed, seeds.len())?;
    }
    let fitted = decay::fit_power_decay_from(
        lengths,
        &purities,
        purities[0],
        P_GUESS,
        Some(purities[purities.len() - OFFSET_GUESS]),
    )
    .map_err(get_analysis_error)?;
    let p = get_known_p(&fitted, lengths, qubit)?;
    Ok([("purity_fidelity".to_string(), p)].into())
}

/// Adds one seed's purity at each length, over the number of `seeds`, to `purities`. `values` holds a row of
/// the lengths for each basis.
fn add_purities(purities: &mut [f64], values: &[Complex64], seeds: usize) -> Result<(), Error> {
    let count = purities.len();
    let rows: Vec<&[Complex64]> = values.chunks(count).collect();
    let ground = rows[GROUND_BASIS].iter().sum::<Complex64>() / count as f64;
    let excited = rows[EXCITED_BASIS].iter().sum::<Complex64>() / count as f64;
    let contrast = excited - ground;
    if contrast.norm() == 0.0 {
        return Err(Error::analysis_failed(
            "the qubit in 0 and in 1 reads the same, so no share in 1 is known",
        ));
    }
    let get_share =
        |value: Complex64| ((value - ground) * contrast.conj()).re / contrast.norm_sqr();
    for (index, purity) in purities.iter_mut().enumerate() {
        *purity += (0..3)
            .map(|basis| (2.0 * get_share(rows[basis][index]) - 1.0).powi(2))
            .sum::<f64>()
            / seeds as f64;
    }
    Ok(())
}
