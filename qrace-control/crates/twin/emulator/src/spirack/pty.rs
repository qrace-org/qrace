// This code is part of rfqontrol.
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

//! An emulated rack behind a pseudo-terminal.

use std::fs::{File, OpenOptions};
use std::io::{self, ErrorKind, Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};

use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};
use rustix::termios::{OptionalActions, ioctl_tiocnxcl, tcgetattr, tcsetattr};

use super::{DacState, Rack, RackConfig};

const BUFFER_LENGTH: usize = 256;

/// An emulated SPI rack that a client opens as a serial port. It stops when dropped.
pub struct RackEmulator {
    port: String,
    rack: Arc<Mutex<Rack>>,
    is_stopping: Arc<AtomicBool>,
    /// The client's end, held open so that the port outlives each client.
    client_end: File,
    thread: Option<JoinHandle<()>>,
}

impl RackEmulator {
    /// Opens a pseudo-terminal and serves the rack on it.
    pub fn start(config: &RackConfig) -> io::Result<Self> {
        let rack = Rack::new(config)
            .map_err(|message| io::Error::new(ErrorKind::InvalidInput, message))?;
        let rack = Arc::new(Mutex::new(rack));
        let (controller_end, client_end, port) = open_terminal()?;

        // `Arc` shares the rack and the flag with the thread; the clones below are of the
        // pointers, not of what they point to.
        let is_stopping = Arc::new(AtomicBool::new(false));
        let shared_end = client_end.try_clone()?;
        let thread = thread::spawn({
            let (rack, is_stopping) = (Arc::clone(&rack), Arc::clone(&is_stopping));
            move || serve(controller_end, &shared_end, &rack, &is_stopping)
        });
        Ok(Self {
            port,
            rack,
            is_stopping,
            client_end,
            thread: Some(thread),
        })
    }

    /// The path of the serial port to open.
    pub fn get_port(&self) -> &str {
        &self.port
    }

    /// Whether the rack is locked, as [`Rack::is_locked`] says.
    pub fn is_locked(&self) -> bool {
        lock(&self.rack).is_locked()
    }

    /// What a DAC outputs; `None` if there is no such DAC.
    pub fn get_dac(&self, module: u8, dac: u8) -> Option<DacState> {
        lock(&self.rack).get_dac(module, dac)
    }

    /// Sets what a DAC outputs, as if it had been left so. Returns whether there is such a DAC.
    pub fn set_dac(&self, module: u8, dac: u8, state: DacState) -> bool {
        lock(&self.rack).set_dac(module, dac, state)
    }
}

impl Drop for RackEmulator {
    fn drop(&mut self) {
        self.is_stopping.store(true, Ordering::SeqCst);
        // The thread waits for a byte: one from this end wakes it.
        let _ = self.client_end.write_all(&[0]);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Opens a pseudo-terminal, and gives both of its ends and the path of the client's.
fn open_terminal() -> io::Result<(File, File, String)> {
    let controller_end = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY)?;
    grantpt(&controller_end)?;
    unlockpt(&controller_end)?;
    let port = ptsname(&controller_end, Vec::new())?
        .into_string()
        .map_err(|error| io::Error::new(ErrorKind::InvalidData, error))?;
    let client_end = OpenOptions::new().read(true).write(true).open(&port)?;
    // Bytes pass as they are: a terminal would otherwise echo them and rewrite line ends.
    let mut settings = tcgetattr(&client_end)?;
    settings.make_raw();
    tcsetattr(&client_end, OptionalActions::Now, &settings)?;
    Ok((File::from(controller_end), client_end, port))
}

/// Answers what the client writes, until the emulator stops.
fn serve(
    mut controller_end: File,
    client_end: &File,
    rack: &Mutex<Rack>,
    is_stopping: &AtomicBool,
) {
    let mut buffer = [0; BUFFER_LENGTH];
    loop {
        let count = match controller_end.read(&mut buffer) {
            Ok(count) => count,
            Err(error) if error.kind() == ErrorKind::Interrupted => continue,
            Err(_) => return,
        };
        if is_stopping.load(Ordering::SeqCst) {
            return;
        }
        // Linux would keep the port to a client that was killed for as long as this holds it open.
        let _ = ioctl_tiocnxcl(client_end);
        let answer = lock(rack).receive(&buffer[..count]);
        if !answer.is_empty() && controller_end.write_all(&answer).is_err() {
            return;
        }
    }
}

/// A test that panics while it holds the rack leaves it as it was, which is still good.
fn lock(rack: &Mutex<Rack>) -> MutexGuard<'_, Rack> {
    rack.lock().unwrap_or_else(PoisonError::into_inner)
}
