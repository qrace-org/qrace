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

use bcc_access::signatures::{self, SignatureError, SignedRequest};
use bcc_access::{Claims, tokens, users};
use bcc_devices::switch;
use bcc_jobs::Job;

use crate::http::device::Device;
use crate::http::reply::{ApiError, conflict, forbidden, not_found, unauthorized};
use crate::http::request::Request;

/// What a request that nobody is shown to have sent is answered
const UNAUTHENTICATED: &str = "user not authenticated";

/// The MSS user that signed the request, whose nonce this claims
pub(crate) async fn verify_mss_user(
    device: &Device,
    request: &Request,
) -> Result<String, ApiError> {
    let refused = || unauthorized(UNAUTHENTICATED);
    let header = |name: &str| request.header(name).ok_or_else(refused);
    let user_id = header("x-mss-user-id")?;
    let signed = SignedRequest {
        user_id: &user_id,
        nonce: &header("x-mss-request-id")?,
        timestamp: &header("x-mss-timestamp")?,
        signature: &header("x-mss-signature")?,
        is_admin: &request.header("x-mss-is-admin").unwrap_or_default(),
        method: request.method.as_str(),
        path: request.path.split(['?', '#']).next().unwrap_or_default(),
    };
    let key = &device.mss_public_key;
    let ttl = device.settings.mss_nonce_ttl;
    match signatures::verify(&device.db, device.name(), key, ttl, &signed).await {
        Ok(()) => Ok(user_id),
        Err(SignatureError::Refused) => Err(refused()),
        Err(SignatureError::Db(error)) => Err(error.into()),
    }
}

/// Whether MSS's header calls the user an admin, which the signature does not have to back
pub(crate) fn is_mss_admin(request: &Request) -> bool {
    request
        .header("x-mss-is-admin")
        .is_some_and(|flag| flag.trim().to_lowercase() == "true")
}

/// The MSS user that signed the request as an admin of MSS
pub(crate) async fn verify_mss_admin(
    device: &Device,
    request: &Request,
) -> Result<String, ApiError> {
    let user_id = verify_mss_user(device, request).await?;
    if !is_mss_admin(request) {
        return Err(forbidden("Forbidden"));
    }
    Ok(user_id)
}

/// Refuses a request to a device that is switched off
pub(crate) async fn check_online(device: &Device) -> Result<(), ApiError> {
    if switch::is_off(&device.db, device.name()).await? {
        return Err(ApiError::Status(
            axum::http::StatusCode::SERVICE_UNAVAILABLE,
            format!("{} is offline", device.name()),
        ));
    }
    Ok(())
}

/// The job's token that the request's `authorization` header carries
pub(crate) fn read_bearer_token(request: &Request) -> Result<String, ApiError> {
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

/// What the job's token says, refused if it does not hold
pub(crate) fn decode_token_claims(device: &Device, token: &str) -> Result<Claims, ApiError> {
    tokens::decode(token, device.settings.jwt_secret.expose())
        .map_err(|error| unauthorized(error.to_string()))
}

/// The job of the id, if the user owns it or is an admin
pub(crate) async fn get_accessible_job(
    device: &Device,
    job_id: &str,
    user_id: &str,
    is_mss_admin: bool,
) -> Result<Job, ApiError> {
    let user = users::get(&device.db, user_id).await?;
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
pub(crate) async fn verify_job_claims(
    device: &Device,
    request: &Request,
    job_id: &str,
    should_job_exist: bool,
) -> Result<Claims, ApiError> {
    let claims = decode_token_claims(device, &read_bearer_token(request)?)?;
    if job_id != claims.job_id {
        return Err(forbidden(format!("unexpected job id {job_id}")));
    }
    match get_accessible_job(device, job_id, &claims.user_id, false).await {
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
