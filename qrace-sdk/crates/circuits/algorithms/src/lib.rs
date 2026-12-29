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

//! Ready-made circuits: the parts that quantum algorithms are put together from.
//!
//! ```
//! use qrace_sdk_algorithms::qft;
//!
//! let transform = qft(3)?;
//!
//! assert_eq!(transform.num_qubits(), 3);
//! # Ok::<(), qrace_control_error::Error>(())
//! ```

mod ansatz;
mod arithmetic;
mod fourier;
mod given;
mod grover;
mod phase;
mod preparation;
mod program;

pub use ansatz::{Entanglement, efficient_su2, qaoa_ansatz, real_amplitudes};
pub use arithmetic::{adder, multiplier};
pub use fourier::qft;
pub use grover::{grover_operator, grover_oracle, optimal_num_iterations};
pub use phase::phase_estimation;
pub use preparation::prepare_state;
