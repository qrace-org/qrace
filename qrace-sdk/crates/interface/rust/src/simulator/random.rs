// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! Random numbers that are the same for the same seed, on every machine and in every release.
//!
//! The generator is xoshiro256++ (Blackman and Vigna), seeded with SplitMix64 as its authors
//! advise. It is written out here so that what a seed gives never changes under a caller.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};

/// 2 to the power of 53: how many numbers a float tells apart between 0 and 1.
const FRACTION_STEPS: f64 = 9_007_199_254_740_992.0;

pub(crate) struct Random {
    state: [u64; 4],
}

impl Random {
    pub(crate) fn new(seed: u64) -> Self {
        let mut seeder = seed;
        let mut state = [0; 4];
        for part in &mut state {
            *part = get_next_seed_part(&mut seeder);
        }
        Self { state }
    }

    /// A number from 0 up to 1, and never 1.
    pub(crate) fn get_fraction(&mut self) -> f64 {
        let top_53_bits = self.get_integer() >> 11;
        top_53_bits as f64 / FRACTION_STEPS
    }

    fn get_integer(&mut self) -> u64 {
        let [first, second, third, fourth] = self.state;
        let result = first
            .wrapping_add(fourth)
            .rotate_left(23)
            .wrapping_add(first);
        let shifted = second << 17;
        let third = third ^ first;
        let fourth = fourth ^ second;
        let second = second ^ third;
        let first = first ^ fourth;
        self.state = [first, second, third ^ shifted, fourth.rotate_left(45)];
        result
    }
}

/// A seed that differs from run to run, for a caller that gives none.
pub(crate) fn get_fresh_seed() -> u64 {
    // The standard library seeds each `RandomState` from the operating system. WebAssembly has
    // none, and there the seed may be the same in every page.
    RandomState::new().build_hasher().finish()
}

/// One step of SplitMix64.
fn get_next_seed_part(seeder: &mut u64) -> u64 {
    *seeder = seeder.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut mixed = *seeder;
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    mixed ^ (mixed >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_seeding_is_splitmix64_as_published() {
        let mut seeder = 0;

        assert_eq!(get_next_seed_part(&mut seeder), 0xE220_A839_7B1D_CDAF);
    }

    /// The first numbers of xoshiro256++ from the state 1, 2, 3, 4, as its reference
    /// implementation gives them.
    #[test]
    fn the_generator_is_xoshiro256_plus_plus_as_published() {
        let mut random = Random {
            state: [1, 2, 3, 4],
        };

        let numbers: Vec<u64> = (0..10).map(|_| random.get_integer()).collect();

        let expected = [
            41_943_041,
            58_720_359,
            3_588_806_011_781_223,
            3_591_011_842_654_386,
            9_228_616_714_210_784_205,
            9_973_669_472_204_895_162,
            14_011_001_112_246_962_877,
            12_406_186_145_184_390_807,
            15_849_039_046_786_891_736,
            10_450_023_813_501_588_000,
        ];
        assert_eq!(numbers, expected);
    }

    #[test]
    fn a_seed_gives_the_same_numbers_each_time_and_another_seed_others() {
        let get_numbers = |seed: u64| {
            let mut random = Random::new(seed);
            [
                random.get_integer(),
                random.get_integer(),
                random.get_integer(),
            ]
        };

        assert_eq!(get_numbers(7), get_numbers(7));
        assert_ne!(get_numbers(7), get_numbers(8));
    }

    #[test]
    fn fractions_are_spread_from_0_up_to_1() {
        let mut random = Random::new(1);
        let fractions: Vec<f64> = (0..10_000).map(|_| random.get_fraction()).collect();

        let mean = fractions.iter().sum::<f64>() / fractions.len() as f64;
        assert!(
            fractions
                .iter()
                .all(|fraction| (0.0..1.0).contains(fraction))
        );
        assert!((mean - 0.5).abs() < 0.02, "{mean}");
    }
}
