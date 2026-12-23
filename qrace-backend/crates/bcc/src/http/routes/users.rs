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

//! The users, their profiles and their job tokens

use bcc_access::{Claims, User, tokens, users};
use bcc_jobs::{JobError, JobStatus};
use bcc_validation::values::{to_bool, to_int};
use chrono::Utc;
use rand::Rng;
use serde::Serialize;

use crate::http::device::Device;
use crate::http::middleware::auth::{check_online, mss_admin, mss_user};
use crate::http::reply::{ApiError, Reply, conflict, forbidden, model, not_found, success};
use crate::http::request::Request;
use crate::http::request::body::{self, Fields, Query};
use crate::http::router::{Route, routes};

pub(super) const ROUTES: &[Route] = routes![
    GET "/me" => view_profile(device, request),
    DELETE "/me" => delete_profile(device, request),
    POST "/token" => token(device, request),
    POST "/users" => create(device, request),
    DELETE "/users/{user_id}" => remove(device, request, user_id),
    GET "/users" => view(device, request),
];

/// A page of the records asked for
#[derive(Serialize)]
pub(super) struct Page<T> {
    pub skip: i64,
    pub limit: Option<i64>,
    pub data: Vec<T>,
}

async fn view_profile(device: &Device, request: &Request) -> Result<Reply, ApiError> {
    let user_id = mss_user(device, request).await?;
    let user = users::get(&device.db, &user_id).await?;
    model(&user.ok_or_else(|| not_found("user not found"))?)
}

/// Erases the user: cancels their jobs that have not ended, removes them from their jobs,
/// and deletes them and their bookings that have not ended
async fn erase(device: &Device, user_id: &str) -> Result<(), ApiError> {
    for job in device.jobs.find(Some(user_id), None, 0, None).await? {
        if job.status.is_terminal() {
            continue;
        }
        let cancelled = device
            .jobs
            .mark_ended(&job.job_id, |job| {
                job.status = JobStatus::Cancelled;
                job.cancellation_reason = Some("Cancelled on user deletion".to_owned());
                job.updated_at = Some(bcc_config::datetime::utc_now_str());
            })
            .await;
        match cancelled {
            // it may end after it was found
            Ok(_) | Err(JobError::AlreadyEnded(..)) => {}
            Err(error) => return Err(error.into()),
        }
    }
    device.jobs.clear_user(user_id).await?;
    users::delete(&device.db, user_id, Utc::now()).await?;
    device.wake_heavy_worker();
    Ok(())
}

async fn delete_profile(device: &Device, request: &Request) -> Result<Reply, ApiError> {
    check_online(device).await?;
    let user_id = mss_user(device, request).await?;
    erase(device, &user_id).await?;
    success("Profile deleted".to_owned())
}

async fn remove(device: &Device, request: &Request, user_id: &str) -> Result<Reply, ApiError> {
    mss_admin(device, request).await?;
    erase(device, user_id).await?;
    success("User deleted".to_owned())
}

#[derive(Serialize)]
struct Token {
    access_token: String,
    token_type: &'static str,
}

async fn token(device: &Device, request: &Request) -> Result<Reply, ApiError> {
    let body = body::read(request)?;
    let mss_user_id = mss_user(device, request).await?;
    let mut fields = Fields::of(body)?;
    let job_id = fields.text("job_id");
    let user_id = fields.text("user_id");
    let is_pulse_allowed = fields.given("is_pulse_allowed", to_bool);
    let (Some(job_id), Some(user_id)) = (job_id, user_id) else {
        return Err(ApiError::Validation(fields.errors));
    };
    fields.finish()?;
    if user_id != mss_user_id {
        return Err(forbidden("Forbidden"));
    }
    let user = get_or_create(device, &user_id).await?;
    let claims = Claims {
        job_id,
        user_id: user.id,
        is_pulse_allowed: is_pulse_allowed.unwrap_or_default(),
    };
    let token = tokens::encode(
        &claims,
        device.settings.jwt_secret.expose(),
        device.settings.jwt_ttl,
    );
    let access_token = device
        .mss_public_key
        .encrypt(token.as_bytes())
        .map_err(|error| ApiError::Unexpected(error.to_string()))?;
    model(&Token {
        access_token,
        token_type: "bearer",
    })
}

/// The user of the id, made up with a random email domain if there is none
pub(super) async fn get_or_create(device: &Device, user_id: &str) -> Result<User, ApiError> {
    let domain: String = {
        let mut random = rand::thread_rng();
        (0..10)
            .map(|_| char::from(random.gen_range(b'a'..=b'z')))
            .collect()
    };
    Ok(users::get_or_create(&device.db, user_id, &domain).await?)
}

async fn create(device: &Device, request: &Request) -> Result<Reply, ApiError> {
    let body = body::read(request)?;
    mss_admin(device, request).await?;
    let mut fields = Fields::of(body)?;
    let id = fields.text("id");
    let name = fields.text("name");
    let email = fields.text("email");
    let is_admin = fields.given("is_admin", to_bool);
    let (Some(id), Some(name), Some(email)) = (id, name, email) else {
        return Err(ApiError::Validation(fields.errors));
    };
    fields.finish()?;
    let user = User {
        id,
        name,
        email,
        is_admin: is_admin.unwrap_or_default(),
    };
    if !users::create(&device.db, &user).await? {
        return Err(conflict(format!(
            "a user with the id {} or the email {} already exists",
            user.id, user.email
        )));
    }
    model(&user)
}

async fn view(device: &Device, request: &Request) -> Result<Reply, ApiError> {
    mss_admin(device, request).await?;
    let mut query = Query::of(request);
    let skip = query.read("skip", to_int).unwrap_or(0);
    let limit = query.read("limit", to_int);
    query.finish()?;
    let data = users::list(&device.db, skip, limit).await?;
    model(&Page { skip, limit, data })
}
