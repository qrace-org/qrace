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

//! What a circuit is fitted to: the gates of a device, and which of its qubits are coupled.

/// A device, as the transpiler sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    /// The numbers of its qubits: `$3` of a fitted circuit is qubit 3.
    pub qubits: Vec<usize>,
    /// The pairs of qubits a gate can be on. A pair is coupled both ways round.
    pub coupling_map: Vec<(usize, usize)>,
    /// The gates it has, by their names in `stdgates.inc`, and `U`.
    pub basis_gates: Vec<String>,
}

impl Target {
    /// A device of `num_qubits` qubits, counted from 0.
    pub fn new(num_qubits: usize, coupling_map: &[(usize, usize)], basis_gates: &[&str]) -> Self {
        Self {
            qubits: (0..num_qubits).collect(),
            coupling_map: coupling_map.to_vec(),
            basis_gates: basis_gates.iter().map(|gate| (*gate).to_owned()).collect(),
        }
    }
}
