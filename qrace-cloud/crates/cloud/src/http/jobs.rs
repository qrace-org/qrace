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

//! Jobs, for the people who send them.

use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use qrace_cloud_devices::Asker;
use qrace_cloud_jobs::{Data, JobFilter, JobResult, JobStatus, NewJob, Timestamps};
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use utoipa::{IntoParams, ToSchema};

use super::body::{Body, check_length};
use super::caller::SignedIn;
use super::page::{Page, Part};
use super::{API_PATH, Shared};
use crate::error::{ApiError, ErrorBody};

const MAX_TEXT: usize = 200;

/// Circuits to run on a device, and what they measured.
#[derive(Debug, Serialize, ToSchema)]
pub struct Job {
    job_id: String,
    /// The name of the device.
    device: String,
    /// Left out once the project is gone.
    #[serde(skip_serializing_if = "Option::is_none")]
    project_id: Option<String>,
    /// Left out once the user is gone.
    #[serde(skip_serializing_if = "Option::is_none")]
    user_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    calibration_date: Option<String>,
    status: JobStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    failure_reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cancellation_reason: Option<String>,
    /// What it measured, once it has. A list leaves it out.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<JobResult>)]
    result: Option<Box<RawValue>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    timestamps: Option<Timestamps>,
    /// The time that it took of its project, once that is known.
    #[serde(skip_serializing_if = "Option::is_none")]
    qpu_seconds: Option<f64>,
    /// Where the file of all that it measured is, once there is one.
    #[serde(skip_serializing_if = "Option::is_none")]
    download_url: Option<String>,
    created_at: DateTime<Utc>,
    /// When its device last told of it.
    updated_at: DateTime<Utc>,
}

/// A job to be.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct NewJobBody {
    /// The name of the device.
    device: String,
    /// The `last_calibrated` of the calibration that its circuits were made for.
    calibration_date: Option<String>,
    /// The project whose time it takes. A token that is for a project says it already.
    project_id: Option<String>,
}

/// A job that waits for its circuits.
// Without `Debug`, so that its token is never logged.
#[derive(Serialize, ToSchema)]
pub struct CreatedJob {
    job_id: String,
    /// Where to send the file with its circuits.
    upload_url: String,
    /// The token that is for this job alone: it sends the circuits, cancels the job and gets its data. It is shown once.
    access_token: String,
}

/// Why a job is cancelled.
#[derive(Debug, Default, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Cancellation {
    reason: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct Which {
    /// The name of a device.
    device: Option<String>,
    #[param(inline)]
    status: Option<JobStatus>,
    /// The id of a project.
    project_id: Option<String>,
    /// The jobs of all, for administrators, and not only one's own.
    #[serde(default)]
    all: bool,
}

impl Shared {
    /// A job as people see it.
    fn show(&self, job: qrace_cloud_jobs::Job) -> Job {
        let reason_if = |status| job.reason.clone().filter(|_| job.status == status);
        let has_data = matches!(job.data, Data::Remote | Data::Kept);
        Job {
            download_url: has_data.then(|| self.get_url(&format!("/jobs/{}/data", job.id))),
            failure_reason: reason_if(JobStatus::Failed),
            cancellation_reason: reason_if(JobStatus::Cancelled),
            job_id: job.id,
            device: job.device,
            project_id: job.project_id,
            user_id: job.user_id,
            calibration_date: job.calibration_date,
            status: job.status,
            result: job.result,
            timestamps: job.timestamps,
            qpu_seconds: job.qpu_seconds,
            created_at: job.created_at,
            updated_at: job.updated_at,
        }
    }

    /// The whole address of a path of the API.
    fn get_url(&self, path: &str) -> String {
        let url = self.config.server.url.as_str().trim_end_matches('/');
        format!("{url}{API_PATH}{path}")
    }

    /// Finds a job that a user may see: their own, and any for an administrator. A token that is for a project shows only
    /// jobs of that project.
    pub async fn find_job(
        &self,
        signed_in: &SignedIn,
        id: &str,
    ) -> Result<qrace_cloud_jobs::Job, ApiError> {
        let job = self.jobs.get(id).await?;
        let is_own = job.user_id.as_ref() == Some(&signed_in.user.id);
        let is_visible = match &signed_in.project_id {
            Some(project_id) => is_own && job.project_id.as_ref() == Some(project_id),
            None => is_own || signed_in.user.is_admin,
        };
        if is_visible {
            Ok(job)
        } else {
            Err(ApiError::NotFound("such job"))
        }
    }
}

impl SignedIn {
    /// The user, as a device is told of them.
    fn to_asker(&self) -> Asker {
        Asker {
            user_id: self.user.id.clone(),
            // A program with the token of a project does not act as an administrator.
            is_admin: self.user.is_admin && self.project_id.is_none(),
        }
    }
}

/// Lists one's jobs, the newest first, without what they measured.
#[utoipa::path(
    get,
    path = "/jobs",
    tag = "jobs",
    params(Which, Part),
    responses((status = 200, body = Page<Job>), (status = 401, body = ErrorBody))
)]
pub async fn list_jobs(
    State(shared): State<Arc<Shared>>,
    signed_in: SignedIn,
    Query(which): Query<Which>,
    part: Part,
) -> Result<Json<Page<Job>>, ApiError> {
    if which.all && !(signed_in.user.is_admin && signed_in.project_id.is_none()) {
        return Err(ApiError::Forbidden(
            "only an administrator may list the jobs of all".to_owned(),
        ));
    }
    let project_id = signed_in.project_id.as_ref().or(which.project_id.as_ref());
    let filter = JobFilter {
        user_id: (!which.all).then_some(signed_in.user.id.as_str()),
        project_id: project_id.map(String::as_str),
        device: which.device.as_deref(),
        status: which.status,
    };
    let jobs = shared.jobs.list(&filter, part.skip, part.limit).await?;
    let data = jobs.into_iter().map(|job| shared.show(job)).collect();
    Ok(Json(part.hold::<Job, Job>(data)))
}

/// Creates a job, whose circuits are to be sent to the address that is given for it.
///
/// It takes its time from the project that the token is for, or that the body names. The device may be offline: the job waits
/// for it.
#[utoipa::path(
    post,
    path = "/jobs",
    tag = "jobs",
    request_body = NewJobBody,
    responses(
        (status = 201, body = CreatedJob),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody),
    )
)]
pub async fn create_job(
    State(shared): State<Arc<Shared>>,
    signed_in: SignedIn,
    Body(new): Body<NewJobBody>,
) -> Result<(StatusCode, Json<CreatedJob>), ApiError> {
    if let Some(date) = &new.calibration_date {
        check_length("calibration_date", date, MAX_TEXT)?;
    }
    let project_id = match (&signed_in.project_id, &new.project_id) {
        (Some(own), Some(named)) if own != named => {
            let message = "this token is for the jobs of another project";
            return Err(ApiError::Forbidden(message.to_owned()));
        }
        (Some(id), _) | (None, Some(id)) => id,
        (None, None) => {
            let message = "a job needs a project: name one, or ask with a token that is for one";
            return Err(ApiError::Invalid(message.to_owned()));
        }
    };
    let project = shared
        .projects
        .get_to_run(&signed_in.user, project_id)
        .await?;
    // Only to see that there is such a device.
    shared.devices.get(&new.device, |_| false).await?;
    let new = NewJob {
        device: &new.device,
        project_id,
        user_id: &signed_in.user.id,
        calibration_date: new.calibration_date.as_deref(),
        is_pulse_allowed: project.is_pulse_allowed,
    };
    let max_open = shared.config.limits.open_jobs_per_project;
    let (job, access_token) = shared.jobs.create(&new, max_open.into()).await?;
    let created = CreatedJob {
        job_id: job.id,
        upload_url: shared.get_url("/uploads"),
        access_token,
    };
    Ok((StatusCode::CREATED, Json(created)))
}

/// Gets a job, with what it measured.
#[utoipa::path(
    get,
    path = "/jobs/{id}",
    tag = "jobs",
    params(("id" = String, Path)),
    responses((status = 200, body = Job), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody))
)]
pub async fn get_job(
    State(shared): State<Arc<Shared>>,
    signed_in: SignedIn,
    Path(id): Path<String>,
) -> Result<Json<Job>, ApiError> {
    let job = shared.find_job(&signed_in, &id).await?;
    Ok(Json(shared.show(job)))
}

/// Cancels a job that has not ended.
#[utoipa::path(
    post,
    path = "/jobs/{id}/cancel",
    tag = "jobs",
    params(("id" = String, Path)),
    request_body = Cancellation,
    responses(
        (status = 200, body = Job),
        (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody),
        (status = 503, body = ErrorBody),
    )
)]
pub async fn cancel_job(
    State(shared): State<Arc<Shared>>,
    signed_in: SignedIn,
    Path(id): Path<String>,
    Body(cancellation): Body<Cancellation>,
) -> Result<Json<Job>, ApiError> {
    let job = shared.find_job(&signed_in, &id).await?;
    let job = cancel(&shared, &job, &signed_in.to_asker(), cancellation).await?;
    Ok(Json(shared.show(job)))
}

/// Deletes a job, with what it measured, here and at the device. One that the device has not begun or has ended.
#[utoipa::path(
    delete,
    path = "/jobs/{id}",
    tag = "jobs",
    params(("id" = String, Path)),
    responses(
        (status = 204, description = "Deleted"),
        (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody),
        (status = 503, body = ErrorBody),
    )
)]
pub async fn delete_job(
    State(shared): State<Arc<Shared>>,
    signed_in: SignedIn,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let job = shared.find_job(&signed_in, &id).await?;
    shared.courier.delete(&job, &signed_in.to_asker()).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Cancels a job for the one who asks, and gives it as it is then.
pub async fn cancel(
    shared: &Shared,
    job: &qrace_cloud_jobs::Job,
    asker: &Asker,
    cancellation: Cancellation,
) -> Result<qrace_cloud_jobs::Job, ApiError> {
    if let Some(reason) = &cancellation.reason {
        check_length("reason", reason, MAX_TEXT)?;
    }
    let reason = cancellation.reason.as_deref();
    let reason = reason.unwrap_or("cancelled by its user");
    shared.courier.cancel(job, asker, reason).await?;
    Ok(shared.jobs.get(&job.id).await?)
}
