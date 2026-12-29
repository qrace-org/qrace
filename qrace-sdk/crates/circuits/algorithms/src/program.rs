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

//! A circuit written as a program, where that is shorter than calling its methods.

use qrace_control_error::Result;
use qrace_sdk_circuit::QuantumCircuit;

const HEADER: &str = "OPENQASM 3.0;\ninclude \"stdgates.inc\";\n";

/// The circuit of some statements of OpenQASM 3, with the gates of `stdgates.inc`.
pub(crate) fn get_circuit(statements: &str) -> Result<QuantumCircuit> {
    QuantumCircuit::from_qasm(&format!("{HEADER}{statements}"))
}
