// This code is part of qrace.
//
// (C) Copyright Eleftherios Moschandreou 2023, 2024, 2025, 2026
// (C) Copyright Michele Faucci Giannelli 2024, 2025
// (C) Copyright Chalmers Next Labs AB 2026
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
use crate::fit::least_squares::{self, Fitted, Parameter};
use crate::nodes::common::get_analysis_error;

/// The most an offset fitted may be off, in GHz, to be kept.
const MAX_OFFSET_ERROR: f64 = 0.1;
/// How much lower than the lowest offset of [`OFFSETS`], in GHz, a fit's offset may go.
const OFFSET_SLACK: f64 = 0.2;
/// The least coupling a pull's fit is taken to say, the most one starts from, and what one starts from where
/// the pull says none, in GHz.
const MIN_COUPLING: f64 = 1e-3;
const MAX_COUPLING: f64 = 0.5;
const DEFAULT_COUPLING: f64 = 0.05;
/// The asymmetries of the SQUID's junctions the fit tries, up to `max_asymmetry`: its curve is
/// `(cos² + d² sin²)^¼`, rounder at its bottom than `sqrt|cos|` as `d` grows.
const ASYMMETRIES: [f64; 7] = [0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6];

/// A curve and its errors.
#[derive(Debug, Clone, Copy)]
pub(super) struct Found {
    pub(super) curve: Curve,
    pub(super) errors: Curve,
    /// The fit's chi-square: of the crossings in steps of the sweep, and of the pulls in steps of theirs.
    /// Fitted at each of [`OFFSETS`], the least of theirs.
    pub(super) cost: f64,
    /// The chi-square of `curve` itself.
    pub(super) own_cost: f64,
    /// Its reduced chi-square, or 1 where it is less: how much more than their steps the residuals scatter.
    pub(super) scatter: f64,
    /// Its errors at its asymmetry alone, which rivals are told apart by: `errors` holds the other
    /// asymmetries' too, which a rival unlike it may be within.
    pub(super) own: Curve,
}

/// The best fit of the crossings and pulls, from `start`, over the asymmetries up to `max`, its errors
/// widened by the asymmetries that fit about as well.
pub(super) fn fit_asymmetries(
    crossings: &[Crossing],
    pulls: &[(Pull, f64)],
    start: Curve,
    step: f64,
    max: f64,
) -> Result<Found, Error> {
    let symmetric = fit_assigned(crossings, pulls, start, step)?;
    let mut fits = vec![symmetric];
    for asymmetry in &ASYMMETRIES[1..] {
        if *asymmetry > max + 1e-9 {
            continue;
        }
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
    let near: Vec<Found> = (fits.iter().copied())
        .filter(|found| found.cost <= best.cost + best.scatter)
        .collect();
    Ok(widen(&best, &near))
}

/// The fit of the crossings and pulls from `start`, at its asymmetry.
pub(super) fn fit_assigned(
    crossings: &[Crossing],
    pulls: &[(Pull, f64)],
    start: Curve,
    step: f64,
) -> Result<Found, Error> {
    let refinement = Refinement::new(crossings, pulls, start, step);
    let mut found = match refinement.fit_free_offset() {
        Some(found) => found,
        None => refinement.fit_each_offset()?,
    };
    centre_on_crossings(&mut found.curve, crossings);
    found.own = found.errors;
    Ok(found)
}

/// `best`, its errors widened by how far the `near` fits are from it.
fn widen(best: &Found, near: &[Found]) -> Found {
    let spreads = get_spreads(near, &best.curve);
    let mut centre_spread: f64 = 0.0;
    for found in near {
        let turns = (found.curve.centre - best.curve.centre) / best.curve.period;
        let apart = (turns - turns.round()) * best.curve.period;
        centre_spread = centre_spread.max(apart.abs());
    }
    Found {
        curve: best.curve,
        errors: Curve {
            top: best.errors.top.hypot(spreads.top),
            centre: best.errors.centre.hypot(centre_spread),
            period: best.errors.period.hypot(spreads.period),
            offset: best.errors.offset.hypot(spreads.offset),
            asymmetry: spreads.asymmetry.max(ASYMMETRIES[1] / 2.0),
        },
        cost: best.cost,
        own_cost: best.own_cost,
        scatter: best.scatter,
        own: best.errors,
    }
}

/// The most each value of the fits' curves is from `curve`'s.
fn get_spreads(fits: &[Found], curve: &Curve) -> Curve {
    let mut spreads = Curve::default();
    for found in fits {
        spreads.top = spreads.top.max((found.curve.top - curve.top).abs());
        spreads.centre = spreads
            .centre
            .max((found.curve.centre - curve.centre).abs());
        spreads.period = spreads
            .period
            .max((found.curve.period - curve.period).abs());
        spreads.offset = spreads
            .offset
            .max((found.curve.offset - curve.offset).abs());
        let asymmetry = (found.curve.asymmetry - curve.asymmetry).abs();
        spreads.asymmetry = spreads.asymmetry.max(asymmetry);
    }
    spreads
}

/// Moves the curve's centre by whole periods to the top nearest the crossings' middle.
fn centre_on_crossings(curve: &mut Curve, crossings: &[Crossing]) {
    let total: f64 = crossings.iter().map(|crossing| crossing.current).sum();
    let middle = total / crossings.len() as f64;
    curve.centre -= ((curve.centre - middle) / curve.period).round() * curve.period;
}

/// A crossing given its place on the curve at the start: its current, its level, and the turn and side of the
/// top it is at.
struct Assigned {
    current: f64,
    level: f64,
    turn: f64,
    side: f64,
}

/// Which peaks of each pull are kept in a fit.
type Kept = Vec<Vec<bool>>;

/// A fit in full from one starting curve.
struct Refinement {
    assigned: Vec<Assigned>,
    /// How many levels are crossed, and the highest.
    level_count: usize,
    highest: f64,
    pulls: Vec<(Pull, f64)>,
    /// Each pull's qubit's frequency and coupling to start from, as it says at `start`.
    starts: Vec<(f64, f64)>,
    start: Curve,
    step: f64,
}

impl Refinement {
    /// The fit of the crossings, each given its place on `start`, and of the pulls.
    fn new(crossings: &[Crossing], pulls: &[(Pull, f64)], start: Curve, step: f64) -> Self {
        let assigned: Vec<Assigned> = (crossings.iter())
            .map(|crossing| assign(crossing, &start))
            .collect();
        let mut levels: Vec<f64> = assigned.iter().map(|crossing| crossing.level).collect();
        levels.sort_by(f64::total_cmp);
        levels.dedup();
        let starts = (pulls.iter())
            .map(|(pull, median)| get_pull_start(pull, *median, &start))
            .collect();
        Self {
            assigned,
            level_count: levels.len(),
            highest: levels[levels.len() - 1],
            pulls: pulls.to_vec(),
            starts,
            start,
            step,
        }
    }

    /// The fit with the offset fitted, where three levels or more are crossed at five crossings or more and no
    /// pull is fitted: if it knows the offset within [`MAX_OFFSET_ERROR`].
    fn fit_free_offset(&self) -> Option<Found> {
        if !(self.pulls.is_empty() && self.level_count >= 3 && self.assigned.len() >= 5) {
            return None;
        }
        let found = self.fit_without_outliers(None).ok()?;
        if found.errors.offset <= MAX_OFFSET_ERROR {
            Some(found)
        } else {
            None
        }
    }

    /// The fit at each of [`OFFSETS`]: the middle one's curve, their spread part of its errors.
    fn fit_each_offset(&self) -> Result<Found, Error> {
        let mut fits = Vec::new();
        for offset in OFFSETS {
            fits.push(self.fit_without_outliers(Some(offset))?);
        }
        let middle = fits[OFFSETS.len() / 2];
        let spreads = get_spreads(&fits, &middle.curve);
        let mut cost = f64::INFINITY;
        for found in &fits {
            cost = cost.min(found.cost);
        }
        Ok(Found {
            curve: middle.curve,
            errors: Curve {
                top: middle.errors.top.hypot(spreads.top),
                centre: middle.errors.centre.hypot(spreads.centre),
                period: middle.errors.period.hypot(spreads.period),
                offset: (OFFSETS[0] - OFFSETS[OFFSETS.len() - 1]) / 2.0,
                asymmetry: 0.0,
            },
            cost,
            own_cost: middle.own_cost,
            scatter: middle.scatter,
            own: Curve::default(),
        })
    }

    /// A fit of all the peaks, then again without those it leaves far off the qubit's branch.
    fn fit_without_outliers(&self, offset: Option<f64>) -> Result<Found, Error> {
        let all: Kept = (self.pulls.iter())
            .map(|(pull, _)| vec![true; pull.currents.len()])
            .collect();
        let (found, values) = self.fit(offset, &all)?;
        if self.pulls.is_empty() {
            return Ok(found);
        }
        let next = self.drop_outliers(&self.get_residuals(&values, &all), all);
        // A peak left out counts as far as it may be off and kept: the chi-square of fits that keep different
        // peaks is then the same truncated sum, and compares.
        let dropped = next.iter().flatten().filter(|kept| !**kept).count();
        let mut found = self.fit(offset, &next)?.0;
        found.cost += PULL_OUTLIER * PULL_OUTLIER * dropped as f64;
        found.own_cost = found.cost;
        Ok(found)
    }

    /// Leaves out the peaks whose residuals, after the crossings', are too large.
    fn drop_outliers(&self, residuals: &[f64], mut kept: Kept) -> Kept {
        let mut index = self.assigned.len();
        for pull in kept.iter_mut() {
            for peak in pull.iter_mut() {
                *peak = residuals[index].abs() <= PULL_OUTLIER;
                index += 1;
            }
            // A pull with too few peaks left tells nothing.
            if pull.iter().filter(|peak| **peak).count() < MIN_PEAKS {
                pull.fill(false);
            }
        }
        kept
    }

    /// The residuals of a curve and each pull's qubit and coupling, `values` after the curve's four: each
    /// crossing's current in steps of the sweep, then each peak's frequency in steps of its pull.
    fn get_residuals(&self, values: &[f64], kept: &[Vec<bool>]) -> Vec<f64> {
        let curve = Curve {
            top: values[0],
            centre: values[1],
            period: values[2],
            offset: values[3],
            asymmetry: self.start.asymmetry,
        };
        let peaks: usize = kept.iter().map(Vec::len).sum();
        let mut residuals = Vec::with_capacity(self.assigned.len() + peaks);
        for crossing in &self.assigned {
            residuals.push(self.get_crossing_residual(&curve, crossing));
        }
        for (index, ((pull, _), kept)) in self.pulls.iter().zip(kept).enumerate() {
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
    }

    /// How far the curve is from a crossing's current, in steps of the sweep.
    fn get_crossing_residual(&self, curve: &Curve, crossing: &Assigned) -> f64 {
        let ratio = ((crossing.level - curve.offset) / (curve.top - curve.offset)).clamp(0.0, 1.0);
        // Below its bottom, the curve's nearest is its bottom, half a period from the top.
        let phase = get_phase(ratio, curve.asymmetry).unwrap_or(0.5);
        let predicted = curve.centre + curve.period * (crossing.turn + crossing.side * phase);
        (crossing.current - predicted) / self.step
    }

    /// The curve's four parameters, with the offset fitted, or at `offset`; then each pull's qubit and
    /// coupling, fitted where it keeps peaks enough.
    fn get_parameters(&self, offset: Option<f64>, kept: &[Vec<bool>]) -> Vec<Parameter> {
        let start = self.start;
        let mut parameters = vec![
            Parameter::bounded(
                "top",
                start.top.clamp(self.highest, MAX_TOP),
                self.highest,
                MAX_TOP,
            ),
            Parameter::new("Ic", start.centre),
            Parameter::bounded("I0", start.period, self.step, f64::INFINITY),
            Parameter::bounded(
                "offset",
                offset.unwrap_or(start.offset).clamp(OFFSETS[2], 0.0),
                OFFSETS[2].min(offset.unwrap_or(0.0)) - OFFSET_SLACK,
                0.0,
            ),
        ];
        parameters[3].vary = offset.is_none();
        for ((qubit, coupling), kept) in self.starts.iter().zip(kept) {
            let fitted = kept.iter().filter(|kept| **kept).count() >= MIN_PEAKS;
            let mut qubit = Parameter::new("qubit", *qubit);
            let mut coupling = Parameter::bounded("coupling", *coupling, 0.0, 1.0);
            (qubit.vary, coupling.vary) = (fitted, fitted);
            parameters.push(qubit);
            parameters.push(coupling);
        }
        // A fit's parameters have names of their own.
        for (index, parameter) in parameters.iter_mut().enumerate().skip(4) {
            parameter.name = format!("{}{}", parameter.name, index);
        }
        parameters
    }

    /// One least-squares fit: the curve and its errors, and the values of all its parameters.
    fn fit(&self, offset: Option<f64>, kept: &[Vec<bool>]) -> Result<(Found, Vec<f64>), Error> {
        let parameters = self.get_parameters(offset, kept);
        let fitted = least_squares::fit(&parameters, |values| self.get_residuals(values, kept))
            .map_err(get_analysis_error)?;
        let values: Vec<f64> = (parameters.iter())
            .map(|parameter| fitted.parameters[parameter.name.as_str()].value)
            .collect();
        let found = self.get_found(&fitted, offset)?;
        Ok((found, values))
    }

    /// The fitted curve, its errors and its chi-square.
    fn get_found(&self, fitted: &Fitted, offset: Option<f64>) -> Result<Found, Error> {
        let get = |name: &str| fitted.parameters[name];
        let error = |name: &str| get_error(fitted, name);
        Ok(Found {
            curve: Curve {
                top: get("top").value,
                centre: get("Ic").value,
                period: get("I0").value,
                offset: get("offset").value,
                asymmetry: self.start.asymmetry,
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
            own_cost: fitted.chi_square,
            scatter: fitted.reduced_chi_square.max(1.0),
            own: Curve::default(),
        })
    }
}

/// The level of a crossing's the curve passes nearest, and its turn and side of the top.
fn assign(crossing: &Crossing, start: &Curve) -> Assigned {
    let level = (crossing.levels.iter().copied())
        .min_by(|a, b| {
            start
                .get_distance(*a, crossing.current)
                .total_cmp(&start.get_distance(*b, crossing.current))
        })
        .expect("a crossing has a level");
    let turns = (crossing.current - start.centre) / start.period;
    let side = if turns >= turns.round() { 1.0 } else { -1.0 };
    Assigned {
        current: crossing.current,
        level,
        turn: turns.round(),
        side,
    }
}

/// The qubit's frequency and coupling to start a fit from, as its pull says at `start`.
fn get_pull_start(pull: &Pull, median: f64, start: &Curve) -> (f64, f64) {
    let fitted = fit_pull(pull, median, start.centre, start.period, start.asymmetry);
    let coupling = (fitted.pull * (start.top - start.offset)).sqrt();
    let coupling = if coupling.is_finite() && coupling > MIN_COUPLING {
        coupling.min(MAX_COUPLING)
    } else {
        DEFAULT_COUPLING
    };
    (fitted.qubit, coupling)
}

/// A parameter's error as the crossings' step and the pulls' say, or as the residuals scatter where they
/// scatter more: a fit through exact crossings knows its curve no better than the sweep that found them, and
/// one through peaks that jitter or a curve that is not quite the coupler's no better than they miss it.
fn get_error(fitted: &Fitted, name: &str) -> Result<f64, Error> {
    match fitted.unscaled_errors.get(name) {
        Some(error) => Ok(error * fitted.reduced_chi_square.sqrt().max(1.0)),
        None => Err(Error::analysis_failed(format!(
            "the fit does not know the curve's {name}"
        ))),
    }
}
