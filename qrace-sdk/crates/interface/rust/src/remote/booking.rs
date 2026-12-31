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

//! Times in which a backend runs the jobs of one user.

use std::time::{Duration, SystemTime};

use qrace_control::Result;
use serde::{Deserialize, Deserializer, Serialize};

use crate::remote::time::{format_time, read_time};

/// A time in which a backend runs the jobs of one user.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Booking {
    pub id: String,
    /// Whose it is, or empty text: only they and administrators are told.
    #[serde(default)]
    pub user_id: String,
    #[serde(deserialize_with = "read_time")]
    pub starts_at: SystemTime,
    #[serde(deserialize_with = "read_time")]
    pub ends_at: SystemTime,
}

/// What a backend allows in a booking.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct BookingRules {
    #[serde(deserialize_with = "read_seconds")]
    pub min_length: Duration,
    #[serde(deserialize_with = "read_seconds")]
    pub max_length: Duration,
    /// The bookings of one user that may start on a day, in UTC.
    pub max_per_day: u64,
    /// How long the user may run nothing before the backend runs jobs of others meanwhile.
    #[serde(deserialize_with = "read_seconds")]
    pub max_idle_time: Duration,
    /// How far ahead a booking may start, in days.
    pub max_days_ahead: u64,
}

/// The times that a booking is to have.
#[derive(Debug, Serialize)]
pub(crate) struct NewBooking {
    starts_at: String,
    ends_at: String,
}

impl NewBooking {
    /// Refuses a time that cannot be written.
    pub(crate) fn new(starts_at: SystemTime, ends_at: SystemTime) -> Result<Self> {
        Ok(Self {
            starts_at: format_time(starts_at)?,
            ends_at: format_time(ends_at)?,
        })
    }
}

/// Reads a number of seconds in a message of a cloud's.
fn read_seconds<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<Duration, D::Error> {
    let seconds = f64::deserialize(deserializer)?;
    Duration::try_from_secs_f64(seconds).map_err(serde::de::Error::custom)
}
