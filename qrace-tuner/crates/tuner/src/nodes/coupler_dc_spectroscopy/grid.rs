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

//! The curve that explains the crossings, sought on a grid and then fitted in full.

use super::curve::Curve;
use super::pull::{Pull, get_pull_misfit};
use super::refine::{Found, fit_assigned, fit_asymmetries};
use super::{CAP, Crossing, MAX_TOP, MIN_PEAKS, OFFSETS, Sweep};
use crate::Error;

/// The grid of curves the fit starts from: periods from a 12th of the sweep to 20 times, and currents of the
/// top over a period.
const PERIODS: usize = 120;
const CENTRES: usize = 64;
/// How much worse than the best, in steps squared, another curve may fit and still be taken for as good.
const MARGIN: f64 = 4.0;
/// The most a curve's errors may be, for it to be stored: of its top in GHz, and of its current and period
/// as a part of the period.
const MAX_TOP_ERROR: f64 = 1.0;
const MAX_CENTRE_ERROR: f64 = 0.1;
const MAX_PERIOD_ERROR: f64 = 0.25;
/// The step assumed for crossings with no sweep, in mA.
const DEFAULT_STEP: f64 = 0.05;
/// How much less than the crossings the pulls count in the grid, whose cells are far coarser than the pulls
/// fix the curve: a curve the pulls rule out is still far behind, and the cell nearest the best is not.
const PULL_SOFTEN: f64 = 10.0;
/// The most curves unlike the best that are fitted in full, with the pulls, to tell whether they explain
/// the crossings and the pulls as well.
const MAX_RIVALS: usize = 40;
/// How far behind the grid's best a cell may score, and how many unlike ones are fitted in full, for the
/// pulls' fit to start from the one that fits best: the grid counts the pulls too coarsely to tell their
/// basins apart.
const START_WINDOW: f64 = 4.0 * MARGIN;
const MAX_STARTS: usize = 10;
/// The least a qubit's peaks must spread over, in steps of its spectroscopy, to show the coupler's pull: flat
/// ones, of a coupler far from the qubit wherever the peak was found, tell nothing of the curve's shape.
const MIN_SPREAD: f64 = 3.0;
const MIN_PULLED: usize = 8;
const MIN_CROSSINGS_PULLED: usize = 2;

/// The curve through the crossings, in GHz and mA, and its errors. Of a grid of periods, currents of the
/// top and offsets, each with each top that puts a crossing on the curve, the curve that explains the
/// crossings and the sweeps best is fitted in full: each crossing's current against where the curve crosses
/// its level. It fails where a crossing is missed, where the curve crosses within a sweep where it found
/// nothing, where a curve unlike it explains them as well, or where its errors are too large to say.
pub(super) fn fit_curve(
    crossings: &[Crossing],
    sweeps: &[Sweep],
    pulls: &[Pull],
    max_asymmetry: f64,
) -> Result<Found, Error> {
    // A qubit's pull, of a few peaks at least that the coupler moves, and its median.
    let pulls: Vec<(Pull, f64)> = (pulls.iter())
        .filter(|pull| pull.currents.len() >= MIN_PEAKS && pull.get_spread() >= MIN_SPREAD)
        .map(|pull| (pull.clone(), pull.get_median()))
        .collect();
    let peaks: usize = pulls.iter().map(|(pull, _)| pull.currents.len()).sum();
    let pulls = if peaks >= MIN_PULLED {
        pulls
    } else {
        Vec::new()
    };
    let fewest = if pulls.is_empty() {
        4
    } else {
        MIN_CROSSINGS_PULLED
    };
    if crossings.len() < fewest {
        return Err(Error::analysis_failed(format!(
            "{} crossings found: the coupler's curve needs at least {fewest}{}",
            crossings.len(),
            if pulls.is_empty() {
                ", or 2 and its qubits' frequencies over the currents"
            } else {
                ""
            }
        )));
    }
    let step = (sweeps.iter())
        .map(|sweep| sweep.step)
        .fold(f64::NAN, f64::max);
    let step = if step > 0.0 { step } else { DEFAULT_STEP };
    let currents: Vec<f64> = crossings.iter().map(|crossing| crossing.current).collect();
    let lowest = currents.iter().copied().fold(f64::INFINITY, f64::min);
    let highest = currents.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let low = (sweeps.iter()).fold(lowest, |low, sweep| low.min(sweep.range[0]));
    let high = (sweeps.iter()).fold(highest, |high, sweep| high.max(sweep.range[1]));
    let span = (high - low).max(4.0 * step);
    // Each cell of the grid: its best score and curve.
    let mut cells: Vec<(f64, Curve)> = Vec::new();
    let shortest = (span / 12.0).max(4.0 * step);
    let longest = 20.0 * span;
    let mut levels: Vec<f64> = (crossings.iter())
        .flat_map(|crossing| crossing.levels.iter().copied())
        .collect();
    levels.sort_by(f64::total_cmp);
    levels.dedup();
    // Each crossing's levels, as places in `levels`.
    let places: Vec<Vec<usize>> = (crossings.iter())
        .map(|crossing| {
            (crossing.levels.iter())
                .map(|level| {
                    levels
                        .iter()
                        .position(|other| other == level)
                        .expect("a level")
                })
                .collect()
        })
        .collect();
    let get_period =
        |period: usize| shortest * (longest / shortest).powf(period as f64 / (PERIODS - 1) as f64);
    let get_centre = |period: f64, centre: usize| low + period * centre as f64 / CENTRES as f64;
    // The pulls' misfit of each period and centre, less the least, a chi-square of the peaks' steps.
    let misfits: Vec<f64> = match pulls.is_empty() {
        true => vec![0.0; PERIODS * CENTRES],
        false => (0..PERIODS * CENTRES)
            .map(|index| {
                let period = get_period(index / CENTRES);
                get_pull_misfit(&pulls, get_centre(period, index % CENTRES), period)
            })
            .collect(),
    };
    let least_misfit = misfits.iter().copied().fold(f64::INFINITY, f64::min);
    let mut phases = vec![0.0; levels.len()];
    for period_index in 0..PERIODS {
        let period = get_period(period_index);
        for centre_index in 0..CENTRES {
            let centre = get_centre(period, centre_index);
            let misfit =
                (misfits[period_index * CENTRES + centre_index] - least_misfit) / PULL_SOFTEN;
            // Each crossing's part of a period from the nearest top, and the curve's shape there.
            let from_tops: Vec<f64> = (currents.iter())
                .map(|current| {
                    let turns = (current - centre) / period;
                    (turns - turns.round()).abs()
                })
                .collect();
            let shapes: Vec<f64> = (from_tops.iter())
                .map(|from_top| (std::f64::consts::PI * from_top).cos().sqrt())
                .collect();
            for offset in OFFSETS {
                let mut tops: Vec<f64> = (shapes.iter().zip(crossings))
                    .flat_map(|(shape, crossing)| {
                        (crossing.levels.iter()).map(move |level| offset + (level - offset) / shape)
                    })
                    .filter(|top| top.is_finite() && *top <= MAX_TOP)
                    .collect();
                tops.sort_by(f64::total_cmp);
                tops.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
                let mut best = (f64::INFINITY, None);
                if misfit.is_nan() {
                    continue;
                }
                for top in tops {
                    let curve = Curve {
                        top,
                        centre,
                        period,
                        offset,
                        asymmetry: 0.0,
                    };
                    for (phase, level) in phases.iter_mut().zip(&levels) {
                        *phase = curve.get_phase(*level).unwrap_or(f64::INFINITY);
                    }
                    // The sweeps only for a curve that may be the best.
                    let mut missed = misfit;
                    for (from_top, places) in from_tops.iter().zip(&places) {
                        let distance = (places.iter())
                            .map(|place| (from_top - phases[*place]).abs() * period)
                            .fold(f64::INFINITY, f64::min);
                        missed += (distance / step).powi(2).min(CAP);
                        if missed >= best.0 {
                            break;
                        }
                    }
                    if missed >= best.0 {
                        continue;
                    }
                    let unseen: usize = sweeps
                        .iter()
                        .map(|sweep| curve.get_unseen(sweep, 0.0).len())
                        .sum();
                    let score = missed + CAP * unseen as f64;
                    if score < best.0 {
                        best = (score, Some(curve));
                    }
                }
                if let (score, Some(curve)) = best {
                    cells.push((score, curve));
                }
            }
        }
    }
    let Some(&(least, start)) = cells.iter().min_by(|a, b| a.0.total_cmp(&b.0)) else {
        return Err(Error::analysis_failed(
            "no curve crosses the levels where the crossings are",
        ));
    };
    let start = if pulls.is_empty() {
        start
    } else {
        // The grid's unlike cells near its best, each fitted in full: the start is the one that fits best.
        let is_alike = |a: &Curve, b: &Curve| {
            let turns = (a.centre - b.centre) / b.period;
            (a.top - b.top).abs() <= 0.1
                && (a.period - b.period).abs() <= b.period / 20.0
                && (turns - turns.round()).abs() <= 1.0 / 20.0
        };
        let mut near: Vec<&(f64, Curve)> = (cells.iter())
            .filter(|(score, _)| *score <= least + START_WINDOW)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut tried: Vec<Curve> = Vec::new();
        let mut best = (f64::INFINITY, start);
        for (_, cell) in near {
            if tried.len() == MAX_STARTS {
                break;
            }
            if tried.iter().any(|tried| is_alike(cell, tried)) {
                continue;
            }
            tried.push(*cell);
            if let Ok(fitted) = fit_assigned(crossings, &pulls, *cell, step)
                && fitted.cost < best.0
            {
                best = (fitted.cost, *cell);
            }
        }
        best.1
    };
    let found = fit_asymmetries(crossings, &pulls, start, step, max_asymmetry)?;
    // The checks below at the fit's own errors; the stored ones, and how well they fix the curve, with the
    // asymmetries'.
    let (curve, errors) = (found.curve, found.own);
    let describe = |curve: &Curve| {
        format!(
            "a top of {:.3} GHz at {:.3} mA and a period of {:.3} mA",
            curve.top, curve.centre, curve.period
        )
    };
    // Each crossing on the curve, and nothing within a sweep where it found nothing.
    for crossing in crossings {
        let distance = (crossing.levels.iter())
            .map(|level| curve.get_distance(*level, crossing.current))
            .fold(f64::INFINITY, f64::min);
        if distance > 3.0 * step + errors.centre {
            return Err(Error::analysis_failed(format!(
                "the best curve, of {}, misses the crossing at {:.3} mA by {distance:.3} mA",
                describe(&curve),
                crossing.current
            )));
        }
    }
    for sweep in sweeps {
        // Not where the curve is too little known to say whether it crosses within the sweep.
        if let Some((level, current)) = curve.get_unseen(sweep, 2.0 * errors.centre).first() {
            return Err(Error::analysis_failed(format!(
                "the best curve, of {}, crosses {level:.3} GHz at {current:.3} mA, where the sweep found no \
                 crossing",
                describe(&curve)
            )));
        }
    }
    // No curve of the grid unlike it explains them as well as the grid's best: beyond a few of its errors,
    // or a tenth of a GHz, a 20th of a period in its current and its period.
    let (top_spread, centre_spread, period_spread) =
        (0.1_f64, curve.period / 20.0, curve.period / 20.0);
    // Beyond `errors` times its errors, or the least spreads above.
    let is_unlike = |other: &Curve, curve: &Curve, times: f64| {
        let turns = (other.centre - curve.centre) / curve.period;
        (other.top - curve.top).abs() > top_spread.max(times * errors.top)
            || (other.period - curve.period).abs() > period_spread.max(times * errors.period)
            || (turns - turns.round()).abs() * curve.period
                > centre_spread.max(times * errors.centre)
    };
    // Each fitted in full, and compared at two of its errors.
    let times = 2.0;
    let rivals = (cells.iter())
        .filter(|(other, _)| *other <= least + MARGIN)
        .map(|(_, other)| other)
        .filter(|other| is_unlike(other, &curve, times));
    // A rival is one that, fitted in full, explains the crossings, and the pulls, which the grid counts only
    // coarsely, as well; one the fit cannot settle is taken for one.
    let rival = {
        let mut tried: Vec<Curve> = Vec::new();
        let mut rival = None;
        for other in rivals {
            if tried.iter().any(|tried| !is_unlike(other, tried, times)) {
                continue;
            }
            if tried.len() == MAX_RIVALS {
                return Err(Error::analysis_failed(format!(
                    "more than {MAX_RIVALS} curves unlike the best, of {}, fit the crossings and the pulls \
                     about as well",
                    describe(&curve)
                )));
            }
            tried.push(*other);
            let other = Curve {
                asymmetry: curve.asymmetry,
                ..*other
            };
            match fit_assigned(crossings, &pulls, other, step) {
                Ok(fitted) if fitted.cost > found.cost + MARGIN => {}
                Ok(fitted) if !is_unlike(&fitted.curve, &curve, times) => {}
                Ok(fitted) => rival = Some(fitted.curve),
                Err(_) => rival = Some(other),
            }
            if rival.is_some() {
                break;
            }
        }
        rival
    };
    if let Some(other) = rival {
        return Err(Error::analysis_failed(format!(
            "the crossings fit a curve of {} and one of {} as well: sweep the resonators over more of the \
             coupler's period, or measure its qubits over the currents",
            describe(&curve),
            describe(&other)
        )));
    }
    let errors = found.errors;
    if errors.top > MAX_TOP_ERROR
        || errors.centre > MAX_CENTRE_ERROR * curve.period
        || errors.period > MAX_PERIOD_ERROR * curve.period
    {
        return Err(Error::analysis_failed(format!(
            "the crossings fix the curve, of {}, only to {:.3} GHz in its top, {:.3} mA in its current and \
             {:.3} mA in its period: sweep the resonators over more of the coupler's period, or measure its \
             qubits over the currents",
            describe(&curve),
            errors.top,
            errors.centre,
            errors.period
        )));
    }
    Ok(found)
}
