// This code is part of rfqontrol-tuner.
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

//! Helpers shared by the tests that run nodes on the twin.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rfqontrol::qblox::HardwareConfig;
use rfqontrol_tuner::{DeviceConfig, NodeConfig, SessionConfig};
use rfqontrol_twin::{Emulators, Options, Twin};

pub const CLUSTER: &str = "cluster0";
pub const TIMEOUT: Duration = Duration::from_secs(120);

/// A chip of `tests/chips/`, behind its twin.
pub struct TestChip {
    pub folder: PathBuf,
    pub twin: Emulators,
}

pub fn start_chip(name: &str) -> TestChip {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/chips")
        .join(name);
    let read = |file: &str| fs::read_to_string(folder.join(file)).unwrap();
    let options = Options {
        cluster: CLUSTER.into(),
        ..Options::default()
    };
    let twin = Twin::start_from_text(&read("chip.toml"), &read("wiring.toml"), &options).unwrap();
    TestChip { folder, twin }
}

impl TestChip {
    pub fn read(&self, file: &str) -> String {
        fs::read_to_string(self.folder.join(file)).unwrap()
    }

    /// A session of `qubits` on the chip, with the configurations a user of it would write.
    pub fn get_session_config(&self, qubits: &[&str]) -> SessionConfig {
        let (address, _) = self.twin.get_addresses();
        SessionConfig {
            qubits: qubits.iter().map(|qubit| qubit.to_string()).collect(),
            device: DeviceConfig::from_toml(&self.read("device_config.toml")).unwrap(),
            nodes: NodeConfig::from_toml(&self.read("node_config.toml")).unwrap(),
            hardware: HardwareConfig::from_json(&self.read("hardware.json")).unwrap(),
            clusters: BTreeMap::from([(CLUSTER.to_string(), address)]),
            start: None,
            output: None,
            timeout: TIMEOUT,
            depends_on: BTreeMap::new(),
        }
    }

    /// A value of the chip's true parameters, such as `resonators.q06.frequency`.
    pub fn get_true_value(&self, path: &str) -> f64 {
        let chip: toml::Value = toml::from_str(&self.read("chip.toml")).unwrap();
        path.split('.')
            .fold(&chip, |value, segment| &value[segment])
            .as_float()
            .unwrap()
    }
}
