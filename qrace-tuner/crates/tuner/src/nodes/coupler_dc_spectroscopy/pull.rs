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

//! A qubit's frequency over the currents, which the coupler pulls, and how well a curve explains it.

use super::curve::get_shape;
use super::{CAP, MIN_PEAKS, PULL_OUTLIER};

/// The highest `1 / s₀` [`fit_pull`] tries: the coupler crosses the qubit where its shape is `s₀`, a third
/// of the way up at the lowest, for a qubit a third of the way up a curve whose top is at most [`MAX_TOP`].
const MAX_POLE: f64 = 3.0;
const POLES: usize = 30;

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
        let (low, high) = (self.frequencies.iter())
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), f| {
                (low.min(*f), high.max(*f))
            });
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

/// How well the curve's shape, `s = sqrt(|cos(π (I - centre) / period)|)`, explains a qubit's pull, whatever
/// its top and offset. Far from a crossing the coupler, at `f_c = offset + (top - offset) s`, pulls the
/// qubit, of `F`, to `F + g² / (F - f_c) = F - k / (s - s₀)`, with `s₀` the shape at which it would cross the
/// qubit and `k = g² / (top - offset)`. For each `t = 1 / s₀` it is linear, `F + L t s / (t s - 1)` with
/// `L = -k t`, and fitted so; then without the peaks it leaves more than [`PULL_OUTLIER`] off, near a crossing
/// or on the coupler's branch; `t` of the least misfit is then refined. A pull that would draw the qubit
/// towards the coupler is none.
pub(super) fn fit_pull(
    pull: &Pull,
    median: f64,
    centre: f64,
    period: f64,
    asymmetry: f64,
) -> PullFit {
    let shape = |current: f64| get_shape((current - centre) / period, asymmetry);
    // Each peak's shape, and its frequency from the median in steps.
    let points: Vec<(f64, f64)> = (pull.currents.iter().zip(&pull.frequencies))
        .map(|(current, frequency)| (shape(*current), (frequency - median) / pull.step))
        .collect();
    let fit_at = |t: f64| -> (f64, f64, f64) {
        let lean = |s: f64| s / (t * s - 1.0);
        let mut kept = vec![true; points.len()];
        let mut best = (f64::INFINITY, 0.0, 0.0);
        for _ in 0..2 {
            let (mut n, mut x, mut y, mut xx, mut xy) = (0.0, 0.0, 0.0, 0.0, 0.0);
            for ((s, f), kept) in points.iter().zip(&kept) {
                if *kept {
                    let h = lean(*s);
                    (n, x, y, xx, xy) = (n + 1.0, x + h, y + f, xx + h * h, xy + h * f);
                }
            }
            let determinant = n * xx - x * x;
            if n < MIN_PEAKS as f64 || determinant <= f64::EPSILON * n * xx {
                break;
            }
            let lean_by = (n * xy - x * y) / determinant;
            let qubit = (y - lean_by * x) / n;
            // `L` is `-k t`, with `k` positive.
            if lean_by > 0.0 || !lean_by.is_finite() {
                break;
            }
            let misses: Vec<f64> = (points.iter())
                .map(|(s, f)| f - qubit - lean_by * lean(*s))
                .collect();
            let misfit = misses.iter().map(|miss| (miss * miss).min(CAP)).sum();
            if misfit < best.0 {
                best = (misfit, qubit, lean_by);
            }
            for (kept, miss) in kept.iter_mut().zip(&misses) {
                *kept = miss.abs() <= PULL_OUTLIER;
            }
        }
        best
    };
    let poles: Vec<(f64, (f64, f64, f64))> = (0..=POLES)
        .map(|index| MAX_POLE * index as f64 / POLES as f64)
        .map(|t| (t, fit_at(t)))
        .collect();
    let (mut low, mut high, mut best) = {
        let index = (0..poles.len())
            .min_by(|a, b| poles[*a].1.0.total_cmp(&poles[*b].1.0))
            .expect("poles");
        let step = MAX_POLE / POLES as f64;
        (
            (poles[index].0 - step).max(0.0),
            (poles[index].0 + step).min(MAX_POLE),
            poles[index],
        )
    };
    // A golden-section search between the best's neighbours.
    let ratio = (5f64.sqrt() - 1.0) / 2.0;
    for _ in 0..10 {
        let (left, right) = (high - ratio * (high - low), low + ratio * (high - low));
        let (at_left, at_right) = (fit_at(left), fit_at(right));
        for (t, fitted) in [(left, at_left), (right, at_right)] {
            if fitted.0 < best.1.0 {
                best = (t, fitted);
            }
        }
        if at_left.0 <= at_right.0 {
            high = right;
        } else {
            low = left;
        }
    }
    let (t, (misfit, qubit, lean_by)) = best;
    PullFit {
        misfit: if misfit.is_finite() {
            misfit
        } else {
            CAP * points.len() as f64
        },
        qubit: median + qubit * pull.step,
        pull: if t > 0.0 {
            -lean_by / t * pull.step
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
