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

//! A rack behind a serial port: an emulated one on a pseudo-terminal.

#![cfg(unix)]

mod utils;

use std::collections::BTreeMap;
use std::fs::File;
use std::io::Write;
use std::thread;
use std::time::{Duration, Instant};

use qrace_control_emulator::spirack::{
    DacState, ModuleType as EmulatedType, RackConfig, RackEmulator,
};
use qrace_control_error::ErrorKind;
use qrace_control_spirack::{ModuleType, Span, SpiRack};
use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};
use rustix::termios::ioctl_tiocexcl;
use utils::{D5A, S4G, assert_close};

const TIMEOUT: Duration = Duration::from_secs(5);

fn start_emulator() -> RackEmulator {
    let config = RackConfig {
        modules: BTreeMap::from([(S4G, EmulatedType::S4g), (D5A, EmulatedType::D5a)]),
        ..RackConfig::default()
    };
    RackEmulator::start(&config).expect("a pseudo-terminal")
}

#[test]
fn a_rack_on_a_serial_port_is_set_and_read_back() {
    let emulator = start_emulator();
    assert!(emulator.is_locked());

    let mut rack = SpiRack::connect(emulator.get_port(), TIMEOUT).expect("the rack");
    rack.add_spi_module(S4G, ModuleType::S4g).expect("an S4g");
    rack.add_spi_module(D5A, ModuleType::D5a).expect("a D5a");
    rack.set_current(S4G, 0, 1.5e-3).expect("a current");
    rack.set_voltage(D5A, 15, -0.25).expect("a voltage");
    rack.set_span(D5A, 15, Span::Range2VBi).expect("a span");

    assert!(!emulator.is_locked());
    assert_eq!(rack.get_firmware_version().as_deref(), Ok("v1.0"));
    assert_eq!(rack.get_temperature(), Ok(25.0));
    let step = rack.get_stepsize(S4G, 0).expect("a step");
    assert!((rack.get_current(S4G, 0).expect("a current") - 1.5e-3).abs() < step);
    assert_close(rack.get_voltage(D5A, 15).expect("a voltage"), -0.25);
    assert_eq!(
        emulator.get_dac(D5A, 15),
        Some(DacState {
            span: 4,
            code: 7 << 14
        })
    );
}

#[test]
fn a_rack_keeps_what_it_was_set_to_between_connections() {
    let emulator = start_emulator();
    {
        let mut rack = SpiRack::connect(emulator.get_port(), TIMEOUT).expect("the rack");
        rack.add_spi_module(D5A, ModuleType::D5a).expect("a D5a");
        rack.set_voltage(D5A, 3, 1.0).expect("a voltage");
    }

    let mut rack = SpiRack::connect(emulator.get_port(), TIMEOUT).expect("the rack again");
    rack.add_spi_module(D5A, ModuleType::D5a).expect("a D5a");

    assert_eq!(rack.get_voltage(D5A, 3), Ok(1.0));
    assert_eq!(rack.get_voltage(D5A, 4), Ok(0.0));
}

#[test]
fn a_rack_takes_one_connection_at_a_time() {
    let emulator = start_emulator();
    let first = SpiRack::connect(emulator.get_port(), TIMEOUT).expect("the rack");

    let Err(error) = SpiRack::connect(emulator.get_port(), TIMEOUT) else {
        panic!("a second connection was taken");
    };

    assert_eq!(error.kind, ErrorKind::Connection, "{error}");
    assert!(error.message.contains("is in use"), "{error}");
    assert!(
        error
            .message
            .ends_with("a rack takes one connection at a time"),
        "{error}"
    );
    // The refused one sent nothing, and the port is free once the first is closed.
    drop(first);
    let mut rack = SpiRack::connect(emulator.get_port(), TIMEOUT).expect("the rack");
    rack.add_spi_module(S4G, ModuleType::S4g).expect("an S4g");
    assert_eq!(rack.get_current(S4G, 0), Ok(0.0));
}

#[test]
fn an_emulated_rack_is_free_after_a_client_that_was_killed() {
    let emulator = start_emulator();
    let mut killed = File::options()
        .read(true)
        .write(true)
        .open(emulator.get_port())
        .expect("the port");
    ioctl_tiocexcl(&killed).expect("exclusive mode");
    killed.write_all(b"u").expect("a command");
    let deadline = Instant::now() + TIMEOUT;
    while emulator.is_locked() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(1));
    }
    drop(killed);

    SpiRack::connect(emulator.get_port(), TIMEOUT).expect("the rack");
}

#[test]
fn a_port_that_is_not_there_is_a_connection_error() {
    let error = SpiRack::connect("/dev/qrace-control-no-such-port", TIMEOUT)
        .err()
        .expect("no such port");

    assert_eq!(error.kind, ErrorKind::Connection);
    assert!(
        error
            .message
            .starts_with("cannot open the serial port '/dev/qrace-control-no-such-port': "),
        "{error}"
    );
}

#[test]
fn a_port_that_nothing_answers_on_is_a_timeout() {
    // A pseudo-terminal with nothing reading the other end.
    let other_end = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY).expect("a pseudo-terminal");
    grantpt(&other_end).expect("grantpt");
    unlockpt(&other_end).expect("unlockpt");
    let port = ptsname(&other_end, Vec::new())
        .expect("a name")
        .into_string()
        .expect("a path");

    let start = Instant::now();
    let error = SpiRack::connect(&port, Duration::from_millis(300))
        .err()
        .expect("nothing answers");

    assert_eq!(error.kind, ErrorKind::Timeout);
    assert_eq!(
        error.message,
        format!("nothing answered on '{port}' in time; is it an SPI rack?")
    );
    assert!(start.elapsed() >= Duration::from_millis(300));
    assert!(start.elapsed() < TIMEOUT);
}
