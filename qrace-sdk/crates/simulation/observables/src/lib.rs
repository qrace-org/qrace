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

//! Pauli operators, and what a state or the counts of a circuit are expected to measure of one.
//!
//! A [`SparsePauliOp`] is a sum of Pauli strings with a number each, as `ZZ + 0.5 * XI`.
//! What it is expected to measure is its mean over many shots.
//!
//! ```
//! use qrace_sdk_observables::{Complex64, SparsePauliOp, get_expectation_value_of_amplitudes};
//!
//! let operator = SparsePauliOp::from_list(&[("Z", 1.0)])?;
//! let one = [Complex64::ZERO, Complex64::ONE];
//!
//! assert_eq!(get_expectation_value_of_amplitudes(&one, &operator)?, -1.0);
//! # Ok::<(), qrace_control_error::Error>(())
//! ```

mod expectation;
mod pauli;

pub use expectation::{
    apply_operator, get_expectation_value_of_amplitudes, get_expectation_value_of_counts,
};
pub use num_complex::Complex64;
pub use pauli::SparsePauliOp;
