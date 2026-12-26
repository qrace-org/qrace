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

//! Builds a Bell pair, draws it, runs it and writes it as OpenQASM 3.
//!
//! `cargo run -p alqontrol --example bell`

use alqontrol::{DrawOptions, QuantumCircuit, SimulationOptions, draw, simulate};

fn main() -> alqontrol::Result<()> {
    let mut circuit = QuantumCircuit::new(2, 2)?;
    circuit.h(0)?;
    circuit.cx(0, 1)?;
    circuit.measure(0, 0)?;
    circuit.measure(1, 1)?;

    print!("{}", draw(&circuit, &DrawOptions::default())?);

    let options = SimulationOptions {
        shots: 1000,
        ..SimulationOptions::default()
    };
    let result = simulate(&circuit, &options)?;
    for (bits, count) in &result.counts {
        println!("{bits}: {count}");
    }

    print!("{}", circuit.to_qasm());
    Ok(())
}
