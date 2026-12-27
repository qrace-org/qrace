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

use alqontrol_observables::SparsePauliOp;
use rfqontrol_error::{Error, ErrorKind, Result};
use rfqontrol_gates::one_qubit::{X, Z};

use crate::qubits::Qubits;
use crate::random::Random;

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

/// An error if a chance is no chance, or a time no time.
pub(crate) fn check_noise(noise: &NoiseModel) -> Result<()> {
    check_chance("a bit flip", noise.bit_flip)?;
    check_chance("a phase flip", noise.phase_flip)?;
    check_chance("depolarizing", noise.depolarizing)?;
    check_chance(
        "depolarizing after two qubits",
        noise.depolarizing_two_qubit,
    )?;
    check_chance("reading a 0 as 1", noise.readout_0_as_1)?;
    check_chance("reading a 1 as 0", noise.readout_1_as_0)?;
    match &noise.relaxation {
        Some(relaxation) => check_relaxation(relaxation),
        None => Ok(()),
    }
}

/// Whether nothing ever goes wrong.
pub(crate) fn is_quiet(noise: &NoiseModel) -> bool {
    *noise == NoiseModel::default()
}

/// What goes wrong with one qubit of a gate, after the gate. `gate_size` is how many
/// qubits the gate is on.
pub(crate) fn disturb(
    noise: &NoiseModel,
    qubits: &mut Qubits,
    qubit: usize,
    gate_size: usize,
    random: &mut Random,
) {
    if should_happen(noise.bit_flip, random) {
        qubits.apply_matrix(&X, qubit);
    }
    if should_happen(noise.phase_flip, random) {
        qubits.apply_matrix(&Z, qubit);
    }
    let depolarizing = if gate_size == 1 {
        noise.depolarizing
    } else {
        noise.depolarizing_two_qubit
    };
    if should_happen(depolarizing, random) {
        apply_random_pauli(qubits, qubit, random);
    }
    if let Some(relaxation) = &noise.relaxation {
        relax_for(relaxation, qubits, qubit, relaxation.gate_seconds, random);
    }
}

/// What goes wrong with a qubit that waits for some seconds.
pub(crate) fn relax(
    noise: &NoiseModel,
    qubits: &mut Qubits,
    qubit: usize,
    seconds: f64,
    random: &mut Random,
) {
    if let Some(relaxation) = &noise.relaxation {
        relax_for(relaxation, qubits, qubit, seconds, random);
    }
}

/// What a qubit is read as, when it is 1 or is not.
pub(crate) fn read_qubit(noise: &NoiseModel, is_one: bool, random: &mut Random) -> bool {
    let misread_chance = if is_one {
        noise.readout_1_as_0
    } else {
        noise.readout_0_as_1
    };
    is_one != should_happen(misread_chance, random)
}

/// An operator as the qubits of one shot are read for it: each letter of its strings may be read
/// wrongly.
pub(crate) fn misread_operator(
    noise: &NoiseModel,
    operator: &SparsePauliOp,
    random: &mut Random,
) -> Result<SparsePauliOp> {
    if noise.readout_0_as_1 == 0.0 && noise.readout_1_as_0 == 0.0 {
        return Ok(operator.clone());
    }
    let mut misread = Vec::new();
    for (label, coefficient) in operator.to_list() {
        misread.push(misread_string(noise, &label, coefficient, random));
    }
    // The operator is made from borrowed strings, which `misread` owns.
    let list: Vec<(&str, f64)> = misread
        .iter()
        .map(|(label, c)| (label.as_str(), *c))
        .collect();
    SparsePauliOp::from_list(&list)
}

/// A Pauli string and its number, as one shot reads them. A letter measures 1 for a qubit read as
/// 0, and -1 for one read as 1.
fn misread_string(
    noise: &NoiseModel,
    label: &str,
    mut coefficient: f64,
    random: &mut Random,
) -> (String, f64) {
    // Either value is misread with the smaller chance. With the rest of the larger one, the
    // qubit is read as the same value whatever it is, which is an I.
    let either_chance = noise.readout_0_as_1.min(noise.readout_1_as_0);
    let larger_chance = noise.readout_0_as_1.max(noise.readout_1_as_0);
    let is_mostly_read_as_1 = noise.readout_0_as_1 > noise.readout_1_as_0;
    let mut misread = String::with_capacity(label.len());
    for letter in label.chars() {
        let point = random.get_fraction();
        if letter == 'I' || point >= larger_chance {
            misread.push(letter);
        } else if point < either_chance {
            misread.push(letter);
            coefficient = -coefficient;
        } else {
            misread.push('I');
            if is_mostly_read_as_1 {
                coefficient = -coefficient;
            }
        }
    }
    (misread, coefficient)
}

fn check_relaxation(relaxation: &Relaxation) -> Result<()> {
    check_time("T1", relaxation.t1)?;
    check_time("T2", relaxation.t2)?;
    if relaxation.t2 > 2.0 * relaxation.t1 {
        let message = format!(
            "T2 is at most twice T1, and {} is more than twice {}",
            relaxation.t2, relaxation.t1
        );
        return Err(get_invalid(message));
    }
    if relaxation.gate_seconds.is_finite() && relaxation.gate_seconds >= 0.0 {
        return Ok(());
    }
    let message = format!(
        "a gate lasts 0 seconds or more, and not {}",
        relaxation.gate_seconds
    );
    Err(get_invalid(message))
}

/// Lets a qubit fall towards 0 and lose its phase, as it does in some seconds.
fn relax_for(
    relaxation: &Relaxation,
    qubits: &mut Qubits,
    qubit: usize,
    seconds: f64,
    random: &mut Random,
) {
    if seconds <= 0.0 {
        return;
    }
    let decay_chance = 1.0 - (-seconds / relaxation.t1).exp();
    qubits.decay(qubit, decay_chance, random);
    if should_happen(get_phase_flip_chance(relaxation, seconds), random) {
        qubits.apply_matrix(&Z, qubit);
    }
}

/// The chance of a Z that makes the phase fade as T2 says, on top of what falling to 0
/// fades of it already: falling alone gives a T2 of twice T1.
fn get_phase_flip_chance(relaxation: &Relaxation, seconds: f64) -> f64 {
    let rate = 1.0 / relaxation.t2 - 1.0 / (2.0 * relaxation.t1);
    (1.0 - (-seconds * rate).exp()) / 2.0
}

/// Whether something with a chance happens this time. Nothing random is drawn for what never
/// happens, so a simulation without noise counts the same with this code as without it.
fn should_happen(chance: f64, random: &mut Random) -> bool {
    chance > 0.0 && random.get_fraction() < chance
}

/// An X, a Y or a Z, each as likely.
fn apply_random_pauli(qubits: &mut Qubits, qubit: usize, random: &mut Random) {
    let third = random.get_fraction() * 3.0;
    if third < 1.0 {
        qubits.apply_matrix(&X, qubit);
    } else if third < 2.0 {
        // A Y is a Z then an X, up to a phase of the whole state, which no measurement sees.
        qubits.apply_matrix(&Z, qubit);
        qubits.apply_matrix(&X, qubit);
    } else {
        qubits.apply_matrix(&Z, qubit);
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
