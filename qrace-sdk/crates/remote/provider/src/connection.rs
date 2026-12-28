// This code is part of alqontrol.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! The requests to a server and to the backends it names, over HTTP.

use std::fmt;
use std::time::Duration;

use rfqontrol_error::{Error, ErrorKind, Result};
use serde::Serialize;
use serde::de::DeserializeOwned;
use ureq::http::{Response, StatusCode};
use ureq::tls::{RootCerts, TlsConfig};
use ureq::{Agent, Body};

use crate::messages::{JobFile, Refusal};

const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
/// How long a job may take to upload, and what it measured to download.
const TRANSFER_TIMEOUT: Duration = Duration::from_secs(300);
/// More than the largest job measures: 20 circuits of a million shots.
const MAX_ANSWER_BYTES: u64 = 1 << 30;

/// A server, the token of an account on it, and the connections that are open.
#[derive(Clone)]
pub(crate) struct Connection {
    url: String,
    token: Option<String>,
    // ureq shares the open connections between the copies of an agent.
    agent: Agent,
}

// Written by hand so that the token is never printed.
impl fmt::Debug for Connection {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Connection({})", self.url)
    }
}

impl Connection {
    pub(crate) fn new(url: &str, token: Option<&str>) -> Result<Self> {
        let url = url.trim_end_matches('/');
        if !url.starts_with("http://") && !url.starts_with("https://") {
            let message = format!("the URL '{url}' starts with neither http:// nor https://");
            return Err(Error::new(ErrorKind::InvalidInput, message));
        }
        Ok(Self {
            url: url.to_owned(),
            token: token.map(str::to_owned),
            agent: get_agent(),
        })
    }

    pub(crate) fn url(&self) -> &str {
        &self.url
    }

    /// Gets what the server has at a path. `action` starts the message of an error.
    pub(crate) fn get<T: DeserializeOwned>(&self, path: &str, action: &str) -> Result<T> {
        let mut request = self.agent.get(self.get_address(path));
        if let Some(token) = &self.token {
            request = request.header("Authorization", get_authorization(token));
        }
        let request = request.config().timeout_global(Some(TRANSFER_TIMEOUT));
        read_answer(request.build().call(), action)
    }

    /// Sends a message to a path of the server, and gives what it answers.
    pub(crate) fn post<T: DeserializeOwned>(
        &self,
        path: &str,
        message: &impl Serialize,
        action: &str,
    ) -> Result<T> {
        let mut request = self.agent.post(self.get_address(path));
        if let Some(token) = &self.token {
            request = request.header("Authorization", get_authorization(token));
        }
        read_answer(request.send_json(message), action)
    }

    pub(crate) fn delete(&self, path: &str, action: &str) -> Result<()> {
        let mut request = self.agent.delete(self.get_address(path));
        if let Some(token) = &self.token {
            request = request.header("Authorization", get_authorization(token));
        }
        check_answer(request.call(), action)?;
        Ok(())
    }

    /// Uploads a job to the backend that runs it, with the token of that job alone.
    pub(crate) fn upload(&self, url: &str, job_token: &str, file: &JobFile) -> Result<()> {
        let action = "the job could not be sent to the backend";
        let content = serde_json::to_string(file)
            .map_err(|error| Error::new(ErrorKind::InvalidInput, error.to_string()))?;
        // JSON on one line cannot hold the line that ends a part, whatever the circuits have.
        let boundary = format!("alqontrol-{}", file.job_id);
        let form = format!(
            "--{boundary}\r\n\
             Content-Disposition: form-data; name=\"upload_file\"; filename=\"{}.json\"\r\n\
             Content-Type: application/json\r\n\r\n\
             {content}\r\n--{boundary}--\r\n",
            file.job_id
        );
        let request = self
            .agent
            .post(url)
            .header("Authorization", get_authorization(job_token))
            .content_type(format!("multipart/form-data; boundary={boundary}"));
        let request = request.config().timeout_global(Some(TRANSFER_TIMEOUT));
        check_answer(request.build().send(form), action)?;
        Ok(())
    }

    /// Asks the backend that runs a job to cancel it, with the token of that job alone.
    pub(crate) fn cancel(&self, url: &str, job_token: &str) -> Result<()> {
        let request = self
            .agent
            .post(url)
            .header("Authorization", get_authorization(job_token));
        let answer = request.send_json(serde_json::json!({}));
        check_answer(answer, "the job could not be cancelled")?;
        Ok(())
    }

    fn get_address(&self, path: &str) -> String {
        format!("{}{path}", self.url)
    }
}

fn get_agent() -> Agent {
    let tls = TlsConfig::builder()
        .root_certs(RootCerts::PlatformVerifier)
        .build();
    let config = Agent::config_builder()
        .timeout_global(Some(REQUEST_TIMEOUT))
        // A refusal is an answer to read, since the server says in it what is wrong.
        .http_status_as_error(false)
        .tls_config(tls)
        .user_agent(concat!("alqontrol/", env!("CARGO_PKG_VERSION")))
        .build();
    Agent::new_with_config(config)
}

fn get_authorization(token: &str) -> String {
    format!("Bearer {token}")
}

fn read_answer<T: DeserializeOwned>(
    answer: std::result::Result<Response<Body>, ureq::Error>,
    action: &str,
) -> Result<T> {
    let mut response = check_answer(answer, action)?;
    let body = response.body_mut().with_config().limit(MAX_ANSWER_BYTES);
    body.read_json().map_err(|error| get_failure(error, action))
}

/// The answer to a request that the server did as it was asked.
fn check_answer(
    answer: std::result::Result<Response<Body>, ureq::Error>,
    action: &str,
) -> Result<Response<Body>> {
    let mut response = answer.map_err(|error| get_failure(error, action))?;
    let status = response.status();
    if status.is_success() {
        return Ok(response);
    }
    let text = response.body_mut().read_to_string().unwrap_or_default();
    let reason = get_reason(&text, status);
    let kind = match status.is_client_error() {
        true => ErrorKind::InvalidInput,
        false => ErrorKind::Instrument,
    };
    Err(Error::new(kind, format!("{action}: {reason}")))
}

/// What a server says is wrong, from the text of its refusal.
fn get_reason(text: &str, status: StatusCode) -> String {
    let Ok(refusal) = serde_json::from_str::<Refusal>(text) else {
        return format!("the server answered {status}");
    };
    let detail = refusal.detail;
    // A circuit that is refused has more than a message: which circuit it is, and where.
    let message = detail.get("message").unwrap_or(&detail);
    match message.as_str() {
        Some(message) => message.to_owned(),
        None => message.to_string(),
    }
}

fn get_failure(error: ureq::Error, action: &str) -> Error {
    let kind = match &error {
        ureq::Error::Timeout(_) => ErrorKind::Timeout,
        ureq::Error::Json(_) | ureq::Error::BodyExceedsLimit(_) => ErrorKind::Instrument,
        ureq::Error::BadUri(_) | ureq::Error::Http(_) => ErrorKind::InvalidInput,
        _ => ErrorKind::Connection,
    };
    Error::new(kind, format!("{action}: {error}"))
}
