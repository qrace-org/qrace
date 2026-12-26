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

//! Noise: what goes wrong with a qubit after a gate, while it waits, and when it is read.
//!
//! A shot is one way things went: each error either happens in it or does not, by chance, and
//! many shots count as a noisy device would.

use rfqontrol_error::{Error, ErrorKind, Result};
use rfqontrol_gates::one_qubit::{X, Z};

use crate::random::Random;
use crate::state::State;

/// How noisy the qubits of a simulation are. A chance is from 0 to 1, and all are 0 unless
/// set: no noise.
///
/// ```
/// use alqontrol_simulator::NoiseModel;
///
/// let noise = NoiseModel { depolarizing: 0.001, ..NoiseModel::default() };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct NoiseModel {
    /// The chance that a gate flips a qubit it is on: an X after it.
    pub bit_flip: f64,
    /// The chance that a gate flips the phase of a qubit it is on: a Z after it.
    pub phase_flip: f64,
    /// The chance that a gate on one qubit is followed by an X, a Y or a Z, each as likely.
    pub depolarizing: f64,
    /// The same chance for a gate on two qubits or more, for each of its qubits.
    pub depolarizing_two_qubit: f64,
    /// How a qubit loses its state as time passes. `None` for a qubit that keeps it.
    pub relaxation: Option<Relaxation>,
    /// The chance that a qubit at 0 is read as 1.
    pub readout_0_as_1: f64,
    /// The chance that a qubit at 1 is read as 0.
    pub readout_1_as_0: f64,
}

/// How a qubit loses its state as time passes: during a `delay`, and during each gate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Relaxation {
    /// T1, in seconds: how long a qubit at 1 takes to have fallen to 0 with a chance of 63%.
    pub t1: f64,
    /// T2, in seconds: how long the phase between 0 and 1 takes to fade to 37%. At most twice
    /// T1.
    pub t2: f64,
    /// How long a gate lasts, in seconds. 0 for gates that take no time.
    pub gate_seconds: f64,
}

impl NoiseModel {
    /// An error if a chance is no chance, or a time no time.
    pub(crate) fn check(&self) -> Result<()> {
        check_chance("a bit flip", self.bit_flip)?;
        check_chance("a phase flip", self.phase_flip)?;
        check_chance("depolarizing", self.depolarizing)?;
        check_chance("depolarizing after two qubits", self.depolarizing_two_qubit)?;
        check_chance("reading a 0 as 1", self.readout_0_as_1)?;
        check_chance("reading a 1 as 0", self.readout_1_as_0)?;
        match &self.relaxation {
            Some(relaxation) => relaxation.check(),
            None => Ok(()),
        }
    }

    /// Whether nothing ever goes wrong.
    pub(crate) fn is_quiet(&self) -> bool {
        *self == NoiseModel::default()
    }

    /// What goes wrong with one qubit of a gate, after the gate. `gate_size` is how many
    /// qubits the gate is on.
    pub(crate) fn disturb(
        &self,
        state: &mut State,
        qubit: usize,
        gate_size: usize,
        random: &mut Random,
    ) {
        if happens(self.bit_flip, random) {
            state.apply_matrix(&X, qubit);
        }
        if happens(self.phase_flip, random) {
            state.apply_matrix(&Z, qubit);
        }
        let depolarizing = if gate_size == 1 {
            self.depolarizing
        } else {
            self.depolarizing_two_qubit
        };
        if happens(depolarizing, random) {
            apply_random_pauli(state, qubit, random);
        }
        if let Some(relaxation) = &self.relaxation {
            relaxation.relax(state, qubit, relaxation.gate_seconds, random);
        }
    }

    /// What goes wrong with a qubit that waits for some seconds.
    pub(crate) fn relax(&self, state: &mut State, qubit: usize, seconds: f64, random: &mut Random) {
        if let Some(relaxation) = &self.relaxation {
            relaxation.relax(state, qubit, seconds, random);
        }
    }

    /// What a qubit is read as, when it is 1 or is not.
    pub(crate) fn read(&self, is_one: bool, random: &mut Random) -> bool {
        let misread_chance = if is_one {
            self.readout_1_as_0
        } else {
            self.readout_0_as_1
        };
        is_one != happens(misread_chance, random)
    }
}

impl Relaxation {
    fn check(&self) -> Result<()> {
        check_time("T1", self.t1)?;
        check_time("T2", self.t2)?;
        if self.t2 > 2.0 * self.t1 {
            let message = format!(
                "T2 is at most twice T1, and {} is more than twice {}",
                self.t2, self.t1
            );
            return Err(get_invalid(message));
        }
        if self.gate_seconds.is_finite() && self.gate_seconds >= 0.0 {
            return Ok(());
        }
        let message = format!(
            "a gate lasts 0 seconds or more, and not {}",
            self.gate_seconds
        );
        Err(get_invalid(message))
    }

    /// Lets a qubit fall towards 0 and lose its phase, as it does in some seconds.
    fn relax(&self, state: &mut State, qubit: usize, seconds: f64, random: &mut Random) {
        if seconds <= 0.0 {
            return;
        }
        let decay_chance = 1.0 - (-seconds / self.t1).exp();
        state.decay(qubit, decay_chance, random);
        if happens(self.get_phase_flip_chance(seconds), random) {
            state.apply_matrix(&Z, qubit);
        }
    }

    /// The chance of a Z that makes the phase fade as T2 says, on top of what falling to 0
    /// fades of it already: falling alone gives a T2 of twice T1.
    fn get_phase_flip_chance(&self, seconds: f64) -> f64 {
        let rate = 1.0 / self.t2 - 1.0 / (2.0 * self.t1);
        (1.0 - (-seconds * rate).exp()) / 2.0
    }
}

/// Whether something with a chance happens this time. Nothing random is drawn for what never
/// happens, so a simulation without noise counts the same with this code as without it.
fn happens(chance: f64, random: &mut Random) -> bool {
    chance > 0.0 && random.get_fraction() < chance
}

/// An X, a Y or a Z, each as likely.
fn apply_random_pauli(state: &mut State, qubit: usize, random: &mut Random) {
    let third = random.get_fraction() * 3.0;
    if third < 1.0 {
        state.apply_matrix(&X, qubit);
    } else if third < 2.0 {
        // A Y is a Z then an X, up to a phase of the whole state, which no measurement sees.
        state.apply_matrix(&Z, qubit);
        state.apply_matrix(&X, qubit);
    } else {
        state.apply_matrix(&Z, qubit);
    }
}

fn check_chance(name: &str, chance: f64) -> Result<()> {
    // A NaN is in no range, so it is refused here too.
    if (0.0..=1.0).contains(&chance) {
        return Ok(());
    }
    let message = format!("the chance of {name} is from 0 to 1, and not {chance}");
    Err(get_invalid(message))
}

fn check_time(name: &str, seconds: f64) -> Result<()> {
    if seconds.is_finite() && seconds > 0.0 {
        return Ok(());
    }
    let message = format!("{name} is a time above 0 seconds, and not {seconds}");
    Err(get_invalid(message))
}

fn get_invalid(message: String) -> Error {
    Error::new(ErrorKind::InvalidInput, message)
}
