// This code is part of alqontrol.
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

//! A circuit is built and simulated through the public API alone.

use alqontrol::{
    ErrorKind, QuantumCircuit, SimulationOptions, SparsePauliOp, get_statevector, simulate,
};

#[test]
fn a_bell_pair_that_is_built_counts_only_00_and_11() {
    let mut circuit = QuantumCircuit::new(2, 2).unwrap();
    circuit.h(0).unwrap();
    circuit.cx(0, 1).unwrap();
    circuit.measure(0, 0).unwrap();
    circuit.measure(1, 1).unwrap();
    let options = SimulationOptions {
        shots: 1000,
        seed: Some(1),
        ..SimulationOptions::default()
    };

    let result = simulate(&circuit, &options).unwrap();

    let keys: Vec<&String> = result.counts.keys().collect();
    assert_eq!(keys, ["00", "11"]);
    assert!((420..=580).contains(&result.counts["00"]), "{result:?}");
}

#[test]
fn a_circuit_read_from_a_program_is_simulated_with_its_loops() {
    let text = "qubit[3] q; bit[3] c; for int i in [0:2] { x q[i]; } c = measure q;";
    let circuit = QuantumCircuit::from_qasm(text).unwrap();

    let result = simulate(&circuit, &SimulationOptions::default()).unwrap();

    assert_eq!(result.counts.get("111"), Some(&1024));
}

#[test]
fn the_state_of_a_circuit_is_read_before_it_measures() {
    let mut circuit = QuantumCircuit::new(1, 0).unwrap();
    circuit.x(0).unwrap();

    let state = get_statevector(&circuit).unwrap();
    let z = SparsePauliOp::from_list(&[("Z", 1.0)]).unwrap();

    assert_eq!(state.probabilities(), [0.0, 1.0]);
    assert_eq!(state.expectation_value(&z).unwrap(), -1.0);
}

#[test]
fn a_program_that_is_not_evaluated_yet_says_so_with_its_place() {
    let text = "qubit q;\nbit c;\nc = measure q;\nextern f(int) -> int;";
    let circuit = QuantumCircuit::from_qasm(text).unwrap();

    let refusal = simulate(&circuit, &SimulationOptions::default()).unwrap_err();

    assert_eq!(refusal.kind, ErrorKind::Unsupported);
    assert_eq!(refusal.position.map(|position| position.line), Some(4));
}
