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

//! Quantum circuits as OpenQASM 3 programs: built, drawn and simulated.
//!
//! A [`QuantumCircuit`] is built with Qiskit's methods and is an OpenQASM 3 program underneath.
//! [`draw`] draws it for a terminal, and [`simulate`] runs it with exact gates and counts what it
//! measures.
//!
//! ```
//! use alqontrol::{QuantumCircuit, SimulationOptions, simulate};
//!
//! let mut circuit = QuantumCircuit::new(2, 0);
//! circuit.h(0)?;
//! circuit.cx(0, 1)?;
//! circuit.measure_all()?;
//!
//! let result = simulate(&circuit, &SimulationOptions::default())?;
//!
//! assert_eq!(result.counts.values().sum::<u64>(), 1024);
//! # Ok::<(), alqontrol::Error>(())
//! ```

pub use alqontrol_circuit::{QuantumCircuit, Register};
pub use alqontrol_diagram::DrawOptions;
pub use alqontrol_simulator::{Complex64, Counts, SimulationOptions, SimulationResult};
pub use rfqontrol_error::{Error, ErrorKind, Position, Result};

/// What a program comes to: its gates and measurements, on numbered qubits and bits.
pub mod evaluator {
    pub use alqontrol_evaluator::*;
}

/// A circuit as text for a terminal, drawn as Qiskit draws one: a line a qubit, a double line a
/// register of bits.
///
/// What a loop or a gate definition of the program does is drawn gate by gate.
pub fn draw(circuit: &QuantumCircuit, options: &DrawOptions) -> Result<String> {
    let evaluation = alqontrol_evaluator::evaluate(circuit.get_program())?;
    Ok(alqontrol_diagram::draw(&evaluation, options))
}

/// Runs a circuit `shots` times with exact gates, and counts what its bits measured.
///
/// A key of the counts has a character a bit, the first bit last: a circuit that flips qubit 0
/// of two and measures both counts `01`.
pub fn simulate(circuit: &QuantumCircuit, options: &SimulationOptions) -> Result<SimulationResult> {
    let evaluation = alqontrol_evaluator::evaluate(circuit.get_program())?;
    alqontrol_simulator::simulate(&evaluation, options)
}

/// The state a circuit that neither measures nor resets leaves: the amplitude of each value
/// of its qubits, by the number the value is, where bit `q` of the number is qubit `q`.
pub fn get_statevector(circuit: &QuantumCircuit) -> Result<Vec<Complex64>> {
    let evaluation = alqontrol_evaluator::evaluate(circuit.get_program())?;
    alqontrol_simulator::get_statevector(&evaluation)
}

/// A program written the one way the library writes OpenQASM 3: a statement a line, blocks
/// indented by four spaces. Comments are not kept.
pub fn format_qasm(text: &str) -> Result<String> {
    let program = rfqontrol_qasm::parse(text)?;
    Ok(program.to_string())
}
