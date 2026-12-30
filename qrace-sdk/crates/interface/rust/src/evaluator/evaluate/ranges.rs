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

//! Positions in a register or an array, and ranges of whole numbers: `start:step:end`.

use qrace_control::qasm::ast::{Expression, Identifier, RangeDefinition};
use qrace_control::{Error, Result};

use crate::evaluator::errors::get_invalid;
use crate::evaluator::evaluate::Evaluator;

/// The whole numbers of `start:step:end`, its end among them: `[0:2]` is 0, 1 and 2. They are
/// counted and not listed, so that a range of a billion numbers takes no memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Range {
    start: i64,
    pub(super) step: i64,
    pub(super) count: u64,
}

impl Range {
    fn new(start: i64, end: i64, step: i64) -> Self {
        Self {
            start,
            step,
            count: count_steps(start, end, step),
        }
    }

    /// The number at a place of the range, the first at place 0.
    pub(super) fn get(&self, place: u64) -> i64 {
        // A place within the range is a number between its start and its end, so this fits.
        let offset = i128::from(place) * i128::from(self.step);
        (i128::from(self.start) + offset) as i64
    }
}

impl Evaluator<'_> {
    /// The whole numbers a range runs over, as the values of a loop: its start and its end are
    /// written.
    pub(super) fn get_range(&mut self, range: &RangeDefinition) -> Result<Range> {
        let (Some(start), Some(end)) = (&range.start, &range.end) else {
            let message = "a range here needs its start and its end";
            return Err(get_invalid(range.span, message));
        };
        let (start, end) = (self.get_integer(start)?, self.get_integer(end)?);
        let step = self.get_step(range)?;
        Ok(Range::new(start, end, step))
    }

    /// The places that the range of an index names among `size` members, each of which is there.
    /// A start left out is the first place, and an end left out the last. A start or an end below
    /// zero counts from the end, so that `[-2:-1]` is the last two.
    pub(super) fn get_index_range(
        &mut self,
        name: &Identifier,
        range: &RangeDefinition,
        size: usize,
    ) -> Result<Range> {
        let last = size as i64 - 1;
        let start = self.get_range_end(name, range.start.as_ref(), 0, size)?;
        let end = self.get_range_end(name, range.end.as_ref(), last, size)?;
        let step = self.get_step(range)?;
        let places = Range::new(start, end, step);
        if places.count > 0 {
            // Every other place is between these two.
            get_place(name, places.get(0), size)?;
            get_place(name, places.get(places.count - 1), size)?;
        }
        Ok(places)
    }

    /// The start or the end of an index's range, counted from the first member.
    fn get_range_end(
        &mut self,
        name: &Identifier,
        end: Option<&Expression>,
        if_left_out: i64,
        size: usize,
    ) -> Result<i64> {
        let Some(end) = end else {
            return Ok(if_left_out);
        };
        let position = self.get_integer(end)?;
        let from_start = count_from_start(position, size);
        if from_start < 0 {
            return Err(get_no_member(name, position, size));
        }
        Ok(from_start)
    }

    /// The step of a range, which is 1 if it is left out and never 0.
    fn get_step(&mut self, range: &RangeDefinition) -> Result<i64> {
        let step = match &range.step {
            Some(step) => self.get_integer(step)?,
            None => 1,
        };
        if step == 0 {
            return Err(get_invalid(range.span, "a range has a step that is not 0"));
        }
        Ok(step)
    }
}

/// A position among `size` members as a place: one below zero counts from the end.
pub(super) fn get_place(name: &Identifier, position: i64, size: usize) -> Result<usize> {
    match usize::try_from(count_from_start(position, size)) {
        Ok(place) if place < size => Ok(place),
        _ => Err(get_no_member(name, position, size)),
    }
}

fn get_no_member(name: &Identifier, position: i64, size: usize) -> Error {
    let message = format!("'{}' has {size} members, and none at {position}", name.name);
    get_invalid(name.span, message)
}

fn count_from_start(position: i64, size: usize) -> i64 {
    if position < 0 {
        position + size as i64
    } else {
        position
    }
}

/// How many numbers there are from `start` to `end` in steps of `step`, the end among them.
/// The step may go down. There are none if the step leads away from the end.
fn count_steps(start: i64, end: i64, step: i64) -> u64 {
    // In 128 bits, the distance between any two 64-bit numbers fits.
    let distance = i128::from(end) - i128::from(start);
    let leads_away = (distance > 0 && step < 0) || (distance < 0 && step > 0);
    if leads_away {
        return 0;
    }
    let steps = distance / i128::from(step);
    u64::try_from(steps + 1).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_range_is_counted_with_its_end_whichever_way_it_goes() {
        let cases = [
            ((0, 2, 1), 3),
            ((2, 0, -1), 3),
            ((0, 5, 2), 3),
            ((0, 0, 7), 1),
            ((0, -1, 1), 0),
            ((0, -1, 2), 0),
            ((0, 1, -3), 0),
            ((i64::MIN, i64::MAX, 1), u64::MAX),
        ];

        for ((start, end, step), count) in cases {
            assert_eq!(count_steps(start, end, step), count, "{start}:{step}:{end}");
        }
    }

    #[test]
    fn a_range_gives_the_number_at_each_place() {
        let range = Range {
            start: 5,
            step: -2,
            count: 3,
        };

        assert_eq!([range.get(0), range.get(1), range.get(2)], [5, 3, 1]);
    }
}
