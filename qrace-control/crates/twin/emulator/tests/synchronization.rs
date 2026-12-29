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

//! Sequencers that synchronize are started one by one, as the instrument coordinator of
//! `qblox-scheduler` starts them: module by module, asking for states in between.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::time::Duration;

use qrace_control_emulator::qblox::{ClusterConfig, ClusterEmulator, ModuleType};

const TIMEOUT: Duration = Duration::from_secs(5);
const RUNNING: &str = "OKAY;RUNNING;;;;";
const STOPPED: &str = "OKAY;STOPPED;;;;";

struct Client(BufReader<TcpStream>);

impl Client {
    fn connect(address: &str) -> Self {
        let stream = TcpStream::connect(address).unwrap();
        stream.set_read_timeout(Some(TIMEOUT)).unwrap();
        Self(BufReader::new(stream))
    }

    fn send(&mut self, command: &str) {
        self.0.get_mut().write_all(command.as_bytes()).unwrap();
        self.0.get_mut().write_all(b"\n").unwrap();
    }

    fn get_state(&mut self, slot: u32) -> String {
        self.send(&format!("SLOT{slot}:SEQuencer0:STATE?"));
        let mut line = String::new();
        self.0.read_line(&mut line).unwrap();
        line.trim_end().to_owned()
    }

    /// Gives the first sequencer of a module a program that synchronizes, and arms it.
    fn arm(&mut self, slot: u32) {
        let config = r#"{"seq_proc": {"sync_en": true, "trg": []}, "awg": [{}], "acq": [{}]}"#;
        for (command, block) in [
            ("CONFiguration", config),
            ("PROGram", "wait_sync 4\nstop\n"),
        ] {
            let length = block.len().to_string();
            let header = format!("#{}{length}", length.len());
            self.send(&format!("SLOT{slot}:SEQuencer0:{command} {header}{block}"));
        }
        self.send(&format!("SLOT{slot}:SEQuencer0:ARM"));
    }
}

fn start_emulator() -> (ClusterEmulator, Client) {
    let config = ClusterConfig {
        modules: BTreeMap::from([(2, ModuleType::Qcm), (4, ModuleType::Qrm)]),
        ..ClusterConfig::default()
    };
    let emulator = ClusterEmulator::start(&config).unwrap();
    let client = Client::connect(&emulator.get_address());
    (emulator, client)
}

#[test]
fn a_synchronized_sequencer_waits_for_those_that_are_armed() {
    let (_emulator, mut client) = start_emulator();
    client.arm(2);
    client.arm(4);

    client.send("SLOT2:SEQuencer0:START");
    assert_eq!(client.get_state(2), RUNNING);
    client.send("SLOT4:SEQuencer0:START");

    assert_eq!(client.get_state(2), STOPPED);
    assert_eq!(client.get_state(4), STOPPED);
}

#[test]
fn a_synchronized_sequencer_goes_on_once_the_armed_one_is_stopped() {
    let (_emulator, mut client) = start_emulator();
    client.arm(2);
    client.arm(4);
    client.send("SLOT2:SEQuencer0:START");
    assert_eq!(client.get_state(2), RUNNING);

    client.send("SLOT4:SEQuencer0:STOP");

    assert_eq!(client.get_state(2), STOPPED);
}
