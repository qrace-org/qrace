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

//! Runs a program on a state of its qubits, and counts what it measures.
//!
//! [`simulate`] runs a program shot by shot. Gates are their matrices, and a [`NoiseModel`]
//! says what goes wrong after them.
//! [`get_statevector`] gives the state a program without measurements leaves, as a
//! [`Statevector`] to ask probabilities and expectation values of. [`get_expectation_value`] gives
//! one of those with no state asked for, and [`get_gradient`] how fast it grows with the inputs
//! of a program.
//!
//! ```
//! use qrace::{QuantumCircuit, SimulationOptions, simulate};
//!
//! let bell = "qubit[2] q; bit[2] c; h q[0]; cx q[0], q[1]; c = measure q;";
//! let circuit = QuantumCircuit::from_qasm(bell)?;
//! let options = SimulationOptions { shots: 1000, seed: Some(7), ..SimulationOptions::default() };
//!
//! let result = simulate(&circuit, &options)?;
//!
//! assert_eq!(result.counts.keys().collect::<Vec<_>>(), ["00", "11"]);
//! # Ok::<(), qrace::Error>(())
//! ```

mod counts;
mod device;
mod expectation;
mod gradient;
mod idle;
mod measured;
mod noise;
mod qubits;
mod random;
mod shots;
mod simulate;
mod stabilizers;
mod state;
mod statevector;
mod turns;

pub use counts::Counts;
#[cfg(not(target_family = "wasm"))]
pub(crate) use counts::get_key;
pub(crate) use expectation::{estimate_expectation_value, get_expectation_value};
pub(crate) use gradient::get_gradient;
pub(crate) use measured::get_counts_of_shots;
pub use noise::{LocalNoise, NoiseModel, Relaxation};
pub use simulate::{SimulationOptions, SimulationResult};
pub(crate) use simulate::{get_statevector, simulate};
pub use statevector::Statevector;
