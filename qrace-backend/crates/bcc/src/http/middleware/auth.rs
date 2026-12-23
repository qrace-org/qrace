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

//! Who a request is from: MSS's signature, a job's token, and whether the device takes it

use std::time::Duration;

use bcc_db::Job;
use bcc_devices::switch;
use bcc_mss::jwt::{self, Claims};
use chrono::Utc;

use crate::http::device::Device;
use crate::http::reply::{ApiError, conflict, forbidden, not_found, unauthorized};
use crate::http::request::Request;

const UNAUTHENTICATED: &str = "user not authenticated";

/// Seconds as Python's `float` reads them
fn seconds(text: &str) -> Option<f64> {
    text.trim().replace('_', "").parse().ok()
}

/// The MSS user that signed the request, whose nonce this claims
///
/// The signature covers the headers, the method and the path, so that the headers cannot
/// be given admin or moved to another route.
pub(crate) async fn mss_user(device: &Device, request: &Request) -> Result<String, ApiError> {
    let refused = || unauthorized(UNAUTHENTICATED);
    let header = |name: &str| request.header(name).ok_or_else(refused);
    let user_id = header("x-mss-user-id")?;
    let nonce = header("x-mss-request-id")?;
    let timestamp = header("x-mss-timestamp")?;
    let signature = header("x-mss-signature")?;
    let is_admin = request.header("x-mss-is-admin").unwrap_or_default();
    let path = request.path.split(['?', '#']).next().unwrap_or_default();
    let message = format!(
        "{user_id}|{nonce}|{timestamp}|{is_admin}|{}|{path}",
        request.method
    );
    if !device.mss_public_key.verify(message.as_bytes(), &signature) {
        return Err(refused());
    }
    let ttl = device.settings.mss_nonce_ttl;
    let now = Utc::now().timestamp_micros() as f64 / 1e6;
    let age = now - seconds(&timestamp).ok_or_else(refused)?;
    if age > ttl || age < 0.0 {
        tracing::error!("the nonce of timestamp {timestamp} is {age}s old");
        return Err(refused());
    }
    // claimed before the route runs, so it cannot be replayed while in flight
    let kept = Duration::try_from_secs_f64(ttl).unwrap_or_default();
    if !device.db.claim_nonce(device.name(), &nonce, kept).await? {
        tracing::error!("duplicate request nonce: '{nonce}'");
        return Err(refused());
    }
    Ok(user_id)
}

/// Whether MSS's header calls the user an admin, which the signature does not have to back
pub(crate) fn is_mss_admin(request: &Request) -> bool {
    request
        .header("x-mss-is-admin")
        .is_some_and(|flag| flag.trim().to_lowercase() == "true")
}

/// The MSS user that signed the request as an admin of MSS
pub(crate) async fn mss_admin(device: &Device, request: &Request) -> Result<String, ApiError> {
    let user_id = mss_user(device, request).await?;
    if !is_mss_admin(request) {
        return Err(forbidden("Forbidden"));
    }
    Ok(user_id)
}

pub(crate) async fn check_online(device: &Device) -> Result<(), ApiError> {
    if switch::is_off(&device.db, device.name()).await? {
        return Err(ApiError::Status(
            axum::http::StatusCode::SERVICE_UNAVAILABLE,
            format!("{} is offline", device.name()),
        ));
    }
    Ok(())
}

pub(crate) fn bearer_token(request: &Request) -> Result<String, ApiError> {
    request
        .header("authorization")
        .and_then(|header| {
            header
                .split("Bearer ")
                .nth(1)
                .map(|token| token.trim().to_owned())
        })
        .ok_or_else(|| unauthorized(UNAUTHENTICATED))
}

pub(crate) fn token_claims(device: &Device, token: &str) -> Result<Claims, ApiError> {
    jwt::decode(token, device.settings.jwt_secret.expose())
        .map_err(|error| unauthorized(error.to_string()))
}

/// The job of the id, if the user owns it or is an admin
pub(crate) async fn get_job(
    device: &Device,
    job_id: &str,
    user_id: &str,
    is_mss_admin: bool,
) -> Result<Job, ApiError> {
    let user = device.db.get_user(user_id).await?;
    if user.is_none() && !is_mss_admin {
        return Err(unauthorized("user not found"));
    }
    let job = device.jobs.get_one(job_id).await?;
    // MSS knows its admins before they have used this device
    let is_admin = is_mss_admin || user.is_some_and(|user| user.is_admin);
    if is_admin || job.user_id.as_deref() == Some(user_id) {
        return Ok(job);
    }
    Err(not_found(format!("Job {job_id} not found")))
}

/// The claims of the request's token, which must be of the job, which must exist or not
/// as said
pub(crate) async fn job_claims(
    device: &Device,
    request: &Request,
    job_id: &str,
    should_job_exist: bool,
) -> Result<Claims, ApiError> {
    let claims = token_claims(device, &bearer_token(request)?)?;
    if job_id != claims.job_id {
        return Err(forbidden(format!("unexpected job id {job_id}")));
    }
    match get_job(device, job_id, &claims.user_id, false).await {
        Ok(_) if !should_job_exist => Err(conflict(format!("job {job_id} already exists"))),
        Ok(_) => Ok(claims),
        Err(ApiError::Status(status, _)) if status == axum::http::StatusCode::UNAUTHORIZED => Err(
            unauthorized(format!("job {job_id} does not exist for current user")),
        ),
        Err(ApiError::Status(status, _)) if status == axum::http::StatusCode::NOT_FOUND => {
            if should_job_exist {
                Err(not_found(format!("job {job_id} does not exist")))
            } else {
                Ok(claims)
            }
        }
        Err(error) => Err(error),
    }
}
