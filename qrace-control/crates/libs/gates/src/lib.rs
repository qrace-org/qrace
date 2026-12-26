// This code is part of rfqontrol.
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

//! The maths of gates: what a gate does as a matrix, and the gates a matrix is taken apart into.
//!
//! [`one_qubit`] has the matrices of the gates on one qubit of `stdgates.inc`, their inverses and
//! powers, and a matrix as rotations about z, y and z. [`two_qubits`] takes a matrix on two
//! qubits apart into `CNOT` and gates on one qubit. [`diagonal`] finds eigenvectors.

pub mod diagonal;
pub mod one_qubit;
pub mod two_qubits;
