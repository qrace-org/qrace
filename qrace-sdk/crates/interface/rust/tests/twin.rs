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

//! A circuit gives the same counts simulated and on qrace-control's twin of a chip, from
//! `examples/twin/`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use qrace_control::qblox::{AcquisitionValues, Cluster, HardwareConfig};
use qrace_control::schedule::QuantumDevice;
use qrace_control_emulator::qblox::{ClusterConfig, DEFAULT_IDN, ModuleType};
use qrace_sdk::{
    Counts, QuantumCircuit, SimulationOptions, Target, TranspileOptions, get_counts_of_shots,
    simulate, transpile,
};
use qrace_twin::{Chip, Emulators, Twin, Wiring};

const CLUSTER: &str = "cluster";
const SHOTS: u32 = 500;
const TIMEOUT: Duration = Duration::from_secs(60);

#[test]
fn a_bell_pair_is_counted_on_the_twin_as_it_is_simulated() {
    let bell = "qubit[2] q; bit[2] c; h q[0]; cx q[0], q[1]; c = measure q;";
    assert_twin_agrees(bell);
}

#[test]
fn a_bell_pair_agrees_in_the_x_basis_too() {
    let bell = "qubit[2] q; bit[2] c; h q[0]; cx q[0], q[1]; h q; c = measure q;";
    assert_twin_agrees(bell);
}

#[test]
fn a_search_finds_the_same_value_on_the_twin() {
    let search = "qubit[2] q; bit[2] c;
        h q; x q[0]; cz q[0], q[1]; x q[0];
        h q; x q; cz q[0], q[1]; x q; h q;
        c = measure q;";
    assert_twin_agrees(search);
}

#[test]
fn a_qubit_is_flipped_on_the_twin_only_where_another_was_1() {
    let copied = "qubit[2] q; bit[2] c; h q[0]; c[0] = measure q[0]; if (c[0]) { x q[1]; }
        c[1] = measure q[1];";
    assert_twin_agrees(copied);
}

/// Asserts that at most one shot in ten differs between a simulation and the twin, whose gates
/// and readout are as good as a chip's.
fn assert_twin_agrees(program: &str) {
    let circuit =
        QuantumCircuit::from_qasm(&format!("include \"stdgates.inc\"; {program}")).unwrap();
    let options = SimulationOptions {
        shots: u64::from(SHOTS),
        seed: Some(1),
        ..SimulationOptions::default()
    };
    let simulated = simulate(&circuit, &options).unwrap().counts;

    let measured = run_on_twin(&circuit);

    let difference = count_differing_shots(&simulated, &measured);
    assert!(
        difference <= u64::from(SHOTS) / 10,
        "{simulated:?} simulated, and {measured:?} on the twin"
    );
}

/// Fits a circuit to the chip, runs it there, and counts what it measured.
fn run_on_twin(circuit: &QuantumCircuit) -> Counts {
    let device_config = read("device.json");
    let target = Target::from_device_config(&device_config).unwrap();
    let fitted = transpile(circuit, &target, &TranspileOptions::default()).unwrap();

    let device = QuantumDevice::from_json_or_yaml(&device_config).unwrap();
    let hardware = HardwareConfig::from_json_or_yaml(&read("hardware.json")).unwrap();
    let program = fitted.circuit.to_qasm();
    let compiled = qrace_control::compile(&program, SHOTS, &device, &hardware).unwrap();
    let instructions = &compiled.clusters[CLUSTER];

    let twin = start_twin();
    let mut cluster = Cluster::connect(&twin.cluster.get_address(), TIMEOUT).unwrap();
    cluster.prepare(instructions).unwrap();
    cluster.start(instructions).unwrap();
    cluster.wait_done(instructions, TIMEOUT).unwrap();
    let mut measured = BTreeMap::new();
    for (bit, result) in cluster.get_results(instructions).unwrap() {
        if let AcquisitionValues::Thresholded(values) = result.values {
            measured.insert(bit, values);
        }
    }
    get_counts_of_shots(&fitted.circuit, &measured).unwrap()
}

fn start_twin() -> Emulators {
    let chip = Chip::read(&get_path("chip.toml")).unwrap();
    let wiring = Wiring::read(&get_path("wiring.toml")).unwrap();
    let config = ClusterConfig {
        port: 0,
        idn: DEFAULT_IDN.to_owned(),
        modules: BTreeMap::from([
            (2, ModuleType::QcmRf),
            (4, ModuleType::QrmRf),
            (6, ModuleType::Qcm),
        ]),
    };
    Twin::start(chip, wiring, CLUSTER, &config).unwrap()
}

/// How many shots of one run would have to give another value for its counts to be the other's.
fn count_differing_shots(counts: &Counts, other: &Counts) -> u64 {
    let mut difference = 0;
    for (value, count) in counts {
        let other_count = other.get(value).unwrap_or(&0);
        difference += count.saturating_sub(*other_count);
    }
    difference
}

fn read(file: &str) -> String {
    std::fs::read_to_string(get_path(file)).unwrap()
}

fn get_path(file: &str) -> PathBuf {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../examples/twin");
    Path::new(folder).join(file)
}
