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

//! How many shots measured each value of the bits.

use std::collections::BTreeMap;

use crate::evaluator::Register;

/// How many shots gave each value of the bits, by the value as text.
///
/// A key is written as Qiskit writes it: a character a bit, the first bit of a register last,
/// as in a binary number, and the registers apart by a space, the first register last.
pub type Counts = BTreeMap<String, u64>;

/// The key of one value of the bits, those of the first register first.
pub(crate) fn get_key(bits: &[bool], cregs: &[Register]) -> String {
    let mut key = String::with_capacity(bits.len() + cregs.len());
    let mut end = bits.len();
    for register in cregs.iter().rev() {
        let start = end - register.size;
        if !key.is_empty() {
            key.push(' ');
        }
        for bit in bits[start..end].iter().rev() {
            key.push(if *bit { '1' } else { '0' });
        }
        end = start;
    }
    key
}

/// Counts one more shot under a key.
pub(crate) fn add_shot(counts: &mut Counts, key: String) {
    *counts.entry(key).or_insert(0) += 1;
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
    fn the_first_bit_is_written_last_and_so_is_the_first_register() {
        let cregs = [get_register("c", 3), get_register("flag", 1)];
        let bits = [true, false, false, true];

        assert_eq!(get_key(&bits, &cregs), "1 001");
    }
}
