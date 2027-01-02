// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2027
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! `qrace lsp`: the language server, spoken to over the standard input and output.

use std::io::{self, BufRead, Read, Write};

use qrace_language_server::Server;

const LENGTH_HEADER: &str = "Content-Length";

/// Answers an editor until it says to end, or is gone. An end without a shutdown before it is a
/// failure, as the protocol has it.
pub(super) fn serve() -> Result<String, String> {
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    let mut server = Server::default();
    while !server.has_ended()
        && let Some(message) = read_message(&mut input)?
    {
        for answer in server.receive(&message) {
            write_message(&mut output, &answer)
                .map_err(|error| format!("the editor takes no answer: {error}"))?;
        }
    }
    if server.has_ended() && !server.is_shut_down() {
        return Err("the editor ended the server without shutting it down".to_owned());
    }
    Ok(String::new())
}

/// Reads a message: lines of headers, of which one is its length in bytes, an empty line and the
/// message itself. None at the end of the input.
fn read_message(input: &mut impl BufRead) -> Result<Option<String>, String> {
    let mut length = None;
    loop {
        let mut line = String::new();
        let count = input.read_line(&mut line).map_err(describe)?;
        if count == 0 {
            return Ok(None);
        }
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case(LENGTH_HEADER)
        {
            length = value.trim().parse::<u64>().ok();
        }
    }
    let length = length.ok_or_else(|| format!("a message has no {LENGTH_HEADER}"))?;
    let mut message = String::new();
    input
        .take(length)
        .read_to_string(&mut message)
        .map_err(describe)?;
    Ok(Some(message))
}

fn write_message(output: &mut impl Write, message: &str) -> io::Result<()> {
    write!(
        output,
        "{LENGTH_HEADER}: {}\r\n\r\n{message}",
        message.len()
    )?;
    output.flush()
}

fn describe(error: io::Error) -> String {
    format!("the editor cannot be read: {error}")
}
