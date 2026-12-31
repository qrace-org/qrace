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

//! Times across the boundary: the seconds since 1970, in UTC, as C's `time` gives them.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use qrace::Result;

use crate::error::get_invalid;

/// Reads a time the caller passed in, to the microsecond: a `double` has no more of a time today.
pub(crate) fn get_time(seconds: f64, name: &str) -> Result<SystemTime> {
    let is_time = Duration::try_from_secs_f64(seconds).is_ok();
    let since_1970 = is_time.then(|| Duration::from_micros((seconds * 1e6).round() as u64));
    let time = since_1970.and_then(|since_1970| UNIX_EPOCH.checked_add(since_1970));
    time.ok_or_else(|| {
        get_invalid(format!(
            "'{name}' is a time in seconds since 1970, and not {seconds}"
        ))
    })
}

/// The seconds of a time, or 0 for one before 1970.
pub(crate) fn get_seconds(time: SystemTime) -> f64 {
    time.duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_time_keeps_its_milliseconds() {
        let time = get_time(1_798_761_600.1, "starts_at").unwrap();

        let expected = Duration::from_millis(1_798_761_600_100);
        assert_eq!(time.duration_since(UNIX_EPOCH).unwrap(), expected);
    }

    #[test]
    fn what_is_no_time_since_1970_is_refused() {
        for seconds in [-1.0, f64::NAN, f64::INFINITY] {
            assert!(get_time(seconds, "starts_at").is_err());
        }
    }
}
