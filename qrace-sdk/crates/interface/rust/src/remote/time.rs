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

//! Times as a cloud writes them: `2027-01-04T09:00:00Z`.

use std::time::{SystemTime, UNIX_EPOCH};

use qrace_control::{Error, ErrorKind, Result};
use serde::Deserializer;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use time::serde::rfc3339;

/// Reads a time in a message of a cloud's.
pub(crate) fn read_time<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<SystemTime, D::Error> {
    rfc3339::deserialize(deserializer).map(SystemTime::from)
}

/// Writes a time as text. One before 1970 or after the year 9999 is refused.
pub(crate) fn format_time(time: SystemTime) -> Result<String> {
    let refuse = || Error::new(ErrorKind::InvalidInput, "a time is from 1970 to 9999");
    let since_1970 = time.duration_since(UNIX_EPOCH).map_err(|_| refuse())?;
    let nanoseconds = i128::try_from(since_1970.as_nanos()).map_err(|_| refuse())?;
    let time = OffsetDateTime::from_unix_timestamp_nanos(nanoseconds).map_err(|_| refuse())?;
    time.format(&Rfc3339).map_err(|_| refuse())
}
