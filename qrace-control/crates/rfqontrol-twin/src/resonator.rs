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

//! A readout resonator's transmission, a hanger's, which its transmon's level moves.

use num_complex::Complex64;

use crate::config::Resonator;

/// The resonator's transmission of a tone in steady state, at a frequency in Hz and an
/// amplitude at the chip, its transmon at a level. A stronger tone pulls the dip towards the
/// bare frequency.
pub(crate) fn get_transmission(
    resonator: &Resonator,
    frequency: f64,
    level: usize,
    amplitude: f64,
) -> Complex64 {
    let pull = 1.0 / (1.0 + (amplitude / resonator.critical_amplitude).powi(2));
    let dip_at_level = resonator.frequency + level as f64 * resonator.dispersive_shift;
    let dip = resonator.bare_frequency + (dip_at_level - resonator.bare_frequency) * pull;
    let loaded = 1.0 / (1.0 / resonator.internal_quality + 1.0 / resonator.coupling_quality);
    let detuning = Complex64::new(0.0, 2.0 * loaded * (frequency - dip) / dip);
    1.0 - (loaded / resonator.coupling_quality) / (1.0 + detuning)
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
        let depth = |frequency, level| get_transmission(&resonator, frequency, level, 0.0).norm();
        assert!(depth(6.5e9, 0) < 0.03);
        assert!(depth(6.499e9, 1) < 0.03);
        assert!(depth(6.5e9, 1) > 0.3);
        assert!((depth(6.4e9, 0) - 1.0).abs() < 1e-3);
    }

    #[test]
    fn a_strong_tone_pulls_the_dip_to_the_bare_frequency() {
        let resonator = get_resonator();
        let strong = get_transmission(&resonator, 6.502e9, 0, 100.0).norm();
        let weak = get_transmission(&resonator, 6.502e9, 0, 0.0).norm();
        assert!(strong < 0.03);
        assert!(weak > 0.5);
    }
}
