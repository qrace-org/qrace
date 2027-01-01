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

//! A qubit's frequency over the currents, which the coupler pulls, and how well a curve explains it.

use std::f64::consts::PI;

use super::{CAP, MIN_PEAKS, PULL_OUTLIER};
use crate::nodes::common::get_squid_shape;

/// The highest `1 / s₀` [`fit_pull`] tries: the coupler crosses the qubit where its shape is `s₀`, a third
/// of the way up at the lowest, for a qubit a third of the way up a curve whose top is at most [`MAX_TOP`].
const MAX_POLE: f64 = 3.0;
const POLES: usize = 30;
/// The steps of the golden-section search for the best `t` between two of the [`POLES`].
const GOLDEN_STEPS: usize = 10;

/// A qubit's frequency at each current where its spectroscopy found its peak, in mA and GHz, and the step of
/// its spectroscopy's frequencies, which each peak is known to: the coupler pulls it by about their coupling
/// squared over their detuning.
#[derive(Debug, Clone)]
pub(super) struct Pull {
    pub(super) currents: Vec<f64>,
    pub(super) frequencies: Vec<f64>,
    pub(super) step: f64,
}

impl Pull {
    /// How far its peaks spread, in its steps.
    pub(super) fn get_spread(&self) -> f64 {
        let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
        for frequency in &self.frequencies {
            (low, high) = (low.min(*frequency), high.max(*frequency));
        }
        (high - low) / self.step
    }

    /// The qubit's frequency far from the coupler, to start from: the median of its peaks.
    pub(super) fn get_median(&self) -> f64 {
        let mut sorted = self.frequencies.clone();
        sorted.sort_by(f64::total_cmp);
        sorted[sorted.len() / 2]
    }
}

/// A qubit's pull fitted at a curve's current of the top and period: how badly, in its steps squared,
/// each peak's capped at [`CAP`]; the qubit's frequency far from the coupler, in GHz; and the coupling
/// squared over the coupler's height, in GHz.
#[derive(Debug, Clone, Copy)]
pub(super) struct PullFit {
    pub(super) misfit: f64,
    pub(super) qubit: f64,
    pub(super) pull: f64,
}

/// How badly the curve's shape explains the qubits' pulls: their misfits, as [`fit_pull`] gives them.
pub(super) fn get_pull_misfit(pulls: &[(Pull, f64)], centre: f64, period: f64) -> f64 {
    (pulls.iter())
        .map(|(pull, median)| fit_pull(pull, *median, centre, period, 0.0).misfit)
        .sum()
}

/// The qubit's frequency and coupling that explain one pull best at a curve's `centre`, `period` and
/// `asymmetry`, its peaks far from `median` counted in steps.
pub(super) fn fit_pull(
    pull: &Pull,
    median: f64,
    centre: f64,
    period: f64,
    asymmetry: f64,
) -> PullFit {
    // Each peak's shape, and its frequency from the median in steps.
    let points: Vec<(f64, f64)> = (pull.currents.iter().zip(&pull.frequencies))
        .map(|(current, frequency)| {
            let turns = (current - centre) / period;
            let shape = get_squid_shape(PI * turns, asymmetry);
            (shape, (frequency - median) / pull.step)
        })
        .collect();
    let (t, line) = find_pole(&points);
    let misfit = if line.misfit.is_finite() {
        line.misfit
    } else {
        CAP * points.len() as f64
    };
    PullFit {
        misfit,
        qubit: median + line.qubit * pull.step,
        pull: if t > 0.0 {
            -line.lean / t * pull.step
        } else {
            0.0
        },
    }
}

/// The qubit's branch of its avoided crossing with the coupler: the one that is the qubit's far from it.
pub(super) fn get_branch(qubit: f64, coupler: f64, coupling: f64) -> f64 {
    let half = (qubit - coupler) / 2.0;
    (qubit + coupler) / 2.0 + half.signum() * half.hypot(coupling)
}

/// The line `qubit + lean · t s / (t s - 1)` through a pull's peaks at one `t`, and how badly it fits.
#[derive(Debug, Clone, Copy)]
struct Line {
    misfit: f64,
    qubit: f64,
    lean: f64,
}

/// The `t`, from 0 to [`MAX_POLE`], of the least misfit, and its line: the best of [`POLES`] steps, then a
/// golden-section search between its neighbours.
fn find_pole(points: &[(f64, f64)]) -> (f64, Line) {
    let mut poles = Vec::with_capacity(POLES + 1);
    for index in 0..=POLES {
        let t = MAX_POLE * index as f64 / POLES as f64;
        poles.push((t, fit_line(points, t)));
    }
    let best = (poles.into_iter())
        .min_by(|a, b| a.1.misfit.total_cmp(&b.1.misfit))
        .expect("poles");
    search_golden(points, best)
}

/// The best `t` and line within a step of `start`'s, by golden-section search.
fn search_golden(points: &[(f64, f64)], start: (f64, Line)) -> (f64, Line) {
    let step = MAX_POLE / POLES as f64;
    let mut low = (start.0 - step).max(0.0);
    let mut high = (start.0 + step).min(MAX_POLE);
    let mut best = start;
    let ratio = (5f64.sqrt() - 1.0) / 2.0;
    for _ in 0..GOLDEN_STEPS {
        let (left, right) = (high - ratio * (high - low), low + ratio * (high - low));
        let (at_left, at_right) = (fit_line(points, left), fit_line(points, right));
        for (t, fitted) in [(left, at_left), (right, at_right)] {
            if fitted.misfit < best.1.misfit {
                best = (t, fitted);
            }
        }
        if at_left.misfit <= at_right.misfit {
            high = right;
        } else {
            low = left;
        }
    }
    best
}

/// The line at one `t`, fitted to all the peaks, then again without those it leaves far off.
fn fit_line(points: &[(f64, f64)], t: f64) -> Line {
    let mut kept = vec![true; points.len()];
    let mut best = Line {
        misfit: f64::INFINITY,
        qubit: 0.0,
        lean: 0.0,
    };
    for _ in 0..2 {
        let Some((lean, qubit)) = solve_line(points, &kept, t) else {
            break;
        };
        let misses: Vec<f64> = (points.iter())
            .map(|(s, f)| f - qubit - lean * get_lean(t, *s))
            .collect();
        let misfit = misses.iter().map(|miss| (miss * miss).min(CAP)).sum();
        if misfit < best.misfit {
            best = Line {
                misfit,
                qubit,
                lean,
            };
        }
        for (kept, miss) in kept.iter_mut().zip(&misses) {
            *kept = miss.abs() <= PULL_OUTLIER;
        }
    }
    best
}

/// The `lean` and `qubit` of the least-squares line at one `t` through the peaks kept; none if they are too
/// few to fix it, or it leans the way no coupling pulls.
fn solve_line(points: &[(f64, f64)], kept: &[bool], t: f64) -> Option<(f64, f64)> {
    let (mut n, mut x, mut y, mut xx, mut xy) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for ((s, f), kept) in points.iter().zip(kept) {
        if *kept {
            let h = get_lean(t, *s);
            (n, x, y, xx, xy) = (n + 1.0, x + h, y + f, xx + h * h, xy + h * f);
        }
    }
    let determinant = n * xx - x * x;
    if n < MIN_PEAKS as f64 || determinant <= f64::EPSILON * n * xx {
        return None;
    }
    let lean = (n * xy - x * y) / determinant;
    let qubit = (y - lean * x) / n;
    // `lean` is `-k t`, with `k` positive.
    if lean > 0.0 || !lean.is_finite() {
        return None;
    }
    Some((lean, qubit))
}

/// What the line's `lean` multiplies at a peak of shape `s`.
fn get_lean(t: f64, s: f64) -> f64 {
    s / (t * s - 1.0)
}
