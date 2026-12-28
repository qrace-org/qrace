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
// Modified from tergite_twin/chip/flux.py of tergite-twin,
// (C) Copyright Chalmers Next Labs AB 2026, licensed under the Apache License, Version 2.0.

//! A coupler's flux: its frequency at a flux, and how finely a pulse is stepped.

use std::f64::consts::PI;

use crate::config::Coupler;

/// A step is at most this long, in seconds.
const MAX_STEP: f64 = 0.125e-9;
/// How many steps a period of a carrier is played in at least.
const CARRIER_SAMPLES: f64 = 128.0;

/// A coupler's frequency from |0> to |1> at a flux, in flux quanta, as a transmon's of its
/// SQUID's Josephson energy: sqrt(8 E_J E_C) - E_C, E_C its anharmonicity's opposite.
pub(crate) fn get_coupler_frequency(coupler: &Coupler, flux: f64) -> f64 {
    let phase = PI * flux;
    let squares = phase.cos().powi(2) + coupler.asymmetry.powi(2) * phase.sin().powi(2);
    let charging = -coupler.anharmonicity;
    (coupler.max_frequency + charging) * squares.powf(0.25) - charging
}

/// How many steps a sample of a pulse, a sample long in seconds, is played in, for a carrier
/// of a frequency in Hz.
pub(crate) fn get_steps_per_sample(frequency: f64, sample: f64) -> usize {
    let shortest = (sample / MAX_STEP).ceil();
    let carrier = (CARRIER_SAMPLES * frequency.abs() * sample).ceil();
    shortest.max(carrier) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_coupler(asymmetry: f64) -> Coupler {
        Coupler {
            transmons: ["q0".into(), "q1".into()],
            max_frequency: 8e9,
            asymmetry,
            anharmonicity: -100e6,
            couplings: [50e6, 50e6],
            direct_coupling: 0.0,
            t1: None,
            t2: None,
            flux_offset: 0.0,
            flux_per_current: 0.0,
            flux_per_amplitude: 0.1,
        }
    }

    #[test]
    fn a_coupler_is_highest_at_zero_flux_and_lowest_at_half_a_quantum() {
        let symmetric = get_coupler(0.0);
        assert!((get_coupler_frequency(&symmetric, 0.0) - 8e9).abs() < 1e-3);
        assert!((get_coupler_frequency(&symmetric, 0.5) + 100e6).abs() < 1e3);
        let asymmetric = get_coupler(0.25);
        let lowest = get_coupler_frequency(&asymmetric, 0.5);
        assert!((lowest - (8.1e9 * 0.5 - 100e6)).abs() < 1e-3, "{lowest}");
        assert_eq!(
            get_coupler_frequency(&asymmetric, 0.2),
            get_coupler_frequency(&asymmetric, -0.2)
        );
    }

    #[test]
    fn a_fast_carrier_takes_more_steps() {
        assert_eq!(get_steps_per_sample(0.0, 1e-9), 8);
        assert_eq!(get_steps_per_sample(500e6, 1e-9), 64);
    }
}
