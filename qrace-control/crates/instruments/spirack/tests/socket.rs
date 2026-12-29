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

//! A rack on a TCP socket, which is what an emulated one is on where there is no
//! pseudo-terminal. These run on every system.

mod utils;

use std::collections::BTreeMap;
use std::net::TcpListener;
use std::time::{Duration, Instant};

use qrace_control_emulator::spirack::{
    DacState, ModuleType as EmulatedType, RackConfig, TcpRackEmulator,
};
use qrace_control_error::ErrorKind;
use qrace_control_spirack::{ModuleType, Ramp, Span, SpiRack};
use utils::{D5A, S4G, assert_close};

const TIMEOUT: Duration = Duration::from_secs(5);

fn start_emulator() -> TcpRackEmulator {
    let config = RackConfig {
        modules: BTreeMap::from([(S4G, EmulatedType::S4g), (D5A, EmulatedType::D5a)]),
        ..RackConfig::default()
    };
    TcpRackEmulator::start(&config, 0).expect("a local port")
}

#[test]
fn a_rack_on_a_socket_is_set_and_read_back() {
    let emulator = start_emulator();
    assert!(emulator.is_locked());
    assert!(emulator.get_port().starts_with("socket://127.0.0.1:"));

    let mut rack = SpiRack::connect(&emulator.get_port(), TIMEOUT).expect("the rack");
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
fn a_ramp_on_a_socket_takes_its_steps() {
    let emulator = start_emulator();
    let mut rack = SpiRack::connect(&emulator.get_port(), TIMEOUT).expect("the rack");
    rack.add_spi_module(D5A, ModuleType::D5a).expect("a D5a");
    let ramp = Ramp {
        rate: 10.0,
        max_step: 0.1,
    };
    rack.set_ramp(D5A, 2, Some(ramp)).expect("a ramp");

    let begin = Instant::now();
    rack.set_voltage(D5A, 2, 2.0).expect("a ramp to the end");

    // 2 V at 10 V a second, in twenty commands that each arrive as one.
    assert!(begin.elapsed() >= Duration::from_millis(200));
    assert_eq!(rack.get_voltage(D5A, 2), Ok(2.0));
    rack.set_dacs_zero().expect("zeros");
    assert_eq!(rack.get_voltage(D5A, 2), Ok(0.0));
}

#[test]
fn a_rack_on_a_socket_takes_one_connection_at_a_time_and_keeps_its_values() {
    let emulator = start_emulator();
    let mut first = SpiRack::connect(&emulator.get_port(), TIMEOUT).expect("the rack");
    first.add_spi_module(D5A, ModuleType::D5a).expect("a D5a");
    first.set_voltage(D5A, 3, 1.0).expect("a voltage");

    let Err(error) = SpiRack::connect(&emulator.get_port(), TIMEOUT) else {
        panic!("a second connection was taken");
    };

    assert_eq!(error.kind, ErrorKind::Connection, "{error}");
    assert!(
        error.message.contains("closed the connection")
            && error
                .message
                .ends_with("a rack takes one connection at a time"),
        "{error}"
    );
    // The first is as it was, and the port is free once it is closed.
    assert_eq!(first.get_voltage(D5A, 3), Ok(1.0));
    drop(first);
    let begin = Instant::now();
    let mut rack = loop {
        // The emulator sees the first go a moment after it is dropped.
        match SpiRack::connect(&emulator.get_port(), TIMEOUT) {
            Ok(rack) => break rack,
            Err(error) if begin.elapsed() < TIMEOUT => {
                assert_eq!(error.kind, ErrorKind::Connection)
            }
            Err(error) => panic!("the port stayed taken: {error}"),
        }
    };
    rack.add_spi_module(D5A, ModuleType::D5a).expect("a D5a");
    assert_eq!(rack.get_voltage(D5A, 3), Ok(1.0));
}

#[test]
fn a_socket_that_nothing_listens_on_is_a_connection_error() {
    // A port that was free a moment ago.
    let port = TcpListener::bind("127.0.0.1:0")
        .and_then(|listener| listener.local_addr())
        .expect("a local port")
        .port();
    let cases = [
        format!("socket://127.0.0.1:{port}"),
        "socket://".to_owned(),
        "socket://127.0.0.1".to_owned(),
        "socket://no such host:1".to_owned(),
    ];
    for port in cases {
        let error = SpiRack::connect(&port, Duration::from_millis(500))
            .err()
            .expect("nothing listens");

        assert_eq!(error.kind, ErrorKind::Connection, "{port}: {error}");
        assert!(
            error
                .message
                .starts_with(&format!("cannot connect to '{port}': ")),
            "{error}"
        );
    }
}

#[test]
fn a_socket_that_nothing_answers_on_is_a_timeout_and_one_that_goes_away_a_connection_error() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a local port");
    let port = format!("socket://{}", listener.local_addr().expect("an address"));

    let error = SpiRack::connect(&port, Duration::from_millis(300))
        .err()
        .expect("nothing answers");

    assert_eq!(error.kind, ErrorKind::Timeout, "{error}");
    assert_eq!(
        error.message,
        format!("nothing answered on '{port}' in time; is it an SPI rack?")
    );

    let emulator = start_emulator();
    let mut rack = SpiRack::connect(&emulator.get_port(), TIMEOUT).expect("the rack");
    drop(emulator);
    let error = rack.get_firmware_version().unwrap_err();
    assert_eq!(error.kind, ErrorKind::Connection, "{error}");
}
