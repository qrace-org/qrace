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

//! A quantum circuit, and the methods that build it.
//!
//! A [`QuantumCircuit`] is an OpenQASM 3 program. A method that adds a gate adds a statement to
//! the program, reading a program is parsing it, and writing one loses nothing of it.
//!
//! ```
//! use qrace_sdk_circuit::QuantumCircuit;
//!
//! let mut circuit = QuantumCircuit::new(2, 2)?;
//! circuit.h(0)?;
//! circuit.cx(0, 1)?;
//! circuit.measure(0, 0)?;
//! circuit.measure(1, 1)?;
//!
//! assert!(circuit.to_qasm().ends_with("h q[0];\ncx q[0], q[1];\nc[0] = measure q[0];\nc[1] = measure q[1];\n"));
//! # Ok::<(), qrace_control_error::Error>(())
//! ```

mod blocks;
mod circuit;
mod conditions;
mod qasm2;
mod reading;
mod rewriting;
mod sources;
mod syntax;
mod writing;

pub use circuit::QuantumCircuit;
pub use qasm2::convert_qasm2;
pub use qrace_sdk_evaluator::Register;
pub use reading::{format_qasm, parse_qasm};
