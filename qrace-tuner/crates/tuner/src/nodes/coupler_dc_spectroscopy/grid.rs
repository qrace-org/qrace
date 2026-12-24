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

pub(super) fn fit_curve(
    crossings: &[Crossing],
    sweeps: &[Sweep],
    pulls: &[Pull],
    max_asymmetry: f64,
) -> Result<Found, Error> {
    let pulls = get_useful_pulls(pulls);
    check_enough(crossings, &pulls)?;
    let step = get_sweep_step(sweeps);
    let cells = search_grid(crossings, sweeps, &pulls, step);
    let Some(&(least, best)) = cells.iter().min_by(|a, b| a.0.total_cmp(&b.0)) else {
        return Err(Error::analysis_failed(
            "no curve crosses the levels where the crossings are",
        ));
    };
    let start = match pulls.is_empty() {
        true => best,
        false => get_best_start(crossings, &pulls, &cells, (least, best), step),
    };
    let found = fit_asymmetries(crossings, &pulls, start, step, max_asymmetry)?;
    check_explains(crossings, sweeps, &found, step)?;
    check_no_rival(crossings, &pulls, &cells, least, &found, step)?;
    check_errors(&found)?;
    Ok(found)
}

/// What the grid's cells are scored against.
// `'a`: all of it is borrowed from the fit's arguments, for as long as the search runs.
struct Problem<'a> {
    crossings: &'a [Crossing],
    sweeps: &'a [Sweep],
    /// The levels of all the crossings, rising, each once.
    levels: Vec<f64>,
    /// Each crossing's levels, as places in `levels`.
    places: Vec<Vec<usize>>,
    step: f64,
}

/// One period and centre of the grid.
struct Spot {
    period: f64,
    centre: f64,
    /// The pulls' misfit here, softened.
    misfit: f64,
    /// Each crossing's part of a period from the nearest top.
    from_tops: Vec<f64>,
    /// The curve's shape at each crossing.
    shapes: Vec<f64>,
}

/// The periods and centres the grid tries.
struct Axes {
    /// The lowest current of the crossings and the sweeps.
    low: f64,
    shortest: f64,
    longest: f64,
}

impl Axes {
    fn new(crossings: &[Crossing], sweeps: &[Sweep], step: f64) -> Self {
        let mut low = f64::INFINITY;
        let mut high = f64::NEG_INFINITY;
        for crossing in crossings {
            low = low.min(crossing.current);
            high = high.max(crossing.current);
        }
        for sweep in sweeps {
            low = low.min(sweep.range[0]);
            high = high.max(sweep.range[1]);
        }
        let span = (high - low).max(4.0 * step);
        Self {
            low,
            shortest: (span / 12.0).max(4.0 * step),
            longest: 20.0 * span,
        }
    }

    fn get_period(&self, index: usize) -> f64 {
        let part = index as f64 / (PERIODS - 1) as f64;
        self.shortest * (self.longest / self.shortest).powf(part)
    }

    fn get_centre(&self, period: f64, index: usize) -> f64 {
        self.low + period * index as f64 / CENTRES as f64
    }
}

/// The pulls of a few peaks at least that the coupler moves, each with its median; none if they have too few
/// peaks between them.
fn get_useful_pulls(pulls: &[Pull]) -> Vec<(Pull, f64)> {
    let useful: Vec<(Pull, f64)> = (pulls.iter())
        .filter(|pull| pull.currents.len() >= MIN_PEAKS && pull.get_spread() >= MIN_SPREAD)
        .map(|pull| (pull.clone(), pull.get_median()))
        .collect();
    let peaks: usize = useful.iter().map(|(pull, _)| pull.currents.len()).sum();
    if peaks >= MIN_PULLED {
        useful
    } else {
        Vec::new()
    }
}

/// That there are crossings enough to fix a curve.
fn check_enough(crossings: &[Crossing], pulls: &[(Pull, f64)]) -> Result<(), Error> {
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
    Ok(())
}

/// The coarsest step of the sweeps, or [`DEFAULT_STEP`] where there is none.
fn get_sweep_step(sweeps: &[Sweep]) -> f64 {
    let mut step = f64::NAN;
    for sweep in sweeps {
        step = f64::max(step, sweep.step);
    }
    if step > 0.0 { step } else { DEFAULT_STEP }
}

/// Each cell of the grid, a period, a centre and an offset: its best score and curve, of the tops that put a
/// crossing on it.
fn search_grid(
    crossings: &[Crossing],
    sweeps: &[Sweep],
    pulls: &[(Pull, f64)],
    step: f64,
) -> Vec<(f64, Curve)> {
    let axes = Axes::new(crossings, sweeps, step);
    let problem = Problem::new(crossings, sweeps, step);
    // The pulls' misfit of each period and centre, less the least, a chi-square of the peaks' steps.
    let misfits = get_pull_misfits(&axes, pulls);
    let least_misfit = misfits.iter().copied().fold(f64::INFINITY, f64::min);
    let mut cells: Vec<(f64, Curve)> = Vec::new();
    let mut phases = vec![0.0; problem.levels.len()];
    for period_index in 0..PERIODS {
        let period = axes.get_period(period_index);
        for centre_index in 0..CENTRES {
            let centre = axes.get_centre(period, centre_index);
            let misfit =
                (misfits[period_index * CENTRES + centre_index] - least_misfit) / PULL_SOFTEN;
            if misfit.is_nan() {
                continue;
            }
            let spot = Spot::new(crossings, period, centre, misfit);
            for offset in OFFSETS {
                if let Some(cell) = problem.get_best_top(&spot, offset, &mut phases) {
                    cells.push(cell);
                }
            }
        }
    }
    cells
}

/// The pulls' misfit of each period and centre of the grid, the centres of each period in turn.
fn get_pull_misfits(axes: &Axes, pulls: &[(Pull, f64)]) -> Vec<f64> {
    if pulls.is_empty() {
        return vec![0.0; PERIODS * CENTRES];
    }
    (0..PERIODS * CENTRES)
        .map(|index| {
            let period = axes.get_period(index / CENTRES);
            get_pull_misfit(pulls, axes.get_centre(period, index % CENTRES), period)
        })
        .collect()
}

impl Spot {
    fn new(crossings: &[Crossing], period: f64, centre: f64, misfit: f64) -> Self {
        let mut from_tops = Vec::with_capacity(crossings.len());
        let mut shapes = Vec::with_capacity(crossings.len());
        for crossing in crossings {
            let turns = (crossing.current - centre) / period;
            let from_top = (turns - turns.round()).abs();
            from_tops.push(from_top);
            shapes.push((std::f64::consts::PI * from_top).cos().sqrt());
        }
        Self {
            period,
            centre,
            misfit,
            from_tops,
            shapes,
        }
    }
}

impl<'a> Problem<'a> {
    fn new(crossings: &'a [Crossing], sweeps: &'a [Sweep], step: f64) -> Self {
        let mut levels: Vec<f64> = Vec::new();
        for crossing in crossings {
            levels.extend_from_slice(&crossing.levels);
        }
        levels.sort_by(f64::total_cmp);
        levels.dedup();
        let get_place = |level: &f64| {
            levels
                .iter()
                .position(|other| other == level)
                .expect("a level")
        };
        let places = (crossings.iter())
            .map(|crossing| crossing.levels.iter().map(get_place).collect())
            .collect();
        Self {
            crossings,
            sweeps,
            levels,
            places,
            step,
        }
    }

    /// The best score and curve at a spot and an offset. `phases` is room for the curve's phase of each level,
    /// kept by the caller so that the grid does not allocate at each curve.
    fn get_best_top(&self, spot: &Spot, offset: f64, phases: &mut [f64]) -> Option<(f64, Curve)> {
        let mut best = (f64::INFINITY, None);
        for top in self.get_tops(spot, offset) {
            let curve = Curve {
                top,
                centre: spot.centre,
                period: spot.period,
                offset,
                asymmetry: 0.0,
            };
            for (phase, level) in phases.iter_mut().zip(&self.levels) {
                *phase = curve.get_phase(*level).unwrap_or(f64::INFINITY);
            }
            // The sweeps only for a curve that may be the best.
            let missed = self.get_missed(spot, phases, best.0);
            if missed >= best.0 {
                continue;
            }
            let unseen: usize = (self.sweeps.iter())
                .map(|sweep| curve.get_unseen(sweep, 0.0).len())
                .sum();
            let score = missed + CAP * unseen as f64;
            if score < best.0 {
                best = (score, Some(curve));
            }
        }
        match best {
            (score, Some(curve)) => Some((score, curve)),
            _ => None,
        }
    }

    /// The tops, rising, that put a crossing on the curve at a spot and an offset.
    fn get_tops(&self, spot: &Spot, offset: f64) -> Vec<f64> {
        let mut tops = Vec::new();
        for (shape, crossing) in spot.shapes.iter().zip(self.crossings) {
            for level in &crossing.levels {
                let top = offset + (level - offset) / shape;
                if top.is_finite() && top <= MAX_TOP {
                    tops.push(top);
                }
            }
        }
        tops.sort_by(f64::total_cmp);
        tops.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
        tops
    }

    /// How badly the curve of `phases` misses the crossings, over the pulls' misfit: counted only until it is
    /// no better than `best`.
    fn get_missed(&self, spot: &Spot, phases: &[f64], best: f64) -> f64 {
        let mut missed = spot.misfit;
        for (from_top, places) in spot.from_tops.iter().zip(&self.places) {
            let mut distance = f64::INFINITY;
            for place in places {
                distance = distance.min((from_top - phases[*place]).abs() * spot.period);
            }
            missed += (distance / self.step).powi(2).min(CAP);
            if missed >= best {
                break;
            }
        }
        missed
    }
}

/// The grid's unlike cells near its best, each fitted in full: the start is the one that fits best.
fn get_best_start(
    crossings: &[Crossing],
    pulls: &[(Pull, f64)],
    cells: &[(f64, Curve)],
    (least, start): (f64, Curve),
    step: f64,
) -> Curve {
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
        if let Ok(fitted) = fit_assigned(crossings, pulls, *cell, step)
            && fitted.cost < best.0
        {
            best = (fitted.cost, *cell);
        }
    }
    best.1
}

/// Whether two cells of the grid are of much the same curve.
fn is_alike(a: &Curve, b: &Curve) -> bool {
    let turns = (a.centre - b.centre) / b.period;
    (a.top - b.top).abs() <= 0.1
        && (a.period - b.period).abs() <= b.period / 20.0
        && (turns - turns.round()).abs() <= 1.0 / 20.0
}

fn describe(curve: &Curve) -> String {
    format!(
        "a top of {:.3} GHz at {:.3} mA and a period of {:.3} mA",
        curve.top, curve.centre, curve.period
    )
}

/// That each crossing is on the curve, and the curve crosses nowhere within a sweep where it found nothing.
/// Checked at the fit's own errors; the stored ones, and how well they fix the curve, are with the
/// asymmetries'.
fn check_explains(
    crossings: &[Crossing],
    sweeps: &[Sweep],
    found: &Found,
    step: f64,
) -> Result<(), Error> {
    let (curve, errors) = (found.curve, found.own);
    for crossing in crossings {
        let mut distance = f64::INFINITY;
        for level in &crossing.levels {
            distance = distance.min(curve.get_distance(*level, crossing.current));
        }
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
    Ok(())
}

/// How far apart two curves must be, in top, centre and period, to be unlike.
struct Spreads {
    top: f64,
    centre: f64,
    period: f64,
}

impl Spreads {
    /// Two of the best curve's errors, or a tenth of a GHz in its top and a 20th of a period in its current
    /// and its period, whichever is more.
    fn new(best: &Curve, errors: &Curve) -> Self {
        let times = 2.0;
        Self {
            top: 0.1_f64.max(times * errors.top),
            centre: (best.period / 20.0).max(times * errors.centre),
            period: (best.period / 20.0).max(times * errors.period),
        }
    }

    fn is_unlike(&self, other: &Curve, curve: &Curve) -> bool {
        let turns = (other.centre - curve.centre) / curve.period;
        (other.top - curve.top).abs() > self.top
            || (other.period - curve.period).abs() > self.period
            || (turns - turns.round()).abs() * curve.period > self.centre
    }
}

/// That no curve of the grid unlike the best explains the crossings and the pulls as well.
fn check_no_rival(
    crossings: &[Crossing],
    pulls: &[(Pull, f64)],
    cells: &[(f64, Curve)],
    least: f64,
    found: &Found,
    step: f64,
) -> Result<(), Error> {
    let curve = found.curve;
    let spreads = Spreads::new(&curve, &found.own);
    let rivals = (cells.iter())
        .filter(|(score, _)| *score <= least + MARGIN)
        .map(|(_, other)| other)
        .filter(|other| spreads.is_unlike(other, &curve));
    // A rival is one that, fitted in full, explains the crossings, and the pulls, which the grid counts only
    // coarsely, as well; one the fit cannot settle is taken for one.
    let mut tried: Vec<Curve> = Vec::new();
    for other in rivals {
        if tried.iter().any(|tried| !spreads.is_unlike(other, tried)) {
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
        let start = Curve {
            asymmetry: curve.asymmetry,
            ..*other
        };
        let rival = match fit_assigned(crossings, pulls, start, step) {
            Ok(fitted) if fitted.cost > found.cost + MARGIN => continue,
            Ok(fitted) if !spreads.is_unlike(&fitted.curve, &curve) => continue,
            Ok(fitted) => fitted.curve,
            Err(_) => start,
        };
        return Err(Error::analysis_failed(format!(
            "the crossings fit a curve of {} and one of {} as well: sweep the resonators over more of the \
             coupler's period, or measure its qubits over the currents",
            describe(&curve),
            describe(&rival)
        )));
    }
    Ok(())
}

/// That the crossings fix the curve well enough to store it.
fn check_errors(found: &Found) -> Result<(), Error> {
    let (curve, errors) = (found.curve, found.errors);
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
    Ok(())
}
