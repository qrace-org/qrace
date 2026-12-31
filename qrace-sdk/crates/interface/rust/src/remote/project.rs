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

//! Projects, which have the time that jobs take, and requests for more of it.

use std::time::SystemTime;

use qrace_control::{Error, ErrorKind, Result};
use serde::{Deserialize, Serialize};

use crate::remote::time::read_time;

/// A group of users with time on the backends of a cloud.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub description: String,
    /// Whether it is the one that a user has to themselves.
    pub is_personal: bool,
    /// Whether it may run jobs.
    pub is_active: bool,
    /// Whether its jobs may have pulses of their own.
    pub is_pulse_allowed: bool,
    /// The seconds left on the backends, which its last job may have made negative.
    pub qpu_seconds: f64,
}

/// What a user asked a cloud for, and what became of it.
#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub id: String,
    /// What it asks for, as the cloud names it: `time`, `new-project`, `pulses` or `membership`.
    pub kind: String,
    /// The name of the project it is about.
    pub project_name: String,
    /// The seconds that it asks for, or 0 if it is for something else.
    pub qpu_seconds: f64,
    /// Why, as its user said.
    pub reason: String,
    pub status: RequestStatus,
    /// What the one who decided had to say, or empty text.
    pub answer: String,
    /// The seconds that it was granted, or 0.
    pub granted_qpu_seconds: f64,
    pub created_at: SystemTime,
}

/// Where a request is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RequestStatus {
    /// Nobody has decided on it yet.
    Pending,
    Granted,
    Declined,
    /// The one who asked took it back.
    Withdrawn,
}

/// A request, as a cloud writes it.
#[derive(Debug, Deserialize)]
pub(crate) struct RequestMessage {
    id: String,
    wish: Wish,
    project_name: String,
    reason: String,
    status: RequestStatus,
    answer: Option<String>,
    granted_qpu_seconds: Option<f64>,
    #[serde(deserialize_with = "read_time")]
    created_at: SystemTime,
}

#[derive(Debug, Deserialize)]
struct Wish {
    kind: String,
    qpu_seconds: Option<f64>,
}

/// What is sent to ask for time.
#[derive(Debug, Serialize)]
pub(crate) struct NewTimeRequest<'a> {
    wish: TimeWish<'a>,
    reason: &'a str,
}

#[derive(Debug, Serialize)]
struct TimeWish<'a> {
    kind: &'static str,
    project_id: &'a str,
    qpu_seconds: f64,
}

impl From<RequestMessage> for Request {
    fn from(message: RequestMessage) -> Self {
        Self {
            id: message.id,
            kind: message.wish.kind,
            project_name: message.project_name,
            qpu_seconds: message.wish.qpu_seconds.unwrap_or_default(),
            reason: message.reason,
            status: message.status,
            answer: message.answer.unwrap_or_default(),
            granted_qpu_seconds: message.granted_qpu_seconds.unwrap_or_default(),
            created_at: message.created_at,
        }
    }
}

impl<'a> NewTimeRequest<'a> {
    /// Refuses a time that is no number.
    pub(crate) fn new(project_id: &'a str, qpu_seconds: f64, reason: &'a str) -> Result<Self> {
        // JSON has no number for what is not finite.
        if !qpu_seconds.is_finite() {
            let message = format!("a time is a number of seconds, and not {qpu_seconds}");
            return Err(Error::new(ErrorKind::InvalidInput, message));
        }
        let wish = TimeWish {
            kind: "time",
            project_id,
            qpu_seconds,
        };
        Ok(Self { wish, reason })
    }
}
