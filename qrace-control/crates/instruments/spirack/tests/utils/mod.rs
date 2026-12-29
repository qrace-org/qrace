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

// Each test file is its own crate and uses only some of this.
#![allow(dead_code)]

use std::collections::{BTreeMap, VecDeque};
use std::io::{self, Read, Write};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use qrace_control_emulator::spirack::{DacState, ModuleType as EmulatedType, Rack, RackConfig};
use qrace_control_spirack::{ModuleType, SpiRack};

pub const S4G: u8 = 2;
pub const D5A: u8 = 4;
pub const EMPTY: u8 = 7;
/// Far below a step of any span.
pub const TOLERANCE: f64 = 1e-12;

/// An emulated rack in memory, and what was written to it: one entry for each write.
#[derive(Clone)]
pub struct MemoryRack {
    rack: Arc<Mutex<Rack>>,
    written: Arc<Mutex<Vec<Vec<u8>>>>,
}

impl MemoryRack {
    /// A rack with an S4g at address 2 and a D5a at address 4.
    pub fn new() -> Self {
        let config = RackConfig {
            modules: BTreeMap::from([(S4G, EmulatedType::S4g), (D5A, EmulatedType::D5a)]),
            ..RackConfig::default()
        };
        Self::from_config(&config)
    }

    pub fn from_config(config: &RackConfig) -> Self {
        Self {
            rack: Arc::new(Mutex::new(
                Rack::new(config).expect("the addresses are valid"),
            )),
            written: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// Connects, and forgets what connecting wrote.
    pub fn connect(&self) -> SpiRack {
        let rack = SpiRack::from_stream(Box::new(self.get_stream())).expect("the rack answers");
        self.take_written();
        rack
    }

    /// Connects and adds both modules.
    pub fn connect_with_modules(&self) -> SpiRack {
        let mut rack = self.connect();
        rack.add_spi_module(S4G, ModuleType::S4g).expect("an S4g");
        rack.add_spi_module(D5A, ModuleType::D5a).expect("a D5a");
        self.take_written();
        rack
    }

    pub fn get_stream(&self) -> MemoryStream {
        MemoryStream {
            rack: self.clone(),
            answer: VecDeque::new(),
        }
    }

    pub fn is_locked(&self) -> bool {
        lock(&self.rack).is_locked()
    }

    pub fn get_dac(&self, module: u8, dac: u8) -> DacState {
        lock(&self.rack)
            .get_dac(module, dac)
            .expect("the DAC exists")
    }

    pub fn set_dac(&self, module: u8, dac: u8, state: DacState) {
        assert!(lock(&self.rack).set_dac(module, dac, state));
    }

    /// What was written since this was last asked.
    pub fn take_written(&self) -> Vec<Vec<u8>> {
        std::mem::take(&mut *lock(&self.written))
    }
}

/// The stream a client holds. A read with nothing to read times out, as a serial port's does.
pub struct MemoryStream {
    rack: MemoryRack,
    answer: VecDeque<u8>,
}

impl Read for MemoryStream {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.answer.is_empty() {
            return Err(io::Error::from(io::ErrorKind::TimedOut));
        }
        self.answer.read(buffer)
    }
}

impl Write for MemoryStream {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        lock(&self.rack.written).push(bytes.to_vec());
        self.answer.extend(lock(&self.rack.rack).receive(bytes));
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < TOLERANCE,
        "{actual} is not {expected}"
    );
}
