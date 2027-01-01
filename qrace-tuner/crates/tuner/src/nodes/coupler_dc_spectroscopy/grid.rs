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
/// Tops closer than this, in GHz, are one.
const TOP_RESOLUTION: f64 = 1e-3;
/// Curves are alike whose tops are this close, in GHz, and whose currents and periods are within this part of
/// a period.
const ALIKE_TOP: f64 = 0.1;
const ALIKE_PART: f64 = 20.0;
/// How many of the best curve's errors another must differ by to be unlike it.
const ALIKE_ERRORS: f64 = 2.0;
/// The most steps of the sweep the best curve may miss a crossing by, besides its error of the current.
const MAX_MISS_STEPS: f64 = 3.0;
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
/// How far behind the grid's best a cell may score, where there are pulls, to be fitted in full as a start or a far
/// rival: the grid counts the pulls too coarsely to tell their basins apart.
const PULLED_WINDOW: f64 = 4.0 * MARGIN;
/// The most far rivals that are fitted in full, the best-scoring first.
const MAX_FAR_RIVALS: usize = 200;
/// How many unlike cells are fitted in full, for the pulls' fit to start from the one that fits best.
const MAX_STARTS: usize = 10;
/// The least a qubit's peaks must spread over, in steps of its spectroscopy, to show the coupler's pull: flat
/// ones, of a coupler far from the qubit wherever the peak was found, tell nothing of the curve's shape. Noise of two
/// steps either way spreads flat ones over four, and a wrong curve that crosses the qubit right at a peak fits it.
const MIN_SPREAD: f64 = 4.5;
const MIN_PULLED: usize = 8;
const MIN_CROSSINGS_PULLED: usize = 2;

/// The curve that explains the crossings and pulls, and no other: fails where they are too few, fit no curve,
/// or fit two as well.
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
    let Some(&best) = cells.iter().min_by(|a, b| a.score.total_cmp(&b.score)) else {
        return Err(Error::analysis_failed(
            "no curve crosses the levels where the crossings are",
        ));
    };
    let start = if pulls.is_empty() {
        best.curve
    } else {
        get_best_start(crossings, &pulls, &cells, best, step)
    };
    let found = fit_asymmetries(crossings, &pulls, start, step, max_asymmetry)?;
    check_explains(crossings, sweeps, &found, step)?;
    check_no_rival(crossings, &pulls, &cells, best.score, &found, step)?;
    if !pulls.is_empty() {
        check_no_far_rival(crossings, sweeps, &pulls, &cells, best.score, &found, step)?;
    }
    check_errors(&found)?;
    Ok(found)
}

/// A cell of the grid: its best curve, and its score, how badly that explains the crossings and pulls.
#[derive(Debug, Clone, Copy)]
struct Cell {
    score: f64,
    curve: Curve,
}

/// What the grid's cells are scored against.
struct Problem {
    crossings: Vec<Crossing>,
    sweeps: Vec<Sweep>,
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
    /// The grid's axes over the currents of the crossings and sweeps.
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

    /// The `index`th period, from the shortest to the longest in equal ratios.
    fn get_period(&self, index: usize) -> f64 {
        let part = index as f64 / (PERIODS - 1) as f64;
        self.shortest * (self.longest / self.shortest).powf(part)
    }

    /// The `index`th current of the top, over one period from the lowest current.
    fn get_centre(&self, period: f64, index: usize) -> f64 {
        self.low + period * index as f64 / CENTRES as f64
    }
}

/// The pulls of a few peaks at least that the coupler moves, each with its median; none if they have too few
/// peaks between them.
fn get_useful_pulls(pulls: &[Pull]) -> Vec<(Pull, f64)> {
    let mut useful = Vec::new();
    let mut peaks = 0;
    for pull in pulls {
        if pull.currents.len() >= MIN_PEAKS && pull.get_spread() >= MIN_SPREAD {
            peaks += pull.currents.len();
            useful.push((pull.clone(), pull.get_median()));
        }
    }
    if peaks < MIN_PULLED {
        return Vec::new();
    }
    useful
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
) -> Vec<Cell> {
    let axes = Axes::new(crossings, sweeps, step);
    let problem = Problem::new(crossings, sweeps, step);
    // The pulls' misfit of each period and centre, less the least, a chi-square of the peaks' steps.
    let misfits = get_pull_misfits(&axes, pulls);
    let mut least_misfit = f64::INFINITY;
    for misfit in &misfits {
        least_misfit = least_misfit.min(*misfit);
    }
    let mut cells = Vec::new();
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
    /// The spot of a period and centre, with each crossing's place and shape there.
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

impl Problem {
    /// The crossings and sweeps, with each level once and each crossing's levels among them.
    fn new(crossings: &[Crossing], sweeps: &[Sweep], step: f64) -> Self {
        let mut levels: Vec<f64> = Vec::new();
        for crossing in crossings {
            levels.extend_from_slice(&crossing.levels);
        }
        levels.sort_by(f64::total_cmp);
        levels.dedup();
        let mut places = Vec::with_capacity(crossings.len());
        for crossing in crossings {
            let own: Vec<usize> = (crossing.levels.iter())
                .map(|level| levels.iter().position(|other| other == level))
                .map(|place| place.expect("a level"))
                .collect();
            places.push(own);
        }
        Self {
            crossings: crossings.to_vec(),
            sweeps: sweeps.to_vec(),
            levels,
            places,
            step,
        }
    }

    /// The best score and curve at a spot and an offset. `phases` is room for the curve's phase of each level,
    /// kept by the caller so that the grid does not allocate at each curve.
    fn get_best_top(&self, spot: &Spot, offset: f64, phases: &mut [f64]) -> Option<Cell> {
        let mut best_score = f64::INFINITY;
        let mut best_curve = None;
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
            let missed = self.get_missed(spot, phases, best_score);
            if missed >= best_score {
                continue;
            }
            let unseen: usize = (self.sweeps.iter())
                .map(|sweep| curve.get_unseen(sweep, 0.0).len())
                .sum();
            let score = missed + CAP * unseen as f64;
            if score < best_score {
                best_score = score;
                best_curve = Some(curve);
            }
        }
        Some(Cell {
            score: best_score,
            curve: best_curve?,
        })
    }

    /// The tops, rising, that put a crossing on the curve at a spot and an offset.
    fn get_tops(&self, spot: &Spot, offset: f64) -> Vec<f64> {
        let mut tops = Vec::new();
        for (shape, crossing) in spot.shapes.iter().zip(&self.crossings) {
            for level in &crossing.levels {
                let top = offset + (level - offset) / shape;
                if top.is_finite() && top <= MAX_TOP {
                    tops.push(top);
                }
            }
        }
        tops.sort_by(f64::total_cmp);
        tops.dedup_by(|a, b| (*a - *b).abs() < TOP_RESOLUTION);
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
    cells: &[Cell],
    best: Cell,
    step: f64,
) -> Curve {
    let mut near: Vec<&Cell> = (cells.iter())
        .filter(|cell| cell.score <= best.score + PULLED_WINDOW)
        .collect();
    near.sort_by(|a, b| a.score.total_cmp(&b.score));
    let mut tried: Vec<Curve> = Vec::new();
    let mut start = best.curve;
    let mut least_cost = f64::INFINITY;
    for cell in near {
        if tried.len() == MAX_STARTS {
            break;
        }
        if tried.iter().any(|tried| is_alike(&cell.curve, tried)) {
            continue;
        }
        tried.push(cell.curve);
        if let Ok(fitted) = fit_assigned(crossings, pulls, cell.curve, step)
            && fitted.cost < least_cost
        {
            start = cell.curve;
            least_cost = fitted.cost;
        }
    }
    start
}

/// Whether two cells of the grid are of much the same curve.
fn is_alike(a: &Curve, b: &Curve) -> bool {
    let turns = (a.centre - b.centre) / b.period;
    (a.top - b.top).abs() <= ALIKE_TOP
        && (a.period - b.period).abs() <= b.period / ALIKE_PART
        && (turns - turns.round()).abs() <= 1.0 / ALIKE_PART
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
        if distance > MAX_MISS_STEPS * step + errors.centre {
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
        Self {
            top: ALIKE_TOP.max(ALIKE_ERRORS * errors.top),
            centre: (best.period / ALIKE_PART).max(ALIKE_ERRORS * errors.centre),
            period: (best.period / ALIKE_PART).max(ALIKE_ERRORS * errors.period),
        }
    }

    /// Whether `other` differs from `curve` by more than these.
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
    cells: &[Cell],
    least: f64,
    found: &Found,
    step: f64,
) -> Result<(), Error> {
    let spreads = Spreads::new(&found.curve, &found.own);
    let near: Vec<Cell> = (cells.iter().copied())
        .filter(|cell| cell.score <= least + MARGIN)
        .collect();
    let others = get_unlike_curves(&near, found, &spreads);
    if others.len() > MAX_RIVALS {
        return Err(Error::analysis_failed(format!(
            "more than {MAX_RIVALS} curves unlike the best, of {}, fit the crossings and the pulls about as well",
            describe(&found.curve)
        )));
    }
    for other in others {
        if let Some(rival) = fit_rival(crossings, pulls, found, &spreads, other, step) {
            return Err(get_rival_error(&found.curve, &rival));
        }
    }
    Ok(())
}

/// That no curve the grid puts further behind the best explains the crossings and the pulls as well once fitted in full:
/// noise in the peaks can put the coupler's own there. One that cannot be fitted is no rival, so far behind.
fn check_no_far_rival(
    crossings: &[Crossing],
    sweeps: &[Sweep],
    pulls: &[(Pull, f64)],
    cells: &[Cell],
    least: f64,
    found: &Found,
    step: f64,
) -> Result<(), Error> {
    let spreads = Spreads::new(&found.curve, &found.own);
    let mut far: Vec<Cell> = (cells.iter().copied())
        .filter(|cell| cell.score > least + MARGIN && cell.score <= least + PULLED_WINDOW)
        .collect();
    far.sort_by(|a, b| a.score.total_cmp(&b.score));
    let others = get_unlike_curves(&far, found, &spreads);
    for other in others.into_iter().take(MAX_FAR_RIVALS) {
        let Ok(rival) = fit_assigned(crossings, pulls, other, step) else {
            continue;
        };
        if rival.own_cost <= found.own_cost + MARGIN * found.scatter
            && spreads.is_unlike(&rival.curve, &found.curve)
            && check_explains(crossings, sweeps, &rival, step).is_ok()
        {
            return Err(get_rival_error(&found.curve, &rival.curve));
        }
    }
    Ok(())
}

/// The cells' curves that are unlike the best and each other, at the best's asymmetry.
fn get_unlike_curves(cells: &[Cell], found: &Found, spreads: &Spreads) -> Vec<Curve> {
    let mut unlike: Vec<Curve> = Vec::new();
    for cell in cells {
        let curve = Curve {
            asymmetry: found.curve.asymmetry,
            ..cell.curve
        };
        let is_tried = unlike.iter().any(|other| !spreads.is_unlike(&curve, other));
        if spreads.is_unlike(&curve, &found.curve) && !is_tried {
            unlike.push(curve);
        }
    }
    unlike
}

/// The error of a curve that `rival` fits as well as.
fn get_rival_error(curve: &Curve, rival: &Curve) -> Error {
    Error::analysis_failed(format!(
        "the crossings fit a curve of {} and one of {} as well: sweep the resonators over more of the coupler's \
         period, or measure its qubits over the currents",
        describe(curve),
        describe(rival)
    ))
}

/// The curve `other` fits to in full, if it rivals the best: explains the crossings, and the pulls, which the
/// grid counts only coarsely, as well, and stays unlike it. One the fit cannot settle is taken for one.
fn fit_rival(
    crossings: &[Crossing],
    pulls: &[(Pull, f64)],
    found: &Found,
    spreads: &Spreads,
    other: Curve,
    step: f64,
) -> Option<Curve> {
    match fit_assigned(crossings, pulls, other, step) {
        Ok(fitted) if fitted.cost > found.cost + MARGIN => None,
        Ok(fitted) if !spreads.is_unlike(&fitted.curve, &found.curve) => None,
        Ok(fitted) => Some(fitted.curve),
        Err(_) => Some(other),
    }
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

/// The curve in the words of an error.
fn describe(curve: &Curve) -> String {
    format!(
        "a top of {:.3} GHz at {:.3} mA and a period of {:.3} mA",
        curve.top, curve.centre, curve.period
    )
}
