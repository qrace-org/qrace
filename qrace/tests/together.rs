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

//! What one component writes, another reads: a circuit of the SDK is compiled by the control
//! library, for a device that both read from one configuration.

#![cfg(feature = "control")]

use qrace::control::qblox::HardwareConfig;
use qrace::control::schedule::QuantumDevice;
use qrace::{QuantumCircuit, Target, TranspileOptions, transpile};

const DEVICE: &str = include_str!("data/device.json");
const HARDWARE: &str = include_str!("data/hardware.json");

#[test]
fn a_circuit_that_is_fitted_to_a_device_compiles_for_its_cluster() {
    let mut circuit = QuantumCircuit::new(2, 0).unwrap();
    circuit.h(0).unwrap();
    circuit.cx(0, 1).unwrap();
    circuit.measure_all().unwrap();
    let target = Target::from_device_config(DEVICE).unwrap();
    let fitted = transpile(&circuit, &target, &TranspileOptions::default()).unwrap();

    let device = QuantumDevice::from_json_or_yaml(DEVICE).unwrap();
    let hardware = HardwareConfig::from_json_or_yaml(HARDWARE).unwrap();
    let compiled =
        qrace::control::compile(&fitted.circuit.to_qasm(), 100, &device, &hardware).unwrap();

    assert!(compiled.clusters.contains_key("cluster"));
}
