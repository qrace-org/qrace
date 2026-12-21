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

//! `coupler_dc_spectroscopy`: the coupler's SQUID curve, `f = fmax · sqrt(|cos(π (I - Ic) / I0)|) + offset`,
//! tergite-autocalibration's model, fitted through where the coupler crosses its qubits and their
//! resonators, each at the frequency it crosses. tergite-autocalibration measures its own sweep of both; this
//! node fits the crossings the coupler's spectroscopy nodes stored, which its sweep would find.
//!
//! A qubit's crossing is at the qubit's frequency. A crossing the resonator's sweep finds may be the
//! resonator's own, or its qubit's, which moves the resonator through their dispersive shift:
//! tergite-autocalibration takes each for the resonator's. Here each is taken at whichever of the two the
//! curve passes, and the curve is the one that crosses where each sweep found a crossing and nowhere else in
//! it, as tergite-autocalibration's sweep would show. A curve the crossings do not single out, or that leaves
//! a crossing unexplained, is not stored.

use serde_json::Value;

use super::coupler_spectroscopy::get_roles;
use super::{Element, Node};
use crate::config::DeviceConfig;
use crate::fit::least_squares::{self, Parameter};
use crate::fit::{Dataset, Fit};
use crate::state::Record;
use crate::{Error, Fits};

/// The fit's units, so that its numbers are of a size: GHz and mA.
const GHZ: f64 = 1e9;
const MA: f64 = 1e-3;
/// The grid of curves the fit starts from: periods from a 12th of the sweep to 20 times, and currents of the
/// top over a period.
const PERIODS: usize = 120;
const CENTRES: usize = 64;
/// The most a crossing's miss counts, in steps of the sweep squared, so that one crossing does not outweigh
/// the rest; a crossing the curve has within the sweep where the sweep found none counts as much.
const CAP: f64 = 16.0;
/// How much worse than the best, in steps squared, another curve may fit and still be taken for as good.
const MARGIN: f64 = 4.0;
/// The offsets the grid tries, in GHz: a coupler's, less its charging energy, which for a transmon is from 0
/// to a few hundred MHz. Where the crossings do not fix it, the curve is fitted at each, and their spread is
/// part of its errors.
const OFFSETS: [f64; 3] = [0.0, -0.15, -0.3];
/// The most an offset fitted may be off, in GHz, to be kept.
const MAX_OFFSET_ERROR: f64 = 0.1;
/// The highest top a coupler has, in GHz: a curve above it is not one.
const MAX_TOP: f64 = 12.0;
/// The most a curve's errors may be, for it to be stored: of its top in GHz, and of its current and period
/// as a part of the period.
const MAX_TOP_ERROR: f64 = 1.0;
const MAX_CENTRE_ERROR: f64 = 0.1;
const MAX_PERIOD_ERROR: f64 = 0.25;
/// The most a level may be of the curve's height for the curve to cross it rather than graze it.
const GRAZE: f64 = 0.999;
/// The step assumed for crossings with no sweep, in mA.
const DEFAULT_STEP: f64 = 0.05;
/// How well a qubit's peak is known, in GHz, where its record keeps no step: about tergite-tuner's step of
/// its spectroscopy, 6 MHz over 71.
const PULL_STEP: f64 = 1e-4;
/// The most a qubit's peak may be off the fitted pull, in steps of its spectroscopy, to be taken for its own branch: a
/// peak further off, near a crossing, is the coupler's.
const PULL_OUTLIER: f64 = 10.0;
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
/// The fewest peaks of a qubit for its pull to be fitted, of the qubits for the pulls to count, and the
/// fewest crossings with them.
const MIN_PEAKS: usize = 4;
/// The least a qubit's peaks must spread over, in steps of its spectroscopy, to show the coupler's pull: flat
/// ones, of a coupler far from the qubit wherever the peak was found, tell nothing of the curve's shape.
const MIN_SPREAD: f64 = 3.0;
const MIN_PULLED: usize = 8;
/// The asymmetries of the SQUID's junctions the fit tries, up to `max_asymmetry`: its curve is
/// `(cos² + d² sin²)^¼`, rounder at its bottom than `sqrt|cos|` as `d` grows.
const ASYMMETRIES: [f64; 7] = [0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6];
/// `max_asymmetry` by default: of a SQUID designed of equal junctions, which fabrication leaves within a few
/// percent of each other.
const MAX_ASYMMETRY: f64 = 0.2;
const MIN_CROSSINGS_PULLED: usize = 2;

pub const NODE: Node = Node {
    name: "coupler_dc_spectroscopy",
    program: "",
    sweeps: &[],
    outer_sweeps: 0,
    outer_fields: &[],
    reads_from: &[],
    // The resonators' crossings, of the coupler with themselves or their qubits, and the qubits' crossings
    // and frequencies over the currents, which the coupler pulls: tergite-autocalibration's measures both.
    depends_on: &["qubit_spectroscopy_vs_current"],
    needs: &["clock_freqs:f01", "clock_freqs:readout"],
    repetitions: 1,
    keeps_shots: false,
    element: Element::CouplerFit,
    keeps_fields: &["clock_freqs:f01", "clock_freqs:readout"],
    get_inputs: None,
    settings: &["max_asymmetry"],
    get_points: get_no_points,
    analyse,
    stored: &[
        ("fmax", "fmax"),
        ("Ic", "Ic"),
        ("I0", "I0"),
        ("offset", "offset"),
        ("asymmetry", "asymmetry"),
    ],
};

fn get_no_points(_: &str, _: &Record, _: &DeviceConfig) -> Result<Vec<Vec<f64>>, Error> {
    Ok(Vec::new())
}

/// A crossing: its current, in mA, and the levels it may be at, in GHz.
#[derive(Debug, Clone)]
struct Crossing {
    current: f64,
    levels: Vec<f64>,
}

/// A resonator's sweep: the levels whose crossings move the resonator, its own and its qubit's, in GHz; the
/// crossings it found; and its currents and step, in mA.
#[derive(Debug, Clone)]
struct Sweep {
    levels: [f64; 2],
    found: Vec<f64>,
    range: [f64; 2],
    step: f64,
}

/// A qubit's frequency at each current where its spectroscopy found its peak, in mA and GHz, and the step of
/// its spectroscopy's frequencies, which each peak is known to: the coupler pulls it by about their coupling
/// squared over their detuning.
#[derive(Debug, Clone)]
struct Pull {
    currents: Vec<f64>,
    frequencies: Vec<f64>,
    step: f64,
}

impl Pull {
    /// How far its peaks spread, in its steps.
    fn get_spread(&self) -> f64 {
        let (low, high) = (self.frequencies.iter())
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), f| {
                (low.min(*f), high.max(*f))
            });
        (high - low) / self.step
    }

    /// The qubit's frequency far from the coupler, to start from: the median of its peaks.
    fn get_median(&self) -> f64 {
        let mut sorted = self.frequencies.clone();
        sorted.sort_by(f64::total_cmp);
        sorted[sorted.len() / 2]
    }
}

/// The qubit's branch of its avoided crossing with the coupler: the one that is the qubit's far from it.
fn get_branch(qubit: f64, coupler: f64, coupling: f64) -> f64 {
    let half = (qubit - coupler) / 2.0;
    (qubit + coupler) / 2.0 + half.signum() * half.hypot(coupling)
}

/// A qubit's pull fitted at a curve's current of the top and period: how badly, in its steps squared,
/// each peak's capped at [`CAP`]; the qubit's frequency far from the coupler, in GHz; and the coupling
/// squared over the coupler's height, in GHz.
#[derive(Debug, Clone, Copy)]
struct PullFit {
    misfit: f64,
    qubit: f64,
    pull: f64,
}

/// The highest `1 / s₀` [`fit_pull`] tries: the coupler crosses the qubit where its shape is `s₀`, a third
/// of the way up at the lowest, for a qubit a third of the way up a curve whose top is at most [`MAX_TOP`].
const MAX_POLE: f64 = 3.0;
const POLES: usize = 30;

/// How well the curve's shape, `s = sqrt(|cos(π (I - centre) / period)|)`, explains a qubit's pull, whatever
/// its top and offset. Far from a crossing the coupler, at `f_c = offset + (top - offset) s`, pulls the
/// qubit, of `F`, to `F + g² / (F - f_c) = F - k / (s - s₀)`, with `s₀` the shape at which it would cross the
/// qubit and `k = g² / (top - offset)`. For each `t = 1 / s₀` it is linear, `F + L t s / (t s - 1)` with
/// `L = -k t`, and fitted so; then without the peaks it leaves more than [`PULL_OUTLIER`] off, near a crossing
/// or on the coupler's branch; `t` of the least misfit is then refined. A pull that would draw the qubit
/// towards the coupler is none.
fn fit_pull(pull: &Pull, median: f64, centre: f64, period: f64, asymmetry: f64) -> PullFit {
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

/// Where a curve of `asymmetry` is at `ratio` of its height, as a part of the period from its top: none
/// below its bottom.
fn get_phase(ratio: f64, asymmetry: f64) -> Option<f64> {
    let squared = asymmetry * asymmetry;
    let cos_squared = (ratio.powi(4) - squared) / (1.0 - squared);
    (cos_squared >= 0.0).then(|| cos_squared.min(1.0).sqrt().acos() / std::f64::consts::PI)
}

/// The curve's shape `turns` of a period from its top, of a SQUID of `asymmetry`: 1 at the top.
fn get_shape(turns: f64, asymmetry: f64) -> f64 {
    let (sin, cos) = (std::f64::consts::PI * turns).sin_cos();
    (cos * cos + asymmetry * asymmetry * sin * sin)
        .sqrt()
        .sqrt()
}

/// How badly the curve's shape explains the qubits' pulls: their misfits, as [`fit_pull`] gives them.
fn get_pull_misfit(pulls: &[(Pull, f64)], centre: f64, period: f64) -> f64 {
    (pulls.iter())
        .map(|(pull, median)| fit_pull(pull, *median, centre, period, 0.0).misfit)
        .sum()
}

/// A curve, in GHz and mA: its top, `fmax + offset`, the current at it, its period, its offset, and its
/// SQUID's asymmetry.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Curve {
    top: f64,
    centre: f64,
    period: f64,
    offset: f64,
    asymmetry: f64,
}

impl Curve {
    /// The coupler's frequency at `current`.
    fn get_frequency(&self, current: f64) -> f64 {
        let shape = get_shape((current - self.centre) / self.period, self.asymmetry);
        self.offset + (self.top - self.offset) * shape
    }

    /// Where the curve crosses `level` in a period, as a part of the period from its top: none if it does not,
    /// nor if its top only grazes the level, which a sweep cannot tell from passing it.
    fn get_phase(&self, level: f64) -> Option<f64> {
        let ratio = (level - self.offset) / (self.top - self.offset);
        (0.0..=GRAZE)
            .contains(&ratio)
            .then(|| get_phase(ratio, self.asymmetry))
            .flatten()
    }

    /// How far `current` is from the curve's nearest crossing of `level`.
    fn get_distance(&self, level: f64, current: f64) -> f64 {
        let Some(phase) = self.get_phase(level) else {
            return f64::INFINITY;
        };
        let turns = (current - self.centre) / self.period;
        let from_top = (turns - turns.round()).abs();
        (from_top - phase).abs() * self.period
    }

    /// Where the curve crosses `level` within `range`.
    fn get_crossings(&self, level: f64, range: [f64; 2]) -> Vec<f64> {
        let Some(phase) = self.get_phase(level) else {
            return Vec::new();
        };
        let first = ((range[0] - self.centre) / self.period).floor() as i64 - 1;
        let last = ((range[1] - self.centre) / self.period).ceil() as i64 + 1;
        let sides: &[f64] = if phase > 0.0 { &[-1.0, 1.0] } else { &[0.0] };
        (first..=last)
            .flat_map(|turn| {
                sides
                    .iter()
                    .map(move |side| self.centre + self.period * (turn as f64 + side * phase))
            })
            .filter(|current| (range[0]..=range[1]).contains(current))
            .collect()
    }

    /// The crossings `sweep` would have found, more than `edge` inside its first and last current, that it
    /// did not: none within two steps. A crossing between two currents shows as the resonator's jump between
    /// them.
    fn get_unseen(&self, sweep: &Sweep, edge: f64) -> Vec<(f64, f64)> {
        let margin = 2.0 * sweep.step;
        let inside = [sweep.range[0] + edge, sweep.range[1] - edge];
        (sweep.levels.iter())
            .flat_map(|level| {
                self.get_crossings(*level, inside)
                    .into_iter()
                    .map(move |current| (*level, current))
            })
            .filter(|(_, current)| {
                !(sweep.found.iter()).any(|found| (found - current).abs() <= margin)
            })
            .collect()
    }
}

/// The coupler's curve, from the crossings its dataset's qubits keep in their attributes.
pub fn analyse(dataset: &Dataset, coupler: &str) -> Result<Fits, Error> {
    let roles = get_roles(dataset, coupler)?;
    let mut crossings = Vec::new();
    let mut sweeps = Vec::new();
    let mut pulls = Vec::new();
    for (element, role) in roles.iter().zip(["control", "target"]) {
        let attributes = &dataset.variables[&format!("y{element}")].attributes;
        let get = |field: &str| {
            (attributes.get(field))
                .and_then(Value::as_f64)
                .ok_or_else(|| Error::invalid_input(format!("y{element} keeps no {field}")))
        };
        let (qubit, resonator) = (
            get("clock_freqs:f01")? / GHZ,
            get("clock_freqs:readout")? / GHZ,
        );
        let get_list = |field: &str| -> Vec<f64> {
            (attributes.get(crate::session::COUPLER_STATE))
                .and_then(|record| record.get(field))
                .and_then(Value::as_array)
                .map(|values| values.iter().filter_map(Value::as_f64).collect())
                .unwrap_or_default()
        };
        for current in get_list(&format!("{role}_qubit_crossing_points")) {
            crossings.push(Crossing {
                current: current / MA,
                levels: vec![qubit],
            });
        }
        let found: Vec<f64> = get_list(&format!("{role}_resonator_crossing_points"))
            .iter()
            .map(|current| current / MA)
            .collect();
        for current in &found {
            crossings.push(Crossing {
                current: *current,
                levels: vec![resonator, qubit],
            });
        }
        let pulled = (get_list(&format!("{role}_qubit_currents")).iter())
            .zip(get_list(&format!("{role}_qubit_frequencies")))
            .map(|(current, frequency)| (current / MA, frequency / GHZ))
            .collect::<Vec<(f64, f64)>>();
        if !pulled.is_empty() {
            let (currents, frequencies) = pulled.into_iter().unzip();
            let step = (attributes.get(crate::session::COUPLER_STATE))
                .and_then(|record| record.get(format!("{role}_qubit_frequency_step")))
                .and_then(Value::as_f64)
                .map(|step| step / GHZ)
                .filter(|step| *step > 0.0)
                .unwrap_or(PULL_STEP);
            pulls.push(Pull {
                currents,
                frequencies,
                step,
            });
        }
        if let [first, last, step] = get_list("resonator_sweep_currents")[..] {
            sweeps.push(Sweep {
                levels: [resonator, qubit],
                found,
                range: [first / MA, last / MA],
                step: step / MA,
            });
        }
    }
    let attributes = &dataset.variables[&format!("y{}", roles[0])].attributes;
    let max_asymmetry = (attributes.get(crate::session::COUPLER_STATE))
        .and_then(|record| record.get("max_asymmetry"))
        .map(|value| {
            value
                .as_f64()
                .filter(|value| (0.0..1.0).contains(value))
                .ok_or_else(|| {
                    Error::invalid_input(format!(
                        "{coupler} max_asymmetry is {value}: give one from 0 to below 1"
                    ))
                })
        })
        .transpose()?
        .unwrap_or(MAX_ASYMMETRY);
    let found = fit_curve(&crossings, &sweeps, &pulls, max_asymmetry)?;
    let (curve, errors) = (found.curve, found.errors);
    let fit = |value: f64, error: f64, scale: f64| Fit {
        value: value * scale,
        error: Some(error * scale),
    };
    Ok([
        (
            "fmax".to_string(),
            fit(
                curve.top - curve.offset,
                errors.top.hypot(errors.offset),
                GHZ,
            ),
        ),
        ("Ic".to_string(), fit(curve.centre, errors.centre, MA)),
        ("I0".to_string(), fit(curve.period, errors.period, MA)),
        ("offset".to_string(), fit(curve.offset, errors.offset, GHZ)),
        (
            "asymmetry".to_string(),
            fit(curve.asymmetry, errors.asymmetry, 1.0),
        ),
    ]
    .into())
}

/// A curve and its errors.
#[derive(Debug, Clone, Copy)]
struct Found {
    curve: Curve,
    errors: Curve,
    /// The fit's chi-square: of the crossings in steps of the sweep, and of the pulls in steps of theirs.
    cost: f64,
    /// Its reduced chi-square, or 1 where it is less: how much more than their steps the residuals scatter.
    scatter: f64,
    /// Its errors at its asymmetry alone, which rivals are told apart by: `errors` holds the other
    /// asymmetries' too, which a rival unlike it may be within.
    own: Curve,
}

/// The curve through the crossings, in GHz and mA, and its errors. Of a grid of periods, currents of the
/// top and offsets, each with each top that puts a crossing on the curve, the curve that explains the
/// crossings and the sweeps best is fitted in full: each crossing's current against where the curve crosses
/// its level. It fails where a crossing is missed, where the curve crosses within a sweep where it found
/// nothing, where a curve unlike it explains them as well, or where its errors are too large to say.
fn fit_curve(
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

/// The curve `start`, fitted in full at each of [`ASYMMETRIES`] up to `max`, from its fit at the first: the one of the
/// least chi-square, its errors widened to the curves of the others within 1 of it, times its reduced
/// chi-square where its residuals scatter more than their steps, as the crossings tell little of the curve's
/// bottom, where the asymmetry shows.
fn fit_asymmetries(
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
fn fit_assigned(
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A chip's qubits and resonators, in GHz.
    const TWO_TRANSMONS: [(f64, f64); 2] = [(4.8, 6.5), (5.1, 6.81)];
    const TERGITE_V8A: [(f64, f64); 2] = [(4.6362, 6.8323), (5.0655, 7.0805)];

    /// The twin's coupler, a symmetric SQUID: `(top + ec) sqrt|cos φ| - ec`, in GHz and mA.
    fn get_frequency(top: f64, centre: f64, period: f64, current: f64) -> f64 {
        let ec = 0.1;
        let phase = std::f64::consts::PI * (current - centre) / period;
        (top + ec) * phase.cos().abs().sqrt() - ec
    }

    /// What each resonator's sweep finds of the coupler, `points` currents over `range`: a crossing between
    /// two currents where the coupler passes the resonator or its qubit, those within two steps one.
    fn get_sweeps(
        chip: &[(f64, f64)],
        [top, centre, period]: [f64; 3],
        range: [f64; 2],
        points: usize,
    ) -> (Vec<Crossing>, Vec<Sweep>) {
        let step = (range[1] - range[0]) / (points - 1) as f64;
        let currents: Vec<f64> = (0..points)
            .map(|index| range[0] + step * index as f64)
            .collect();
        let (mut crossings, mut sweeps) = (Vec::new(), Vec::new());
        for (qubit, resonator) in chip {
            let mut found: Vec<f64> = Vec::new();
            for pair in currents.windows(2) {
                let [before, after] =
                    [pair[0], pair[1]].map(|current| get_frequency(top, centre, period, current));
                if [*qubit, *resonator]
                    .iter()
                    .any(|level| (before > *level) != (after > *level))
                {
                    found.push((pair[0] + pair[1]) / 2.0);
                }
            }
            let mut groups: Vec<Vec<f64>> = Vec::new();
            for current in found {
                match groups.last_mut() {
                    Some(group) if current - group[group.len() - 1] <= 2.0 * step => {
                        group.push(current)
                    }
                    _ => groups.push(vec![current]),
                }
            }
            let found: Vec<f64> = (groups.iter())
                .map(|group| group.iter().sum::<f64>() / group.len() as f64)
                .collect();
            for current in &found {
                crossings.push(Crossing {
                    current: *current,
                    levels: vec![*resonator, *qubit],
                });
            }
            sweeps.push(Sweep {
                levels: [*resonator, *qubit],
                found,
                range,
                step,
            });
        }
        (crossings, sweeps)
    }

    /// What each qubit's spectroscopy finds at `points` currents over `range`: its peak, the qubit's branch of
    /// its avoided crossing with the coupler, coupled by 70 MHz, to tergite-tuner's step of 6 MHz over 71,
    /// where it is within the 6 MHz around the qubit's `f01` as calibrated at 0 A; each moved by up to `jitter` steps either way, as noise
    /// or drift would.
    fn get_pulls(
        chip: &[(f64, f64)],
        [top, centre, period]: [f64; 3],
        range: [f64; 2],
        points: usize,
        jitter: i64,
    ) -> Vec<Pull> {
        // A draw of whole steps, the same each run.
        let mut seed: u64 = 0x2545_f491_4f6c_dd1d;
        let mut draw = move || {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            ((seed >> 33) % (2 * jitter as u64 + 1)) as i64 - jitter
        };
        let (coupling, span, frequency_step) = (0.07, 6e-3, 6e-3 / 70.0);
        let step = (range[1] - range[0]) / (points - 1) as f64;
        (chip.iter())
            .map(|(qubit, _)| {
                let parked = get_branch(*qubit, get_frequency(top, centre, period, 0.0), coupling);
                let (currents, frequencies) = (0..points)
                    .map(|index| range[0] + step * index as f64)
                    .map(|current| {
                        let coupler = get_frequency(top, centre, period, current);
                        let peak = get_branch(*qubit, coupler, coupling);
                        let steps = ((peak - parked) / frequency_step).round() + draw() as f64;
                        (current, parked + steps * frequency_step)
                    })
                    .filter(|(_, peak)| (peak - parked).abs() <= span / 2.0)
                    .unzip();
                Pull {
                    currents,
                    frequencies,
                    step: frequency_step,
                }
            })
            .collect()
    }

    /// Whether the curve is the coupler's, within twice its errors and the sweep's step.
    fn is_right(found: &Found, truth: [f64; 3]) -> bool {
        is_within(found, truth, 2.0)
    }

    /// Whether the curve is the coupler's, within `sigmas` of its errors and the sweep's step.
    fn is_within(found: &Found, [top, centre, period]: [f64; 3], sigmas: f64) -> bool {
        let (curve, errors) = (found.curve, found.errors);
        let turns = (curve.centre - centre) / period;
        (curve.top - top).abs() < sigmas * errors.top + 0.02
            && (turns - turns.round()).abs() * period < sigmas * errors.centre + 0.05
            && (curve.period - period).abs() < sigmas * errors.period + 0.01 * period
    }

    /// Over couplers of many tops, periods and currents on both test chips' qubits, swept over the DAC's ±3 mA:
    /// the fit gives the coupler's curve or fails, never another curve. Slow unoptimised: run it with
    /// `cargo test --release -- --ignored`.
    #[test]
    #[ignore = "a minute or more unoptimised"]
    fn the_fit_gives_the_coupler_s_curve_or_none() {
        // Right, failed and wrong, from the crossings alone, with the qubits' pull, and with it moved by up to
        // two steps either way: a fit of jittered peaks, whose errors are as honest as their scatter, is
        // wrong beyond four of its errors, as about one of the scan's 450 values is beyond three by chance.
        let mut counts = [[0, 0, 0]; 3];
        for chip in [TWO_TRANSMONS, TERGITE_V8A] {
            for top in [5.5, 6.1, 6.7, 7.3, 7.6] {
                for period in [2.5, 3.333, 5.0, 6.667, 10.0] {
                    for centre in [-2.0, -0.7, 0.5] {
                        let truth = [top, centre, period];
                        let (crossings, sweeps) = get_sweeps(&chip, truth, [-3.0, 3.0], 61);
                        let pulls = get_pulls(&chip, truth, [-3.0, 3.0], 61, 0);
                        let jittered = get_pulls(&chip, truth, [-3.0, 3.0], 61, 2);
                        for (case, (pulls, counts)) in [&[][..], &pulls[..], &jittered[..]]
                            .iter()
                            .zip(&mut counts)
                            .enumerate()
                        {
                            let sigmas = if case == 2 { 4.0 } else { 2.0 };
                            match fit_curve(&crossings, &sweeps, pulls, MAX_ASYMMETRY) {
                                Ok(found) if is_within(&found, truth, sigmas) => counts[0] += 1,
                                Ok(found) => {
                                    eprintln!("WRONG {truth:?}, case {case}: {found:?}");
                                    counts[2] += 1;
                                }
                                Err(error) => {
                                    eprintln!(
                                        "FAILED {truth:?} {} crossings, {} pulls: {}",
                                        crossings.len(),
                                        pulls.len(),
                                        error.message
                                    );
                                    counts[1] += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
        let [
            [alone, alone_failed, _],
            [pulled, pulled_failed, _],
            [jittered, jittered_failed, _],
        ] = counts;
        eprintln!(
            "crossings alone: {alone} right, {alone_failed} failed; with the pull: {pulled} right, \
             {pulled_failed} failed; with it jittered: {jittered} right, {jittered_failed} failed"
        );
        assert!(
            counts.iter().all(|counts| counts[2] == 0)
                && alone >= alone_failed
                && pulled > alone
                && jittered >= alone,
            "{counts:?}"
        );
    }

    /// The test chips' couplers over their sweeps, and tergite_v8a's over the DAC's ±3 mA, which crosses ten
    /// times: each curve is found, with its qubits' pull, as the node measures them.
    #[test]
    fn the_test_chips_couplers_are_found() {
        for (chip, truth, range, points) in [
            (TWO_TRANSMONS, [6.2, -0.667, 6.667], [-2.8, 2.8], 57),
            (TERGITE_V8A, [7.3, -0.833, 3.333], [-1.5, 0.6], 43),
            (TERGITE_V8A, [7.3, -0.833, 3.333], [-3.0, 3.0], 61),
        ] {
            let (crossings, sweeps) = get_sweeps(&chip, truth, range, points);
            let pulls = get_pulls(&chip, truth, range, points, 0);
            let found = fit_curve(&crossings, &sweeps, &pulls, MAX_ASYMMETRY).unwrap();
            assert!(
                is_right(&found, truth),
                "{truth:?} over {range:?}: {found:?}"
            );
        }
    }

    /// two_transmons' resonators jump where its coupler crosses their qubits, a pair on either side of its
    /// top. Taken for the resonators' own crossings, they fit as well, but the curve then crosses the qubits
    /// within the sweep, where their resonators did not jump: they are the qubits'. The crossings alone do
    /// not tell its bottom, nor so its SQUID's asymmetry: its qubits' pull, as the node measures it, does.
    #[test]
    fn crossings_that_fit_either_way_are_those_the_sweep_agrees_with() {
        let found = [(5.1, 6.81, [-2.4, 1.1]), (4.8, 6.5, [-2.6, 1.3])];
        let (mut crossings, mut sweeps) = (Vec::new(), Vec::new());
        for (qubit, resonator, currents) in found {
            for current in currents {
                crossings.push(Crossing {
                    current,
                    levels: vec![resonator, qubit],
                });
            }
            sweeps.push(Sweep {
                levels: [resonator, qubit],
                found: currents.to_vec(),
                range: [-2.8, 2.8],
                step: 0.1,
            });
        }

        let pulls = get_pulls(&TWO_TRANSMONS, [6.2, -0.667, 6.667], [-2.2, 2.0], 43, 0);

        let curve = fit_curve(&crossings, &sweeps, &pulls, MAX_ASYMMETRY)
            .unwrap()
            .curve;

        assert!((curve.top - 6.2).abs() < 0.4, "{curve:?}");
        assert!((curve.centre + 0.65).abs() < 0.05, "{curve:?}");
    }

    /// Over [-2.8, 2.0] mA, as two_transmons' configuration sweeps, the resonators' reading puts the
    /// qubits' crossings just beyond the sweep for some charging energies: both fit, and none is stored.
    #[test]
    fn crossings_that_fit_either_way_over_a_short_sweep_fail() {
        let found = [(5.1, 6.81, [-2.4, 1.1]), (4.8, 6.5, [-2.6, 1.3])];
        let (mut crossings, mut sweeps) = (Vec::new(), Vec::new());
        for (qubit, resonator, currents) in found {
            for current in currents {
                crossings.push(Crossing {
                    current,
                    levels: vec![resonator, qubit],
                });
            }
            sweeps.push(Sweep {
                levels: [resonator, qubit],
                found: currents.to_vec(),
                range: [-2.8, 2.0],
                step: 0.1,
            });
        }
        assert!(fit_curve(&crossings, &sweeps, &[], MAX_ASYMMETRY).is_err());
    }

    #[test]
    fn too_few_crossings_fail() {
        let crossings: Vec<Crossing> = (0..3)
            .map(|index| Crossing {
                current: index as f64,
                levels: vec![5.0],
            })
            .collect();
        assert!(fit_curve(&crossings, &[], &[], MAX_ASYMMETRY).is_err());
    }
}
