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

//! The circuits tergite-backend sends, each with the device it is compiled for, and the
//! hardware they run on: the corpus of `tests/reference/backend_corpus.py`.

#![allow(dead_code)] // not every test uses every part

use std::path::{Path, PathBuf};
use std::process::Command;

use qrace_control::qblox::HardwareConfig;
use qrace_control::schedule::{ConversionOptions, QuantumDevice};
use serde_json::Value;

/// How many times a circuit is run
pub const REPETITIONS: u32 = 1024;
/// The length of `dt`, in seconds, as tergite-backend gives it
pub const TIME_STEP: f64 = 1e-9;

/// The options tergite-backend converts a circuit with, for a device
pub fn get_options(device: &QuantumDevice) -> ConversionOptions {
    let mut options = ConversionOptions::default();
    options.time_step = Some(TIME_STEP);
    options.device = Some(device.clone());
    options
}

pub struct Case {
    pub name: String,
    pub device: usize,
    pub circuit: String,
}

pub struct Corpus {
    pub devices: Vec<QuantumDevice>,
    pub hardware: HardwareConfig,
    pub cases: Vec<Case>,
}

/// A file of the repository's
pub fn get_path(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .join(path)
}

/// Reads the corpus; `xz` decompresses it.
pub fn read() -> Corpus {
    let folder = get_path("tests/reference/backend_corpus");
    let output = Command::new("xz")
        .arg("-dc")
        .arg(folder.join("corpus.json.xz"))
        .output()
        .expect("xz, to decompress the corpus");
    assert!(
        output.status.success(),
        "xz: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let corpus: Value = serde_json::from_slice(&output.stdout).expect("the corpus' JSON");
    let devices = corpus["devices"]
        .as_array()
        .expect("devices")
        .iter()
        .map(|device| serde_json::from_value(device.clone()).expect("a device"))
        .collect();
    let cases = corpus["cases"]
        .as_array()
        .expect("cases")
        .iter()
        .map(|case| Case {
            name: case["name"].as_str().expect("a name").to_owned(),
            device: case["device"].as_u64().expect("a device") as usize,
            circuit: case["circuit"].as_str().expect("a circuit").to_owned(),
        })
        .collect();
    let hardware = std::fs::read_to_string(folder.join("hardware.json")).expect("the hardware");
    Corpus {
        devices,
        hardware: HardwareConfig::from_json_or_yaml(&hardware).expect("a hardware config"),
        cases,
    }
}
