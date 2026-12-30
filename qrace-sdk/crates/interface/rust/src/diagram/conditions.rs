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

//! What an `if` asks of bits, as it is written in its box.

use crate::evaluator::Condition;

use crate::diagram::wires::Wires;

/// The most numbers a condition lists: the rest are left out, as a box has to fit its page.
const MAX_NUMBERS: usize = 4;

/// A bit, or `!` and a bit, for a condition on one: `c[0]`. One on more is on the number they
/// make, the first bit its lowest: `c == 2`, `c[0] ++ d[1] != 3`, `c in {1, 2}`.
pub(crate) fn get_condition_text(condition: &Condition, wires: &Wires) -> String {
    let places = get_places_by_clbit(&condition.clbits);
    let clbits: Vec<usize> = places
        .iter()
        .map(|place| condition.clbits[*place])
        .collect();
    let numbers = get_numbers_that_hold(condition, &places);
    if let [clbit] = clbits.as_slice() {
        let name = wires.get_clbit_name(*clbit);
        return if numbers == [1] {
            name
        } else {
            format!("!{name}")
        };
    }
    let largest = condition.holds.len() - 1;
    format!(
        "{} {}",
        get_bits_text(&clbits, wires),
        get_comparison(&numbers, largest)
    )
}

/// The places of the bits in a condition, the place of the first bit of the circuit first.
fn get_places_by_clbit(clbits: &[usize]) -> Vec<usize> {
    let mut places: Vec<usize> = (0..clbits.len()).collect();
    places.sort_by_key(|place| clbits[*place]);
    places
}

/// The numbers for which a condition holds, the least first, where the bit at the first of
/// `places` is the lowest.
fn get_numbers_that_hold(condition: &Condition, places: &[usize]) -> Vec<usize> {
    let mut numbers = Vec::new();
    for (number_in_condition, holds) in condition.holds.iter().enumerate() {
        if !holds {
            continue;
        }
        let mut number = 0;
        for (bit, place) in places.iter().enumerate() {
            number |= (number_in_condition >> place & 1) << bit;
        }
        numbers.push(number);
    }
    numbers.sort_unstable();
    numbers
}

/// The name of a register for all its bits, and else each bit: `c[0] ++ c[2]`.
fn get_bits_text(clbits: &[usize], wires: &Wires) -> String {
    let register = wires.get_clbit(clbits[0]).wire;
    let is_in_register = |clbit: &usize| wires.get_clbit(*clbit).wire == register;
    if clbits.len() == wires.get_register_size(register) && clbits.iter().all(is_in_register) {
        return wires.names[register].clone();
    }
    let names: Vec<String> = clbits
        .iter()
        .map(|clbit| wires.get_clbit_name(*clbit))
        .collect();
    names.join(" ++ ")
}

/// How a number up to `largest` is compared so that only `numbers`, sorted, are let through.
fn get_comparison(numbers: &[usize], largest: usize) -> String {
    if let [number] = numbers {
        return format!("== {number}");
    }
    if numbers.len() == largest {
        return format!("!= {}", get_missing_number(numbers));
    }
    let first = numbers[0];
    let last = numbers[numbers.len() - 1];
    let has_no_gap = last - first + 1 == numbers.len();
    if has_no_gap && first == 0 {
        return format!("<= {last}");
    }
    if has_no_gap && last == largest {
        return format!(">= {first}");
    }
    format!("in {{{}}}", list(numbers))
}

/// The first number from 0 up that is not one of `numbers`, which are sorted.
fn get_missing_number(numbers: &[usize]) -> usize {
    for (expected, number) in numbers.iter().enumerate() {
        if *number != expected {
            return expected;
        }
    }
    numbers.len()
}

fn list(numbers: &[usize]) -> String {
    let mut texts = Vec::new();
    for number in numbers.iter().take(MAX_NUMBERS) {
        texts.push(number.to_string());
    }
    if numbers.len() > MAX_NUMBERS {
        texts.push("…".to_owned());
    }
    texts.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_compared_in_the_shortest_way() {
        let cases: [(&[usize], &str); 8] = [
            (&[2], "== 2"),
            (&[0, 1, 2, 3, 4, 5, 7], "!= 6"),
            (&[0, 1, 2, 3, 4, 5, 6], "!= 7"),
            (&[0, 1, 2], "<= 2"),
            (&[5, 6, 7], ">= 5"),
            (&[2, 3], "in {2, 3}"),
            (&[0, 7], "in {0, 7}"),
            (&[0, 2, 4, 5, 6], "in {0, 2, 4, 5, …}"),
        ];

        for (numbers, expected) in cases {
            assert_eq!(get_comparison(numbers, 7), expected);
        }
    }
}
