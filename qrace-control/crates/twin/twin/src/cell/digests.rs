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

//! Digests of samples, which key what a cell keeps.

use num_complex::Complex64;

/// The runs of equal samples, each its value and length.
pub(super) fn get_runs(samples: &[Complex64]) -> Vec<(Complex64, usize)> {
    let mut runs: Vec<(Complex64, usize)> = Vec::new();
    for sample in samples {
        match runs.last_mut() {
            Some((value, length)) if value == sample => *length += 1,
            _ => runs.push((*sample, 1)),
        }
    }
    runs
}

/// The bits of samples, which tell an envelope apart.
pub(crate) fn get_bits(samples: &[Complex64]) -> Vec<[u64; 2]> {
    samples
        .iter()
        .map(|sample| [sample.re.to_bits(), sample.im.to_bits()])
        .collect()
}

/// A digest of samples, 128 bits of their bits, which two lists of samples share only by chance
/// of one in 2^128: a key to tell them apart at a cost of a few cycles a sample, where their
/// bits themselves are a list to build and hash.
pub(crate) fn get_digest(samples: &[Complex64]) -> [u64; 2] {
    const KEYS: [u64; 2] = [0x9e37_79b9_7f4a_7c15, 0xd6e8_feb8_6659_fd93];
    let fold = |hash: u64, word: u64, key: u64| {
        let product = u128::from(hash ^ word) * u128::from(key);
        (product as u64) ^ ((product >> 64) as u64)
    };
    let mut hashes = [samples.len() as u64, !(samples.len() as u64)];
    // A pulse is mostly runs of equal samples: each run is taken once, with its length.
    let mut runs = samples.chunk_by(|first, second| {
        (first.re.to_bits(), first.im.to_bits()) == (second.re.to_bits(), second.im.to_bits())
    });
    for run in &mut runs {
        let (re, im) = (run[0].re.to_bits(), run[0].im.to_bits());
        let length = run.len() as u64;
        hashes[0] = fold(
            fold(fold(hashes[0], re, KEYS[0]), im, KEYS[1]),
            length,
            KEYS[0],
        );
        hashes[1] = fold(
            fold(fold(hashes[1], im, KEYS[0]), re, KEYS[1]),
            length,
            KEYS[1],
        );
    }
    hashes
}
