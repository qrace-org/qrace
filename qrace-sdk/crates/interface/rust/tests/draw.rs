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

//! A circuit is drawn through the public API alone.

use alqontrol::{DrawOptions, QuantumCircuit, draw};

#[test]
fn a_circuit_that_is_built_is_drawn() {
    let mut circuit = QuantumCircuit::new(2, 0);
    circuit.h(0).unwrap();
    circuit.cx(0, 1).unwrap();

    let drawing = draw(&circuit, &DrawOptions::default()).unwrap();

    let expected = [
        "     ┌───┐",
        "q_0: ┤ H ├──■──",
        "     └───┘┌─┴─┐",
        "q_1: ─────┤ X ├",
        "          └───┘",
        "",
    ];
    assert_eq!(drawing, expected.join("\n"));
}

#[test]
fn a_program_that_is_not_evaluated_yet_is_not_drawn() {
    let circuit =
        QuantumCircuit::from_qasm("qubit q; bit c; c = measure q; if (c) { x q; }").unwrap();

    assert!(draw(&circuit, &DrawOptions::default()).is_err());
}
