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

//! The ports of the modules of an emulated cluster, as the driver of `qblox-instruments` uses
//! them. They are fixed, so one test binds those of slots 19 and 20 and no other does.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, TcpStream};
use std::time::Duration;

use qrace_control_emulator::qblox::{
    ClusterConfig, ClusterEmulator, MODULE_PORT_OFFSET, ModuleType,
};

const TIMEOUT: Duration = Duration::from_secs(5);

struct Client(BufReader<TcpStream>);

impl Client {
    fn connect(address: impl std::net::ToSocketAddrs) -> Self {
        let stream = TcpStream::connect(address).unwrap();
        stream.set_read_timeout(Some(TIMEOUT)).unwrap();
        Self(BufReader::new(stream))
    }

    fn send(&mut self, command: &str) {
        let command = format!("{command}\n");
        self.0.get_mut().write_all(command.as_bytes()).unwrap();
    }

    fn ask(&mut self, query: &str) -> String {
        self.send(query);
        let mut line = String::new();
        self.0.read_line(&mut line).unwrap();
        line.trim_end().to_owned()
    }
}

#[test]
fn each_module_answers_on_its_own_port() {
    let config = ClusterConfig {
        modules: BTreeMap::from([(19, ModuleType::Qcm), (20, ModuleType::Qrm)]),
        ..ClusterConfig::default()
    };
    let mut emulator = ClusterEmulator::start(&config).unwrap();
    emulator.open_module_ports().unwrap();
    let mut cluster = Client::connect(emulator.get_address());
    let mut first = Client::connect((Ipv4Addr::LOCALHOST, MODULE_PORT_OFFSET + 19));
    let mut second = Client::connect((Ipv4Addr::LOCALHOST, MODULE_PORT_OFFSET + 20));

    // A command without a slot is for the module of the port.
    second.send("AFE:GAIN:INAMP0 6");
    assert_eq!(second.ask("AFE:GAIN:INAMP0?"), "6");
    assert_eq!(cluster.ask("SLOT20:AFE:GAIN:INAMP0?"), "6");
    assert_eq!(first.ask("AFE:GAIN:INAMP0?"), "0");
    first.send("SEQuencer:ARM");
    assert_eq!(first.ask("SEQuencer5:STATE?"), "OKAY;ARMED;;;;");
    assert_eq!(second.ask("SEQuencer5:STATE?"), "OKAY;IDLE;;;;");
    assert_eq!(first.ask("SLOT19:SEQuencer0:STATE?"), "OKAY;ARMED;;;;");

    // What the whole cluster answers, it answers on every port.
    assert_eq!(first.ask("*IDN?"), cluster.ask("*IDN?"));
    assert_eq!(cluster.ask("BP:MODules?"), (3 << 18).to_string());

    // Each port has an error queue of its own.
    first.send("NOTHing");
    assert_eq!(first.ask("SYSTem:ERRor:COUNt?"), "1");
    assert_eq!(second.ask("SYSTem:ERRor:COUNt?"), "0");
    assert_eq!(cluster.ask("SYSTem:ERRor:COUNt?"), "0");
    assert!(first.ask("SYSTem:ERRor:NEXT?").contains("NOTHing"));

    // The ports are taken until the emulator stops.
    let mut other = ClusterEmulator::start(&config).unwrap();
    let error = other.open_module_ports().unwrap_err();
    assert!(error.to_string().contains("port 25019"), "{error}");
    drop(emulator);
    other.open_module_ports().unwrap();
}
