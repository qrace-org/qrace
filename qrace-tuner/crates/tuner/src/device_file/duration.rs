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

//! A record's duration, as the device file writes it.

use crate::Error;
use crate::state::{Record, get_number};

use super::qubit::{ACQUISITION_DELAY, DRAG_DURATION, DRAG_DURATION_12, RESET_DURATION};

/// The longest a pulse or an integration may last: far longer than any of a transmon's.
const MAX_PULSE: f64 = 100e-6;
/// The shortest DRAG pulse, in ns.
const MIN_DRAG: f64 = 8.0;
/// The nanoseconds of a second.
pub(super) const NANOSECONDS: f64 = 1e9;
/// How far from a whole nanosecond a duration may be, in ns: what rounding in a file leaves.
const WHOLE_WITHIN: f64 = 1e-3;

/// A duration in seconds, as whole nanoseconds of OpenQASM.
pub(super) fn get_duration(record: &Record, qubit: &str, path: &str) -> Result<String, Error> {
    let seconds = get_number(record, qubit, path)?;
    check_length(qubit, path, seconds)?;
    let nanoseconds = (seconds * NANOSECONDS).round();
    let is_whole =
        nanoseconds.is_finite() && (seconds * NANOSECONDS - nanoseconds).abs() <= WHOLE_WITHIN;
    if !is_whole {
        return Err(Error::invalid_input(format!(
            "{qubit} {path} is {seconds} s, not a whole number of nanoseconds"
        )));
    }
    // A turned DRAG pulse sets its frame's phase before and after it, which the instrument takes 4 ns apart
    // at the least; a sigma of an eighth of the pulse is then at least 1 ns.
    if [DRAG_DURATION, DRAG_DURATION_12].contains(&path) && nanoseconds < MIN_DRAG {
        return Err(Error::invalid_input(format!(
            "{qubit} {path} is {seconds} s: a DRAG pulse lasts at least {MIN_DRAG} ns"
        )));
    }
    Ok(format!("{nanoseconds}ns"))
}

/// That a wait is not negative, and that a pulse or an integration lasts, and not too long.
fn check_length(qubit: &str, path: &str, seconds: f64) -> Result<(), Error> {
    // A pulse or an integration lasts; a wait may be none.
    let is_wait = [ACQUISITION_DELAY, RESET_DURATION].contains(&path);
    if seconds < 0.0 || (!is_wait && seconds == 0.0) {
        return Err(Error::invalid_input(format!(
            "{qubit} {path} is {seconds} s: give one above 0"
        )));
    }
    if !is_wait && seconds > MAX_PULSE {
        return Err(Error::invalid_input(format!(
            "{qubit} {path} is {seconds} s, longer than the {MAX_PULSE} s a pulse or an integration may last"
        )));
    }
    Ok(())
}
