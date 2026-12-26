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

//! Runs what a program comes to on a state of its qubits, and counts what it measures.
//!
//! [`simulate`] runs a circuit shot by shot. Gates are their matrices, with no noise.
//! [`get_statevector`] gives the state a circuit without measurements leaves.
//!
//! ```
//! use alqontrol_simulator::{SimulationOptions, simulate};
//!
//! let bell = "qubit[2] q; bit[2] c; h q[0]; cx q[0], q[1]; c = measure q;";
//! let evaluation = alqontrol_evaluator::evaluate(&rfqontrol_qasm::parse(bell)?)?;
//! let options = SimulationOptions { shots: 1000, seed: Some(7), ..SimulationOptions::default() };
//!
//! let result = simulate(&evaluation, &options)?;
//!
//! assert_eq!(result.counts.keys().collect::<Vec<_>>(), ["00", "11"]);
//! # Ok::<(), rfqontrol_error::Error>(())
//! ```

mod counts;
mod random;
mod shots;
mod simulate;
mod state;

pub use counts::Counts;
pub use num_complex::Complex64;
pub use simulate::{SimulationOptions, SimulationResult, get_statevector, simulate};
