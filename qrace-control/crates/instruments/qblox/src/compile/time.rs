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

//! Times in whole nanoseconds, the grid a sequencer runs on.

use qrace_control_error::{Error, ErrorKind, Result};

const NANOSECONDS_PER_SECOND: f64 = 1e9;
/// How far from a whole nanosecond a time may be, in nanoseconds.
const GRID_TIME_TOLERANCE: f64 = 0.0011;
/// Far more nanoseconds than any schedule lasts, and exact in a float.
const MAX_TIME: f64 = 1e15;

/// Seconds as nanoseconds. Fails with `InvalidInput` if they are not a whole number of them.
pub(crate) fn to_grid_time(seconds: f64, what: &str) -> Result<i64> {
    let nanoseconds = seconds * NANOSECONDS_PER_SECOND;
    let rounded = nanoseconds.round_ties_even();
    let is_on_grid = (nanoseconds - rounded).abs() <= GRID_TIME_TOLERANCE;
    if !is_on_grid || rounded.abs() > MAX_TIME {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!("{what} is {nanoseconds} ns; times and durations are whole nanoseconds"),
        ));
    }
    #[allow(clippy::cast_possible_truncation)] // Whole and within range: checked above.
    Ok(rounded as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_time_within_tolerance_of_the_grid_is_on_it() {
        assert_eq!(to_grid_time(200.124e-6, "a time").unwrap(), 200_124);
        assert_eq!(to_grid_time(100.001e-9, "a time").unwrap(), 100);
        assert_eq!(to_grid_time(0.0, "a time").unwrap(), 0);
    }

    #[test]
    fn a_time_off_the_grid_is_invalid_input() {
        for seconds in [100.5e-9, 0.01e-9, f64::NAN, f64::INFINITY, 1e9] {
            let error = to_grid_time(seconds, "the time of operation 3").unwrap_err();

            assert_eq!(error.kind, ErrorKind::InvalidInput);
            assert!(error.message.contains("operation 3"), "{}", error.message);
        }
    }
}
