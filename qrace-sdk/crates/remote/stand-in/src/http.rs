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

//! As much of HTTP as the tests' requests need: one request a connection, with a length.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::TcpStream;

use serde_json::Value;

/// What an answer holds.
pub(crate) enum Body {
    Json(Value),
    File(Vec<u8>),
}

/// A request that was sent.
pub(crate) struct Request {
    pub method: String,
    /// Without what follows a `?`.
    pub path: String,
    /// What follows the `?`, if there is one.
    pub query: String,
    pub authorization: String,
    /// The name and the user of a client that signed the request.
    pub client: String,
    pub user: String,
    pub body: String,
}

pub(crate) fn read_request(stream: &TcpStream) -> io::Result<Request> {
    let mut reader = BufReader::new(stream);
    let mut first_line = String::new();
    reader.read_line(&mut first_line)?;
    let mut words = first_line.split_whitespace();
    let method = words.next().unwrap_or_default().to_owned();
    let address = words.next().unwrap_or_default();
    let (path, query) = address.split_once('?').unwrap_or((address, ""));
    let (path, query) = (path.to_owned(), query.to_owned());

    let mut authorization = String::new();
    let mut client = String::new();
    let mut user = String::new();
    let mut length = 0;
    loop {
        let mut line = String::new();
        reader.read_line(&mut line)?;
        // An empty line ends the headers.
        let Some((name, value)) = line.trim_end().split_once(": ") else {
            break;
        };
        match name.to_ascii_lowercase().as_str() {
            "authorization" => authorization = value.to_owned(),
            "x-client-name" => client = value.to_owned(),
            "x-client-user" => user = value.to_owned(),
            "content-length" => length = value.parse().unwrap_or(0),
            _ => {}
        }
    }

    let mut body = vec![0; length];
    reader.read_exact(&mut body)?;
    Ok(Request {
        method,
        path,
        query,
        authorization,
        client,
        user,
        body: String::from_utf8_lossy(&body).into_owned(),
    })
}

/// Answers with an HTTP status and a body.
pub(crate) fn write_answer(mut stream: &TcpStream, status: u16, body: &Body) -> io::Result<()> {
    let (content_type, bytes) = match body {
        Body::Json(json) => ("application/json", json.to_string().into_bytes()),
        Body::File(bytes) => ("application/octet-stream", bytes.clone()),
    };
    write!(
        stream,
        "HTTP/1.1 {status} Any\r\nContent-Type: {content_type}\r\n\
         Content-Length: {}\r\nConnection: close\r\n\r\n",
        bytes.len()
    )?;
    stream.write_all(&bytes)
}
