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

//! Fits a circuit to a device, as Qiskit's transpiler does.
//!
//! A [`Target`] says which gates a device has and which of its qubits are coupled. [`transpile`]
//! gives a circuit that does the same with those gates, on those qubits:
//!
//! 1. every gate is opened into gates on one qubit and `cx` (`opening`, `controls`),
//! 2. each qubit of the circuit is placed on one of the device (`layout`, `groups`),
//! 3. qubits that are to meet are swapped next to one another (`routing`, `couplings`),
//! 4. gates that follow one another are merged (`merging`),
//! 5. what is left is written in the gates of the target (`basis`),
//! 6. the qubits it uses are reset first (`resetting`).
//!
//! ```
//! use qrace_sdk_circuit::QuantumCircuit;
//! use qrace_sdk_transpiler::{Target, TranspileOptions, transpile};
//!
//! let mut circuit = QuantumCircuit::new(3, 0)?;
//! circuit.h(0)?;
//! circuit.cx(0, 1)?;
//! circuit.cx(0, 2)?;
//! let target = Target::new(3, &[(0, 1), (1, 2)], &["rx", "ry", "rz", "cz"]);
//!
//! let fitted = transpile(&circuit, &target, &TranspileOptions::default())?;
//!
//! assert_eq!(fitted.circuit.count_ops()?["cz"], 2);
//! assert_eq!(fitted.initial_layout[0], 1);
//! # Ok::<(), qrace_control_error::Error>(())
//! ```

mod basis;
mod controls;
mod couplings;
mod groups;
mod layout;
mod merging;
mod opening;
mod resetting;
mod routing;
mod step;
mod target;
mod transpile;

pub use target::{MAX_TARGET_QUBITS, Target};
pub use transpile::{FittedCircuit, TranspileOptions, transpile};
