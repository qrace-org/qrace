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

//! What a request gets that cannot be answered.

use std::time::Duration;

use axum::Json;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use qrace_cloud_accounts::AccountError;
use qrace_cloud_db::DbError;
use serde::Serialize;
use utoipa::ToSchema;

/// Why a request was not answered.
#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("there is no {0}")]
    NotFound(&'static str),
    /// It does not say who it is from, or what it shows is of no use, or no longer.
    #[error("sign in, or show a token that has not ended")]
    Unknown,
    /// The one who asks may not do it.
    #[error("{0}")]
    Forbidden(String),
    /// It cannot be done as things are.
    #[error("{0}")]
    Conflict(String),
    /// What it asks for makes no sense.
    #[error("{0}")]
    Invalid(String),
    /// Its body could not be read.
    #[error("{1}")]
    Rejected(StatusCode, String),
    /// A server that the cloud needs did not do its part.
    #[error("{0}")]
    BadGateway(String),
    #[error("too many requests")]
    TooMany(Duration),
    /// A fault of the cloud, which is logged and not told.
    #[error(transparent)]
    Internal(#[from] DbError),
}

/// The body of every answer that is an error.
#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorBody {
    /// What is wrong, for a person to read.
    pub detail: String,
}

impl From<AccountError> for ApiError {
    fn from(error: AccountError) -> Self {
        match error {
            AccountError::NotFound(what) => Self::NotFound(what),
            AccountError::Refused(reason) => Self::Forbidden(reason),
            AccountError::Conflict(reason) => Self::Conflict(reason),
            AccountError::Provider { provider, reason } => {
                // The reason is for the operator, who can do something about it.
                tracing::error!("signing in with {provider} failed: {reason}");
                Self::BadGateway(format!(
                    "signing in with {provider} does not work now: try again later"
                ))
            }
            AccountError::Database(error) => Self::Internal(error),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = match self {
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::Unknown => StatusCode::UNAUTHORIZED,
            Self::Forbidden(_) => StatusCode::FORBIDDEN,
            Self::Conflict(_) => StatusCode::CONFLICT,
            Self::Invalid(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::Rejected(status, _) => status,
            Self::BadGateway(_) => StatusCode::BAD_GATEWAY,
            Self::TooMany(_) => StatusCode::TOO_MANY_REQUESTS,
            Self::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        let detail = if let Self::Internal(error) = &self {
            tracing::error!("{error}");
            "the cloud has a fault, which its operator can read in its log".to_owned()
        } else {
            self.to_string()
        };
        let mut response = (status, Json(ErrorBody { detail })).into_response();
        if let Self::TooMany(wait) = self {
            response
                .headers_mut()
                .insert(header::RETRY_AFTER, HeaderValue::from(wait.as_secs() + 1));
        }
        response
    }
}
