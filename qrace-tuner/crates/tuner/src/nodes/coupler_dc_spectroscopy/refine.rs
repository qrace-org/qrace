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
//
// Modified from tergite_autocalibration/lib/nodes/coupler/spectroscopy of tergite-autocalibration.

//! A curve fitted in full to the crossings and the pulls.

use super::curve::{Curve, get_phase};
use super::pull::{Pull, fit_pull, get_branch};
use super::{Crossing, MAX_TOP, MIN_PEAKS, OFFSETS, PULL_OUTLIER};
use crate::Error;
use crate::fit::least_squares::{self, Parameter};

/// The most an offset fitted may be off, in GHz, to be kept.
const MAX_OFFSET_ERROR: f64 = 0.1;
/// The asymmetries of the SQUID's junctions the fit tries, up to `max_asymmetry`: its curve is
/// `(cos² + d² sin²)^¼`, rounder at its bottom than `sqrt|cos|` as `d` grows.
const ASYMMETRIES: [f64; 7] = [0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6];

/// A curve and its errors.
#[derive(Debug, Clone, Copy)]
pub(super) struct Found {
    pub(super) curve: Curve,
    pub(super) errors: Curve,
    /// The fit's chi-square: of the crossings in steps of the sweep, and of the pulls in steps of theirs.
    pub(super) cost: f64,
    /// Its reduced chi-square, or 1 where it is less: how much more than their steps the residuals scatter.
    pub(super) scatter: f64,
    /// Its errors at its asymmetry alone, which rivals are told apart by: `errors` holds the other
    /// asymmetries' too, which a rival unlike it may be within.
    pub(super) own: Curve,
}

/// The curve `start`, fitted in full at each of [`ASYMMETRIES`] up to `max`, from its fit at the first: the one of the
/// least chi-square, its errors widened to the curves of the others within 1 of it, times its reduced
/// chi-square where its residuals scatter more than their steps, as the crossings tell little of the curve's
/// bottom, where the asymmetry shows.
pub(super) fn fit_asymmetries(
    crossings: &[Crossing],
    pulls: &[(Pull, f64)],
    start: Curve,
    step: f64,
    max: f64,
) -> Result<Found, Error> {
    let symmetric = fit_assigned(crossings, pulls, start, step)?;
    let mut fits = vec![symmetric];
    for asymmetry in ASYMMETRIES[1..]
        .iter()
        .filter(|asymmetry| **asymmetry <= max + 1e-9)
    {
        let start = Curve {
            asymmetry: *asymmetry,
            ..symmetric.curve
        };
        if let Ok(found) = fit_assigned(crossings, pulls, start, step) {
            fits.push(found);
        }
    }
    let best = *(fits.iter())
        .min_by(|a, b| a.cost.total_cmp(&b.cost))
        .expect("the symmetric fit");
    let near: Vec<&Found> = (fits.iter())
        .filter(|found| found.cost <= best.cost + best.scatter)
        .collect();
    let spread = |get: fn(&Curve) -> f64| {
        (near.iter())
            .map(|found| (get(&found.curve) - get(&best.curve)).abs())
            .fold(0.0, f64::max)
    };
    let turns = |curve: &Curve| {
        let turns = (curve.centre - best.curve.centre) / best.curve.period;
        (turns - turns.round()) * best.curve.period
    };
    let centre_spread = (near.iter())
        .map(|found| turns(&found.curve).abs())
        .fold(0.0, f64::max);
    Ok(Found {
        curve: best.curve,
        errors: Curve {
            top: best.errors.top.hypot(spread(|curve| curve.top)),
            centre: best.errors.centre.hypot(centre_spread),
            period: best.errors.period.hypot(spread(|curve| curve.period)),
            offset: best.errors.offset.hypot(spread(|curve| curve.offset)),
            asymmetry: spread(|curve| curve.asymmetry).max(ASYMMETRIES[1] / 2.0),
        },
        cost: best.cost,
        scatter: best.scatter,
        own: best.errors,
    })
}

/// The curve `start`, fitted in full: each crossing's current against where the curve crosses the level and
/// at the side of the top it was nearest at `start`. The offset is fitted where three levels or more are
/// crossed at five crossings or more, if the fit knows it within [`MAX_OFFSET_ERROR`]; else the curve is
/// fitted at each of [`OFFSETS`], and is the middle one's, their spread part of its errors. The top is the
/// one nearest the crossings' middle.
pub(super) fn fit_assigned(
    crossings: &[Crossing],
    pulls: &[(Pull, f64)],
    start: Curve,
    step: f64,
) -> Result<Found, Error> {
    // Each crossing's level, turn and side of the top at `start`.
    let assigned: Vec<(f64, f64, f64, f64)> = (crossings.iter())
        .map(|crossing| {
            let level = (crossing.levels.iter().copied())
                .min_by(|a, b| {
                    start
                        .get_distance(*a, crossing.current)
                        .total_cmp(&start.get_distance(*b, crossing.current))
                })
                .expect("a crossing has a level");
            let turns = (crossing.current - start.centre) / start.period;
            let side = if turns >= turns.round() { 1.0 } else { -1.0 };
            (crossing.current, level, turns.round(), side)
        })
        .collect();
    let mut levels: Vec<f64> = assigned.iter().map(|(_, level, ..)| *level).collect();
    levels.sort_by(f64::total_cmp);
    levels.dedup();
    let highest = levels[levels.len() - 1];
    // The peaks of each pull on the qubit's branch: all at first, then those within `PULL_OUTLIER` of it.
    let all: Vec<Vec<bool>> = (pulls.iter())
        .map(|(pull, _)| vec![true; pull.currents.len()])
        .collect();
    // Each qubit's frequency and coupling to start from, as its pull says at `start`.
    let starts: Vec<(f64, f64)> = (pulls.iter())
        .map(|(pull, median)| {
            let fitted = fit_pull(pull, *median, start.centre, start.period, start.asymmetry);
            let coupling = (fitted.pull * (start.top - start.offset)).sqrt();
            (
                fitted.qubit,
                if coupling.is_finite() && coupling > 1e-3 {
                    coupling.min(0.5)
                } else {
                    0.05
                },
            )
        })
        .collect();
    // The residuals of a curve and each pull's qubit and coupling, `values` after the curve's four.
    let get_residuals = |values: &[f64], kept: &[Vec<bool>]| -> Vec<f64> {
        let curve = Curve {
            top: values[0],
            centre: values[1],
            period: values[2],
            offset: values[3],
            asymmetry: start.asymmetry,
        };
        let mut residuals: Vec<f64> = (assigned.iter())
            .map(|(current, level, turn, side)| {
                let ratio = ((level - curve.offset) / (curve.top - curve.offset)).clamp(0.0, 1.0);
                // Below its bottom, the curve's nearest is its bottom, half a period from the top.
                let phase = get_phase(ratio, curve.asymmetry).unwrap_or(0.5);
                let predicted = curve.centre + curve.period * (turn + side * phase);
                (current - predicted) / step
            })
            .collect();
        for (index, ((pull, _), kept)) in pulls.iter().zip(kept).enumerate() {
            let (qubit, coupling) = (values[4 + 2 * index], values[5 + 2 * index]);
            for ((current, frequency), kept) in
                (pull.currents.iter().zip(&pull.frequencies)).zip(kept)
            {
                let coupler = curve.get_frequency(*current);
                let missed = (frequency - get_branch(qubit, coupler, coupling)) / pull.step;
                residuals.push(if *kept { missed } else { 0.0 });
            }
        }
        residuals
    };
    // The curve and its errors, with the offset fitted, or at `offset`.
    let fit = |offset: Option<f64>, kept: &[Vec<bool>]| -> Result<(Found, Vec<f64>), Error> {
        let mut parameters = vec![
            Parameter::bounded("top", start.top.clamp(highest, MAX_TOP), highest, MAX_TOP),
            Parameter::new("Ic", start.centre),
            Parameter::bounded("I0", start.period, step, f64::INFINITY),
            Parameter::bounded(
                "offset",
                offset.unwrap_or(start.offset).clamp(OFFSETS[2], 0.0),
                OFFSETS[2].min(offset.unwrap_or(0.0)) - 0.2,
                0.0,
            ),
        ];
        parameters[3].vary = offset.is_none();
        for ((qubit, coupling), kept) in starts.iter().zip(kept) {
            let fitted = kept.iter().filter(|kept| **kept).count() >= MIN_PEAKS;
            let mut qubit = Parameter::new("qubit", *qubit);
            let mut coupling = Parameter::bounded("coupling", *coupling, 0.0, 1.0);
            (qubit.vary, coupling.vary) = (fitted, fitted);
            parameters.push(qubit);
            parameters.push(coupling);
        }
        let names: Vec<String> = (0..parameters.len())
            .map(|index| match index {
                0..4 => parameters[index].name.to_string(),
                _ => format!("{}{}", parameters[index].name, index),
            })
            .collect();
        for (parameter, name) in parameters.iter_mut().zip(&names) {
            parameter.name = name.clone();
        }
        let fitted = least_squares::fit(&parameters, |values| get_residuals(values, kept))
            .map_err(|error| Error::analysis_failed(error.message))?;
        let values: Vec<f64> = names
            .iter()
            .map(|name| fitted.parameters[name.as_str()].value)
            .collect();
        let get = |name: &str| fitted.parameters[name];
        let error = |name: &str| -> Result<f64, Error> {
            // The errors as the crossings' step and the pulls' say, or as the residuals scatter where they
            // scatter more: a fit through exact crossings knows its curve no better than the sweep that found
            // them, and one through peaks that jitter or a curve that is not quite the coupler's no better
            // than they miss it.
            let scale = fitted.reduced_chi_square.sqrt().max(f64::MIN_POSITIVE);
            (get(name).error)
                .map(|error| error / scale * scale.max(1.0))
                .filter(|error| error.is_finite())
                .ok_or_else(|| {
                    Error::analysis_failed(format!("the fit does not know the curve's {name}"))
                })
        };
        let found = Found {
            curve: Curve {
                top: get("top").value,
                centre: get("Ic").value,
                period: get("I0").value,
                offset: get("offset").value,
                asymmetry: start.asymmetry,
            },
            errors: Curve {
                top: error("top")?,
                centre: error("Ic")?,
                period: error("I0")?,
                offset: if offset.is_none() {
                    error("offset")?
                } else {
                    0.0
                },
                asymmetry: 0.0,
            },
            cost: fitted.chi_square,
            scatter: fitted.reduced_chi_square.max(1.0),
            own: Curve::default(),
        };
        Ok((found, values))
    };
    // Each fit once, then again without the peaks it leaves far off the qubit's branch.
    let fit = |offset: Option<f64>| -> Result<Found, Error> {
        let (found, values) = fit(offset, &all)?;
        if pulls.is_empty() {
            return Ok(found);
        }
        let residuals = get_residuals(&values, &all);
        let mut next = all.clone();
        let mut index = assigned.len();
        for kept in next.iter_mut() {
            for kept in kept.iter_mut() {
                *kept = residuals[index].abs() <= PULL_OUTLIER;
                index += 1;
            }
            // A pull with too few peaks left tells nothing.
            if kept.iter().filter(|kept| **kept).count() < MIN_PEAKS {
                kept.fill(false);
            }
        }
        // A peak left out counts as far as it may be off and kept: the chi-square of fits that keep different
        // peaks is then the same truncated sum, and compares.
        let dropped = next.iter().flatten().filter(|kept| !**kept).count();
        let mut found = fit(offset, &next)?.0;
        found.cost += PULL_OUTLIER * PULL_OUTLIER * dropped as f64;
        Ok(found)
    };
    let free = (pulls.is_empty() && levels.len() >= 3 && assigned.len() >= 5)
        .then(|| fit(None))
        .and_then(Result::ok)
        .filter(|found| found.errors.offset <= MAX_OFFSET_ERROR);
    let mut found = match free {
        Some(found) => found,
        None => {
            let fits = OFFSETS
                .iter()
                .map(|offset| fit(Some(*offset)))
                .collect::<Result<Vec<_>, _>>()?;
            let middle = fits[OFFSETS.len() / 2];
            let spread = |get: fn(&Curve) -> f64| {
                (fits.iter())
                    .map(|found| (get(&found.curve) - get(&middle.curve)).abs())
                    .fold(0.0, f64::max)
            };
            Found {
                curve: middle.curve,
                errors: Curve {
                    top: middle.errors.top.hypot(spread(|curve| curve.top)),
                    centre: middle.errors.centre.hypot(spread(|curve| curve.centre)),
                    period: middle.errors.period.hypot(spread(|curve| curve.period)),
                    offset: (OFFSETS[0] - OFFSETS[OFFSETS.len() - 1]) / 2.0,
                    asymmetry: 0.0,
                },
                cost: fits
                    .iter()
                    .map(|found| found.cost)
                    .fold(f64::INFINITY, f64::min),
                scatter: middle.scatter,
                own: Curve::default(),
            }
        }
    };
    let middle = (crossings.iter())
        .map(|crossing| crossing.current)
        .sum::<f64>()
        / crossings.len() as f64;
    let curve = &mut found.curve;
    curve.centre -= ((curve.centre - middle) / curve.period).round() * curve.period;
    found.own = found.errors;
    Ok(found)
}
