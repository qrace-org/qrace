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

//! A connection whose timeouts hold though signals interrupt a wait.

use std::io::{self, Read, Write};
#[cfg(unix)]
use std::os::fd::AsFd as Pollable;
use std::time::Duration;

/// The longest single `poll`: macOS refuses one of more than 24 days.
#[cfg(unix)]
const LONGEST_POLL: Duration = Duration::from_secs(24 * 60 * 60);

/// A stream that gives up a read or a write in time, however often signals interrupt it.
///
/// A socket has a timeout of its own, but a signal ends its wait early, and the standard library,
/// or the system itself, then starts the wait again with the whole timeout. A process that is sent
/// signals faster than that, as one that is profiled is, would wait for ever.
pub(crate) struct TimedStream<S> {
    stream: S,
    timeout: Duration,
}

/// What a stream is about to do, and must be ready for.
enum Transfer {
    Read,
    Write,
}

impl<S> TimedStream<S> {
    /// Takes a stream, of which each read and each write is to begin within `timeout`.
    pub(crate) fn new(stream: S, timeout: Duration) -> Self {
        Self { stream, timeout }
    }
}

impl<S: Pollable + Read> Read for TimedStream<S> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        wait_until_ready(&self.stream, Transfer::Read, self.timeout)?;
        self.stream.read(buffer)
    }
}

impl<S: Pollable + Write> Write for TimedStream<S> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        wait_until_ready(&self.stream, Transfer::Write, self.timeout)?;
        self.stream.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.stream.flush()
    }
}

/// Waits until a stream has something to read, or room for what is written.
#[cfg(unix)]
fn wait_until_ready(
    stream: &impl Pollable,
    transfer: Transfer,
    timeout: Duration,
) -> io::Result<()> {
    use rustix::event::{PollFd, PollFlags, Timespec, poll};
    use rustix::io::Errno;
    use std::time::Instant;

    let event = match transfer {
        Transfer::Read => PollFlags::IN,
        Transfer::Write => PollFlags::OUT,
    };
    let start = Instant::now();
    loop {
        let left = timeout.saturating_sub(start.elapsed());
        let wait = Timespec::try_from(left.min(LONGEST_POLL)).map_err(io::Error::other)?;
        // Unlike a read, `poll` is never started again by the system after a signal.
        match poll(&mut [PollFd::new(stream, event)], Some(&wait)) {
            Ok(0) if left <= LONGEST_POLL => return Err(io::ErrorKind::TimedOut.into()),
            Ok(0) | Err(Errno::INTR) => {}
            Ok(_) => return Ok(()),
            Err(error) => return Err(error.into()),
        }
    }
}

/// Any stream will do where nothing is polled.
#[cfg(not(unix))]
pub trait Pollable {}

#[cfg(not(unix))]
impl<S> Pollable for S {}

/// Windows has no signals that interrupt a wait: the timeout of the stream itself holds.
#[cfg(not(unix))]
fn wait_until_ready(_: &impl Pollable, _: Transfer, _: Duration) -> io::Result<()> {
    Ok(())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::io::ErrorKind;
    use std::os::unix::net::UnixStream;

    const SHORT: Duration = Duration::from_millis(10);

    #[test]
    fn a_read_of_what_has_come_gives_it() {
        let (stream, mut other) = UnixStream::pair().unwrap();
        let mut bytes = [0; 2];

        other.write_all(&[1, 2]).unwrap();
        TimedStream::new(stream, SHORT)
            .read_exact(&mut bytes)
            .unwrap();

        assert_eq!(bytes, [1, 2]);
    }

    #[test]
    fn a_timeout_may_be_as_long_as_one_likes() {
        let (stream, mut other) = UnixStream::pair().unwrap();
        let mut stream = TimedStream::new(stream, Duration::MAX);

        other.write_all(&[1]).unwrap();
        stream.read_exact(&mut [0]).unwrap();

        stream.write_all(&[1]).unwrap();
    }

    #[test]
    fn a_read_times_out_if_nothing_comes() {
        let (stream, _other) = UnixStream::pair().unwrap();

        let error = TimedStream::new(stream, SHORT).read(&mut [0]).unwrap_err();

        assert_eq!(error.kind(), ErrorKind::TimedOut);
    }

    #[test]
    fn a_write_times_out_if_nothing_takes_it() {
        let (stream, _other) = UnixStream::pair().unwrap();
        stream.set_nonblocking(true).unwrap();

        let error = TimedStream::new(stream, SHORT)
            .write_all(&vec![0; 10_000_000])
            .unwrap_err();

        assert_eq!(error.kind(), ErrorKind::TimedOut);
    }

    #[test]
    fn a_read_of_a_closed_stream_is_its_end() {
        let (stream, other) = UnixStream::pair().unwrap();
        drop(other);

        let length = TimedStream::new(stream, SHORT).read(&mut [0]).unwrap();

        assert_eq!(length, 0);
    }
}
