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

//! The `fit` strategy of a coupler's search: the coupler's SQUID curve, fitted through how far it pushes its
//! qubits, or their resonators, at the first pass's currents, predicts where it crosses them.
//!
//! Far from a crossing, the coupler pushes a level `F` by its coupling squared over their detuning,
//! `g² / (F - f_c(I))`, so one over the push is `(F - f_c(I)) / g²`: the coupler's curve, scaled and
//! offset. The fit takes the curve's shape, `f_c(I) = top · s(I)`, over a grid of its centre, period and
//! asymmetry, and, at each, the scale and offset by linear least squares; the crossings are where the fitted
//! `F - f_c(I)` changes sign. A push this far from the crossing fixes the curve only up to its scale and
//! offset, which leave the crossings where they are.

use crate::Error;

/// The fit's units: frequencies in MHz and currents in mA, so that its numbers are of a size.
const MHZ: f64 = 1e6;
const MA: f64 = 1e-3;
/// The grid of the curve's shape: centres over three times the sweep, periods from a quarter to 20 times
/// it, and asymmetries.
const CENTRES: usize = 61;
const PERIODS: usize = 40;
const ASYMMETRIES: [f64; 5] = [0.0, 0.2, 0.4, 0.6, 0.8];
/// The shortest period of the grid is the sweep over this, and the longest this ratio longer.
const SHORTEST_PERIOD_PART: f64 = 4.0;
const PERIOD_RATIO: f64 = 80.0;
/// The fewest frequencies of an element the curve is fitted through.
const MIN_FOUND: usize = 6;
/// The steps over the sweep at which the fitted curve is looked at for its crossings.
const CROSSING_STEPS: usize = 400;

/// An element's frequencies found at the first pass's currents, NaN where none is.
pub struct Series {
    pub currents: Vec<f64>,
    pub found: Vec<f64>,
}

/// The currents at which the fitted coupler crosses each element's level, within the series' currents: an
/// error if there are too few frequencies found to fit.
pub fn predict(series: &[Series]) -> Result<Vec<f64>, Error> {
    let currents = &series[0].currents;
    let (lowest, highest) = (currents[0] / MA, currents[currents.len() - 1] / MA);
    let range = highest - lowest;
    let mut elements = Vec::new();
    for series in series {
        elements.push(get_pushed(series)?);
    }
    let Some(best) = find_shape(&elements, lowest, range) else {
        return Err(Error::analysis_failed(
            "the coupler's SQUID curve does not fit",
        ));
    };
    Ok(get_crossings(&best, lowest, range))
}

/// The shape of a SQUID's frequency over the current: its top at `centre`, a flux quantum every `period`,
/// both in mA, and its asymmetry.
#[derive(Clone, Copy)]
struct Shape {
    centre: f64,
    period: f64,
    asymmetry: f64,
}

/// An element's points the coupler pushes, each a current in mA and a frequency in MHz, and its level: the
/// median.
struct Pushed {
    points: Vec<(f64, f64)>,
    level: f64,
}

/// A shape fitted to the elements: each one's line `a + b · s(I)`, and the sum of the squared residuals.
struct ShapeFit {
    shape: Shape,
    lines: Vec<[f64; 2]>,
    total: f64,
}

/// The series' frequencies found, in the fit's units, apart from those at their level.
fn get_pushed(series: &Series) -> Result<Pushed, Error> {
    let points: Vec<(f64, f64)> = (series.currents.iter().zip(&series.found))
        .filter(|(_, found)| found.is_finite())
        .map(|(current, found)| (current / MA, found / MHZ))
        .collect();
    let mut sorted: Vec<f64> = points.iter().map(|(_, found)| *found).collect();
    sorted.sort_by(f64::total_cmp);
    if sorted.len() < MIN_FOUND {
        return Err(Error::analysis_failed(
            "too few frequencies found to fit the coupler's curve",
        ));
    }
    let level = sorted[sorted.len() / 2];
    // Points at the median are not pushed, so tell nothing of the curve.
    let points = points
        .into_iter()
        .filter(|(_, found)| *found != level)
        .collect();
    Ok(Pushed { points, level })
}

/// The fit of the shape of the grid that fits best; `None` if none fits.
fn find_shape(elements: &[Pushed], lowest: f64, range: f64) -> Option<ShapeFit> {
    let mut best: Option<ShapeFit> = None;
    for centre in 0..CENTRES {
        let centre = lowest - range + 3.0 * range * centre as f64 / (CENTRES - 1) as f64;
        for period in 0..PERIODS {
            let part = period as f64 / (PERIODS - 1) as f64;
            let period = range / SHORTEST_PERIOD_PART * PERIOD_RATIO.powf(part);
            for asymmetry in ASYMMETRIES {
                let shape = Shape {
                    centre,
                    period,
                    asymmetry,
                };
                let Some(fitted) = fit_shape(elements, shape) else {
                    continue;
                };
                if fitted.total.is_finite()
                    && best.as_ref().is_none_or(|best| fitted.total < best.total)
                {
                    best = Some(fitted);
                }
            }
        }
    }
    best
}

/// For one shape, each element's line, one over its push times the coupling squared, fitted as
/// `(f - F)(a + b s) = 1` with `F` its level; `None` if an element's points do not fix its line.
fn fit_shape(elements: &[Pushed], shape: Shape) -> Option<ShapeFit> {
    let mut lines = Vec::with_capacity(elements.len());
    let mut total = 0.0;
    for element in elements {
        let [a, b] = fit_line(element, shape)?;
        total += (element.points.iter())
            .map(|(current, found)| {
                let push = found - element.level;
                (push * (a + b * get_shape(*current, shape)) - 1.0).powi(2)
            })
            .sum::<f64>();
        lines.push([a, b]);
    }
    Some(ShapeFit {
        shape,
        lines,
        total,
    })
}

/// The `[a, b]` of least squared residual, from the normal equations of `(f - F)(a + b s) - 1`.
fn fit_line(element: &Pushed, shape: Shape) -> Option<[f64; 2]> {
    let (mut xx, mut xy, mut yy, mut x1, mut y1) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for (current, found) in &element.points {
        let push = found - element.level;
        let (x, y) = (push, push * get_shape(*current, shape));
        (xx, xy, yy, x1, y1) = (xx + x * x, xy + x * y, yy + y * y, x1 + x, y1 + y);
    }
    let determinant = xx * yy - xy * xy;
    if determinant.abs() < f64::EPSILON * xx * yy {
        return None;
    }
    let a = (x1 * yy - y1 * xy) / determinant;
    let b = (y1 * xx - x1 * xy) / determinant;
    Some([a, b])
}

/// The shape of the curve at `current`, in mA: 1 at its top.
fn get_shape(current: f64, shape: Shape) -> f64 {
    let phase = std::f64::consts::PI * (current - shape.centre) / shape.period;
    let (cos, tan) = (phase.cos(), phase.tan());
    (cos.abs() * (1.0 + shape.asymmetry * shape.asymmetry * tan * tan).sqrt()).sqrt()
}

/// Where `a + b s(I)`, the level less the coupler, changes sign for each line, in A, between currents a
/// 400th of the sweep apart.
fn get_crossings(fitted: &ShapeFit, lowest: f64, range: f64) -> Vec<f64> {
    let mut crossings = Vec::new();
    for [a, b] in &fitted.lines {
        let side = |step: usize| {
            let current = lowest + range * step as f64 / CROSSING_STEPS as f64;
            (current, a + b * get_shape(current, fitted.shape) > 0.0)
        };
        for step in 0..CROSSING_STEPS {
            let ((before, was), (after, is)) = (side(step), side(step + 1));
            if was != is {
                crossings.push((before + after) / 2.0 * MA);
            }
        }
    }
    crossings
}

#[cfg(test)]
mod tests {
    //! The prediction of a known coupler's crossings.

    use super::*;

    /// A qubit pushed by a coupler of a known curve, seen at 11 currents 0.4 mA apart, gives its crossings back
    /// within a quarter of that.
    #[test]
    fn a_squid_curve_fitted_through_its_pushes_predicts_its_crossings() {
        let top = 6000.0;
        let curve = Shape {
            centre: 0.3,
            period: 3.0,
            asymmetry: 0.2,
        };
        let currents: Vec<f64> = (0..11)
            .map(|step| (-2.0 + 0.4 * step as f64) * MA)
            .collect();
        let level = 4800.0;
        let found: Vec<f64> = (currents.iter())
            .map(|current| {
                let detuning = level - top * get_shape(current / MA, curve);
                (level + 70.0 * 70.0 / detuning) * MHZ
            })
            .collect();
        let series = [Series { currents, found }];

        let crossings = predict(&series).unwrap();

        let truth: Vec<f64> = (0..=4000)
            .map(|step| -2.0 + step as f64 / 1000.0)
            .collect::<Vec<_>>()
            .windows(2)
            .filter(|pair| {
                (top * get_shape(pair[0], curve) > level)
                    != (top * get_shape(pair[1], curve) > level)
            })
            .map(|pair| pair[0] * MA)
            .collect();
        assert_eq!(
            crossings.len(),
            truth.len(),
            "{crossings:?} against {truth:?}"
        );
        for (found, truth) in crossings.iter().zip(&truth) {
            assert!(
                (found - truth).abs() < 0.1 * MA,
                "{crossings:?} against {truth:?}"
            );
        }
    }
}
