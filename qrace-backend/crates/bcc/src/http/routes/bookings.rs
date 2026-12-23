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

//! The bookings of the device

use bcc_access::users;
use bcc_bookings::{Booking, BookingColumn, BookingQuery};
use bcc_config::pyjson::float_repr;
use bcc_validation::json::Json;
use bcc_validation::values::{Detail, python_naive_time, python_time, to_datetime, to_int};
use chrono::{DateTime, Days, NaiveTime, TimeDelta, Utc};
use serde::Serialize;

use super::users::{Page, get_or_create};
use crate::http::device::Device;
use crate::http::middleware::auth::{check_online, is_mss_admin, mss_user};
use crate::http::reply::{
    ApiError, Reply, bad_request, conflict, model, not_found, success, unprocessable,
};
use crate::http::request::Request;
use crate::http::request::body::{self, Fields, Query};
use crate::http::router::{Route, routes};

pub(super) const ROUTES: &[Route] = routes![
    POST "/bookings" => create(device, request),
    POST "/bookings/{booking_id}/cancel" => cancel(device, request, booking_id),
    GET "/bookings" => view(device, request),
    GET "/bookings/config" => config(device, request),
];

/// The start and end a new booking asks for
fn times(body: Option<Json>) -> Result<(DateTime<Utc>, DateTime<Utc>), ApiError> {
    let mut fields = Fields::of(body)?;
    let start = fields.required("start_utc", to_datetime);
    let end = fields.required("end_utc", to_datetime);
    let start = start.map(|time| time.to_utc());
    let end = end.map(|time| time.to_utc());
    if let (Some(start), Some(end)) = (start, end)
        && end < start
    {
        let message = format!(
            "Value error, end_utc ({}) comes earlier than start_utc ({})",
            python_time(end),
            python_time(start)
        );
        let input = fields.value("end_utc");
        let context = Json::Object(Default::default());
        fields.errors.push(
            Detail::new("value_error", &["body", "end_utc"], message, input)
                .with_context("error", context),
        );
    }
    match (start, end) {
        (Some(start), Some(end)) if fields.errors.is_empty() => Ok((start, end)),
        _ => Err(ApiError::Validation(fields.errors)),
    }
}

fn seconds(from: DateTime<Utc>, to: DateTime<Utc>) -> f64 {
    let span = to - from;
    match span.num_microseconds() {
        Some(micros) => micros as f64 / 1e6,
        None => span.num_seconds() as f64,
    }
}

/// Books the device for the user, within its limits and where no one else has it
async fn book(
    device: &Device,
    user_id: String,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
) -> Result<Booking, ApiError> {
    let settings = &device.settings;
    let now = settings.utc_now();
    if now
        .checked_sub_signed(TimeDelta::seconds(1))
        .is_some_and(|floor| start < floor)
    {
        return Err(unprocessable(format!(
            "start_utc ({}) is in the past",
            python_time(start)
        )));
    }
    let duration = seconds(start, end);
    if duration > settings.max_time_slot_length {
        return Err(unprocessable(format!(
            "duration is beyond the limit of {} seconds",
            float_repr(settings.max_time_slot_length)
        )));
    }
    if duration < settings.min_time_slot_length {
        return Err(unprocessable(format!(
            "duration is too short compared to the minimum of {} seconds",
            float_repr(settings.min_time_slot_length)
        )));
    }
    let day_start = start.date_naive().and_time(NaiveTime::MIN).and_utc();
    let day_end = day_start
        .checked_add_days(Days::new(1))
        .ok_or_else(|| ApiError::Unexpected("date value out of range".to_owned()))?;

    let mut transaction = device.db.begin_immediate().await?;
    let overlapping =
        bcc_bookings::overlapping(&mut transaction, device.name(), start, end, None).await?;
    if let Some(other) = overlapping.first() {
        return Err(conflict(format!(
            "booking conflicts with another booking at {} to {}",
            python_naive_time(other.start_utc),
            python_naive_time(other.end_utc)
        )));
    }
    let of_the_day = bcc_bookings::overlapping(
        &mut transaction,
        device.name(),
        day_start,
        day_end,
        Some(&user_id),
    )
    .await?;
    if i64::try_from(of_the_day.len()).unwrap_or(i64::MAX) >= settings.max_slots_per_day {
        return Err(bad_request(format!(
            "you have exceeded the maximum {} bookings per day for {}-{}",
            settings.max_slots_per_day,
            python_time(day_start),
            python_time(day_end)
        )));
    }
    let booking = Booking {
        id: uuid::Uuid::new_v4().to_string(),
        device_name: device.name().to_owned(),
        user_id: Some(user_id),
        start_utc: start,
        end_utc: end,
        total_duration: duration,
    };
    bcc_bookings::insert(&mut transaction, &booking).await?;
    transaction.commit().await?;
    Ok(booking)
}

async fn create(device: &Device, request: &Request) -> Result<Reply, ApiError> {
    let body = body::read(request)?;
    check_online(device).await?;
    let user_id = mss_user(device, request).await?;
    let (start, end) = times(body)?;
    get_or_create(device, &user_id).await?;
    let booking = book(device, user_id, start, end).await?;
    device.wake_heavy_worker();
    model(&booking)
}

async fn cancel(device: &Device, request: &Request, booking_id: &str) -> Result<Reply, ApiError> {
    check_online(device).await?;
    let user_id = mss_user(device, request).await?;
    let is_mss_admin = is_mss_admin(request);
    let user = users::get(&device.db, &user_id).await?;
    if user.is_none() && !is_mss_admin {
        return Err(not_found(format!("the user of id {user_id} was not found")));
    }
    // MSS knows its admins before they have used this device
    let is_admin = is_mss_admin || user.is_some_and(|user| user.is_admin);
    let booking = bcc_bookings::get(&device.db, device.name(), booking_id)
        .await?
        .filter(|booking| is_admin || booking.user_id.as_deref() == Some(&user_id))
        .ok_or_else(|| not_found(format!("the booking of id {booking_id} was not found")))?;
    let now = device.settings.utc_now();
    if booking.start_utc <= now && now <= booking.end_utc {
        return Err(bad_request(format!(
            "the booking of id {booking_id} is already active"
        )));
    }
    if booking.end_utc < now {
        return Err(bad_request(format!(
            "the booking of id {booking_id} is already complete"
        )));
    }
    bcc_bookings::delete(&device.db, device.name(), booking_id).await?;
    device.wake_heavy_worker();
    success(format!("Booking of id {booking_id} cancelled"))
}

/// The columns to sort by, one written `-name` descending
fn sort(fields: &[String]) -> Result<Vec<(BookingColumn, bool)>, ApiError> {
    fields
        .iter()
        .map(|field| {
            let is_descending = field.starts_with('-');
            let name = field.trim_start_matches('-');
            // the model has this name, but it is no column
            if name == "user" {
                return Err(ApiError::Internal("user is no column".to_owned()));
            }
            let column = BookingColumn::from_name(name)
                .ok_or_else(|| bad_request(format!("field {name} does not exist")))?;
            Ok((column, is_descending))
        })
        .collect()
}

async fn view(device: &Device, request: &Request) -> Result<Reply, ApiError> {
    mss_user(device, request).await?;
    let mut query = Query::of(request);
    let skip = query.read("skip", to_int).unwrap_or(0);
    let limit = query.read("limit", to_int);
    let min_start_utc = query.read("min_start_utc", to_datetime);
    let max_start_utc = query.read("max_start_utc", to_datetime);
    query.finish()?;
    let filters = BookingQuery {
        min_start_utc: min_start_utc.map(|time| time.to_utc()),
        max_start_utc: max_start_utc.map(|time| time.to_utc()),
        user_id: request.query_value("user_id"),
        skip,
        limit,
        sort: sort(&request.query_all("sort"))?,
    };
    let data = bcc_bookings::list(&device.db, device.name(), &filters).await?;
    model(&Page { skip, limit, data })
}

#[derive(Serialize)]
struct BookingsConfig {
    max_time_slot_length: f64,
    min_time_slot_length: f64,
    max_slots_per_day: i64,
    max_idle_time: i64,
}

async fn config(device: &Device, request: &Request) -> Result<Reply, ApiError> {
    mss_user(device, request).await?;
    let settings = &device.settings;
    model(&BookingsConfig {
        max_time_slot_length: settings.max_time_slot_length,
        min_time_slot_length: settings.min_time_slot_length,
        max_slots_per_day: settings.max_slots_per_day,
        max_idle_time: settings.max_idle_time,
    })
}
