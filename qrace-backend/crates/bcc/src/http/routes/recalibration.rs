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

//! The device's recalibration, which only MSS's admins see and schedule

use bcc_config::datetime::format_utc;
use bcc_validation::values::{to_datetime, to_float};
use chrono::{DateTime, Utc};
use serde::{Serialize, Serializer};

use crate::http::device::Device;
use crate::http::middleware::auth::{check_online, mss_admin};
use crate::http::reply::{ApiError, Reply, model, success};
use crate::http::request::Request;
use crate::http::request::body::Query;
use crate::http::router::{Route, routes};

pub(super) const ROUTES: &[Route] = routes![
    POST "/recalibration/init" => init(device, request),
    GET "/recalibration/info" => info(device, request),
    POST "/recalibration/cancel" => cancel(device, request),
];

fn time<S: Serializer>(time: &Option<DateTime<Utc>>, serializer: S) -> Result<S::Ok, S::Error> {
    time.map(format_utc).serialize(serializer)
}

#[derive(Default, Serialize)]
struct Info {
    current_job_id: Option<String>,
    current_job_status: Option<String>,
    #[serde(serialize_with = "time")]
    current_job_started_at: Option<DateTime<Utc>>,
    previous_job_id: Option<String>,
    previous_job_status: Option<String>,
    #[serde(serialize_with = "time")]
    previous_job_started_at: Option<DateTime<Utc>>,
    #[serde(serialize_with = "time")]
    previous_job_ended_at: Option<DateTime<Utc>>,
    previous_job_error: Option<String>,
    next_job_id: Option<String>,
    next_job_status: Option<String>,
    #[serde(serialize_with = "time")]
    next_job_enqueued_at: Option<DateTime<Utc>>,
    interval: Option<f64>,
}

async fn init(device: &Device, request: &Request) -> Result<Reply, ApiError> {
    mss_admin(device, request).await?;
    check_online(device).await?;
    let mut query = Query::of(request);
    let due_at = query.read("start_timestamp", to_datetime);
    let interval = query.read("interval", to_float);
    query.finish()?;
    let due_at = due_at.map_or_else(Utc::now, |time| time.to_utc());
    let interval = interval.unwrap_or(device.settings.default_recalibration_interval);
    bcc_recalibration::schedule_next(&device.db, &device.settings, due_at, interval).await?;
    success(None)
}

async fn info(device: &Device, request: &Request) -> Result<Reply, ApiError> {
    mss_admin(device, request).await?;
    let name = device.name();
    let mut info = Info::default();
    if let Some(previous) = bcc_recalibration::previous(&device.db, name).await? {
        info.previous_job_id = Some(previous.id);
        info.previous_job_status = Some(previous.status);
        info.previous_job_started_at = previous.started_at;
        info.previous_job_ended_at = previous.ended_at;
        info.previous_job_error = previous.error;
        info.interval = previous.interval;
    }
    if let Some(current) = bcc_recalibration::current(&device.db, name).await? {
        info.current_job_id = Some(current.id);
        info.current_job_status = Some(current.status);
        info.current_job_started_at = current.started_at;
        info.interval = current.interval;
    }
    if let Some(next) = bcc_recalibration::next(&device.db, name).await? {
        info.next_job_id = Some(next.id);
        info.next_job_status = Some(next.status);
        info.next_job_enqueued_at = Some(next.due_at);
        info.interval = next.interval;
    }
    model(&info)
}

async fn cancel(device: &Device, request: &Request) -> Result<Reply, ApiError> {
    mss_admin(device, request).await?;
    check_online(device).await?;
    bcc_recalibration::stop(&device.db, device.name()).await?;
    success(None)
}
