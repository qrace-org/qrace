// This code is part of alqontrol.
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

//! What is written in a drawing: the names of gates, and angles as a person writes them.

use std::f64::consts::PI;

use alqontrol_evaluator::{Gate, Instruction};

/// The parts of a turn an angle is written as a fraction of π for.
const DENOMINATORS: [i64; 9] = [1, 2, 3, 4, 5, 6, 8, 12, 16];
/// The largest count of those parts written as a fraction: beyond it an angle is a decimal.
const MAX_NUMERATOR: i64 = 64;
const NANOSECOND: f64 = 1e-9;
/// What a number is multiplied by to keep four of its decimals as it is rounded.
const FOUR_DECIMALS: f64 = 1e4;
/// The units a length of time is written in, the largest first, and the seconds in each.
const TIME_UNITS: [(&str, f64); 4] = [("s", 1.0), ("ms", 1e-3), ("us", 1e-6), ("ns", NANOSECOND)];

/// How near a fraction of π an angle is to be written as it.
const CLOSE: f64 = 1e-9;

/// What is written in the box of a gate: `H`, or `Rz(π/2)`.
pub(crate) fn get_gate_label(gate: &Gate) -> String {
    let name = get_base_label(&gate.base);
    if gate.params.is_empty() {
        return name;
    }
    let angles: Vec<String> = gate
        .params
        .iter()
        .map(|angle| get_angle_text(*angle))
        .collect();
    format!("{name}({})", angles.join(","))
}

/// The line above a drawing that says the phase of the whole circuit, if it has one.
pub(crate) fn get_phase_line(instructions: &[Instruction]) -> String {
    let mut phase = 0.0;
    for instruction in instructions {
        if let Instruction::GlobalPhase { angle } = instruction {
            phase += angle;
        }
    }
    if phase == 0.0 {
        return String::new();
    }
    format!("global phase: {}\n", get_angle_text(phase))
}

/// An angle as a person writes it: a fraction of π where it is one, and a decimal otherwise.
pub(crate) fn get_angle_text(angle: f64) -> String {
    if angle == 0.0 {
        return "0".to_owned();
    }
    for denominator in DENOMINATORS {
        if let Some(numerator) = get_numerator(angle, denominator) {
            return write_fraction(numerator, denominator);
        }
    }
    write_decimal(angle)
}

/// A length of time in the largest unit it is one or more of: `100ns`, `2.5us`, `1s`.
pub(crate) fn get_duration_text(seconds: f64) -> String {
    for (unit, seconds_in_unit) in TIME_UNITS {
        if seconds >= seconds_in_unit {
            return format!("{}{unit}", round(seconds / seconds_in_unit));
        }
    }
    format!("{}ns", round(seconds / NANOSECOND))
}

/// A number with four decimals at most, so that `0.1 + 0.2` reads `0.3`.
fn round(number: f64) -> f64 {
    (number * FOUR_DECIMALS).round() / FOUR_DECIMALS
}

fn get_base_label(base: &str) -> String {
    let label = match base {
        "sx" => "√X",
        "sxdg" => "√Xdg",
        "id" => "I",
        other => return capitalise(other),
    };
    label.to_owned()
}

/// A name with its first letter a capital: `Rz`, `Sdg`, `U_dg`.
fn capitalise(name: &str) -> String {
    let mut letters = name.chars();
    match letters.next() {
        Some(first) => format!("{}{}", first.to_uppercase(), letters.as_str()),
        None => String::new(),
    }
}

/// How many parts of π an angle is, for parts of `π / denominator`, if it is a whole number of
/// them.
fn get_numerator(angle: f64, denominator: i64) -> Option<i64> {
    let parts = angle * denominator as f64 / PI;
    let nearest = parts.round();
    let is_whole = (parts - nearest).abs() < CLOSE;
    // An angle that is not 0 is not written as no parts of π, however small it is.
    let is_in_range = nearest != 0.0 && nearest.abs() <= MAX_NUMERATOR as f64;
    if is_whole && is_in_range {
        Some(nearest as i64)
    } else {
        None
    }
}

/// `3π/4`, with a numerator of 1 and a denominator of 1 left out: `π/2`, `-π`, `2π`.
fn write_fraction(numerator: i64, denominator: i64) -> String {
    let count = match numerator {
        1 => String::new(),
        -1 => "-".to_owned(),
        other => other.to_string(),
    };
    if denominator == 1 {
        return format!("{count}π");
    }
    format!("{count}π/{denominator}")
}

/// Four digits after the point, without the zeros that end them.
fn write_decimal(angle: f64) -> String {
    let fixed = format!("{angle:.4}");
    let trimmed = fixed.trim_end_matches('0').trim_end_matches('.');
    // An angle too small for four digits is written with an exponent.
    if trimmed == "0" || trimmed == "-0" {
        return format!("{angle:.1e}");
    }
    trimmed.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_angle_is_a_fraction_of_pi_where_it_is_one() {
        let cases = [
            (0.0, "0"),
            (PI, "π"),
            (-PI, "-π"),
            (PI / 2.0, "π/2"),
            (-PI / 4.0, "-π/4"),
            (3.0 * PI / 4.0, "3π/4"),
            (2.0 * PI, "2π"),
            (5.0 * PI / 6.0, "5π/6"),
            (0.7, "0.7"),
            (-1.25, "-1.25"),
            (1.0 / 3.0, "0.3333"),
            (1e-7, "1.0e-7"),
            (-1e-9, "-1.0e-9"),
            (1e-12, "1.0e-12"),
        ];

        for (angle, expected) in cases {
            assert_eq!(get_angle_text(angle), expected, "{angle}");
        }
    }
}
