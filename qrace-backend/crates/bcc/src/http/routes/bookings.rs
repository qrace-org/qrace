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
use bcc_bookings::{BookingColumn, BookingQuery};
use bcc_validation::json::Json;
use bcc_validation::values::{Detail, python_time, to_datetime, to_int};
use chrono::{DateTime, Utc};
use serde::Serialize;

use super::users::{Page, get_or_create};
use crate::http::device::Device;
use crate::http::middleware::auth::{check_online, is_mss_admin, mss_user};
use crate::http::reply::{ApiError, Reply, bad_request, model, not_found, success};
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

async fn create(device: &Device, request: &Request) -> Result<Reply, ApiError> {
    let body = body::read(request)?;
    check_online(device).await?;
    let user_id = mss_user(device, request).await?;
    let (start, end) = times(body)?;
    get_or_create(device, &user_id).await?;
    let booking = bcc_bookings::book(&device.db, &device.settings, user_id, start, end).await?;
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
    bcc_bookings::cancel(&device.db, &device.settings, booking_id, &user_id, is_admin).await?;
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
