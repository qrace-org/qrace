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

//! An emulated SPI rack on a local TCP port, for where there is no pseudo-terminal.

use std::io::{self, ErrorKind, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use super::{DacState, Rack, RackConfig};

const BUFFER_LENGTH: usize = 256;
/// What a client's port starts with: the rest is `host:port`.
const SOCKET_PREFIX: &str = "socket://";
/// How often a thread that waits for bytes looks whether the emulator is stopping.
const STOP_INTERVAL: Duration = Duration::from_millis(50);
/// How long a client that comes while another is served waits for it to go: a client that
/// has just closed its connection is seen to have gone a moment later.
const BUSY_WAIT: Duration = Duration::from_millis(200);
const BUSY_INTERVAL: Duration = Duration::from_millis(2);

/// An emulated SPI rack that a client connects to as `socket://127.0.0.1:<port>`. It takes
/// one client at a time, as a rack does, and stops when dropped.
pub struct TcpRackEmulator {
    address: SocketAddr,
    rack: Arc<Mutex<Rack>>,
    is_stopping: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl TcpRackEmulator {
    /// Listens on a port of the local machine, 0 for a free one, and serves the rack on it.
    pub fn start(config: &RackConfig, port: u16) -> io::Result<Self> {
        let rack = Rack::new(config)
            .map_err(|message| io::Error::new(ErrorKind::InvalidInput, message))?;
        // `Arc` shares the rack and the flag with the threads, which outlive this call; the
        // `Mutex` lets one thread at a time use the rack.
        let rack = Arc::new(Mutex::new(rack));
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))?;
        let address = listener.local_addr()?;
        let is_stopping = Arc::new(AtomicBool::new(false));
        let thread = thread::spawn({
            let (rack, is_stopping) = (Arc::clone(&rack), Arc::clone(&is_stopping));
            move || accept_clients(&listener, &rack, &is_stopping)
        });
        Ok(Self {
            address,
            rack,
            is_stopping,
            thread: Some(thread),
        })
    }

    /// What to open as the port of the rack: `socket://127.0.0.1:<port>`.
    pub fn get_port(&self) -> String {
        format!("{SOCKET_PREFIX}{}", self.address)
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

impl Drop for TcpRackEmulator {
    fn drop(&mut self) {
        self.is_stopping.store(true, Ordering::SeqCst);
        // The thread waits for a client: one from here wakes it.
        let _ = TcpStream::connect(self.address);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Serves one client at a time on a thread of its own, until the emulator stops.
fn accept_clients(listener: &TcpListener, rack: &Arc<Mutex<Rack>>, is_stopping: &Arc<AtomicBool>) {
    let is_busy = Arc::new(AtomicBool::new(false));
    let mut clients = Vec::new();
    for stream in listener.incoming() {
        if is_stopping.load(Ordering::SeqCst) {
            break;
        }
        let Ok(stream) = stream else { continue };
        if !take_rack(&is_busy) {
            continue;
        }
        // The thread of a client gets its own pointers (`Arc`) to what it shares.
        let (rack, is_stopping, is_busy) = (
            Arc::clone(rack),
            Arc::clone(is_stopping),
            Arc::clone(&is_busy),
        );
        clients.retain(|client: &JoinHandle<()>| !client.is_finished());
        clients.push(thread::spawn(move || {
            // A client that goes away mid-command is not the emulator's problem.
            let _ = serve(stream, &rack, &is_stopping);
            is_busy.store(false, Ordering::SeqCst);
        }));
    }
    for client in clients {
        let _ = client.join();
    }
}

/// Takes the rack for a new client, and says whether it did. A rack takes one connection at a
/// time: another is refused, unless the one before it is just going.
fn take_rack(is_busy: &AtomicBool) -> bool {
    let begin = Instant::now();
    while is_busy.load(Ordering::SeqCst) && begin.elapsed() < BUSY_WAIT {
        thread::sleep(BUSY_INTERVAL);
    }
    !is_busy.swap(true, Ordering::SeqCst)
}

/// Answers what one client writes, until it goes or the emulator stops.
fn serve(mut stream: TcpStream, rack: &Mutex<Rack>, is_stopping: &AtomicBool) -> io::Result<()> {
    stream.set_nodelay(true)?;
    stream.set_read_timeout(Some(STOP_INTERVAL))?;
    let mut buffer = [0; BUFFER_LENGTH];
    while !is_stopping.load(Ordering::SeqCst) {
        let count = match stream.read(&mut buffer) {
            Ok(0) => return Ok(()),
            Ok(count) => count,
            Err(error)
                if matches!(
                    error.kind(),
                    ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted
                ) =>
            {
                continue;
            }
            Err(error) => return Err(error),
        };
        let answer = lock(rack).receive(&buffer[..count]);
        if !answer.is_empty() {
            stream.write_all(&answer)?;
        }
    }
    Ok(())
}

/// A test that panics while it holds the rack leaves it as it was, which is still good.
fn lock(rack: &Mutex<Rack>) -> MutexGuard<'_, Rack> {
    rack.lock().unwrap_or_else(PoisonError::into_inner)
}
