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

pub const NODE: Node = Node {
    name: "coupler_dc_spectroscopy",
    program: "",
    sweeps: &[],
    outer_sweeps: 0,
    outer_fields: &[],
    reads_from: &[],
    // The resonators' crossings, of the coupler with themselves or their qubits; those of the qubits'
    // spectroscopy too, where it ran: it fails where the coupling pushes a qubit out of its span.
    depends_on: &["resonator_spectroscopy_vs_current"],
    needs: &["clock_freqs:f01", "clock_freqs:readout"],
    repetitions: 1,
    keeps_shots: false,
    element: Element::CouplerFit,
    keeps_fields: &["clock_freqs:f01", "clock_freqs:readout"],
    get_inputs: None,
    settings: &[],
    get_points: get_no_points,
    analyse,
    stored: &[
        ("fmax", "fmax"),
        ("Ic", "Ic"),
        ("I0", "I0"),
        ("offset", "offset"),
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

/// A curve, in GHz and mA: its top, `fmax + offset`, the current at it, its period and its offset.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Curve {
    top: f64,
    centre: f64,
    period: f64,
    offset: f64,
}

impl Curve {
    /// Where the curve crosses `level` in a period, as a part of the period from its top: none if it does not,
    /// nor if its top only grazes the level, which a sweep cannot tell from passing it.
    fn get_phase(&self, level: f64) -> Option<f64> {
        let ratio = (level - self.offset) / (self.top - self.offset);
        (0.0..=GRAZE)
            .contains(&ratio)
            .then(|| (ratio * ratio).acos() / std::f64::consts::PI)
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
        if let [first, last, step] = get_list("resonator_sweep_currents")[..] {
            sweeps.push(Sweep {
                levels: [resonator, qubit],
                found,
                range: [first / MA, last / MA],
                step: step / MA,
            });
        }
    }
    let found = fit_curve(&crossings, &sweeps)?;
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
    ]
    .into())
}

/// A curve and its errors.
#[derive(Debug, Clone, Copy)]
struct Found {
    curve: Curve,
    errors: Curve,
}

/// The curve through the crossings, in GHz and mA, and its errors. Of a grid of periods, currents of the
/// top and offsets, each with each top that puts a crossing on the curve, the curve that explains the
/// crossings and the sweeps best is fitted in full: each crossing's current against where the curve crosses
/// its level. It fails where a crossing is missed, where the curve crosses within a sweep where it found
/// nothing, where a curve unlike it explains them as well, or where its errors are too large to say.
fn fit_curve(crossings: &[Crossing], sweeps: &[Sweep]) -> Result<Found, Error> {
    if crossings.len() < 4 {
        return Err(Error::analysis_failed(format!(
            "{} crossings found: the coupler's curve needs at least 4",
            crossings.len()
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
    let mut phases = vec![0.0; levels.len()];
    for period in 0..PERIODS {
        let period = shortest * (longest / shortest).powf(period as f64 / (PERIODS - 1) as f64);
        for centre in 0..CENTRES {
            let centre = low + period * centre as f64 / CENTRES as f64;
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
                for top in tops {
                    let curve = Curve {
                        top,
                        centre,
                        period,
                        offset,
                    };
                    for (phase, level) in phases.iter_mut().zip(&levels) {
                        *phase = curve.get_phase(*level).unwrap_or(f64::INFINITY);
                    }
                    // The sweeps only for a curve that may be the best.
                    let mut missed = 0.0;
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
    let found = fit_assigned(crossings, start, step)?;
    let (curve, errors) = (found.curve, found.errors);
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
    // No curve of the grid unlike it explains them as well as the grid's best: beyond three of its errors,
    // or a tenth of a GHz, a 20th of a period in its current and its period.
    let (top_spread, centre_spread, period_spread) = (
        (3.0 * errors.top).max(0.1),
        (3.0 * errors.centre).max(curve.period / 20.0),
        (3.0 * errors.period).max(curve.period / 20.0),
    );
    let rival = (cells.iter())
        .filter(|(other, _)| *other <= least + MARGIN)
        .map(|(_, other)| other)
        .find(|other| {
            let turns = (other.centre - curve.centre) / curve.period;
            (other.top - curve.top).abs() > top_spread
                || (other.period - curve.period).abs() > period_spread
                || (turns - turns.round()).abs() * curve.period > centre_spread
        });
    if let Some(other) = rival {
        return Err(Error::analysis_failed(format!(
            "the crossings fit a curve of {} and one of {} as well: sweep the resonators over more of the \
             coupler's period, or measure its qubits' crossings",
            describe(&curve),
            describe(other)
        )));
    }
    if errors.top > MAX_TOP_ERROR
        || errors.centre > MAX_CENTRE_ERROR * curve.period
        || errors.period > MAX_PERIOD_ERROR * curve.period
    {
        return Err(Error::analysis_failed(format!(
            "the crossings fix the curve, of {}, only to {:.3} GHz in its top, {:.3} mA in its current and \
             {:.3} mA in its period: sweep the resonators over more of the coupler's period, or measure its \
             qubits' crossings",
            describe(&curve),
            errors.top,
            errors.centre,
            errors.period
        )));
    }
    Ok(found)
}

/// The curve `start`, fitted in full: each crossing's current against where the curve crosses the level and
/// at the side of the top it was nearest at `start`. The offset is fitted where three levels or more are
/// crossed at five crossings or more, if the fit knows it within [`MAX_OFFSET_ERROR`]; else the curve is
/// fitted at each of [`OFFSETS`], and is the middle one's, their spread part of its errors. The top is the
/// one nearest the crossings' middle.
fn fit_assigned(crossings: &[Crossing], start: Curve, step: f64) -> Result<Found, Error> {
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
    // The curve and its errors, with the offset fitted, or at `offset`.
    let fit = |offset: Option<f64>| -> Result<Found, Error> {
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
        let fitted = least_squares::fit(&parameters, |values| {
            let curve = Curve {
                top: values[0],
                centre: values[1],
                period: values[2],
                offset: values[3],
            };
            (assigned.iter())
                .map(|(current, level, turn, side)| {
                    let ratio =
                        ((level - curve.offset) / (curve.top - curve.offset)).clamp(0.0, 1.0);
                    let phase = (ratio * ratio).acos() / std::f64::consts::PI;
                    let predicted = curve.centre + curve.period * (turn + side * phase);
                    (current - predicted) / step
                })
                .collect()
        })
        .map_err(|error| Error::analysis_failed(error.message))?;
        let get = |name: &str| fitted.parameters[name];
        let error = |name: &str| -> Result<f64, Error> {
            // The errors as the crossings' step says, not as the residuals scatter: a fit through exact
            // crossings knows its curve no better than the sweep that found them.
            let scale = fitted.reduced_chi_square.sqrt().max(f64::MIN_POSITIVE);
            (get(name).error)
                .map(|error| error / scale)
                .filter(|error| error.is_finite())
                .ok_or_else(|| {
                    Error::analysis_failed(format!("the fit does not know the curve's {name}"))
                })
        };
        Ok(Found {
            curve: Curve {
                top: get("top").value,
                centre: get("Ic").value,
                period: get("I0").value,
                offset: get("offset").value,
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
            },
        })
    };
    let free = (levels.len() >= 3 && assigned.len() >= 5)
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
                },
            }
        }
    };
    let middle = (crossings.iter())
        .map(|crossing| crossing.current)
        .sum::<f64>()
        / crossings.len() as f64;
    let curve = &mut found.curve;
    curve.centre -= ((curve.centre - middle) / curve.period).round() * curve.period;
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

    /// Whether the curve is the coupler's, within twice its errors and the sweep's step.
    fn is_right(found: &Found, [top, centre, period]: [f64; 3]) -> bool {
        let (curve, errors) = (found.curve, found.errors);
        let turns = (curve.centre - centre) / period;
        (curve.top - top).abs() < 2.0 * errors.top + 0.02
            && (turns - turns.round()).abs() * period < 2.0 * errors.centre + 0.05
            && (curve.period - period).abs() < 2.0 * errors.period + 0.01 * period
    }

    /// Over couplers of many tops, periods and currents on both test chips' qubits, swept over the DAC's ±3 mA:
    /// the fit gives the coupler's curve or fails, never another curve. Slow unoptimised: run it with
    /// `cargo test --release -- --ignored`.
    #[test]
    #[ignore = "a minute or more unoptimised"]
    fn the_fit_gives_the_coupler_s_curve_or_none() {
        let (mut right, mut failed) = (0, 0);
        for chip in [TWO_TRANSMONS, TERGITE_V8A] {
            for top in [5.5, 6.1, 6.7, 7.3, 7.6] {
                for period in [2.5, 3.333, 5.0, 6.667, 10.0] {
                    for centre in [-2.0, -0.7, 0.5] {
                        let truth = [top, centre, period];
                        let (crossings, sweeps) = get_sweeps(&chip, truth, [-3.0, 3.0], 61);
                        match fit_curve(&crossings, &sweeps) {
                            Ok(found) => {
                                assert!(is_right(&found, truth), "{truth:?}: {found:?}");
                                right += 1;
                            }
                            Err(error) => {
                                eprintln!(
                                    "FAILED {truth:?} {}: {}",
                                    crossings.len(),
                                    error.message
                                );
                                failed += 1;
                            }
                        }
                    }
                }
            }
        }
        eprintln!("{right} right, {failed} failed");
        assert!(right >= failed, "{right} right, {failed} failed");
    }

    /// The test chips' couplers over their sweeps, and tergite_v8a's over the DAC's ±3 mA, which crosses ten
    /// times: each curve is found.
    #[test]
    fn the_test_chips_couplers_are_found() {
        for (chip, truth, range, points) in [
            (TWO_TRANSMONS, [6.2, -0.667, 6.667], [-2.8, 2.8], 57),
            (TERGITE_V8A, [7.3, -0.833, 3.333], [-1.5, 0.6], 43),
            (TERGITE_V8A, [7.3, -0.833, 3.333], [-3.0, 3.0], 61),
        ] {
            let (crossings, sweeps) = get_sweeps(&chip, truth, range, points);
            let found = fit_curve(&crossings, &sweeps).unwrap();
            assert!(
                is_right(&found, truth),
                "{truth:?} over {range:?}: {found:?}"
            );
        }
    }

    /// two_transmons' resonators jump where its coupler crosses their qubits, a pair on either side of its
    /// top. Taken for the resonators' own crossings, they fit as well, but the curve then crosses the qubits
    /// within the sweep, where their resonators did not jump: they are the qubits'.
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

        let curve = fit_curve(&crossings, &sweeps).unwrap().curve;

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
        assert!(fit_curve(&crossings, &sweeps).is_err());
    }

    #[test]
    fn too_few_crossings_fail() {
        let crossings: Vec<Crossing> = (0..3)
            .map(|index| Crossing {
                current: index as f64,
                levels: vec![5.0],
            })
            .collect();
        assert!(fit_curve(&crossings, &[]).is_err());
    }
}
