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

//! A circuit written as a program, where that is shorter than calling its methods.

use alqontrol_circuit::QuantumCircuit;
use rfqontrol_error::Result;

const HEADER: &str = "OPENQASM 3.0;\ninclude \"stdgates.inc\";\n";

/// The circuit of some statements of OpenQASM 3, with the gates of `stdgates.inc`.
pub(crate) fn get_circuit(statements: &str) -> Result<QuantumCircuit> {
    QuantumCircuit::from_qasm(&format!("{HEADER}{statements}"))
}
