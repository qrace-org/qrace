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

//! The jobs: their upload, status, cancellation and removal

use std::sync::Arc;

use bcc_circuits::check_upload;
use bcc_config::datetime::utc_now_str;
use bcc_config::folders::delete_job_files;
use bcc_config::pyjson::to_model_json;
use bcc_db::{Job, JobStatus, Stage};
use bcc_jobs::JobFile;
use bcc_mss::jwt::Claims;
use bcc_mss::{DeviceEvent, EventData, send_mss_event};
use bcc_validation::json::{self, Dialect, Json};
use bcc_validation::values::{Detail, to_bool, to_int, to_str};
use serde::Serialize;

use super::devices;
use crate::http::device::Device;
use crate::http::middleware::auth::{
    bearer_token, check_online, get_job, is_mss_admin, job_claims, mss_user, token_claims,
};
use crate::http::reply::{ApiError, Reply, bad_request, conflict, forbidden, model, success};
use crate::http::request::Request;
use crate::http::request::body::{self, Fields, Query};
use crate::http::request::multipart::{FormValue, read_form};
use crate::http::router::{Route, routes};
use crate::http::server::Api;

pub(super) const ROUTES: &[Route] = routes![
    POST "/jobs" => submit(api, device, request),
    GET "/jobs/{job_id}" => view_one(device, request, job_id),
    POST "/jobs/{job_id}/cancel" => cancel(device, request, job_id),
    DELETE "/jobs/{job_id}" => remove(device, request, job_id),
    GET "/jobs" => view(device, request),
];

const PAGE_SIZE: i64 = 100;
const MAX_PAGE_SIZE: i64 = 1000;
const STATUSES: &str = "'pending', 'executing', 'failed', 'successful' or 'cancelled'";

/// Whether the string is a UUID4 as Python's `uuid` writes one
fn is_uuid4(text: &str) -> bool {
    uuid::Uuid::try_parse(text).is_ok_and(|id| {
        id.hyphenated().to_string() == text
            && id.get_version_num() == 4
            && id.get_variant() == uuid::Variant::RFC4122
    })
}

/// Refuses circuits the device does not take, reading them away from the threads that
/// serve requests
async fn check_circuits(
    api: &Api,
    device: &Device,
    job: JobFile,
    is_pulse_allowed: bool,
) -> Result<(), ApiError> {
    let config = Arc::clone(&device.backend_config);
    api.circuits
        .run(move || check_upload(&config, &job.params, is_pulse_allowed))
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))??;
    Ok(())
}

async fn enqueue(
    api: &Api,
    device: &Device,
    content: &[u8],
    job_file: JobFile,
    claims: Claims,
    is_booking_excluded: bool,
) -> Result<Job, ApiError> {
    let job_id = claims.job_id;
    if device.jobs.is_stored(&job_id).await? {
        return Err(conflict(format!("job_id {job_id} already exists")));
    }
    check_circuits(api, device, job_file, claims.is_pulse_allowed).await?;
    let pool = device.settings.job_upload_pool();
    tokio::fs::create_dir_all(&pool).await?;
    tokio::fs::write(pool.join(&job_id), content).await?;
    let now = utc_now_str();
    let job = Job {
        job_id,
        device: device.backend_config.name.clone(),
        calibration_date: devices::calibration(device).await?.last_calibrated,
        user_id: Some(claims.user_id),
        estimated_duration: None,
        timestamps: None,
        stage: Stage::PreProcQ,
        status: JobStatus::Pending,
        failure_reason: None,
        cancellation_reason: None,
        download_url: None,
        result: None,
        created_at: Some(now.clone()),
        updated_at: Some(now),
    };
    device.jobs.insert(&job, is_booking_excluded).await?;
    device.wake_heavy_worker();
    Ok(job)
}

async fn submit(api: &Api, device: &Device, request: &Request) -> Result<Reply, ApiError> {
    let upload = read_form(request)?.take("upload_file");
    check_online(device).await?;
    let no_job_id = || bad_request("The job does not have a valid UUID4 job_id");
    let content = match upload {
        Some(FormValue::File(content)) => content,
        // the Python backend fails to read a text field as a file
        Some(FormValue::Text(_)) => {
            return Err(ApiError::Internal("upload_file is no file".to_owned()));
        }
        None => return Err(no_job_id()),
    };
    let job_file = JobFile::from_json(&content)
        .map_err(|error| bad_request(format!("Invalid file: {error}")))?;
    let job_id = job_file.job_id.clone();
    if !is_uuid4(&job_id) {
        return Err(no_job_id());
    }
    let claims = job_claims(device, request, &job_id, false).await?;
    let mut query = Query::of(request);
    let force = query.read("force_normal_queue", to_bool).unwrap_or(false);
    query.finish()?;
    model(&enqueue(api, device, &content, job_file, claims, force).await?)
}

async fn view_one(device: &Device, request: &Request, job_id: &str) -> Result<Reply, ApiError> {
    check_online(device).await?;
    let user_id = mss_user(device, request).await?;
    model(&get_job(device, job_id, &user_id, is_mss_admin(request)).await?)
}

/// Cancels the job, and tells MSS
async fn end_cancelled(device: &Device, job_id: &str, reason: String) -> Result<(), ApiError> {
    let job = device
        .jobs
        .mark_ended(job_id, |job| {
            job.status = JobStatus::Cancelled;
            job.cancellation_reason = Some(reason);
            job.updated_at = Some(utc_now_str());
        })
        .await?;
    // a job cancelled with its job token, not through MSS, is news to MSS
    let event = DeviceEvent::new(EventData::JobUpdated(Box::new(job)));
    send_mss_event(&device.db, &device.mss, &event).await?;
    Ok(())
}

async fn cancel(device: &Device, request: &Request, job_id: &str) -> Result<Reply, ApiError> {
    let body = body::read(request)?;
    check_online(device).await?;
    let (user_id, is_admin) = match mss_user(device, request).await {
        Ok(user_id) => (user_id, is_mss_admin(request)),
        Err(ApiError::Status(..)) => {
            let claims = token_claims(device, &bearer_token(request)?)?;
            if claims.job_id != job_id {
                return Err(forbidden("forbidden"));
            }
            (claims.user_id, false)
        }
        Err(error) => return Err(error),
    };
    let mut fields = Fields::of(body)?;
    let reason = fields.given("reason", |value| match value {
        Json::Null => Ok(None),
        value => to_str(value).map(Some),
    });
    fields.finish()?;
    get_job(device, job_id, &user_id, is_admin).await?;
    let reason = reason
        .flatten()
        .unwrap_or_else(|| "Cancelled by a user".to_owned());
    end_cancelled(device, job_id, reason).await?;
    success(format!("Job of id {job_id} cancelled"))
}

async fn remove(device: &Device, request: &Request, job_id: &str) -> Result<Reply, ApiError> {
    check_online(device).await?;
    let user_id = mss_user(device, request).await?;
    let job = get_job(device, job_id, &user_id, is_mss_admin(request)).await?;
    if !job.status.is_terminal() {
        match end_cancelled(device, job_id, "Cancelled by a user".to_owned()).await {
            // it may end after it was found
            Err(ApiError::Status(status, _))
                if status == axum::http::StatusCode::NOT_ACCEPTABLE => {}
            result => result?,
        }
    }
    let experiment_folder = device.jobs.delete(job_id).await?;
    delete_job_files(&device.settings, job_id, experiment_folder.as_deref())?;
    success(format!("Job of id {job_id} deleted"))
}

#[derive(Serialize)]
struct Jobs {
    skip: i64,
    limit: i64,
    data: Vec<Json>,
}

/// The job without its fields that are null
fn without_nulls(job: &Job) -> Result<Json, ApiError> {
    let text = to_model_json(job)?;
    let value = json::parse(text.as_bytes(), Dialect::Python)
        .map_err(|error| ApiError::Unexpected(error.message.to_owned()))?;
    Ok(value.without_nulls())
}

async fn view(device: &Device, request: &Request) -> Result<Reply, ApiError> {
    check_online(device).await?;
    let user_id = mss_user(device, request).await?;
    let mut query = Query::of(request);
    let status = request.query_value("status").and_then(|text| {
        let status = JobStatus::ALL
            .into_iter()
            .find(|status| status.as_str() == text);
        if status.is_none() {
            let message = format!("Input should be {STATUSES}");
            let input = Json::Str(text);
            let detail = Detail::new("enum", &["query", "status"], message, input);
            query
                .errors
                .push(detail.with_context("expected", Json::Str(STATUSES.to_owned())));
        }
        status
    });
    let bounded = |query: &mut Query, name: &str, minimum: i64, maximum: Option<i64>| {
        let number = query.read(name, to_int)?;
        let bound = if number < minimum {
            Some((
                "greater_than_equal",
                "greater than or equal to",
                "ge",
                minimum,
            ))
        } else {
            maximum
                .filter(|maximum| number > *maximum)
                .map(|maximum| ("less_than_equal", "less than or equal to", "le", maximum))
        };
        let Some((kind, words, key, limit)) = bound else {
            return Some(number);
        };
        let input = Json::Str(request.query_value(name)?);
        let message = format!("Input should be {words} {limit}");
        let detail = Detail::new(kind, &["query", name], message, input);
        query
            .errors
            .push(detail.with_context(key, Json::Int(limit.to_string())));
        None
    };
    let skip = bounded(&mut query, "skip", 0, None).unwrap_or(0);
    let limit = bounded(&mut query, "limit", 1, Some(MAX_PAGE_SIZE)).unwrap_or(PAGE_SIZE);
    query.finish()?;
    let owner = Some(user_id.as_str()).filter(|id| !id.is_empty());
    let jobs = device.jobs.find(owner, status, skip, Some(limit)).await?;
    let data = jobs.iter().map(without_nulls).collect::<Result<_, _>>()?;
    model(&Jobs { skip, limit, data })
}
