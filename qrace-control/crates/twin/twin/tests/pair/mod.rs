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

//! Two transmons and a coupler between them behind a twin, and programs that measure them.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use num_complex::Complex64;
use qrace_control::qblox::{AcquisitionValues, Cluster, HardwareConfig};
use qrace_control::schedule::QuantumDevice;
use qrace_control::spirack::{ModuleType as RackModuleType, SpiRack};
use qrace_twin::emulator::qblox::{ClusterConfig, DEFAULT_IDN, ModuleType};
use qrace_twin::{Chip, Emulators, Twin, Wiring};

pub const DATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data");
pub const TIMEOUT: Duration = Duration::from_secs(60);
/// How long a run may take.
pub const RUN_TIMEOUT: Duration = Duration::from_secs(1800);
/// What lets the transmons relax between shots, in µs: five times their T1.
pub const RESET: u32 = 300;

pub fn start() -> Emulators {
    start_wired(get_wiring())
}

/// The wiring of the pair.
pub fn get_wiring() -> Wiring {
    Wiring::read(&Path::new(DATA).join("pair_wiring.toml")).unwrap()
}

/// Starts the pair's chip behind a wiring.
pub fn start_wired(wiring: Wiring) -> Emulators {
    let chip = Chip::read(&Path::new(DATA).join("pair_chip.toml")).unwrap();
    let config = ClusterConfig {
        port: 0,
        idn: DEFAULT_IDN.to_owned(),
        modules: BTreeMap::from([
            (2, ModuleType::QcmRf),
            (4, ModuleType::QrmRf),
            (6, ModuleType::Qcm),
        ]),
    };
    Twin::start(chip, wiring, "cluster", &config).unwrap()
}

/// Sets the current of the coupler's bias through the SPI rack, in amperes.
pub fn set_current(emulators: &Emulators, current: f64) {
    let mut rack = SpiRack::connect(&emulators.racks["spi"].get_port(), TIMEOUT).unwrap();
    rack.add_spi_module(1, RackModuleType::S4g).unwrap();
    rack.set_current(1, 0, current).unwrap();
}

/// The text of a file of the tests' data.
pub fn read(name: &str) -> String {
    std::fs::read_to_string(Path::new(DATA).join(name)).unwrap()
}

/// Runs a program of captures `c[0]`, `c[1]` and so on, and gives the mean of each over its
/// shots.
pub fn run(emulators: &Emulators, program: &str, shots: u32) -> Vec<Complex64> {
    run_with_hardware(
        emulators,
        program,
        shots,
        &read("pair_hardware_config.json"),
    )
}

/// As [`run`], with the text of another hardware configuration.
pub fn run_with_hardware(
    emulators: &Emulators,
    program: &str,
    shots: u32,
    hardware: &str,
) -> Vec<Complex64> {
    let device = QuantumDevice::from_json_or_yaml(&read("device_config.yaml")).unwrap();
    let hardware = HardwareConfig::from_json_or_yaml(hardware).unwrap();
    let compiled = qrace_control::compile(program, shots, &device, &hardware).unwrap();
    let instructions = &compiled.clusters["cluster"];
    let mut cluster = Cluster::connect(&emulators.cluster.get_address(), RUN_TIMEOUT).unwrap();
    cluster.prepare(instructions).unwrap();
    cluster.start(instructions).unwrap();
    cluster.wait_done(instructions, RUN_TIMEOUT).unwrap();
    let mut values = BTreeMap::new();
    for (label, result) in cluster.get_results(instructions).unwrap() {
        let AcquisitionValues::Iq(points) = result.values else {
            panic!("{label} is not a point in the IQ plane");
        };
        let index: usize = label[2..label.len() - 1].parse().unwrap();
        values.insert(
            index,
            points.iter().sum::<Complex64>() / points.len() as f64,
        );
    }
    values.into_values().collect()
}

/// A program of `count` steps, each `step` with `i` the index of the step, after the drives
/// and flux pulses `before` each step, then a readout of a transmon at a frequency into
/// `c[i]`.
pub fn get_program(count: usize, transmon: &str, readout: f64, before: &str, step: &str) -> String {
    let frames = "q0_01, q1_01, c01_flux, ro, acquire";
    format!(
        "OPENQASM 3;
defcalgrammar \"openpulse\";
bit[{count}] c;
cal {{
    port q0_mw;
    port q1_mw;
    port {transmon}_res;
    port c01_fl;
    frame q0_01 = newframe(q0_mw, 4.8e9, 0.0);
    frame q1_01 = newframe(q1_mw, 4.5e9, 0.0);
    frame c01_flux = newframe(c01_fl, 0.0, 0.0);
    @qrace.clock {transmon}.ro
    frame ro = newframe({transmon}_res, {readout:e}, 0.0);
    @qrace.clock {transmon}.ro
    frame acquire = newframe({transmon}_res, {readout:e}, 0.0);
}}
cal {{
    for int i in [0:{last}] {{
        delay[{RESET}us] {frames};
        barrier {frames};
        {before}
        barrier {frames};
        {step}
        barrier {frames};
        play(ro, constant(0.05, 1200ns));
        delay[100ns] acquire;
        c[i] = capture_v1(acquire, 1us);
    }}
}}
",
        last = count - 1,
    )
}
