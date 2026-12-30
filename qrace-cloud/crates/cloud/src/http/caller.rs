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

//! Who sends a request.

use std::sync::Arc;

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::{HeaderMap, Method, header};
use qrace_cloud_accounts::User;

use super::Shared;
use super::cookies::{SESSION, find_cookie};
use crate::error::ApiError;

const SAFE_METHODS: [Method; 3] = [Method::GET, Method::HEAD, Method::OPTIONS];

/// A user, in their browser or by a program with any of their tokens.
#[derive(Debug, Clone)]
pub struct SignedIn {
    pub user: User,
    /// The project that their token is for, if it is for one.
    pub project_id: Option<String>,
    /// Whether they are in a browser that is signed in.
    pub is_browser: bool,
}

/// A user, in their browser or by a program with a token that is for no project.
#[derive(Debug, Clone)]
pub struct Caller {
    pub user: User,
    /// Whether they are in a browser that is signed in.
    pub is_browser: bool,
}

/// A user who may do everything.
#[derive(Debug, Clone)]
pub struct Admin(pub User);

/// A user in their browser.
#[derive(Debug, Clone)]
pub struct Browser(pub User);

impl FromRequestParts<Arc<Shared>> for SignedIn {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, shared: &Arc<Shared>) -> Result<Self, ApiError> {
        if let Some(secret) = find_token(&parts.headers) {
            let owner = shared
                .tokens
                .find_owner(secret)
                .await?
                .ok_or(ApiError::Unknown)?;
            return Ok(Self {
                user: owner.user,
                project_id: owner.project_id,
                is_browser: false,
            });
        }
        let secret =
            find_cookie(&parts.headers, &shared.cookies.name(SESSION)).ok_or(ApiError::Unknown)?;
        check_origin(parts, shared)?;
        let user = shared
            .sessions
            .find_user(&secret)
            .await?
            .ok_or(ApiError::Unknown)?;
        Ok(Self {
            user,
            project_id: None,
            is_browser: true,
        })
    }
}

impl FromRequestParts<Arc<Shared>> for Caller {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, shared: &Arc<Shared>) -> Result<Self, ApiError> {
        let signed_in = SignedIn::from_request_parts(parts, shared).await?;
        if signed_in.project_id.is_some() {
            let message =
                "this token is for the jobs of a project: ask with one that is for no project";
            return Err(ApiError::Forbidden(message.to_owned()));
        }
        Ok(Self {
            user: signed_in.user,
            is_browser: signed_in.is_browser,
        })
    }
}

impl FromRequestParts<Arc<Shared>> for Admin {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, shared: &Arc<Shared>) -> Result<Self, ApiError> {
        let caller = Caller::from_request_parts(parts, shared).await?;
        if !caller.user.is_admin {
            return Err(ApiError::Forbidden(
                "only an administrator may do that".to_owned(),
            ));
        }
        Ok(Self(caller.user))
    }
}

impl FromRequestParts<Arc<Shared>> for Browser {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, shared: &Arc<Shared>) -> Result<Self, ApiError> {
        let caller = Caller::from_request_parts(parts, shared).await?;
        if !caller.is_browser {
            return Err(ApiError::Forbidden(
                "a token may not do that: sign in with a browser".to_owned(),
            ));
        }
        Ok(Self(caller.user))
    }
}

/// The token that a program shows.
pub fn find_token(headers: &HeaderMap) -> Option<&str> {
    let value = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    let (scheme, token) = value.split_once(' ')?;
    scheme.eq_ignore_ascii_case("bearer").then(|| token.trim())
}

/// Refuses a change that a page of another site has the browser ask for, which sends the cookie along.
fn check_origin(parts: &Parts, shared: &Shared) -> Result<(), ApiError> {
    if SAFE_METHODS.contains(&parts.method) {
        return Ok(());
    }
    let own = shared.config.server.url.origin().ascii_serialization();
    match parts.headers.get(header::ORIGIN) {
        Some(origin) if origin.as_bytes() == own.as_bytes() => Ok(()),
        _ => Err(ApiError::Forbidden(format!(
            "a browser may ask for a change from {own} only"
        ))),
    }
}
