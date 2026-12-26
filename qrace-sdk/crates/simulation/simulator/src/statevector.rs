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

//! The state a circuit leaves, as a value to ask things of.

use std::collections::BTreeMap;

use alqontrol_observables::{SparsePauliOp, get_expectation_value_of_amplitudes};
use num_complex::Complex64;
use rfqontrol_error::Result;

/// The state of some qubits: an amplitude for each value they can be measured as, at the
/// index whose bit `q` is the value of qubit `q`.
#[derive(Debug, Clone, PartialEq)]
pub struct Statevector {
    amplitudes: Vec<Complex64>,
}

impl Statevector {
    pub(crate) fn new(amplitudes: Vec<Complex64>) -> Self {
        Self { amplitudes }
    }

    /// How many qubits the state is of.
    pub fn num_qubits(&self) -> usize {
        // A state of n qubits has 2 to the power n amplitudes, a 1 with n zeros after it.
        self.amplitudes.len().trailing_zeros() as usize
    }

    /// The amplitude of each basis state: the one at index 1 is of qubit 0 at 1.
    pub fn amplitudes(&self) -> &[Complex64] {
        &self.amplitudes
    }

    /// The amplitudes themselves, with nothing copied: the state is used up.
    pub fn into_amplitudes(self) -> Vec<Complex64> {
        self.amplitudes
    }

    /// How likely each value of the qubits is to be measured, by the number the value is.
    pub fn probabilities(&self) -> Vec<f64> {
        self.amplitudes.iter().map(Complex64::norm_sqr).collect()
    }

    /// How likely each value of the qubits is to be measured, by the value as a count's key
    /// writes it: qubit 0 last. A value that is never measured is left out.
    pub fn probabilities_dict(&self) -> BTreeMap<String, f64> {
        let width = self.num_qubits();
        let mut probabilities = BTreeMap::new();
        for (value, amplitude) in self.amplitudes.iter().enumerate() {
            let probability = amplitude.norm_sqr();
            if probability > 0.0 {
                // `{:0width$b}` writes a number in binary, with zeros before it up to a width.
                probabilities.insert(format!("{value:0width$b}"), probability);
            }
        }
        probabilities
    }

    /// What the state is expected to measure of an operator: its mean over many shots.
    pub fn expectation_value(&self, operator: &SparsePauliOp) -> Result<f64> {
        get_expectation_value_of_amplitudes(&self.amplitudes, operator)
    }
}
