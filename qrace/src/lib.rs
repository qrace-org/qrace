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

//! Quantum circuits, and what runs them.
//!
//! What builds, draws, simulates and sends a circuit is here by itself. The rest of qrace is in
//! modules that a feature of the same name adds: `control`, `twin`, `tuner` and `cloud`.
//!
//! ```
//! use qrace::{QuantumCircuit, SimulationOptions, simulate};
//!
//! let mut circuit = QuantumCircuit::new(2, 0)?;
//! circuit.h(0)?;
//! circuit.cx(0, 1)?;
//! circuit.measure_all()?;
//!
//! let result = simulate(&circuit, &SimulationOptions::default())?;
//! assert!(result.counts.keys().all(|bits| bits == "00" || bits == "11"));
//! # Ok::<(), qrace::Error>(())
//! ```

#[cfg(feature = "cloud")]
pub use qrace_cloud_client as cloud;
#[cfg(feature = "control")]
pub use qrace_control as control;
pub use qrace_sdk::*;
#[cfg(feature = "tuner")]
pub use qrace_tuner as tuner;
#[cfg(feature = "twin")]
pub use qrace_twin as twin;

// for by grace you have been saved through faith, and that not of yourselves; it is the gift of
// God (Ephesians 2:8)
