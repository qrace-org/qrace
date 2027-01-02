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

//! A gate between a session and an instrument, which the test closes.

use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::{io, thread};

/// Passes on what goes to an address and comes back, until it is closed.
pub struct Gate {
    /// Where the instrument is reached through the gate, `HOST:PORT`.
    pub address: String,
    // `Arc<Mutex>`: the thread that takes connections adds to them, and the test closes them.
    streams: Arc<Mutex<Vec<TcpStream>>>,
}

impl Gate {
    /// A gate to the instrument at `target`, `HOST:PORT`.
    pub fn open(target: &str) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap().to_string();
        let streams = Arc::new(Mutex::new(Vec::new()));
        let (target, kept) = (target.to_string(), Arc::clone(&streams));
        thread::spawn(move || {
            for stream in listener.incoming() {
                let (near, far) = (stream.unwrap(), TcpStream::connect(&target).unwrap());
                pass_on(&near, &far);
                pass_on(&far, &near);
                kept.lock().unwrap().extend([near, far]);
            }
        });
        Self { address, streams }
    }

    /// Ends each connection, so that whatever is sent after it fails.
    pub fn close(&self) {
        for stream in self.streams.lock().unwrap().iter() {
            // One that has ended already is as closed.
            let _ = stream.shutdown(Shutdown::Both);
        }
    }
}

/// Starts passing on what comes from one stream to another.
fn pass_on(from: &TcpStream, to: &TcpStream) {
    let (mut from, mut to) = (from.try_clone().unwrap(), to.try_clone().unwrap());
    thread::spawn(move || io::copy(&mut from, &mut to));
}
