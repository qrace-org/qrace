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

//! Bookings: times in which a device runs the jobs of one user. Its backend keeps them, and its rules hold.

use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use chrono::{DateTime, SecondsFormat, TimeDelta, Utc};
use qrace_cloud_devices::Request;
use serde::{Deserialize, Serialize};
use serde_json::json;
use url::form_urlencoded::Serializer;
use utoipa::{IntoParams, ToSchema};

use super::Shared;
use super::body::Body;
use super::caller::{Caller, SignedIn, read_id};
use super::page::{Page, Part};
use crate::error::{ApiError, ErrorBody};

/// A time in which a device runs the jobs of one user.
#[derive(Debug, Serialize, ToSchema)]
pub struct Booking {
    id: String,
    /// Whose it is. Only they and administrators are told.
    #[serde(skip_serializing_if = "Option::is_none")]
    user_id: Option<String>,
    starts_at: DateTime<Utc>,
    ends_at: DateTime<Utc>,
}

/// A booking to be.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct NewBooking {
    starts_at: DateTime<Utc>,
    ends_at: DateTime<Utc>,
}

/// What a device allows in a booking.
#[derive(Debug, Serialize, ToSchema)]
pub struct BookingRules {
    /// In seconds.
    min_length: f64,
    /// In seconds.
    max_length: f64,
    /// The bookings of one user that may start on a day, in UTC.
    max_per_day: u64,
    /// How long, in seconds, the user may run nothing before the device runs jobs of others meanwhile.
    max_idle_time: u64,
    /// How far ahead a booking may start, in days.
    max_days_ahead: u32,
}

/// Which bookings to list.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct Which {
    /// Those that end then or later, so one that is running then is there too.
    since: Option<DateTime<Utc>>,
    /// Those that start then or earlier.
    until: Option<DateTime<Utc>>,
    /// Only one's own.
    #[serde(default)]
    mine: bool,
}

/// A booking, as a backend writes it.
#[derive(Debug, Deserialize)]
struct BackendBooking {
    id: String,
    user_id: Option<String>,
    start_utc: DateTime<Utc>,
    end_utc: DateTime<Utc>,
}

/// The bookings of a device, as its backend lists them.
#[derive(Debug, Deserialize)]
struct BackendPage {
    data: Vec<BackendBooking>,
}

/// What a backend says of how its device is booked.
#[derive(Debug, Deserialize)]
struct BackendRules {
    min_time_slot_length: f64,
    max_time_slot_length: f64,
    max_slots_per_day: u64,
    max_idle_time: u64,
}

impl BackendBooking {
    /// The booking, as one who asks for it may see it.
    fn show_to(self, asker: &SignedIn) -> Booking {
        let is_known = asker.acts_as_admin() || self.user_id.as_ref() == Some(&asker.user.id);
        Booking {
            id: self.id,
            user_id: self.user_id.filter(|_| is_known),
            starts_at: self.start_utc,
            ends_at: self.end_utc,
        }
    }
}

/// Lists the bookings of a device, by when they start.
#[utoipa::path(
    get,
    path = "/devices/{name}/bookings",
    tag = "bookings",
    params(("name" = String, Path), Which, Part),
    responses(
        (status = 200, body = Page<Booking>),
        (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody),
        (status = 503, body = ErrorBody),
    )
)]
pub async fn list_bookings(
    State(shared): State<Arc<Shared>>,
    signed_in: SignedIn,
    Path(name): Path<String>,
    Query(which): Query<Which>,
    part: Part,
) -> Result<Json<Page<Booking>>, ApiError> {
    let earliest = match which.since {
        Some(since) => shared.find_earliest_start(&name, &signed_in, since).await?,
        None => None,
    };
    let query = write_query(&which, earliest, part, &signed_in);
    let request = Request::new("GET", format!("/bookings?{query}"));
    let answer = shared.ask_device(&name, &signed_in, request).await?;
    let page: BackendPage = answer.read_json().await?;
    let bookings = page.data.into_iter();
    let data = bookings
        .map(|booking| booking.show_to(&signed_in))
        .collect();
    Ok(Json(part.hold::<Booking, Booking>(data)))
}

/// Books a device for oneself. It needs a project that may run jobs.
#[utoipa::path(
    post,
    path = "/devices/{name}/bookings",
    tag = "bookings",
    params(("name" = String, Path)),
    request_body = NewBooking,
    responses(
        (status = 201, body = Booking),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody, description = "Another booking is in the way"),
        (status = 422, body = ErrorBody),
        (status = 503, body = ErrorBody),
    )
)]
pub async fn create_booking(
    State(shared): State<Arc<Shared>>,
    caller: Caller,
    Path(name): Path<String>,
    Body(new): Body<NewBooking>,
) -> Result<(StatusCode, Json<Booking>), ApiError> {
    if new.ends_at <= new.starts_at {
        let message = "a booking ends after it starts";
        return Err(ApiError::Invalid(message.to_owned()));
    }
    let max_days = shared.config.limits.max_booking_days;
    if new.starts_at > Utc::now() + TimeDelta::days(max_days.into()) {
        let message = format!("a booking starts within {max_days} days");
        return Err(ApiError::Invalid(message));
    }
    // Or anyone who can sign in could keep a device from those who have time on it.
    if !shared.projects.has_time(&caller.user).await? {
        let message = "none of your projects has time left on the devices";
        return Err(ApiError::Forbidden(message.to_owned()));
    }
    let signed_in = SignedIn::from(caller);
    let request = Request::new("POST", "/bookings").with_json(&json!({
        "start_utc": write_time(new.starts_at),
        "end_utc": write_time(new.ends_at),
    }));
    let answer = shared.ask_device(&name, &signed_in, request).await?;
    let booking: BackendBooking = answer.read_json().await?;
    shared.watchers.tell_of_booking(&name);
    Ok((StatusCode::CREATED, Json(booking.show_to(&signed_in))))
}

/// Cancels a booking of one's own that has not started, or for an administrator, of anyone.
#[utoipa::path(
    delete,
    path = "/devices/{name}/bookings/{id}",
    tag = "bookings",
    params(("name" = String, Path), ("id" = String, Path)),
    responses(
        (status = 204, description = "Cancelled"),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody),
        (status = 503, body = ErrorBody),
    )
)]
pub async fn cancel_booking(
    State(shared): State<Arc<Shared>>,
    caller: Caller,
    Path((name, id)): Path<(String, String)>,
) -> Result<StatusCode, ApiError> {
    let id = read_id(&id, "such booking")?;
    let request = Request::new("POST", format!("/bookings/{id}/cancel"));
    let answer = shared.ask_device(&name, &caller.into(), request).await?;
    answer.read_success().await?;
    shared.watchers.tell_of_booking(&name);
    Ok(StatusCode::NO_CONTENT)
}

/// Gets what a device allows in a booking.
#[utoipa::path(
    get,
    path = "/devices/{name}/booking-rules",
    tag = "bookings",
    params(("name" = String, Path)),
    responses(
        (status = 200, body = BookingRules),
        (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody),
        (status = 503, body = ErrorBody),
    )
)]
pub async fn get_booking_rules(
    State(shared): State<Arc<Shared>>,
    signed_in: SignedIn,
    Path(name): Path<String>,
) -> Result<Json<BookingRules>, ApiError> {
    let rules = shared.get_rules(&name, &signed_in).await?;
    Ok(Json(BookingRules {
        min_length: rules.min_time_slot_length,
        max_length: rules.max_time_slot_length,
        max_per_day: rules.max_slots_per_day,
        max_idle_time: rules.max_idle_time,
        max_days_ahead: shared.config.limits.max_booking_days,
    }))
}

impl Shared {
    /// Asks a device for its rules of bookings.
    async fn get_rules(&self, name: &str, asker: &SignedIn) -> Result<BackendRules, ApiError> {
        let request = Request::new("GET", "/bookings/config");
        let answer = self.ask_device(name, asker, request).await?;
        Ok(answer.read_json().await?)
    }

    /// When a booking that ends at a time or later started at the earliest, if the rules of the device bound it.
    ///
    /// A backend of 2027.1.0-rc.5 or before knows no bound of the end, and would list its oldest bookings first.
    async fn find_earliest_start(
        &self,
        name: &str,
        asker: &SignedIn,
        end: DateTime<Utc>,
    ) -> Result<Option<DateTime<Utc>>, ApiError> {
        let max_length = self.get_rules(name, asker).await?.max_time_slot_length;
        let max_length = TimeDelta::try_milliseconds((max_length * 1000.0).ceil() as i64);
        Ok(max_length.and_then(|length| end.checked_sub_signed(length)))
    }
}

/// The query of a backend's bookings, of which none starts before the earliest.
fn write_query(
    which: &Which,
    earliest: Option<DateTime<Utc>>,
    part: Part,
    asker: &SignedIn,
) -> String {
    let mut query = Serializer::new(String::new());
    query
        .append_pair("sort", "start_utc")
        .append_pair("skip", &part.skip.to_string())
        .append_pair("limit", &part.limit.to_string());
    for (field, time) in [
        ("min_start_utc", earliest),
        ("min_end_utc", which.since),
        ("max_start_utc", which.until),
    ] {
        if let Some(time) = time {
            query.append_pair(field, &write_time(time));
        }
    }
    if which.mine {
        query.append_pair("user_id", &asker.user.id);
    }
    query.finish()
}

/// A time as backends read it.
fn write_time(time: DateTime<Utc>) -> String {
    time.to_rfc3339_opts(SecondsFormat::Millis, true)
}
