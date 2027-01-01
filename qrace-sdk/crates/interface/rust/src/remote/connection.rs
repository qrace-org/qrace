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

//! The requests to a server, over HTTP.

use std::fmt;
use std::time::Duration;

use qrace_control::{Error, ErrorKind, Result};
use serde::Serialize;
use serde::de::DeserializeOwned;
use ureq::http::{Request, Response, StatusCode};
use ureq::tls::{RootCerts, TlsConfig};
use ureq::{Agent, AsSendBody, Body};

use crate::remote::key::{ClientKey, Question};
use crate::remote::messages::{Fault, JobFile, Page, Refusal};

const UPLOAD: &str = "the job could not be sent to the backend";
/// How long a server may be silent. A long answer may take longer, as long as more of it keeps coming.
const MAX_SILENCE: Duration = Duration::from_secs(30);
/// How long the server may take to check a job that it was sent.
const MAX_CHECK: Duration = Duration::from_secs(300);
/// The points of some 40 million shots as JSON: an answer without an end would fill the memory.
const MAX_ANSWER_BYTES: u64 = 2 << 30;
/// How many of a list a cloud gives at once, at most.
const PAGE_LENGTH: usize = 200;

/// A server, what proves who asks it, and the connections that are open.
#[derive(Clone)]
pub(crate) struct Connection {
    url: String,
    account: Account,
    max_silence: Duration,
    // ureq shares the open connections between the copies of an agent.
    agent: Agent,
}

/// What proves who sends a request.
#[derive(Clone)]
pub(crate) enum Account {
    /// A token that a cloud gave.
    Token(String),
    /// A key that a runner knows, which signs each request.
    Key(ClientKey),
}

/// What a request carries.
struct Content {
    content_type: String,
    body: String,
    /// How long the server may take to answer, if that is longer than it may else be silent.
    max_check: Option<Duration>,
}

type Headers = Vec<(&'static str, String)>;
type Answer = std::result::Result<Response<Body>, ureq::Error>;

// Written by hand so that no token is ever printed.
impl fmt::Debug for Connection {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Connection({})", self.url)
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
            max_silence: MAX_SILENCE,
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

    /// Whether the server is a runner, rather than a cloud that knows some.
    pub(crate) fn is_to_runner(&self) -> bool {
        matches!(self.account, Account::Key(_))
    }

    /// Refuses what only a cloud has, if the server is a runner.
    pub(crate) fn check_is_to_cloud(&self) -> Result<()> {
        if self.is_to_runner() {
            let message =
                "a runner has no projects, requests or bookings for a program: ask a cloud";
            return Err(Error::new(ErrorKind::Unsupported, message));
        }
        Ok(())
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

    /// Gets the whole of a list that a cloud gives in parts.
    pub(crate) fn get_list<T: DeserializeOwned>(&self, path: &str, action: &str) -> Result<Vec<T>> {
        self.check_is_to_cloud()?;
        let joint = if path.contains('?') { '&' } else { '?' };
        let mut listed = Vec::new();
        loop {
            let part = format!("{path}{joint}skip={}&limit={PAGE_LENGTH}", listed.len());
            let page: Page<T> = self.get(&part, action)?;
            let is_last = page.data.len() < PAGE_LENGTH;
            listed.extend(page.data);
            if is_last {
                return Ok(listed);
            }
        }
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

    /// Puts a message in place of what a path of the server has.
    pub(crate) fn put(&self, path: &str, message: &impl Serialize, action: &str) -> Result<()> {
        self.ask("PUT", path, Some(Content::json(message)?), action)?;
        Ok(())
    }

    /// Sends a path of the server a message without content.
    pub(crate) fn post_empty(&self, path: &str, action: &str) -> Result<()> {
        let content = Content::json(&serde_json::json!({}))?;
        self.ask("POST", path, Some(content), action)?;
        Ok(())
    }

    pub(crate) fn delete(&self, path: &str, action: &str) -> Result<()> {
        self.ask("DELETE", path, None, action)?;
        Ok(())
    }

    /// Uploads a job to a path of the server.
    pub(crate) fn upload(&self, path: &str, file: &JobFile) -> Result<()> {
        self.ask("POST", path, Some(Content::form(file)?), UPLOAD)?;
        Ok(())
    }

    /// Uploads a job to the address that a cloud gave for it, with the token that is for it alone.
    pub(crate) fn upload_to(&self, address: &str, token: &str, file: &JobFile) -> Result<()> {
        let headers = vec![get_authorization(token)];
        self.send("POST", address, headers, Some(Content::form(file)?), UPLOAD)?;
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
                self.run(request.body(content.body), content.max_check)
            }
            None => self.run(request.body(()), None),
        };
        check_answer(answer, action)
    }

    /// Sends a request. The server has `max_check` to begin its answer, or as long as it may be silent.
    // `impl AsSendBody` is whatever ureq can send: here a text, or `()` for nothing.
    fn run(
        &self,
        request: ureq::http::Result<Request<impl AsSendBody>>,
        max_check: Option<Duration>,
    ) -> Answer {
        let max_silence = max_check.unwrap_or(self.max_silence);
        let request = self.agent.configure_request(request?);
        let request = request
            .timeout_recv_response(Some(max_silence))
            .timeout_per_read(Some(max_silence))
            .timeout_per_write(Some(self.max_silence));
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
            max_check: None,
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
            max_check: Some(MAX_CHECK),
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
        .timeout_connect(Some(MAX_SILENCE))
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

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    use super::*;

    const MAX_SILENCE: Duration = Duration::from_millis(300);
    const PAUSE: Duration = Duration::from_millis(100);
    const PIECES: [&str; 6] = ["[1", ",2", ",3", ",4", ",5", ",6]"];

    /// Starts a server that sends the first pieces of its answer with a pause before each, and then
    /// says nothing more. The connection to it does not wait for long.
    fn connect_to_slow_server(piece_count: usize) -> Connection {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let _ = stream.read(&mut [0; 4096]).unwrap();
            let length = PIECES.concat().len();
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {length}\r\n\r\n"
            )
            .unwrap();
            for piece in &PIECES[..piece_count] {
                thread::sleep(PAUSE);
                stream.write_all(piece.as_bytes()).unwrap();
            }
            thread::sleep(10 * MAX_SILENCE);
        });
        let account = Account::Token("token".to_owned());
        Connection {
            max_silence: MAX_SILENCE,
            ..Connection::new(&url, account).unwrap()
        }
    }

    #[test]
    fn a_long_answer_is_read_to_its_end_while_more_of_it_comes() {
        let connection = connect_to_slow_server(PIECES.len());

        let numbers: Vec<u32> = connection.get("/", "the list could not be read").unwrap();

        assert_eq!(numbers, [1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn an_answer_that_stops_halfway_is_a_timeout() {
        let answer = connect_to_slow_server(3).get::<Vec<u32>>("/", "the list could not be read");
        let file = connect_to_slow_server(3).get_file("/", "the file could not be read");

        assert_eq!(answer.unwrap_err().kind, ErrorKind::Timeout);
        assert_eq!(file.unwrap_err().kind, ErrorKind::Timeout);
    }
}
