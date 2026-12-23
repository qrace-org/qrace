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

//! The Clifford group on one qubit, as tergite-tuner's: 24 elements, each a sequence of turns about an axis
//! in the xy plane, and random sequences of them that end in the element that inverts the rest.

pub mod two_qubit;

use std::f64::consts::FRAC_PI_2;
use std::sync::LazyLock;

/// The number of elements.
pub const COUNT: usize = 24;

/// Each element's turns in the order they are played, as `(theta, phi)` in quarter turns: a turn by
/// `theta` about the axis at `phi` from x. tergite-tuner's `epstein_efficient_decomposition`, element 0 the
/// identity, a turn by 0.
const TURNS: [&[(i8, i8)]; COUNT] = [
    &[(0, 0)],
    &[(1, 1), (1, 0)],
    &[(-1, 0), (-1, 1)],
    &[(2, 0)],
    &[(-1, 1), (-1, 0)],
    &[(1, 0), (-1, 1)],
    &[(2, 1)],
    &[(-1, 1), (1, 0)],
    &[(1, 0), (1, 1)],
    &[(2, 0), (2, 1)],
    &[(1, 1), (-1, 0)],
    &[(-1, 0), (1, 1)],
    &[(1, 1), (2, 0)],
    &[(-1, 0)],
    &[(1, 0), (-1, 1), (-1, 0)],
    &[(-1, 1)],
    &[(1, 0)],
    &[(1, 0), (1, 1), (1, 0)],
    &[(-1, 1), (2, 0)],
    &[(1, 0), (2, 1)],
    &[(1, 0), (-1, 1), (1, 0)],
    &[(1, 1)],
    &[(-1, 0), (2, 1)],
    &[(1, 0), (1, 1), (-1, 0)],
];

/// The elements that are one gate of the device file, by tergite-tuner's names in `INTERLEAVED_CLIFFORDS`.
pub const GATES: [(&str, usize); 4] = [("X", 3), ("Y", 6), ("X90", 16), ("Y90", 21)];

/// A turn of the Bloch sphere: a signed permutation of x, y and z.
type Rotation = [[i8; 3]; 3];

/// The rotation of each element, and its products: `PRODUCTS[then][first]` is the element that is `first`
/// followed by `then`.
static TABLES: LazyLock<([Rotation; COUNT], [[usize; COUNT]; COUNT])> = LazyLock::new(|| {
    let rotations: [Rotation; COUNT] = std::array::from_fn(|element| {
        (TURNS[element].iter()).fold(IDENTITY, |rotation, (theta, phi)| {
            multiply(&get_turn(*theta, *phi), &rotation)
        })
    });
    let products = std::array::from_fn(|then| {
        std::array::from_fn(|first| {
            let product = multiply(&rotations[then], &rotations[first]);
            (rotations.iter())
                .position(|rotation| *rotation == product)
                .expect("the Clifford group is closed")
        })
    });
    (rotations, products)
});

const IDENTITY: Rotation = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];

/// A right-handed turn by `theta` quarter turns about the axis at `phi` quarter turns from x.
fn get_turn(theta: i8, phi: i8) -> Rotation {
    let (cos, sin) = match theta.rem_euclid(4) {
        0 => (1, 0),
        1 => (0, 1),
        2 => (-1, 0),
        _ => (0, -1),
    };
    // Rodrigues' formula about (a, b, 0), a and b each 0 or ±1.
    let (a, b) = match phi.rem_euclid(4) {
        0 => (1, 0),
        1 => (0, 1),
        2 => (-1, 0),
        _ => (0, -1),
    };
    let axis = [a, b, 0];
    let cross = [[0, 0, b], [0, 0, -a], [-b, a, 0]];
    std::array::from_fn(|row| {
        std::array::from_fn(|column| {
            let identity = i8::from(row == column);
            cos * identity + sin * cross[row][column] + (1 - cos) * axis[row] * axis[column]
        })
    })
}

fn multiply(left: &Rotation, right: &Rotation) -> Rotation {
    std::array::from_fn(|row| {
        std::array::from_fn(|column| (0..3).map(|k| left[row][k] * right[k][column]).sum())
    })
}

/// The element that is `first` followed by `then`.
///
/// # Panics
///
/// If either is not an element, 0 to 23; as each function of an element here.
pub fn get_product(then: usize, first: usize) -> usize {
    TABLES.1[then][first]
}

/// The element that undoes `element`.
pub fn get_inverse(element: usize) -> usize {
    (0..COUNT)
        .find(|other| get_product(*other, element) == 0)
        .expect("every element has an inverse")
}

/// The element's turns in the order they are played, as `(theta, phi)` in radians.
pub fn get_turns(element: usize) -> impl Iterator<Item = (f64, f64)> {
    (TURNS[element].iter())
        .map(|(theta, phi)| (f64::from(*theta) * FRAC_PI_2, f64::from(*phi) * FRAC_PI_2))
}

/// The element's turn of the Bloch sphere's x, y and z.
pub fn get_rotation(element: usize) -> [[i8; 3]; 3] {
    TABLES.0[element]
}

/// A sequence of `length` random elements, each followed by `interleaved` if there is one, and with
/// `inverted` the element that inverts the rest after them, as tergite-tuner's
/// `randomized_benchmarking_sequence`. The elements are drawn from `random`, so that sequences drawn one
/// after another from it differ.
///
/// # Panics
///
/// If `interleaved` is not an element, or the sequence would not fit in memory.
pub fn get_sequence(
    length: usize,
    interleaved: Option<usize>,
    inverted: bool,
    random: &mut Random,
) -> Vec<usize> {
    let mut sequence = Vec::with_capacity(2 * length + 1);
    for _ in 0..length {
        sequence.push(random.get_below(COUNT as u64) as usize);
        sequence.extend(interleaved);
    }
    if inverted {
        let net = (sequence.iter()).fold(0, |net, element| get_product(*element, net));
        sequence.push(get_inverse(net));
    }
    sequence
}

/// A generator of random numbers from a seed, the same on every machine: SplitMix64. It is not numpy's, so
/// a seed gives other sequences than tergite-tuner's.
#[derive(Debug, Clone)]
pub struct Random {
    state: u64,
}

impl Random {
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    pub fn get_next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut value = self.state;
        value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        value ^ (value >> 31)
    }

    /// A whole number from 0 to `bound - 1`, each equally likely: Lemire's, which rejects the few values
    /// that would favour some.
    ///
    /// # Panics
    ///
    /// If `bound` is 0.
    pub fn get_below(&mut self, bound: u64) -> u64 {
        let threshold = bound.wrapping_neg() % bound;
        loop {
            let product = u128::from(self.get_next()) * u128::from(bound);
            if (product as u64) >= threshold {
                return (product >> 64) as u64;
            }
        }
    }
}
