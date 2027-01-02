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

//! The serial port of a rack, which one connection has at a time.

use std::io::{self, Read, Write};
#[cfg(unix)]
use std::os::fd::{AsFd, BorrowedFd};
use std::time::Duration;

use serial2::SerialPort;

use crate::error::{Error, ErrorKind, Result};
use crate::spirack::controller::Stream;
use crate::timeouts::TimedStream;

/// The controller is a USB device, which has no baud rate; this is what the reference asks for.
const BAUD_RATE: u32 = 9600;

/// Opens a serial port, keeps it to this connection, and empties it.
pub(super) fn open_serial_port(port: &str, timeout: Duration) -> Result<Box<dyn Stream>> {
    let to_error = |error: io::Error| {
        Error::new(
            ErrorKind::Connection,
            format!("cannot open the serial port '{port}': {error}"),
        )
    };
    let to_open_error = |error: io::Error| match error.kind() {
        io::ErrorKind::ResourceBusy => to_lock_error(port, &error),
        _ => to_error(error),
    };
    let serial_port = SerialPort::open(port, BAUD_RATE).map_err(to_open_error)?;
    let mut locked_port = Port::lock(serial_port).map_err(|error| to_lock_error(port, &error))?;
    locked_port.0.set_read_timeout(timeout).map_err(to_error)?;
    locked_port.0.set_write_timeout(timeout).map_err(to_error)?;
    // What an earlier program left unread is not an answer to this one.
    locked_port.0.discard_buffers().map_err(to_error)?;
    Ok(Box::new(TimedStream::new(locked_port, timeout)))
}

/// A serial port that is kept to one connection, as a stream.
struct Port(SerialPort);

impl Port {
    /// Keeps the port to this connection: two that write to a rack at once garble each other's
    /// bytes, and the rack takes what is left as values to set.
    #[cfg(unix)]
    fn lock(port: SerialPort) -> io::Result<Self> {
        use rustix::fs::{FlockOperation, flock};

        // A lock stops another connection of this library and any program that asks for one. The
        // terminal's own exclusive mode stops others where the system keeps to it, which a
        // pseudo-terminal on macOS does not.
        flock(&port, FlockOperation::NonBlockingLockExclusive)?;
        rustix::termios::ioctl_tiocexcl(&port)?;
        Ok(Self(port))
    }

    /// Windows opens a serial port for one program at a time.
    #[cfg(not(unix))]
    fn lock(port: SerialPort) -> io::Result<Self> {
        Ok(Self(port))
    }
}

// Linux keeps a port exclusive after this connection if another program has it open too.
#[cfg(unix)]
impl Drop for Port {
    fn drop(&mut self) {
        let _ = rustix::termios::ioctl_tiocnxcl(&self.0);
    }
}

impl Read for Port {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.0.read(buffer)
    }
}

impl Write for Port {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.write(bytes)
    }

    /// A write goes to the port at once. Waiting until it has left the computer would have no
    /// end if nothing takes it, and the timeout is for that.
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

// What waits for a port asks the system about it by its descriptor.
#[cfg(unix)]
impl AsFd for Port {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.0.as_fd()
    }
}

/// The error for a serial port that another connection has.
fn to_lock_error(port: &str, error: &io::Error) -> Error {
    Error::new(
        ErrorKind::Connection,
        format!(
            "the serial port '{port}' is in use: {error}; a rack takes one connection at a time"
        ),
    )
}
