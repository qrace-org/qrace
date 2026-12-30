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

//! The state a circuit leaves, as a value to ask things of.

use std::collections::BTreeMap;
use std::f64::consts::FRAC_1_SQRT_2;

use num_complex::Complex64;
use qrace_control::qasm::ast::Program;
use qrace_control::{Error, ErrorKind, Result};

use crate::evaluator::{Evaluation, Instruction, evaluate, get_size};
use crate::observables::{SparsePauliOp, get_expectation_value_of_amplitudes};
use crate::simulator::counts::{Counts, add_shot};
use crate::simulator::random::{Random, get_fresh_seed};
use crate::simulator::shots::{accumulate, pick, play_gates_on};
use crate::simulator::simulate::{DEFAULT_MAX_QUBITS, check_has_shots, check_has_state};
use crate::simulator::state::State;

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

    /// A state with a letter a qubit, qubit 0 last: `0`, `1`, `+` for `h` of a 0, `-` for `h` of a
    /// 1, and `r` and `l` for those with an `s` after the `h`.
    ///
    /// ```
    /// use qrace::Statevector;
    ///
    /// let state = Statevector::from_label("+0")?;
    ///
    /// assert!((state.probabilities()[2] - 0.5).abs() < 1e-12);
    /// # Ok::<(), qrace::Error>(())
    /// ```
    pub fn from_label(label: &str) -> Result<Self> {
        let num_qubits = label.chars().count();
        if !(1..=DEFAULT_MAX_QUBITS).contains(&num_qubits) {
            let message = format!(
                "the label of a state has 1 to {DEFAULT_MAX_QUBITS} letters, and not {num_qubits}"
            );
            return Err(get_invalid(message));
        }
        let mut amplitudes = State::new(num_qubits)?.into_amplitudes();
        // The last letter is qubit 0. The amplitudes of the qubits before one are done when it is
        // its turn, and are those of its 0 and of its 1 but for a factor.
        for (qubit, letter) in label.chars().rev().enumerate() {
            let (of_zero, of_one) = get_letter_amplitudes(letter, label)?;
            let size = 1 << qubit;
            for index in 0..size {
                let amplitude = amplitudes[index];
                amplitudes[index] = amplitude * of_zero;
                amplitudes[index + size] = amplitude * of_one;
            }
        }
        Ok(Self { amplitudes })
    }

    /// The state that the gates of a program leave of this one.
    ///
    /// The program is on as many qubits as the state, and neither measures nor resets one.
    pub fn evolve(&self, program: &Program) -> Result<Self> {
        let evaluation = evaluate(program)?;
        check_resets_nothing(&evaluation)?;
        check_has_state(&evaluation)?;
        let num_qubits = get_size(&evaluation.qregs);
        if num_qubits != self.num_qubits() {
            let message = format!(
                "the circuit is on {num_qubits} qubits, and the state on {}",
                self.num_qubits()
            );
            return Err(get_invalid(message));
        }
        let mut state = State::from(self.amplitudes.clone());
        play_gates_on(&mut state, &evaluation);
        Ok(Self::new(state.into_amplitudes()))
    }

    /// Measures every qubit of `shots` copies of the state, and counts what they were. The same
    /// seed gives the same counts.
    pub fn sample_counts(&self, shots: u64, seed: Option<u64>) -> Result<Counts> {
        check_has_shots(shots)?;
        let mut random = Random::new(seed.unwrap_or_else(get_fresh_seed));
        let running_totals = accumulate(&self.probabilities());
        let width = self.num_qubits();
        let mut counts = Counts::new();
        for _ in 0..shots {
            let value = pick(&running_totals, &mut random);
            add_shot(&mut counts, format!("{value:0width$b}"));
        }
        Ok(counts)
    }

    /// Measures some qubits of the state, or every one if none is named. It gives what they were
    /// and the state after that, and leaves this one as it is.
    ///
    /// The value is written as a count's key is: the first of `qubits` last.
    pub fn measure(&self, qubits: &[usize], seed: Option<u64>) -> Result<(String, Self)> {
        let every_qubit: Vec<usize> = (0..self.num_qubits()).collect();
        let qubits = if qubits.is_empty() {
            &every_qubit
        } else {
            qubits
        };
        let mut random = Random::new(seed.unwrap_or_else(get_fresh_seed));
        let mut state = State::from(self.amplitudes.clone());
        let mut value = String::new();
        for qubit in qubits {
            if *qubit >= self.num_qubits() {
                let message = format!(
                    "there is no qubit {qubit} in a state of {} qubits",
                    self.num_qubits()
                );
                return Err(get_invalid(message));
            }
            let is_one = state.measure(*qubit, &mut random);
            value.insert(0, if is_one { '1' } else { '0' });
        }
        Ok((value, Self::new(state.into_amplitudes())))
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

/// The amplitudes of a qubit's 0 and 1, for a letter of the label of a state.
fn get_letter_amplitudes(letter: char, label: &str) -> Result<(Complex64, Complex64)> {
    let (zero, one, half) = (Complex64::ZERO, Complex64::ONE, FRAC_1_SQRT_2);
    match letter {
        '0' => Ok((one, zero)),
        '1' => Ok((zero, one)),
        '+' => Ok((half.into(), half.into())),
        '-' => Ok((half.into(), (-half).into())),
        'r' => Ok((half.into(), Complex64::new(0.0, half))),
        'l' => Ok((half.into(), Complex64::new(0.0, -half))),
        _ => {
            let message = format!(
                "the label of a state is of 0, 1, +, -, r and l, and '{label}' has '{letter}'"
            );
            Err(get_invalid(message))
        }
    }
}

fn get_invalid(message: String) -> Error {
    Error::new(ErrorKind::InvalidInput, message)
}

/// Refuses a reset. One is let pass by [`check_has_state`] on a qubit that is still 0, which a
/// qubit of a state may not be.
fn check_resets_nothing(evaluation: &Evaluation) -> Result<()> {
    let is_reset = |instruction| matches!(instruction, &Instruction::Reset { .. });
    if evaluation.instructions.iter().any(is_reset) {
        let message = "a circuit that resets a qubit leaves no one state of another";
        return Err(get_invalid(message.to_owned()));
    }
    Ok(())
}
