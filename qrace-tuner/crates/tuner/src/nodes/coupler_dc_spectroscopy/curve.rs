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

//! The coupler's curve: its SQUID's frequency over the current.

use super::Sweep;

/// The most a level may be of the curve's height for the curve to cross it rather than graze it.
const GRAZE: f64 = 0.999;

/// A curve, in GHz and mA: its top, `fmax + offset`, the current at it, its period, its offset, and its
/// SQUID's asymmetry.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Curve {
    pub(super) top: f64,
    pub(super) centre: f64,
    pub(super) period: f64,
    pub(super) offset: f64,
    pub(super) asymmetry: f64,
}

impl Curve {
    /// The coupler's frequency at `current`.
    pub(super) fn get_frequency(&self, current: f64) -> f64 {
        let shape = get_shape((current - self.centre) / self.period, self.asymmetry);
        self.offset + (self.top - self.offset) * shape
    }

    /// Where the curve crosses `level` in a period, as a part of the period from its top: none if it does not,
    /// nor if its top only grazes the level, which a sweep cannot tell from passing it.
    pub(super) fn get_phase(&self, level: f64) -> Option<f64> {
        let ratio = (level - self.offset) / (self.top - self.offset);
        if !(0.0..=GRAZE).contains(&ratio) {
            return None;
        }
        get_phase(ratio, self.asymmetry)
    }

    /// How far `current` is from the curve's nearest crossing of `level`.
    pub(super) fn get_distance(&self, level: f64, current: f64) -> f64 {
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
        let mut crossings = Vec::new();
        for turn in first..=last {
            for side in sides {
                let current = self.centre + self.period * (turn as f64 + side * phase);
                if (range[0]..=range[1]).contains(&current) {
                    crossings.push(current);
                }
            }
        }
        crossings
    }

    /// The crossings `sweep` would have found, more than `edge` inside its first and last current, that it
    /// did not: none within two steps. A crossing between two currents shows as the resonator's jump between
    /// them.
    pub(super) fn get_unseen(&self, sweep: &Sweep, edge: f64) -> Vec<(f64, f64)> {
        let margin = 2.0 * sweep.step;
        let inside = [sweep.range[0] + edge, sweep.range[1] - edge];
        let mut unseen = Vec::new();
        for level in &sweep.levels {
            for current in self.get_crossings(*level, inside) {
                let is_seen = (sweep.found.iter()).any(|found| (found - current).abs() <= margin);
                if !is_seen {
                    unseen.push((*level, current));
                }
            }
        }
        unseen
    }
}

/// Where a curve of `asymmetry` is at `ratio` of its height, as a part of the period from its top: none
/// below its bottom.
pub(super) fn get_phase(ratio: f64, asymmetry: f64) -> Option<f64> {
    let squared = asymmetry * asymmetry;
    let cos_squared = (ratio.powi(4) - squared) / (1.0 - squared);
    (cos_squared >= 0.0).then(|| cos_squared.min(1.0).sqrt().acos() / std::f64::consts::PI)
}

/// The curve's shape `turns` of a period from its top, of a SQUID of `asymmetry`: 1 at the top.
pub(super) fn get_shape(turns: f64, asymmetry: f64) -> f64 {
    let (sin, cos) = (std::f64::consts::PI * turns).sin_cos();
    (cos * cos + asymmetry * asymmetry * sin * sin)
        .sqrt()
        .sqrt()
}
