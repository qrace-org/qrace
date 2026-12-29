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

//! How a program rounded its angles, so that it can be evaluated close by with the same steps.
//!
//! An `angle[4]` goes from step to step, and does not move with an input that moves a little. To
//! say how a gate moves, the program is evaluated again from the steps its angles were at: one that
//! would be given 0.01 more is then 0.01 past its step.

use qrace_control_error::{Error, ErrorKind, Result};

/// Every angle that a program rounded to a step of its size, in order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Roundings(Vec<Rounding>);

#[derive(Debug, Clone, Copy, PartialEq)]
struct Rounding {
    given: f64,
    rounded: f64,
}

/// What an evaluator does as it rounds an angle.
#[derive(Debug)]
pub(crate) enum RoundingMode<'a> {
    Round,
    /// Rounds, and writes down how.
    Note(Roundings),
    /// Starts from how the program rounded before. `next` is the place of the next angle in it.
    MoveFrom {
        earlier: &'a Roundings,
        next: usize,
    },
}

impl RoundingMode<'_> {
    /// The angle that a program goes on with, where it was given one and rounded it.
    pub(crate) fn place(&mut self, given: f64, rounded: f64) -> f64 {
        match self {
            Self::Round => rounded,
            Self::Note(roundings) => {
                roundings.0.push(Rounding { given, rounded });
                rounded
            }
            Self::MoveFrom { earlier, next } => {
                *next += 1;
                match earlier.0.get(*next - 1) {
                    // One that did not move is at its step, to the last digit.
                    Some(before) if before.given != given => {
                        before.rounded + (given - before.given)
                    }
                    _ => rounded,
                }
            }
        }
    }

    /// Refuses a program that rounded more angles, or fewer, than it did before: it went another
    /// way, and its angles are not the same ones.
    pub(crate) fn check_went_the_same_way(&self) -> Result<()> {
        match self {
            Self::MoveFrom { earlier, next } if *next != earlier.0.len() => {
                let message = "the program goes another way, and rounds other angles";
                Err(Error::new(ErrorKind::InvalidInput, message))
            }
            _ => Ok(()),
        }
    }
}
