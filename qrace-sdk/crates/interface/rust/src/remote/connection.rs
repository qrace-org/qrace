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

//! The requests to a server and to the backends it names, over HTTP.

use std::fmt;
use std::time::Duration;

use qrace_control::{Error, ErrorKind, Result};
use serde::Serialize;
use serde::de::DeserializeOwned;
use ureq::http::{Request, Response, StatusCode};
use ureq::tls::{RootCerts, TlsConfig};
use ureq::{Agent, AsSendBody, Body};

use crate::remote::key::{ClientKey, Question};
use crate::remote::messages::{Fault, JobFile, Refusal};

const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
/// How long the backend may take over a job, and what it measured to download.
const TRANSFER_TIMEOUT: Duration = Duration::from_secs(300);
/// The points of some 40 million shots as JSON: an answer without an end would fill the memory.
const MAX_ANSWER_BYTES: u64 = 2 << 30;

/// A server, what proves who asks it, and the connections that are open.
#[derive(Clone)]
pub(crate) struct Connection {
    url: String,
    account: Account,
    // ureq shares the open connections between the copies of an agent.
    agent: Agent,
}

/// What proves who sends a request.
#[derive(Clone)]
pub(crate) enum Account {
    /// Nothing: the server lets anyone in.
    Anyone,
    /// A token that a frontend gave.
    Token(String),
    /// A key that a backend knows, which signs each request.
    Key(ClientKey),
}

/// Where a backend takes a job, and what proves whose it is.
#[derive(Clone)]
pub(crate) enum JobRoute {
    /// The URL that a frontend named, with the token it gave for this job alone.
    Token { url: String, token: String },
    /// A path of the server itself, asked with the account.
    Account { path: String },
}

/// What a request carries.
struct Content {
    content_type: String,
    body: String,
    timeout: Duration,
}

type Headers = Vec<(&'static str, String)>;
type Answer = std::result::Result<Response<Body>, ureq::Error>;

// Written by hand so that no token is ever printed.
impl fmt::Debug for Connection {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Connection({})", self.url)
    }
}

// Written by hand so that no token is ever printed.
impl fmt::Debug for JobRoute {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Token { url, .. } => write!(formatter, "JobRoute({url})"),
            Self::Account { path } => write!(formatter, "JobRoute({path})"),
        }
    }
}

impl Connection {
    pub(crate) fn new(url: &str, account: Account) -> Result<Self> {
        let url = url.trim_end_matches('/');
        if !url.starts_with("http://") && !url.starts_with("https://") {
            let message = format!("the URL '{url}' starts with neither http:// nor https://");
            return Err(Error::new(ErrorKind::InvalidInput, message));
        }
        Ok(Self {
            url: url.to_owned(),
            account,
            agent: get_agent(),
        })
    }

    pub(crate) fn url(&self) -> &str {
        &self.url
    }

    pub(crate) fn account(&self) -> &Account {
        &self.account
    }

    /// The same server, asked by another account.
    pub(crate) fn with_account(&self, account: Account) -> Self {
        Self {
            account,
            ..self.clone()
        }
    }

    /// Whether the server is a backend itself, rather than a frontend that knows some.
    pub(crate) fn is_to_backend(&self) -> bool {
        matches!(self.account, Account::Key(_))
    }

    /// Gets what the server has at a path. `action` starts the message of an error.
    pub(crate) fn get<T: DeserializeOwned>(&self, path: &str, action: &str) -> Result<T> {
        let mut response = self.ask("GET", path, None, action)?;
        let body = response.body_mut().with_config().limit(MAX_ANSWER_BYTES);
        body.read_json().map_err(|error| get_failure(error, action))
    }

    /// Gets a file that the server has at a path.
    pub(crate) fn get_file(&self, path: &str, action: &str) -> Result<Vec<u8>> {
        let response = self.ask("GET", path, None, action)?;
        read_file(response, action)
    }

    /// Gets a file that a backend has at an address, which a job's own token opens.
    pub(crate) fn get_file_at(&self, address: &str, token: &str, action: &str) -> Result<Vec<u8>> {
        let headers = vec![get_authorization(token)];
        let response = self.send("GET", address, headers, None, action)?;
        read_file(response, action)
    }

    /// Sends a message to a path of the server, and gives what it answers.
    pub(crate) fn post<T: DeserializeOwned>(
        &self,
        path: &str,
        message: &impl Serialize,
        action: &str,
    ) -> Result<T> {
        let content = Content::json(message)?;
        let mut response = self.ask("POST", path, Some(content), action)?;
        let answer = response.body_mut().read_json();
        answer.map_err(|error| get_failure(error, action))
    }

    pub(crate) fn delete(&self, path: &str, action: &str) -> Result<()> {
        self.ask("DELETE", path, None, action)?;
        Ok(())
    }

    /// Uploads a job to the backend that runs it.
    pub(crate) fn upload(&self, route: &JobRoute, file: &JobFile) -> Result<()> {
        let content = Content::form(file)?;
        let action = "the job could not be sent to the backend";
        self.ask_backend(route, "", content, action)
    }

    /// Asks the backend that runs a job to cancel it.
    pub(crate) fn cancel(&self, route: &JobRoute, job_id: &str) -> Result<()> {
        let content = Content::json(&serde_json::json!({}))?;
        let action = "the job could not be cancelled";
        self.ask_backend(route, &format!("/{job_id}/cancel"), content, action)
    }

    /// Sends a request about a job to where its backend takes them, or to a path below that.
    fn ask_backend(
        &self,
        route: &JobRoute,
        path: &str,
        content: Content,
        action: &str,
    ) -> Result<()> {
        match route {
            JobRoute::Token { url, token } => {
                let address = format!("{url}{path}");
                let headers = vec![get_authorization(token)];
                self.send("POST", &address, headers, Some(content), action)?;
            }
            JobRoute::Account { path: root } => {
                self.ask("POST", &format!("{root}{path}"), Some(content), action)?;
            }
        }
        Ok(())
    }

    /// Sends a request to a path of the server, with what proves who sends it.
    fn ask(
        &self,
        method: &'static str,
        path: &str,
        content: Option<Content>,
        action: &str,
    ) -> Result<Response<Body>> {
        let headers = self.get_headers(method, path, content.as_ref())?;
        self.send(method, &self.get_address(path), headers, content, action)
    }

    /// The headers that prove who sends a request.
    fn get_headers(
        &self,
        method: &'static str,
        path: &str,
        content: Option<&Content>,
    ) -> Result<Headers> {
        match &self.account {
            Account::Anyone => Ok(Vec::new()),
            Account::Token(token) => Ok(vec![get_authorization(token)]),
            Account::Key(key) => {
                let body = content.map_or("", |content| &content.body).as_bytes();
                key.get_headers(&Question { method, path, body })
            }
        }
    }

    /// Sends a request, and gives the answer if the server did as it was asked.
    fn send(
        &self,
        method: &str,
        address: &str,
        headers: Headers,
        content: Option<Content>,
        action: &str,
    ) -> Result<Response<Body>> {
        let mut request = Request::builder().method(method).uri(address);
        for (name, value) in headers {
            request = request.header(name, value);
        }
        let answer = match content {
            Some(content) => {
                let request = request.header("Content-Type", content.content_type);
                self.run(request.body(content.body), content.timeout)
            }
            None => self.run(request.body(()), REQUEST_TIMEOUT),
        };
        check_answer(answer, action)
    }

    /// Sends a request. The server has until `timeout` to begin its answer, and longer to end it.
    // `impl AsSendBody` is whatever ureq can send: here a text, or `()` for nothing.
    fn run(
        &self,
        request: ureq::http::Result<Request<impl AsSendBody>>,
        timeout: Duration,
    ) -> Answer {
        let request = self.agent.configure_request(request?);
        let request = request
            .timeout_recv_response(Some(timeout))
            .timeout_global(Some(TRANSFER_TIMEOUT));
        self.agent.run(request.build())
    }

    fn get_address(&self, path: &str) -> String {
        format!("{}{path}", self.url)
    }
}

impl Content {
    fn json(message: &impl Serialize) -> Result<Self> {
        Ok(Self {
            content_type: "application/json".to_owned(),
            body: get_json(message)?,
            timeout: REQUEST_TIMEOUT,
        })
    }

    /// The form that uploads the file of a job.
    fn form(file: &JobFile) -> Result<Self> {
        let content = get_json(file)?;
        // JSON on one line cannot hold the line that ends a part, whatever the circuits have.
        let boundary = format!("qrace-{}", file.job_id);
        let body = format!(
            "--{boundary}\r\n\
             Content-Disposition: form-data; name=\"upload_file\"; filename=\"{}.json\"\r\n\
             Content-Type: application/json\r\n\r\n\
             {content}\r\n--{boundary}--\r\n",
            file.job_id
        );
        Ok(Self {
            content_type: format!("multipart/form-data; boundary={boundary}"),
            body,
            timeout: TRANSFER_TIMEOUT,
        })
    }
}

fn get_json(message: &impl Serialize) -> Result<String> {
    serde_json::to_string(message)
        .map_err(|error| Error::new(ErrorKind::InvalidInput, error.to_string()))
}

fn get_agent() -> Agent {
    let tls = TlsConfig::builder()
        .root_certs(RootCerts::PlatformVerifier)
        .build();
    let config = Agent::config_builder()
        .timeout_connect(Some(REQUEST_TIMEOUT))
        // Another address would be sent what proves who asks, and could use it.
        .max_redirects(0)
        // A refusal is an answer to read, since the server says in it what is wrong.
        .http_status_as_error(false)
        .tls_config(tls)
        .user_agent(concat!("qrace/", env!("CARGO_PKG_VERSION")))
        .build();
    Agent::new_with_config(config)
}

fn get_authorization(token: &str) -> (&'static str, String) {
    ("Authorization", format!("Bearer {token}"))
}

fn read_file(mut response: Response<Body>, action: &str) -> Result<Vec<u8>> {
    let body = response.body_mut().with_config().limit(MAX_ANSWER_BYTES);
    body.read_to_vec()
        .map_err(|error| get_failure(error, action))
}

/// The answer to a request that the server did as it was asked.
fn check_answer(answer: Answer, action: &str) -> Result<Response<Body>> {
    let mut response = answer.map_err(|error| get_failure(error, action))?;
    let status = response.status();
    if status.is_success() {
        return Ok(response);
    }
    if status.is_redirection() {
        let reason = get_new_address(&response);
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!("{action}: {reason}"),
        ));
    }
    let text = response.body_mut().read_to_string().unwrap_or_default();
    let reason = get_reason(&text, status);
    let kind = match status.is_client_error() {
        true => ErrorKind::InvalidInput,
        false => ErrorKind::Instrument,
    };
    Err(Error::new(kind, format!("{action}: {reason}")))
}

/// Where a server says that it is now.
fn get_new_address(response: &Response<Body>) -> String {
    let location = response.headers().get("Location");
    let location = location.and_then(|location| location.to_str().ok());
    let address = location.unwrap_or("another address");
    format!("the server sends its callers to {address}, so give the provider the URL it has there")
}

/// What a server says is wrong, from the text of its refusal.
fn get_reason(text: &str, status: StatusCode) -> String {
    let Ok(refusal) = serde_json::from_str::<Refusal>(text) else {
        return format!("the server answered {status}");
    };
    match refusal {
        Refusal::Nested { detail: fault } | Refusal::Flat(fault) => describe_fault(fault),
        Refusal::Other { detail } => detail.to_string(),
    }
}

/// What is wrong, after its place: `circuit 2, line 5, column 3: ...`. What the message says of
/// the place itself is not said twice.
fn describe_fault(fault: Fault) -> String {
    let message = fault.message;
    let mut place = Vec::new();
    if let Some(index) = fault.circuit_index
        && !message.starts_with("circuit ")
    {
        place.push(format!("circuit {index}"));
    }
    if let (Some(line), Some(column)) = (fault.line, fault.column) {
        let position = format!("line {line}, column {column}");
        if !message.contains(&position) {
            place.push(position);
        }
    }
    if place.is_empty() {
        return message;
    }
    format!("{}: {message}", place.join(", "))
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
