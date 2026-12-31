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

//! A stand-in for a cloud or a runner.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;

/// A request that a stand-in was sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    /// The method and the path: `GET /devices?skip=0&limit=200`.
    pub line: String,
    pub authorization: String,
    /// The headers that a client's key signs a request with, by their names.
    pub client_headers: HashMap<String, String>,
    pub body: String,
}

/// A server on this computer that gives answers written beforehand.
pub struct StandIn {
    pub url: String,
    requests: Arc<Mutex<Vec<Request>>>,
}

impl StandIn {
    /// Starts a server that gives each request the first answer left for its method and path, and
    /// the last one again when no other is left. `{url}` in an answer is the server's own URL.
    /// The text of an answer of status 307 is the address that it sends the caller to.
    pub fn start(answers: &[(&str, u16, &str)]) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let mut left: Vec<(String, u16, String)> = Vec::new();
        for (line, status, body) in answers {
            left.push(((*line).to_owned(), *status, body.replace("{url}", &url)));
        }
        let requests = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&requests);
        thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let request = read_request(&stream);
                let (status, body) = take_answer(&mut left, &request.line);
                seen.lock().unwrap().push(request);
                let location = match status {
                    307 => format!("Location: {body}\r\n"),
                    _ => String::new(),
                };
                write!(
                    stream,
                    "HTTP/1.1 {status} Any\r\nContent-Type: application/json\r\n{location}\
                     Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
                .unwrap();
            }
        });
        Self { url, requests }
    }

    /// The requests so far, in the order they came.
    pub fn get_requests(&self) -> Vec<Request> {
        self.requests.lock().unwrap().clone()
    }

    /// The methods and paths of the requests so far.
    pub fn get_lines(&self) -> Vec<String> {
        let requests = self.get_requests();
        requests.into_iter().map(|request| request.line).collect()
    }
}

fn take_answer(left: &mut Vec<(String, u16, String)>, line: &str) -> (u16, String) {
    let Some(place) = left.iter().position(|(other, ..)| other == line) else {
        let refusal = format!(r#"{{"detail": "no answer was written for {line}"}}"#);
        return (404, refusal);
    };
    let (_, status, body) = left[place].clone();
    let is_last = left.iter().filter(|(other, ..)| other == line).count() == 1;
    if !is_last {
        left.remove(place);
    }
    (status, body)
}

fn read_request(stream: &TcpStream) -> Request {
    let mut reader = BufReader::new(stream);
    let mut first = String::new();
    reader.read_line(&mut first).unwrap();
    let mut length = 0;
    let mut authorization = String::new();
    let mut client_headers = HashMap::new();
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        let Some((name, value)) = line.trim_end().split_once(": ") else {
            break;
        };
        match name.to_ascii_lowercase().as_str() {
            "content-length" => length = value.parse().unwrap(),
            "authorization" => authorization = value.to_owned(),
            name if name.starts_with("x-client-") => {
                client_headers.insert(name.to_owned(), value.to_owned());
            }
            _ => {}
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).unwrap();
    Request {
        line: first.trim_end().replace(" HTTP/1.1", ""),
        authorization,
        client_headers,
        body: String::from_utf8(body).unwrap(),
    }
}
