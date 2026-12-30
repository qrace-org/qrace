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

//! Signing in and out.

use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{AppendHeaders, IntoResponse, Redirect};
use chrono::TimeDelta;
use qrace_cloud_accounts::login::Return;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use super::Shared;
use super::caller::Browser;
use super::cookies::{LOGIN, SESSION, find_cookie};
use crate::error::{ApiError, ErrorBody};

/// How long a browser keeps the state of a login. The cloud decides whether it is still good.
const LOGIN_LIFETIME: TimeDelta = TimeDelta::minutes(15);

/// The longest address that a login may lead to. The cloud keeps it for whoever asks, signed in or not.
const MAX_ADDRESS_LENGTH: usize = 2000;

/// A way to sign in.
#[derive(Debug, Serialize, ToSchema)]
pub struct Provider {
    /// Its name in the address `/auth/{provider}/login`.
    name: String,
    /// What people know it as.
    title: String,
}

/// What a login is begun with.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct LoginQuery {
    /// The address on this cloud to go to in the end, from its first `/`.
    #[serde(default = "get_home")]
    #[param(default = "/")]
    return_to: String,
}

/// What a provider sends a browser back with.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct CallbackQuery {
    code: Option<String>,
    state: Option<String>,
    /// Why the provider did not sign them in.
    error: Option<String>,
}

/// Lists the ways to sign in.
#[utoipa::path(get, path = "/auth/providers", tag = "auth", responses((status = 200, body = Vec<Provider>)))]
pub async fn list_providers(State(shared): State<Arc<Shared>>) -> Json<Vec<Provider>> {
    let providers = shared.logins.list();
    Json(
        providers
            .map(|(name, title)| Provider {
                name: name.to_owned(),
                title: title.to_owned(),
            })
            .collect(),
    )
}

/// Sends a browser to a provider, to sign in.
#[utoipa::path(
    get,
    path = "/auth/{provider}/login",
    tag = "auth",
    params(("provider" = String, Path), LoginQuery),
    responses(
        (status = 303, description = "To the provider"),
        (status = 404, body = ErrorBody),
        (status = 502, body = ErrorBody),
    )
)]
pub async fn begin_login(
    State(shared): State<Arc<Shared>>,
    Path(provider): Path<String>,
    Query(query): Query<LoginQuery>,
) -> Result<impl IntoResponse, ApiError> {
    check_own_address(&shared, &query.return_to)?;
    let beginning = shared.logins.begin(&provider, &query.return_to).await?;
    let cookie = shared.cookies.set(LOGIN, &beginning.state, LOGIN_LIFETIME);
    Ok((
        [(header::SET_COOKIE, cookie)],
        Redirect::to(beginning.url.as_str()),
    ))
}

/// Takes a browser back from a provider, and signs it in.
#[utoipa::path(
    get,
    path = "/auth/{provider}/callback",
    tag = "auth",
    params(("provider" = String, Path), CallbackQuery),
    responses(
        (status = 303, description = "To where the login was to lead"),
        (status = 403, body = ErrorBody),
        (status = 502, body = ErrorBody),
    )
)]
pub async fn finish_login(
    State(shared): State<Arc<Shared>>,
    Path(provider): Path<String>,
    Query(query): Query<CallbackQuery>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, ApiError> {
    let kept_state = find_cookie(&headers, &shared.cookies.name(LOGIN)).unwrap_or_default();
    let (Some(code), Some(state)) = (&query.code, &query.state) else {
        let reason = query.error.as_deref().unwrap_or("it gave no code");
        return Err(ApiError::Forbidden(format!(
            "you are not signed in: {reason}"
        )));
    };
    let back = Return {
        code,
        state,
        kept_state: &kept_state,
    };
    let (user, return_to) = shared.logins.finish(&provider, &back).await?;
    let accounts = &shared.config.accounts;
    if accounts
        .admins
        .iter()
        .any(|email| email.trim().eq_ignore_ascii_case(&user.email))
    {
        shared
            .users
            .make_admins(std::slice::from_ref(&user.email))
            .await?;
    }
    shared
        .projects
        .ensure_personal(&user, accounts.qpu_seconds)
        .await?;
    let secret = shared.sessions.begin(&user).await?;
    let lifetime = TimeDelta::hours(accounts.session_hours.into());
    let cookies = AppendHeaders([
        (
            header::SET_COOKIE,
            shared.cookies.set(SESSION, &secret, lifetime),
        ),
        (header::SET_COOKIE, shared.cookies.remove(LOGIN)),
    ]);
    Ok((cookies, Redirect::to(&return_to)))
}

/// Signs a browser out.
#[utoipa::path(
    post,
    path = "/auth/logout",
    tag = "auth",
    responses((status = 204, description = "Signed out"), (status = 401, body = ErrorBody))
)]
pub async fn log_out(
    State(shared): State<Arc<Shared>>,
    _: Browser,
    headers: HeaderMap,
) -> Result<impl IntoResponse, ApiError> {
    if let Some(secret) = find_cookie(&headers, &shared.cookies.name(SESSION)) {
        shared.sessions.end(&secret).await?;
    }
    Ok((
        StatusCode::NO_CONTENT,
        [(header::SET_COOKIE, shared.cookies.remove(SESSION))],
    ))
}

/// Refuses an address of another site, to which a link could otherwise lead people by way of this cloud.
fn check_own_address(shared: &Shared, address: &str) -> Result<(), ApiError> {
    let own = &shared.config.server.url;
    // As a browser reads it, to which `//host` and `/\host` are other sites.
    let is_own = address.len() <= MAX_ADDRESS_LENGTH
        && address.starts_with('/')
        && own
            .join(address)
            .is_ok_and(|url| url.origin() == own.origin());
    if is_own {
        Ok(())
    } else {
        Err(ApiError::Invalid(
            "return_to is a short address on this cloud, as /jobs".to_owned(),
        ))
    }
}

/// Where a login leads if it names no page.
fn get_home() -> String {
    "/".to_owned()
}
