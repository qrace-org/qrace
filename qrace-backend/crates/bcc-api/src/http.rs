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

//! A request as the Python backend's framework sees it, and the answers it gives

use axum::body::{Body, Bytes};
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode};
use axum::response::Response;
use bcc_config::pyjson::{to_model_json, to_response};
use bcc_db::{DbError, JobError};
use bcc_mss::MssError;
use serde::Serialize;

use crate::checker::CircuitRefusal;
use crate::json::Json;
use crate::validate::Detail;

pub(crate) struct Request {
    pub method: Method,
    /// the path with its escapes decoded
    pub path: String,
    /// the query as sent
    pub query: String,
    pub headers: HeaderMap,
    pub body: Bytes,
}

/// A byte of a header is a character of latin-1
fn latin1(value: &HeaderValue) -> String {
    value.as_bytes().iter().map(|byte| *byte as char).collect()
}

fn unquote_plus(text: &str) -> String {
    percent_decode(&text.replace('+', " "))
}

/// The text with its `%xx` escapes decoded, what is not UTF-8 replaced
pub(crate) fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let escaped = bytes
            .get(at + 1..at + 3)
            .filter(|hex| bytes[at] == b'%' && hex.iter().all(u8::is_ascii_hexdigit))
            .and_then(|hex| std::str::from_utf8(hex).ok())
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        match escaped {
            Some(byte) => {
                decoded.push(byte);
                at += 3;
            }
            None => {
                decoded.push(bytes[at]);
                at += 1;
            }
        }
    }
    String::from_utf8_lossy(&decoded).into_owned()
}

impl Request {
    /// The first of the headers of the name
    pub fn header(&self, name: &str) -> Option<String> {
        self.headers.get(name).map(latin1)
    }

    /// Every value of the query's parameter, in order
    pub fn query_all(&self, name: &str) -> Vec<String> {
        self.query
            .split('&')
            .filter(|pair| !pair.is_empty())
            .filter_map(|pair| {
                let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
                (unquote_plus(key) == name).then(|| unquote_plus(value))
            })
            .collect()
    }

    /// The last value of the query's parameter
    pub fn query_value(&self, name: &str) -> Option<String> {
        self.query_all(name).pop()
    }
}

pub(crate) struct Reply {
    pub status: StatusCode,
    pub headers: Vec<(HeaderName, String)>,
    pub body: Body,
}

impl Reply {
    pub fn new(status: StatusCode, content_type: &str, body: impl Into<Body>) -> Self {
        Self {
            status,
            headers: vec![(
                HeaderName::from_static("content-type"),
                content_type.to_owned(),
            )],
            body: body.into(),
        }
    }

    pub fn empty(status: StatusCode) -> Self {
        Self {
            status,
            headers: Vec::new(),
            body: Body::empty(),
        }
    }

    pub fn text(status: StatusCode, text: impl Into<String>) -> Self {
        Self::new(status, "text/plain; charset=utf-8", text.into())
    }

    pub fn json(status: StatusCode, json: String) -> Self {
        Self::new(status, "application/json", json)
    }

    pub fn header(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.headers
            .push((HeaderName::from_static(name), value.into()));
        self
    }

    pub fn into_response(self) -> Response {
        let mut response = Response::new(self.body);
        *response.status_mut() = self.status;
        for (name, value) in self.headers {
            let bytes: Vec<u8> = value.chars().map(|c| c as u8).collect();
            if let Ok(value) = HeaderValue::from_bytes(&bytes) {
                response.headers_mut().append(name, value);
            }
        }
        response
    }
}

/// A 200 of the value, written as FastAPI writes the value of a route that declares its
/// type
pub(crate) fn model<T: Serialize + ?Sized>(value: &T) -> Result<Reply, ApiError> {
    Ok(Reply::json(StatusCode::OK, to_model_json(value)?))
}

/// A 200 of the value, written as FastAPI writes the value of a route that declares no
/// type
pub(crate) fn plain<T: Serialize + ?Sized>(value: &T) -> Result<Reply, ApiError> {
    Ok(Reply::json(StatusCode::OK, to_response(value)?))
}

/// What a route answers instead of its value
#[derive(Debug)]
pub(crate) enum ApiError {
    /// the status, with the message as the body's detail
    Status(StatusCode, String),
    Validation(Vec<Detail>),
    Circuit {
        message: String,
        circuit_index: usize,
        line: Option<u64>,
        column: Option<u64>,
    },
    /// a server error the Python backend expects, whose message it keeps to itself
    Unexpected(String),
    /// one it does not expect, which it answers without its middleware
    Internal(String),
}

macro_rules! status_error {
    ($($name:ident => $status:ident),*) => {
        $(pub(crate) fn $name(message: impl Into<String>) -> ApiError {
            ApiError::Status(StatusCode::$status, message.into())
        })*
    };
}

status_error!(
    bad_request => BAD_REQUEST,
    unauthorized => UNAUTHORIZED,
    forbidden => FORBIDDEN,
    not_found => NOT_FOUND,
    conflict => CONFLICT,
    unprocessable => UNPROCESSABLE_ENTITY
);

#[derive(Serialize)]
struct Failure<T> {
    detail: T,
}

#[derive(Serialize)]
struct CircuitDetail<'a> {
    message: &'a str,
    circuit_index: usize,
    line: Option<u64>,
    column: Option<u64>,
}

fn failure<T: Serialize>(status: StatusCode, detail: T) -> Reply {
    match to_response(&Failure { detail }) {
        Ok(json) => Reply::json(status, json),
        Err(error) => ApiError::Internal(error.to_string()).into_reply(),
    }
}

impl ApiError {
    pub fn into_reply(self) -> Reply {
        match self {
            Self::Status(status, message) => {
                tracing::error!("{message}");
                failure(status, message)
            }
            Self::Validation(details) => {
                let details: Vec<Json> = details.iter().map(Detail::to_json).collect();
                // json.dumps writes no number that is not finite
                if details.iter().any(Json::has_non_finite) {
                    return Self::Unexpected("Out of range float values".to_owned()).into_reply();
                }
                failure(StatusCode::UNPROCESSABLE_ENTITY, details)
            }
            Self::Circuit {
                message,
                circuit_index,
                line,
                column,
            } => failure(
                StatusCode::UNPROCESSABLE_ENTITY,
                CircuitDetail {
                    message: &message,
                    circuit_index,
                    line,
                    column,
                },
            ),
            Self::Unexpected(message) => {
                tracing::error!("{message}");
                failure(StatusCode::INTERNAL_SERVER_ERROR, "Unexpected server error")
            }
            Self::Internal(message) => {
                tracing::error!("{message}");
                Reply::text(StatusCode::INTERNAL_SERVER_ERROR, "Internal Server Error")
            }
        }
    }
}

impl From<DbError> for ApiError {
    fn from(error: DbError) -> Self {
        Self::Internal(error.to_string())
    }
}

impl From<serde_json::Error> for ApiError {
    fn from(error: serde_json::Error) -> Self {
        Self::Unexpected(error.to_string())
    }
}

impl From<std::io::Error> for ApiError {
    fn from(error: std::io::Error) -> Self {
        Self::Internal(error.to_string())
    }
}

impl From<JobError> for ApiError {
    fn from(error: JobError) -> Self {
        let message = error.to_string();
        match error {
            JobError::Exists(_) => conflict(message),
            JobError::NotFound(_) => not_found(message),
            JobError::AlreadyEnded(..) => Self::Status(StatusCode::NOT_ACCEPTABLE, message),
            JobError::Json(_) => Self::Unexpected(message),
            JobError::Db(_) => Self::Internal(message),
        }
    }
}

impl From<MssError> for ApiError {
    fn from(error: MssError) -> Self {
        let message = error.to_string();
        match error {
            MssError::Rejected(_) => Self::Status(StatusCode::BAD_GATEWAY, message),
            MssError::Timeout(_) => Self::Status(StatusCode::GATEWAY_TIMEOUT, message),
        }
    }
}

impl From<CircuitRefusal> for ApiError {
    fn from(refusal: CircuitRefusal) -> Self {
        match refusal {
            CircuitRefusal::InvalidCircuit {
                message,
                circuit_index,
                line,
                column,
            } => Self::Circuit {
                message,
                circuit_index,
                line,
                column,
            },
            CircuitRefusal::Unauthorized(message) => forbidden(message),
            CircuitRefusal::InvalidRequest(message) => bad_request(message),
            CircuitRefusal::Internal(message) => Self::Unexpected(message),
        }
    }
}

#[cfg(test)]
mod tests {
    use bcc_db::JobStatus;

    use super::*;

    /// tests/api/test_app.py's `test_errors_map_to_their_status_codes`
    #[test]
    fn errors_map_to_their_status_codes() {
        let message = String::new;
        let cases: Vec<(ApiError, u16)> = vec![
            (unauthorized(message()), 401),
            (forbidden(message()), 403),
            (not_found(message()), 404),
            (JobError::NotFound(message()).into(), 404),
            (
                JobError::AlreadyEnded(message(), JobStatus::Cancelled).into(),
                406,
            ),
            (conflict(message()), 409),
            (JobError::Exists(message()).into(), 409),
            (bad_request(message()), 400),
            (unprocessable(message()), 422),
            (ApiError::Unexpected(message()), 500),
            (ApiError::Internal(message()), 500),
            (MssError::Rejected(message()).into(), 502),
            (MssError::Timeout(message()).into(), 504),
        ];

        for (error, status) in cases {
            assert_eq!(error.into_reply().status.as_u16(), status);
        }
    }
}
