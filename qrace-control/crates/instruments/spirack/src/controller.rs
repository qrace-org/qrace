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

//! The controller of an SPI rack: the bytes that choose a chip and pass data to and from it.

use std::io::{self, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
#[cfg(unix)]
use std::os::fd::{AsFd, BorrowedFd};
use std::time::Duration;

use qrace_control_error::{Error, ErrorKind, Result};
use qrace_control_timeouts::TimedStream;
use serial2::SerialPort;

/// The controller is a USB device, which has no baud rate; this is what the reference asks for.
const BAUD_RATE: u32 = 9600;
const CONTROLLER: u8 = 0;
const MAX_VERSION_LENGTH: usize = 256;
/// What the port of a rack on a TCP socket starts with, as in pyserial: the rest is
/// `host:port`.
pub(crate) const SOCKET_PREFIX: &str = "socket://";

const ADC: Chip = Chip {
    module: CONTROLLER,
    chip: 0,
    mode: 0,
    speed: 84,
};
const THERMOMETER: Chip = Chip {
    module: CONTROLLER,
    chip: 1,
    mode: 0,
    speed: 84,
};
const ADC_STEPS: f64 = 4096.0;
const ADC_REFERENCE: f64 = 3.3;
const POSITIVE_BATTERY_SCALE: f64 = 2.171;
const NEGATIVE_BATTERY_SCALE: f64 = -2.148;
const THERMOMETER_STEPS_PER_DEGREE: f64 = 32.0;
const THERMOMETER_SIGN: u16 = 0x2000;
const THERMOMETER_RANGE: f64 = 16384.0;

/// What a rack is spoken to over: a serial port, or anything else that passes bytes both ways.
// A trait is a set of abilities: a stream can be read, written and sent to another thread.
pub trait Stream: Read + Write + Send {}

// Every type with those abilities is a stream, without saying so.
impl<T: Read + Write + Send> Stream for T {}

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

/// A chip in the rack, and how the controller clocks data to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Chip {
    pub(crate) module: u8,
    pub(crate) chip: u8,
    /// The SPI mode, 0 to 3.
    pub(crate) mode: u8,
    /// The divider of the SPI clock.
    pub(crate) speed: u8,
}

pub(crate) struct Controller {
    /// A serial port or a TCP connection: `Box<dyn Stream>` holds either.
    stream: Box<dyn Stream>,
    /// The chip that data now goes to, if this has chosen one.
    active: Option<Chip>,
}

impl Controller {
    pub(crate) fn open(port: &str, timeout: Duration) -> Result<Self> {
        if let Some(address) = port.strip_prefix(SOCKET_PREFIX) {
            return Self::open_socket(port, address, timeout);
        }
        Self::open_serial(port, timeout)
    }

    /// Opens a serial port, keeps it to this connection, and empties it.
    fn open_serial(port: &str, timeout: Duration) -> Result<Self> {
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
        let mut locked_port =
            Port::lock(serial_port).map_err(|error| to_lock_error(port, &error))?;
        locked_port.0.set_read_timeout(timeout).map_err(to_error)?;
        locked_port.0.set_write_timeout(timeout).map_err(to_error)?;
        // What an earlier program left unread is not an answer to this one.
        locked_port.0.discard_buffers().map_err(to_error)?;
        Ok(Self::new(Box::new(TimedStream::new(locked_port, timeout))))
    }

    /// Connects to a rack that is on a TCP socket, as an emulated one may be.
    fn open_socket(port: &str, address: &str, timeout: Duration) -> Result<Self> {
        let to_error = |error: io::Error| {
            Error::new(
                ErrorKind::Connection,
                format!("cannot connect to '{port}': {error}"),
            )
        };
        let mut last_error = io::Error::new(
            io::ErrorKind::InvalidInput,
            "it names no address; a socket is 'socket://<host>:<port>'",
        );
        for address in address.to_socket_addrs().map_err(to_error)? {
            match TcpStream::connect_timeout(&address, timeout) {
                Ok(stream) => {
                    stream.set_read_timeout(Some(timeout)).map_err(to_error)?;
                    stream.set_write_timeout(Some(timeout)).map_err(to_error)?;
                    // A command is sent as it is written, not held back for the next.
                    stream.set_nodelay(true).map_err(to_error)?;
                    return Ok(Self::new(Box::new(TimedStream::new(stream, timeout))));
                }
                Err(error) => last_error = error,
            }
        }
        Err(to_error(last_error))
    }

    pub(crate) fn new(stream: Box<dyn Stream>) -> Self {
        Self {
            stream,
            active: None,
        }
    }

    /// A controller ignores data until it is unlocked.
    pub(crate) fn unlock(&mut self) -> Result<()> {
        self.send(b"u")
    }

    pub(crate) fn get_firmware_version(&mut self) -> Result<String> {
        self.send(b"v")?;
        let line = self.receive_version_line()?;
        match String::from_utf8(line) {
            Ok(version) => Ok(version.trim_end().to_owned()),
            Err(error) => Err(Error::new(
                ErrorKind::Protocol,
                format!(
                    "the firmware version is not text: {:?}; is this an SPI rack?",
                    String::from_utf8_lossy(error.as_bytes())
                ),
            )),
        }
    }

    /// In degrees Celsius.
    pub(crate) fn get_temperature(&mut self) -> Result<f64> {
        let answer = self.read_data(THERMOMETER, &[0, 0])?;
        let steps = u16::from_be_bytes([answer[0], answer[1]]);
        let steps = if steps & THERMOMETER_SIGN == 0 {
            f64::from(steps)
        } else {
            f64::from(steps) - THERMOMETER_RANGE
        };
        Ok(steps / THERMOMETER_STEPS_PER_DEGREE)
    }

    /// The positive and the negative battery voltage, in volts.
    pub(crate) fn get_battery_voltages(&mut self) -> Result<[f64; 2]> {
        let positive = self.read_adc(1)?;
        let negative = self.read_adc(0)?;
        Ok([
            POSITIVE_BATTERY_SCALE * ADC_REFERENCE * positive / ADC_STEPS,
            NEGATIVE_BATTERY_SCALE * ADC_REFERENCE * negative / ADC_STEPS,
        ])
    }

    fn read_adc(&mut self, channel: u8) -> Result<f64> {
        let answer = self.read_data(ADC, &[1, 160 | channel << 6, 0])?;
        Ok(f64::from(u16::from_be_bytes([answer[1] & 0x0f, answer[2]])))
    }

    pub(crate) fn write_data(&mut self, chip: Chip, data: &[u8]) -> Result<()> {
        self.select(chip)?;
        self.send(&[b"w", data].concat())
    }

    /// Sends data and returns what the chip sent back meanwhile: as many bytes.
    pub(crate) fn read_data(&mut self, chip: Chip, data: &[u8]) -> Result<Vec<u8>> {
        self.select(chip)?;
        self.send(&[b"r", data].concat())?;
        self.receive(data.len())
    }

    fn select(&mut self, chip: Chip) -> Result<()> {
        // As qblox-instruments does before every transfer: a controller that lost power
        // meanwhile is locked again.
        self.unlock()?;
        let is_active = self.active.is_some_and(|active| {
            (active.module, active.chip, active.speed) == (chip.module, chip.chip, chip.speed)
        });
        if !is_active {
            self.send(&[b'c', chip.chip << 4 | chip.module, chip.mode, chip.speed])?;
            self.active = Some(chip);
        }
        Ok(())
    }

    /// One write for each command: the controller takes a command as one USB packet.
    fn send(&mut self, bytes: &[u8]) -> Result<()> {
        self.stream.write_all(bytes).map_err(get_write_error)?;
        self.stream.flush().map_err(get_write_error)
    }

    fn receive(&mut self, length: usize) -> Result<Vec<u8>> {
        let mut bytes = vec![0; length];
        self.stream.read_exact(&mut bytes).map_err(get_read_error)?;
        Ok(bytes)
    }

    /// The bytes of the version the rack sends, up to the end of its line.
    fn receive_version_line(&mut self) -> Result<Vec<u8>> {
        let mut line = Vec::new();
        loop {
            let byte = self.receive(1)?[0];
            if byte == b'\n' {
                return Ok(line);
            }
            line.push(byte);
            if line.len() > MAX_VERSION_LENGTH {
                return Err(Error::new(
                    ErrorKind::Protocol,
                    format!(
                        "the firmware version is longer than {MAX_VERSION_LENGTH} bytes; is this \
                         an SPI rack?"
                    ),
                ));
            }
        }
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

/// The error for bytes that could not be sent to the rack.
fn get_write_error(error: io::Error) -> Error {
    match error.kind() {
        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => Error::new(
            ErrorKind::Timeout,
            "the SPI rack did not take what was sent in time",
        ),
        _ => Error::new(
            ErrorKind::Connection,
            format!("cannot write to the SPI rack: {error}"),
        ),
    }
}

/// The error for bytes that could not be read from the rack.
fn get_read_error(error: io::Error) -> Error {
    match error.kind() {
        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => {
            Error::new(ErrorKind::Timeout, "the SPI rack did not answer in time")
        }
        io::ErrorKind::UnexpectedEof => Error::new(
            ErrorKind::Connection,
            "the connection to the SPI rack was closed",
        ),
        _ => Error::new(
            ErrorKind::Connection,
            format!("cannot read from the SPI rack: {error}"),
        ),
    }
}
