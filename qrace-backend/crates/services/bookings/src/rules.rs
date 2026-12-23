// This code is part of Tergite
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE.txt file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! What a user may book and cancel: the device's limits on a booking's start, length and
//! number a day, and no booking over another

use bcc_config::DeviceSettings;
use bcc_config::pyjson::float_repr;
use bcc_db::{Db, DbError};
use bcc_validation::values::{python_naive_time, python_time};
use chrono::{DateTime, Days, NaiveTime, TimeDelta, Utc};

use crate::{Booking, delete, get, insert, overlapping};

/// Why a booking was refused
#[derive(Debug, thiserror::Error)]
pub enum BookingError {
    /// one the device's limits do not allow
    #[error("{0}")]
    Refused(String),
    /// one over another
    #[error("{0}")]
    Conflict(String),
    /// one past the user's bookings a day, or a cancellation of one that has started
    #[error("{0}")]
    Limit(String),
    #[error("{0}")]
    NotFound(String),
    #[error(transparent)]
    Db(#[from] DbError),
    #[error("{0}")]
    Unexpected(String),
}

/// Books the device for the user, within its limits and where no one else has it
pub async fn book(
    db: &Db,
    settings: &DeviceSettings,
    user_id: String,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
) -> Result<Booking, BookingError> {
    let device_name = settings.default_prefix.as_str();
    let now = settings.utc_now();
    if now
        .checked_sub_signed(TimeDelta::seconds(1))
        .is_some_and(|floor| start < floor)
    {
        return Err(BookingError::Refused(format!(
            "start_utc ({}) is in the past",
            python_time(start)
        )));
    }
    let duration = seconds(start, end);
    if duration > settings.max_time_slot_length {
        return Err(BookingError::Refused(format!(
            "duration is beyond the limit of {} seconds",
            float_repr(settings.max_time_slot_length)
        )));
    }
    if duration < settings.min_time_slot_length {
        return Err(BookingError::Refused(format!(
            "duration is too short compared to the minimum of {} seconds",
            float_repr(settings.min_time_slot_length)
        )));
    }
    let day_start = start.date_naive().and_time(NaiveTime::MIN).and_utc();
    let day_end = day_start
        .checked_add_days(Days::new(1))
        .ok_or_else(|| BookingError::Unexpected("date value out of range".to_owned()))?;

    let mut transaction = db.begin_immediate().await?;
    let others = overlapping(&mut transaction, device_name, start, end, None).await?;
    if let Some(other) = others.first() {
        return Err(BookingError::Conflict(format!(
            "booking conflicts with another booking at {} to {}",
            python_naive_time(other.start_utc),
            python_naive_time(other.end_utc)
        )));
    }
    let of_the_day = overlapping(
        &mut transaction,
        device_name,
        day_start,
        day_end,
        Some(&user_id),
    )
    .await?;
    if i64::try_from(of_the_day.len()).unwrap_or(i64::MAX) >= settings.max_slots_per_day {
        return Err(BookingError::Limit(format!(
            "you have exceeded the maximum {} bookings per day for {}-{}",
            settings.max_slots_per_day,
            python_time(day_start),
            python_time(day_end)
        )));
    }
    let booking = Booking {
        id: uuid::Uuid::new_v4().to_string(),
        device_name: device_name.to_owned(),
        user_id: Some(user_id),
        start_utc: start,
        end_utc: end,
        total_duration: duration,
    };
    insert(&mut transaction, &booking).await?;
    transaction.commit().await?;
    Ok(booking)
}

/// Cancels the user's booking, or anyone's for an admin, unless it has started
pub async fn cancel(
    db: &Db,
    settings: &DeviceSettings,
    booking_id: &str,
    user_id: &str,
    is_admin: bool,
) -> Result<(), BookingError> {
    let booking = get(db, &settings.default_prefix, booking_id)
        .await?
        .filter(|booking| is_admin || booking.user_id.as_deref() == Some(user_id))
        .ok_or_else(|| {
            BookingError::NotFound(format!("the booking of id {booking_id} was not found"))
        })?;
    let now = settings.utc_now();
    if booking.start_utc <= now && now <= booking.end_utc {
        return Err(BookingError::Limit(format!(
            "the booking of id {booking_id} is already active"
        )));
    }
    if booking.end_utc < now {
        return Err(BookingError::Limit(format!(
            "the booking of id {booking_id} is already complete"
        )));
    }
    delete(db, &settings.default_prefix, booking_id).await?;
    Ok(())
}

fn seconds(from: DateTime<Utc>, to: DateTime<Utc>) -> f64 {
    let span = to - from;
    match span.num_microseconds() {
        Some(micros) => micros as f64 / 1e6,
        None => span.num_seconds() as f64,
    }
}
