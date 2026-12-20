// This code is part of rfqontrol.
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

//! Measurements of two transmons and the coupler between them, as OpenQASM 3 programs that
//! rfqontrol compiles and runs on a cluster and an SPI rack with the twin behind them. Each
//! finds what tergite-twin's chip gives, from `tests/fixtures/coupler_chip.json`.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use num_complex::Complex64;
use rfqontrol::qblox::{AcquisitionValues, Cluster, HardwareConfig};
use rfqontrol::schedule::QuantumDevice;
use rfqontrol::spirack::{ModuleType as RackModuleType, SpiRack};
use rfqontrol_emulator::qblox::{ClusterConfig, DEFAULT_IDN, ModuleType};
use rfqontrol_twin::{Chip, Emulators, Twin, Wiring};
use serde_json::Value;

const DATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data");
const FIXTURE: &str = include_str!("fixtures/coupler_chip.json");
const TIMEOUT: Duration = Duration::from_secs(60);
const SHOTS: u32 = 100;
/// What lets the transmons relax between shots, in µs: five times their T1.
const RESET: u32 = 300;

fn start() -> Emulators {
    let chip = Chip::read(&Path::new(DATA).join("pair_chip.toml")).unwrap();
    let wiring = Wiring::read(&Path::new(DATA).join("pair_wiring.toml")).unwrap();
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
fn set_current(emulators: &Emulators, current: f64) {
    let mut rack = SpiRack::connect(&emulators.racks["spi"].get_port(), TIMEOUT).unwrap();
    rack.add_spi_module(1, RackModuleType::S4g).unwrap();
    rack.set_current(1, 0, current).unwrap();
}

/// Runs a program of captures `c[0]`, `c[1]` and so on, and gives the mean of each over the
/// shots.
fn run(emulators: &Emulators, program: &str) -> Vec<Complex64> {
    let read = |name: &str| std::fs::read_to_string(Path::new(DATA).join(name)).unwrap();
    let device = QuantumDevice::from_json_or_yaml(&read("device_config.yaml")).unwrap();
    let hardware = HardwareConfig::from_json_or_yaml(&read("pair_hardware_config.json")).unwrap();
    let compiled = rfqontrol::compile(program, SHOTS, &device, &hardware).unwrap();
    let instructions = &compiled.clusters["cluster"];
    let mut cluster = Cluster::connect(&emulators.cluster.get_address(), TIMEOUT).unwrap();
    cluster.prepare(instructions).unwrap();
    cluster.start(instructions).unwrap();
    cluster.wait_done(instructions, TIMEOUT).unwrap();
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
fn get_program(count: usize, transmon: &str, readout: f64, before: &str, step: &str) -> String {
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
    @rfqontrol.clock {transmon}.ro
    frame ro = newframe({transmon}_res, {readout:e}, 0.0);
    @rfqontrol.clock {transmon}.ro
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

/// The index of the reading farthest from a reference.
fn get_farthest(readings: &[Complex64], reference: Complex64) -> usize {
    let distances: Vec<f64> = readings
        .iter()
        .map(|reading| (reading - reference).norm())
        .collect();
    (0..distances.len())
        .max_by(|left, right| distances[*left].total_cmp(&distances[*right]))
        .unwrap()
}

/// A coupler's bias moves its transmons: a qubit spectroscopy of q0 at three currents of the
/// SPI rack finds the frequencies that tergite-twin's chip gives them. Its pulse is a pi pulse on
/// resonance.
#[test]
fn a_coupler_spectroscopy_finds_the_transmon_moved_by_the_bias() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    let emulators = start();
    for case in fixture["currents"].as_array().unwrap() {
        let current = case["current"].as_f64().unwrap();
        let expected = case["shifted"]["q0"][0].as_f64().unwrap();
        set_current(&emulators, current);
        let first = (expected / 1e6).round() * 1e6 - 3e6;
        let step = "set_frequency(q0_01, {first:e} + 0.25e6 * i); delay[4ns] q0_01; \
                    play(q0_01, constant(0.01, 2us));"
            .replace("{first:e}", &format!("{first:e}"));
        let program = get_program(25, "q0", 6.4995e9, "", &step);
        let readings = run(&emulators, &program);
        let found = first + 0.25e6 * get_farthest(&readings, readings[0]) as f64;
        assert!(
            (found - expected).abs() <= 0.25e6,
            "at {current} A, q0 is at {found}, and the chip has it at {expected}"
        );
    }
}

/// A flux pulse at the frequency between |11> and |20> swaps them: the swap of a slice of a
/// CZ chevron is at that frequency of tergite-twin's chip.
#[test]
fn a_cz_chevron_swaps_at_the_frequency_of_the_chip() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    let swap = fixture["swap_frequency"].as_f64().unwrap();
    let emulators = start();
    let first = (swap / 1e6).round() * 1e6 - 4e6;
    let before = "play(q0_01, constant(0.5, 40ns)); barrier q0_01, q1_01; \
                  play(q1_01, constant(0.5, 40ns));";
    let step = format!(
        "set_frequency(c01_flux, {first:e} + 1e6 * i); delay[4ns] c01_flux; \
         play(c01_flux, constant(0.2, 400ns));"
    );
    let program = get_program(9, "q1", 6.6995e9, before, &step);
    let readings = run(&emulators, &program);
    // Far from the swap, q1 stays excited.
    let unswapped = (readings[0] + readings[8]) / 2.0;
    let found = first + 1e6 * get_farthest(&readings, unswapped) as f64;
    assert!(
        (found - swap).abs() <= 0.5e6,
        "the swap is at {found}, and the chip has it at {swap}"
    );
}
