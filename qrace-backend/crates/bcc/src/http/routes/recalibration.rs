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

//! The device's recalibration and its recalibration recipes, which only MSS's admins see and
//! schedule

use bcc_config::datetime::format_utc;
use bcc_recalibration::{CancelOutcome, Recalibration};
use bcc_validation::values::{to_datetime, to_float};
use chrono::{DateTime, Utc};
use serde::{Serialize, Serializer};

use crate::http::device::Device;
use crate::http::middleware::auth::{check_online, mss_admin};
use crate::http::reply::{ApiError, Reply, conflict, model, not_found, success};
use crate::http::request::Request;
use crate::http::request::body::Query;
use crate::http::router::{Route, routes};

pub(super) const ROUTES: &[Route] = routes![
    POST "/recalibration/init" => init(device, request),
    GET "/recalibration/info" => info(device, request),
    POST "/recalibration/cancel" => cancel(device, request),
    GET "/recalibration/recipes" => recipes(device, request),
    POST "/recalibration/recipes/{name}/run" => run_recipe(device, request, name),
    GET "/recalibration/runs" => runs(device, request),
    POST "/recalibration/runs/{run_id}/cancel" => cancel_run(device, request, run_id),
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

/// A configured recipe
#[derive(Serialize)]
struct RecipeView {
    name: String,
    label: String,
    nodes: Vec<String>,
    trigger: &'static str,
    interval: Option<i64>,
    /// when it next runs on its schedule
    #[serde(serialize_with = "time")]
    next_run_at: Option<DateTime<Utc>>,
}

/// One recalibration of the device
#[derive(Serialize)]
struct Run {
    id: String,
    recipe: Option<String>,
    status: String,
    #[serde(serialize_with = "time")]
    due_at: Option<DateTime<Utc>>,
    #[serde(serialize_with = "time")]
    started_at: Option<DateTime<Utc>>,
    #[serde(serialize_with = "time")]
    ended_at: Option<DateTime<Utc>>,
    interval: Option<f64>,
    error: Option<String>,
    is_cancel_requested: bool,
}

impl From<Recalibration> for Run {
    fn from(recalibration: Recalibration) -> Self {
        Self {
            id: recalibration.id,
            recipe: recalibration.recipe,
            status: recalibration.status,
            due_at: Some(recalibration.due_at),
            started_at: recalibration.started_at,
            ended_at: recalibration.ended_at,
            interval: recalibration.interval,
            error: recalibration.error,
            is_cancel_requested: recalibration.is_cancel_requested,
        }
    }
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

/// The configured recipes, in the order of their names
async fn recipes(device: &Device, request: &Request) -> Result<Reply, ApiError> {
    mss_admin(device, request).await?;
    let next_runs = bcc_recalibration::next_runs(&device.db, device.name()).await?;
    let mut views = Vec::new();
    for (name, recipe) in &device.backend_config.recipes {
        // a manual recipe has no schedule, whatever rows are left of one it had
        let next_run_at = match recipe.interval {
            Some(_) => next_runs.get(name).copied(),
            None => None,
        };
        views.push(RecipeView {
            name: name.clone(),
            label: recipe.label.clone(),
            nodes: recipe.nodes.clone(),
            trigger: recipe.trigger(),
            interval: recipe.interval,
            next_run_at,
        });
    }
    model(&views)
}

/// Queues a run of the recipe, due now and not repeating
async fn run_recipe(device: &Device, request: &Request, name: &str) -> Result<Reply, ApiError> {
    mss_admin(device, request).await?;
    check_online(device).await?;
    if !device.backend_config.recipes.contains_key(name) {
        return Err(not_found(format!("recipe '{name}' is not configured")));
    }
    let id = uuid::Uuid::new_v4().to_string();
    let is_queued =
        bcc_recalibration::queue_run(&device.db, device.name(), &id, name, Utc::now()).await?;
    if !is_queued {
        let message = format!("recipe '{name}' already has a run queued or under way");
        return Err(conflict(message));
    }
    device.wake_heavy_worker();
    let queued = bcc_recalibration::find(&device.db, device.name(), &id).await?;
    let queued = queued.ok_or_else(|| run_not_found(&id))?;
    model(&Run::from(queued))
}

/// The device's recalibrations, full ones and recipes', the latest due first
async fn runs(device: &Device, request: &Request) -> Result<Reply, ApiError> {
    mss_admin(device, request).await?;
    let recalibrations = bcc_recalibration::list(&device.db, device.name()).await?;
    let runs: Vec<Run> = recalibrations.into_iter().map(Run::from).collect();
    model(&runs)
}

/// Cancels a recalibration that is scheduled, or asks the worker to stop one under way
async fn cancel_run(device: &Device, request: &Request, run_id: &str) -> Result<Reply, ApiError> {
    mss_admin(device, request).await?;
    let outcome = bcc_recalibration::cancel(&device.db, device.name(), run_id, Utc::now()).await?;
    match outcome {
        CancelOutcome::Cancelled(recalibration) => model(&Run::from(recalibration)),
        CancelOutcome::AlreadyEnded => {
            let message = format!("recalibration {run_id} has already ended");
            Err(conflict(message))
        }
        CancelOutcome::NotFound => Err(run_not_found(run_id)),
    }
}

fn run_not_found(id: &str) -> ApiError {
    not_found(format!("recalibration {id} not found"))
}
