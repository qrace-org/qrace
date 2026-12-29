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

//! SCPI over TCP, with IEEE 488.2 binary blocks, as a Qblox cluster speaks it.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::time::Duration;

use qrace_control_error::{Error, ErrorKind, Result};
use qrace_control_timeouts::TimedStream;

pub(crate) const DEFAULT_PORT: u16 = 5025;
const COMMAND_END: &[u8] = b"\n";
/// A response, text or block, ends in a carriage return and a line feed.
const RESPONSE_END_LENGTH: usize = 2;
const BLOCK_START: u8 = b'#';
/// Blocks of one response may be separated by commas.
const BLOCK_SEPARATOR: u8 = b',';

/// An open connection to a cluster's SCPI port.
pub(crate) struct ScpiConnection {
    reader: BufReader<TimedStream<TcpStream>>,
    writer: TimedStream<TcpStream>,
}

impl ScpiConnection {
    /// Connects to `address`, a host or a `host:port`; the port defaults to 5025.
    pub(crate) fn open(address: &str, timeout: Duration) -> Result<Self> {
        let socket_address = resolve(address)?;
        let (stream, writer) = open_streams(&socket_address, timeout)
            .map_err(|error| to_connection_error(address, &error))?;

        Ok(Self {
            reader: BufReader::new(TimedStream::new(stream, timeout)),
            writer: TimedStream::new(writer, timeout),
        })
    }

    /// Sends a command that has no response.
    pub(crate) fn write_command(&mut self, command: &str) -> Result<()> {
        self.write_all(&[command.as_bytes(), COMMAND_END])
    }

    /// Sends a command whose last argument is a binary block.
    pub(crate) fn write_block(&mut self, command: &str, block: &[u8]) -> Result<()> {
        let header = get_block_header(block.len());
        self.write_all(&[
            command.as_bytes(),
            b" ",
            header.as_bytes(),
            block,
            COMMAND_END,
        ])
    }

    /// Sends a query and returns its one line of text.
    pub(crate) fn query_line(&mut self, query: &str) -> Result<String> {
        self.write_command(query)?;
        let mut line = String::new();
        let length = self.reader.read_line(&mut line).map_err(to_read_error)?;
        if length == 0 {
            return Err(get_closed_error());
        }
        Ok(line.trim_end().to_owned())
    }

    /// Sends a query and returns its one binary block.
    pub(crate) fn query_block(&mut self, query: &str) -> Result<Vec<u8>> {
        self.write_command(query)?;
        let block = self.read_block()?;
        self.read_response_end()?;
        Ok(block)
    }

    /// Reads the next binary block of a response that has several.
    pub(crate) fn read_block(&mut self) -> Result<Vec<u8>> {
        let mut start = self.read_byte()?;
        if start == BLOCK_SEPARATOR {
            start = self.read_byte()?;
        }
        if start != BLOCK_START {
            return Err(Error::new(
                ErrorKind::Protocol,
                format!(
                    "expected a binary block, got a byte {start:#04x} ('{}')",
                    char::from(start)
                ),
            ));
        }
        let digit_count = self.read_number(1)?;
        let length = self.read_number(digit_count)?;
        self.read_bytes(length)
    }

    /// Reads past the end of a response made of binary blocks.
    pub(crate) fn read_response_end(&mut self) -> Result<()> {
        self.read_bytes(RESPONSE_END_LENGTH)?;
        Ok(())
    }

    fn write_all(&mut self, parts: &[&[u8]]) -> Result<()> {
        // One write per command: a cluster may act on a command as soon as its line ends.
        let message = parts.concat();
        self.writer.write_all(&message).map_err(to_write_error)?;
        self.writer.flush().map_err(to_write_error)
    }

    fn read_number(&mut self, digit_count: usize) -> Result<usize> {
        let digits = self.read_bytes(digit_count)?;
        if let Ok(text) = std::str::from_utf8(&digits)
            && let Ok(number) = text.parse()
        {
            return Ok(number);
        }
        Err(Error::new(
            ErrorKind::Protocol,
            format!(
                "expected {digit_count} digit(s) in a block header, got {:?}",
                String::from_utf8_lossy(&digits)
            ),
        ))
    }

    fn read_byte(&mut self) -> Result<u8> {
        Ok(self.read_bytes(1)?[0])
    }

    fn read_bytes(&mut self, length: usize) -> Result<Vec<u8>> {
        let mut bytes = vec![0; length];
        self.reader.read_exact(&mut bytes).map_err(to_read_error)?;
        Ok(bytes)
    }
}

/// The header that announces a binary block of `length` bytes: `#`, the digit count, the length.
pub(crate) fn get_block_header(length: usize) -> String {
    let length = length.to_string();
    format!("{}{}{length}", char::from(BLOCK_START), length.len())
}

fn get_address_with_port(address: &str) -> String {
    if address.contains(':') {
        address.to_owned()
    } else {
        format!("{address}:{DEFAULT_PORT}")
    }
}

/// The first socket address that `address` names.
fn resolve(address: &str) -> Result<SocketAddr> {
    let mut socket_addresses = get_address_with_port(address)
        .to_socket_addrs()
        .map_err(|error| to_connection_error(address, &error))?;
    let Some(socket_address) = socket_addresses.next() else {
        return Err(Error::new(
            ErrorKind::Connection,
            format!("'{address}' is not an address"),
        ));
    };
    Ok(socket_address)
}

/// Connects, and returns the connection twice over: one to read from and one to write to.
fn open_streams(
    socket_address: &SocketAddr,
    timeout: Duration,
) -> io::Result<(TcpStream, TcpStream)> {
    let stream = TcpStream::connect_timeout(socket_address, timeout)?;
    configure(&stream, timeout)?;
    let writer = stream.try_clone()?;
    Ok((stream, writer))
}

fn configure(stream: &TcpStream, timeout: Duration) -> io::Result<()> {
    stream.set_read_timeout(Some(timeout))?;
    stream.set_write_timeout(Some(timeout))?;
    // Commands are short and each waits for its answer, so batching them only adds delay.
    stream.set_nodelay(true)
}

fn to_connection_error(address: &str, error: &io::Error) -> Error {
    let kind = if is_timeout(error) {
        ErrorKind::Timeout
    } else {
        ErrorKind::Connection
    };
    Error::new(kind, format!("could not connect to '{address}': {error}"))
}

fn to_write_error(error: io::Error) -> Error {
    to_io_error("could not send to the instrument", &error)
}

fn to_read_error(error: io::Error) -> Error {
    if error.kind() == io::ErrorKind::UnexpectedEof {
        return get_closed_error();
    }
    to_io_error("could not read from the instrument", &error)
}

fn get_closed_error() -> Error {
    Error::new(
        ErrorKind::Connection,
        "the instrument closed the connection",
    )
}

fn to_io_error(context: &str, error: &io::Error) -> Error {
    if is_timeout(error) {
        Error::new(ErrorKind::Timeout, format!("{context}: no answer in time"))
    } else {
        Error::new(ErrorKind::Connection, format!("{context}: {error}"))
    }
}

/// A socket timeout is `WouldBlock` on Unix and `TimedOut` on Windows.
fn is_timeout(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_header_counts_the_digits_of_the_length() {
        assert_eq!(get_block_header(0), "#10");
        assert_eq!(get_block_header(9), "#19");
        assert_eq!(get_block_header(1024), "#41024");
    }

    #[test]
    fn address_without_a_port_gets_the_scpi_port() {
        assert_eq!(get_address_with_port("192.168.0.2"), "192.168.0.2:5025");
        assert_eq!(get_address_with_port("localhost:7000"), "localhost:7000");
    }
}
