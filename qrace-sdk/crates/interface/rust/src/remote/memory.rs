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

//! From what a backend sends of each shot to texts, counts and points.

use num_complex::Complex64;
use qrace_control::{Error, ErrorKind, Result};

use crate::evaluator::Register;
use crate::simulator::{Counts, get_key};

const HEX_PREFIX: &str = "0x";
const BITS_PER_DIGIT: usize = 4;
/// More than any backend measures. What a server says is not to use up the memory.
const MAX_CLBITS: usize = 1 << 12;

/// The bits of each shot of one circuit as text, with the registers apart. Each shot is the value
/// of its bits in hexadecimal, such as `0x3`.
pub(crate) fn get_shots(memory: &[&str], cregs: &[Register]) -> Result<Vec<String>> {
    let num_bits = get_bit_count(cregs)?;
    let mut shots = Vec::with_capacity(memory.len());
    for shot in memory {
        shots.push(get_key(&get_bits(shot, num_bits)?, cregs));
    }
    Ok(shots)
}

/// How many of the shots measured each value of the bits.
pub(crate) fn count_shots(shots: &[String]) -> Counts {
    let mut counts = Counts::new();
    for shot in shots {
        match counts.get_mut(shot) {
            Some(count) => *count += 1,
            None => {
                counts.insert(shot.clone(), 1);
            }
        }
    }
    counts
}

/// The points of each bit that was measured, of a circuit whose points came shot by shot.
pub(crate) fn get_points_by_bit(shots: &[Vec<(f64, f64)>]) -> Result<Vec<Vec<Complex64>>> {
    let num_bits = shots.first().map_or(0, Vec::len);
    let mut points = vec![Vec::with_capacity(shots.len()); num_bits];
    for shot in shots {
        if shot.len() != num_bits {
            let message = "the backend measured more bits in one shot than in another";
            return Err(Error::new(ErrorKind::Instrument, message));
        }
        for (bit_points, &(i, q)) in points.iter_mut().zip(shot) {
            bit_points.push(Complex64::new(i, q));
        }
    }
    Ok(points)
}

/// The signal of each bit that was measured, of a circuit whose bits came one by one.
pub(crate) fn get_traces(bits: &[Vec<(f64, f64)>]) -> Vec<Vec<Complex64>> {
    let mut traces = Vec::new();
    for bit in bits {
        traces.push(bit.iter().map(|&(i, q)| Complex64::new(i, q)).collect());
    }
    traces
}

fn get_bit_count(cregs: &[Register]) -> Result<usize> {
    let mut count: usize = 0;
    for register in cregs {
        count = count.saturating_add(register.size);
    }
    if count > MAX_CLBITS {
        let message = format!("a circuit of {count} bits is too large: {MAX_CLBITS} is the most");
        return Err(Error::new(ErrorKind::Instrument, message));
    }
    Ok(count)
}

/// The bits of a number in hexadecimal, the lowest first.
fn get_bits(shot: &str, num_bits: usize) -> Result<Vec<bool>> {
    let digits = shot.strip_prefix(HEX_PREFIX).unwrap_or(shot);
    let mut bits = Vec::with_capacity(num_bits);
    for character in digits.chars().rev() {
        let Some(digit) = character.to_digit(16) else {
            return Err(get_unreadable(shot, num_bits));
        };
        for place in 0..BITS_PER_DIGIT {
            bits.push(digit >> place & 1 == 1);
        }
    }
    let is_too_large = bits.iter().skip(num_bits).any(|bit| *bit);
    if digits.is_empty() || is_too_large {
        return Err(get_unreadable(shot, num_bits));
    }
    bits.resize(num_bits, false);
    Ok(bits)
}

fn get_unreadable(shot: &str, num_bits: usize) -> Error {
    let message = format!("the backend measured '{shot}', which is no value of {num_bits} bits");
    Error::new(ErrorKind::Instrument, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_register(name: &str, size: usize) -> Register {
        Register {
            name: name.to_owned(),
            size,
            is_indexed: true,
        }
    }

    #[test]
    fn shots_are_counted_with_the_registers_apart() {
        let cregs = [get_register("c", 3), get_register("flag", 1)];

        let shots = get_shots(&["0x9", "0x1", "0x9"], &cregs).unwrap();

        assert_eq!(shots, ["1 001", "0 001", "1 001"]);
        let expected = [("0 001".to_owned(), 1), ("1 001".to_owned(), 2)];
        assert_eq!(count_shots(&shots), Counts::from(expected));
    }

    #[test]
    fn a_shot_may_have_more_bits_than_a_number_of_the_computer() {
        let cregs = [get_register("c", 200)];
        let shot = format!("0x8{}", "0".repeat(49));

        let shots = get_shots(&[&shot], &cregs).unwrap();

        assert_eq!(shots, [format!("1{}", "0".repeat(199))]);
    }

    #[test]
    fn more_bits_than_a_backend_measures_are_refused() {
        for size in [MAX_CLBITS, usize::MAX] {
            let cregs = [get_register("c", size), get_register("flag", 1)];
            let error = get_shots(&["0x0"], &cregs).unwrap_err();
            assert_eq!(error.kind, ErrorKind::Instrument);
        }
    }

    #[test]
    fn a_shot_that_is_no_value_of_the_bits_is_refused() {
        let cregs = [get_register("c", 2)];
        for shot in ["0x4", "0x", "0xg", ""] {
            let error = get_shots(&[shot], &cregs).unwrap_err();
            assert_eq!(error.kind, ErrorKind::Instrument, "{shot}");
        }
    }

    #[test]
    fn shots_of_different_lengths_are_refused() {
        let shots = [vec![(0.0, 1.0)], vec![(0.0, 1.0), (1.0, 0.0)]];

        let error = get_points_by_bit(&shots).unwrap_err();

        assert_eq!(error.kind, ErrorKind::Instrument);
    }
}
