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

//! A sum of Pauli strings.

use rfqontrol_error::{Error, ErrorKind, Result};

/// The most qubits a Pauli string is on: a bit for each in one number.
const MAX_QUBITS: usize = 64;

/// A sum of Pauli strings, each with a number: `ZZ + 0.5 * XI`.
///
/// A string has a letter a qubit, `I`, `X`, `Y` or `Z`, with qubit 0 last, as the bits of a
/// count's key are and as Qiskit writes one.
#[derive(Debug, Clone, PartialEq)]
pub struct SparsePauliOp {
    num_qubits: usize,
    terms: Vec<Term>,
}

/// One Pauli string, and the number it is multiplied by.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Term {
    pub(crate) label: String,
    pub(crate) coefficient: f64,
    /// The bit of each qubit the string flips: those with an X or a Y.
    pub(crate) flips: u64,
    /// The bit of each qubit whose 1 changes the sign: those with a Z or a Y.
    pub(crate) signs: u64,
    pub(crate) y_count: u32,
}

impl SparsePauliOp {
    /// The sum of some Pauli strings, each with its number: `[("ZZ", 1.0), ("XI", 0.5)]`.
    ///
    /// The strings are as long as one another, and are of the letters `I`, `X`, `Y` and `Z`.
    pub fn from_list(list: &[(&str, f64)]) -> Result<Self> {
        let Some((first, _)) = list.first() else {
            return Err(get_invalid(
                "an operator has one Pauli string or more".to_owned(),
            ));
        };
        let num_qubits = first.chars().count();
        check_qubit_count(num_qubits)?;
        let mut terms = Vec::with_capacity(list.len());
        for (label, coefficient) in list {
            terms.push(get_term(label, *coefficient, num_qubits)?);
        }
        Ok(Self { num_qubits, terms })
    }

    /// How many qubits the operator is on.
    pub fn num_qubits(&self) -> usize {
        self.num_qubits
    }

    /// The Pauli strings with their numbers, as [`SparsePauliOp::from_list`] takes them.
    pub fn to_list(&self) -> Vec<(String, f64)> {
        let mut list = Vec::with_capacity(self.terms.len());
        for term in &self.terms {
            list.push((term.label.clone(), term.coefficient));
        }
        list
    }

    pub(crate) fn get_terms(&self) -> &[Term] {
        &self.terms
    }
}

fn check_qubit_count(num_qubits: usize) -> Result<()> {
    if (1..=MAX_QUBITS).contains(&num_qubits) {
        return Ok(());
    }
    let message = format!("a Pauli string is on 1 to {MAX_QUBITS} qubits, and not {num_qubits}");
    Err(get_invalid(message))
}

fn get_term(label: &str, coefficient: f64, num_qubits: usize) -> Result<Term> {
    if label.chars().count() != num_qubits {
        let message = format!(
            "the Pauli strings of an operator are as long as one another, and '{label}' is not \
             of {num_qubits}"
        );
        return Err(get_invalid(message));
    }
    if !coefficient.is_finite() {
        let message = format!("the number of '{label}' is {coefficient}, which is no number");
        return Err(get_invalid(message));
    }
    let mut term = Term {
        label: label.to_owned(),
        coefficient,
        flips: 0,
        signs: 0,
        y_count: 0,
    };
    // The last letter is qubit 0, so the letters are read from the end.
    for (qubit, letter) in label.chars().rev().enumerate() {
        let bit = 1 << qubit;
        match letter {
            'I' => {}
            'X' => term.flips |= bit,
            'Z' => term.signs |= bit,
            'Y' => {
                term.flips |= bit;
                term.signs |= bit;
                term.y_count += 1;
            }
            _ => {
                let message =
                    format!("a Pauli string is of I, X, Y and Z, and '{label}' has '{letter}'");
                return Err(get_invalid(message));
            }
        }
    }
    Ok(term)
}

fn get_invalid(message: String) -> Error {
    Error::new(ErrorKind::InvalidInput, message)
}
