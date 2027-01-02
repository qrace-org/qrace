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

//! Helpers shared by the tests that run nodes on the twin.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use qrace_control::qblox::HardwareConfig;
use qrace_control::spirack::SpiConfig;
use qrace_tuner::{DeviceConfig, Limits, NodeConfig, SessionConfig};
use qrace_twin::{Emulators, Options, Twin};

mod gate;
mod snapshot;
#[allow(unused_imports)] // only some tests close the connections
pub use gate::Gate;
#[allow(unused_imports)] // not every test checks a snapshot
pub use snapshot::check_snapshot;

/// The name of the test chips' cluster.
pub const CLUSTER: &str = "cluster0";
/// How long a test's session waits for the twin.
pub const TIMEOUT: Duration = Duration::from_secs(120);

/// A chip of `tests/chips/`, behind its twin.
pub struct TestChip {
    pub folder: PathBuf,
    pub twin: Emulators,
}

/// Starts a twin of a chip of `tests/chips/`, as its files describe it.
pub fn start_chip(name: &str) -> TestChip {
    start_chip_with(name, |chip| chip)
}

/// Starts a twin of a chip of `tests/chips/` with its static ZZ, which the chips leave out to play their
/// qubits apart: the twin then plays each pair together, slower.
#[allow(dead_code)]
pub fn start_chip_with_zz(name: &str) -> TestChip {
    start_chip_with(name, |chip| {
        assert!(chip.contains("static_zz = false"));
        chip.replace("static_zz = false", "static_zz = true")
    })
}

/// Starts a twin of a chip of `tests/chips/` with its `chip.toml` changed by `edit`.
#[allow(dead_code)]
pub fn start_chip_with(name: &str, edit: impl FnOnce(String) -> String) -> TestChip {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/chips")
        .join(name);
    let read = |file: &str| fs::read_to_string(folder.join(file)).unwrap();
    let options = Options {
        cluster: CLUSTER.into(),
        ..Options::default()
    };
    let chip = edit(read("chip.toml"));
    let twin = Twin::start_from_text(&chip, &read("wiring.toml"), &options).unwrap();
    TestChip { folder, twin }
}

impl TestChip {
    /// The text of a file of the chip's folder.
    pub fn read(&self, file: &str) -> String {
        fs::read_to_string(self.folder.join(file)).unwrap()
    }

    /// A session of `qubits` on the chip, with the configurations a user of it would write.
    pub fn get_session_config(&self, qubits: &[&str]) -> SessionConfig {
        let (address, racks) = self.twin.get_addresses();
        // A chip with couplers has one rack, and tergite-tuner's SPI configuration of it.
        let spi_port = racks.values().next().cloned();
        let spi = (spi_port.as_ref())
            .map(|_| SpiConfig::from_toml(&self.read("spi_config.toml")).unwrap());
        SessionConfig {
            qubits: qubits.iter().map(|qubit| qubit.to_string()).collect(),
            couplers: Vec::new(),
            spi,
            spi_port,
            device: DeviceConfig::from_toml(&self.read("device_config.toml")).unwrap(),
            nodes: NodeConfig::from_toml(&self.read("node_config.toml")).unwrap(),
            hardware: HardwareConfig::from_json(&self.read("hardware.json")).unwrap(),
            clusters: BTreeMap::from([(CLUSTER.to_string(), address)]),
            start: None,
            output: None,
            timeout: TIMEOUT,
            depends_on: BTreeMap::new(),
            limits: None,
        }
    }

    /// Limits wide enough for every node on the chip.
    pub fn get_limits(&self) -> Limits {
        Limits::read(&self.folder.join("limits.toml")).unwrap()
    }

    /// Where the qubit's resonator dips, its transmon at `level`, read out at `amplitude` of full scale: the
    /// twin's dip pulled towards its bare frequency by the amplitude at the chip, after the feedline's gain.
    pub fn get_dip(&self, qubit: &str, level: usize, amplitude: f64) -> f64 {
        let value = |name: &str| self.get_true_value(&format!("resonators.{qubit}.{name}"));
        let gain = self.get_feedline_gain(qubit);
        let at_chip = amplitude * 10f64.powf(gain / 20.0);
        let pull = 1.0 / (1.0 + (at_chip / value("critical_amplitude")).powi(2));
        let bare = value("bare_frequency");
        let dip = value("frequency") + level as f64 * value("dispersive_shift");
        bare + (dip - bare) * pull
    }

    /// A value of the chip's true parameters, such as `resonators.q06.frequency`.
    pub fn get_true_value(&self, path: &str) -> f64 {
        let chip: toml::Value = toml::from_str(&self.read("chip.toml")).unwrap();
        let mut value = &chip;
        for segment in path.split('.') {
            value = &value[segment];
        }
        value.as_float().unwrap()
    }

    /// The gain, in dB, of the source of the feedline that reads the qubit out: 0 if it says none.
    fn get_feedline_gain(&self, qubit: &str) -> f64 {
        let wiring: toml::Value = toml::from_str(&self.read("wiring.toml")).unwrap();
        for line in wiring["feedlines"].as_array().unwrap() {
            let transmons = line["transmons"].as_array().unwrap();
            if !transmons.iter().any(|name| name.as_str() == Some(qubit)) {
                continue;
            }
            return match line["source"].get("gain") {
                Some(toml::Value::Integer(gain)) => *gain as f64,
                Some(gain) => gain.as_float().unwrap(),
                None => 0.0,
            };
        }
        panic!("no feedline reads {qubit}")
    }
}
