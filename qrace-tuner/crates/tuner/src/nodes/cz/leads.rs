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

//! Each qubit's shares of 0, 1 and 2 from its shots, and the pair's leads towards the CZ's other state.

use super::super::common::{check_finite, get_variable};
use super::super::coupler_spectroscopy::get_roles;
use super::super::randomized_benchmarking::get_sectors;
use crate::Error;
use crate::fit::Dataset;

/// A qubit's sweeps, and its shares of 0, 1 and 2 at each of their points.
pub(super) type Shares = (Vec<Vec<f64>>, Vec<[f64; 3]>);

/// The pair's leads at each point: how far each qubit has gone from 1 to the state the CZ takes it to, summed,
/// from -2, both in 1, to 2. The qubit that goes to 2 is the one more often found there, so that the coupler's
/// path, through |20> or |02>, is read from the data, where tergite-tuner's configuration gives it.
pub(super) fn get_leads(
    dataset: &Dataset,
    coupler: &str,
) -> Result<(Vec<Vec<f64>>, Vec<f64>), Error> {
    let [control, target] = get_roles(dataset, coupler)?;
    let (sweeps, control) = get_shares(dataset, &control)?;
    let (other, target) = get_shares(dataset, &target)?;
    if sweeps != other || control.len() != target.len() {
        return Err(Error::invalid_input(format!(
            "{coupler}'s control and target qubit are not over the same sweeps"
        )));
    }
    let total =
        |shares: &[[f64; 3]], state: usize| shares.iter().map(|share| share[state]).sum::<f64>();
    let (control_end, target_end) = if total(&control, 2) >= total(&target, 2) {
        (2, 0)
    } else {
        (0, 2)
    };
    let leads = (control.iter().zip(&target))
        .map(|(control, target)| control[control_end] - control[1] + target[target_end] - target[1])
        .collect();
    Ok((sweeps, leads))
}

/// A qubit's shares of 0, 1 and 2 at each point of its sweeps, from its shots, the last axis.
pub(super) fn get_shares(dataset: &Dataset, element: &str) -> Result<Shares, Error> {
    let (values, axes) = get_variable(dataset, element)?;
    let Some((shots, sweeps)) = axes.split_last() else {
        return Err(Error::invalid_input(format!("y{element} is over no axes")));
    };
    check_finite(values, element, "shot")?;
    let sectors = get_sectors(dataset, element)?;
    let mut shares = Vec::with_capacity(values.len() / shots.len());
    for point in values.chunks(shots.len()) {
        let mut counts = [0.0; 3];
        for shot in point {
            counts[usize::from(sectors.get_state(*shot))] += 1.0;
        }
        shares.push(counts.map(|count| count / point.len() as f64));
    }
    let sweeps = sweeps.iter().map(|axis| axis.to_vec()).collect();
    Ok((sweeps, shares))
}
