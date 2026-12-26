// This code is part of rfqontrol.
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
// Modified from tergite_twin/chip/resonator.py of tergite-twin,
// (C) Copyright Chalmers Next Labs AB 2026, licensed under the Apache License, Version 2.0.

//! A readout resonator's transmission, a hanger's, which its transmon and couplers move.

use num_complex::Complex64;

use crate::cell::LEVELS;
use crate::config::{Resonator, Transmon};

const MIN_LINEWIDTH: f64 = 1.0;

/// A parked coupler as the resonator of one of its transmons meets it, in Hz.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ParkedCoupler {
    /// The coupler's frequency at its flux.
    pub(crate) frequency: f64,
    /// At its flux offset, where the chip's values hold.
    pub(crate) offset_frequency: f64,
    /// Its coupling to the resonator's transmon.
    pub(crate) coupling: f64,
    /// Its coupling to its other transmon.
    pub(crate) other_coupling: f64,
    /// The frequency of its other transmon.
    pub(crate) other_frequency: f64,
    /// Its half width at half maximum.
    pub(crate) linewidth: f64,
}

/// A coupler that exchanges photons with a resonator, through the transmon between them; each
/// value by the transmon's level, in Hz.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Crossing {
    frequencies: [f64; LEVELS],
    couplings: [f64; LEVELS],
    /// How far it pushes the dip at its flux offset, which the chip's dips already have in them.
    offset_pushes: [f64; LEVELS],
    linewidth: f64,
}

/// A resonator as its transmon and the couplers beside it leave it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DressedResonator {
    resonator: Resonator,
    /// Its dip's frequency, in Hz, by its transmon's level, as that transmon alone moves it.
    dips: [f64; LEVELS],
    /// The couplers that split its dip as they cross it.
    crossings: Vec<Crossing>,
}

impl From<Resonator> for DressedResonator {
    /// The resonator as the chip has it.
    fn from(resonator: Resonator) -> Self {
        Self {
            dips: get_configured_dips(&resonator),
            resonator,
            crossings: Vec::new(),
        }
    }
}

/// A resonator as its transmon and its parked couplers dress it.
///
/// The resonator couples to its transmon alone, as strongly as its dip's distance from its bare
/// frequency says, so a coupler reaches it through that transmon: it moves the transmon's
/// frequency, and crosses the resonator with the product of both couplings over their
/// detuning. A coupler at its flux offset changes nothing, as the chip has the resonator as it
/// leaves it. `moved` is the transmon as the couplers' currents leave it.
pub(crate) fn get_dressed_resonator(
    resonator: &Resonator,
    transmon: &Transmon,
    moved: &Transmon,
    couplers: &[ParkedCoupler],
) -> DressedResonator {
    let bare = resonator.bare_frequency;
    let coupling = ((resonator.frequency - bare) * (bare - transmon.frequency))
        .abs()
        .sqrt();
    if couplers.is_empty() || coupling == 0.0 {
        return DressedResonator::from(*resonator);
    }
    let moved_dips = get_moved_dips(resonator, transmon, moved);
    let mut crossings = Vec::new();
    for parked in couplers {
        if parked.frequency == parked.offset_frequency {
            continue;
        }
        let ratio = parked.coupling / coupling;
        crossings.push(get_crossing(
            parked,
            ratio,
            resonator,
            transmon,
            moved,
            &moved_dips,
        ));
    }
    DressedResonator {
        resonator: *resonator,
        dips: moved_dips,
        crossings,
    }
}

/// The resonator's transmission of a tone in steady state, at a frequency in Hz and an
/// amplitude at the chip, its transmon at a level. A stronger tone pulls the dip towards the
/// bare frequency, and away from any coupler.
pub(crate) fn get_transmission(
    dressed: &DressedResonator,
    frequency: f64,
    level: usize,
    amplitude: f64,
) -> Complex64 {
    let resonator = &dressed.resonator;
    let pull = 1.0 / (1.0 + (amplitude / resonator.critical_amplitude).powi(2));
    let dip = resonator.bare_frequency + (dressed.dips[level] - resonator.bare_frequency) * pull;
    let loaded = 1.0 / (1.0 / resonator.internal_quality + 1.0 / resonator.coupling_quality);
    let mut detuning = Complex64::new(0.0, 2.0 * loaded * (frequency - dip) / dip);
    for crossing in &dressed.crossings {
        let offset = Complex64::new(0.0, crossing.offset_pushes[level] * pull.powi(2));
        let away = Complex64::new(crossing.linewidth, frequency - crossing.frequencies[level]);
        let exchange = (crossing.couplings[level] * pull).powi(2) / away;
        detuning += 2.0 * loaded / dip * (exchange + offset);
    }
    1.0 - (loaded / resonator.coupling_quality) / (1.0 + detuning)
}

/// How a coupler away from its flux offset crosses a resonator. `ratio` is of its coupling to
/// the transmon to the resonator's.
fn get_crossing(
    coupler: &ParkedCoupler,
    ratio: f64,
    resonator: &Resonator,
    transmon: &Transmon,
    moved: &Transmon,
    moved_dips: &[f64; LEVELS],
) -> Crossing {
    let bare = resonator.bare_frequency;
    let configured = get_configured_dips(resonator);
    let offset_frequencies = get_pushed_frequencies(coupler, coupler.offset_frequency, transmon);
    let exchanges = get_exchanges(ratio, &configured, bare);
    let offset_pushes = std::array::from_fn(|level| {
        get_push(
            exchanges[level].powi(2),
            configured[level] - offset_frequencies[level],
        )
    });
    Crossing {
        frequencies: get_pushed_frequencies(coupler, coupler.frequency, moved),
        couplings: get_exchanges(ratio, moved_dips, bare),
        offset_pushes,
        linewidth: coupler.linewidth.max(MIN_LINEWIDTH),
    }
}

/// The dips the chip gives a resonator, by its transmon's level.
fn get_configured_dips(resonator: &Resonator) -> [f64; LEVELS] {
    std::array::from_fn(|level| resonator.frequency + level as f64 * resonator.dispersive_shift)
}

/// The dips by the transmon's level, moved with it as the dispersive shift's formula has it;
/// the chip's own shifts are scaled by how the formula's change, so they need not follow it.
fn get_moved_dips(resonator: &Resonator, transmon: &Transmon, moved: &Transmon) -> [f64; LEVELS] {
    let bare = resonator.bare_frequency;
    let sums = |transmon: &Transmon| [0, 1].map(|level| get_dispersive_sum(transmon, bare, level));
    let (before, after) = (sums(transmon), sums(moved));
    let ground = bare + (resonator.frequency - bare) * (after[0] / before[0]);
    let mut shift = resonator.dispersive_shift;
    if transmon.anharmonicity != 0.0 {
        shift *= (after[1] - after[0]) / (before[1] - before[0]);
    }
    std::array::from_fn(|level| ground + level as f64 * shift)
}

/// How far a transmon at a level pushes a mode at a frequency, over their coupling squared.
fn get_dispersive_sum(transmon: &Transmon, frequency: f64, level: usize) -> f64 {
    let up = transmon.frequency + level as f64 * transmon.anharmonicity;
    let down = up - transmon.anharmonicity;
    let lower = if level > 0 {
        level as f64 / (down - frequency)
    } else {
        0.0
    };
    lower - (level as f64 + 1.0) / (up - frequency)
}

/// A coupler's coupling to the resonator, through the transmon, by the transmon's level; the
/// ratio is of the coupler's coupling to the transmon to the resonator's.
fn get_exchanges(ratio: f64, dips: &[f64; LEVELS], bare_frequency: f64) -> [f64; LEVELS] {
    dips.map(|dip| (ratio * (dip - bare_frequency)).abs())
}

/// A coupler's frequency as its transmons push it, by the level of the resonator's, the other
/// in |0>.
fn get_pushed_frequencies(
    coupler: &ParkedCoupler,
    frequency: f64,
    transmon: &Transmon,
) -> [f64; LEVELS] {
    let squared = coupler.coupling.powi(2);
    let other = get_push(
        coupler.other_coupling.powi(2),
        frequency - coupler.other_frequency,
    );
    std::array::from_fn(|level| {
        let up = transmon.frequency + level as f64 * transmon.anharmonicity;
        let down = up - transmon.anharmonicity;
        let push = get_push((level as f64 + 1.0) * squared, frequency - up)
            - get_push(level as f64 * squared, frequency - down);
        frequency + push + other
    })
}

/// How far a mode is pushed by another a detuning below it, at most by their coupling.
fn get_push(squared_coupling: f64, detuning: f64) -> f64 {
    let half = detuning.abs() / 2.0;
    ((half.powi(2) + squared_coupling).sqrt() - half).copysign(detuning)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_resonator() -> Resonator {
        Resonator {
            frequency: 6.5e9,
            dispersive_shift: -1e6,
            bare_frequency: 6.502e9,
            critical_amplitude: 0.5,
            internal_quality: 1e6,
            coupling_quality: 2e4,
        }
    }

    #[test]
    fn the_dip_is_deepest_at_the_frequency_of_the_level() {
        let resonator = get_resonator();
        let depth =
            |frequency, level| get_transmission(&resonator.into(), frequency, level, 0.0).norm();
        assert!(depth(6.5e9, 0) < 0.03);
        assert!(depth(6.499e9, 1) < 0.03);
        assert!(depth(6.5e9, 1) > 0.3);
        assert!((depth(6.4e9, 0) - 1.0).abs() < 1e-3);
    }

    #[test]
    fn a_strong_tone_pulls_the_dip_to_the_bare_frequency() {
        let resonator = get_resonator();
        let resonator = DressedResonator::from(resonator);
        let strong = get_transmission(&resonator, 6.502e9, 0, 100.0).norm();
        let weak = get_transmission(&resonator, 6.502e9, 0, 0.0).norm();
        assert!(strong < 0.03);
        assert!(weak > 0.5);
    }
}
