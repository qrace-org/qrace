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

//! Noise: what goes wrong with a qubit after a gate, while it waits, and when it is read.
//!
//! A shot is one way things went: each error either happens in it or does not, by chance, and
//! many shots count as a noisy device would.

use std::collections::BTreeMap;

use qrace_control_error::{Error, ErrorKind, Result};
use qrace_control_gates::one_qubit::{X, Z};
use qrace_sdk_evaluator::Gate;
use qrace_sdk_observables::SparsePauliOp;

use crate::qubits::Qubits;
use crate::random::Random;
use crate::shots::get_qubits;

/// How noisy the qubits of a simulation are. A chance is from 0 to 1, and all are 0 unless
/// set: no noise.
///
/// ```
/// use qrace_sdk_simulator::NoiseModel;
///
/// let noise = NoiseModel { depolarizing: 0.001, ..NoiseModel::default() };
/// ```
#[derive(Debug, Clone, PartialEq, Default)]
pub struct NoiseModel {
    /// The chance that a gate flips a qubit it is on: an X after it.
    pub bit_flip: f64,
    /// The chance that a gate flips the phase of a qubit it is on: a Z after it.
    pub phase_flip: f64,
    /// The chance that a gate on one qubit is followed by an X, a Y or a Z, each as likely.
    pub depolarizing: f64,
    /// The same chance for a gate on two qubits or more, for each of its qubits.
    pub depolarizing_two_qubit: f64,
    /// The chance that a gate on two qubits is followed by an error on the pair: an X, a Y, a Z or
    /// nothing on each, and not nothing on both. Each of these 15 is as likely.
    pub depolarizing_pair: f64,
    /// How a qubit loses its state as time passes. `None` for a qubit that keeps it.
    pub relaxation: Option<Relaxation>,
    /// The chance that a qubit at 0 is read as 1.
    pub readout_0_as_1: f64,
    /// The chance that a qubit at 1 is read as 0.
    pub readout_1_as_0: f64,
    /// The gates and the qubits that have noise of their own. The last that fits counts.
    pub local: Vec<LocalNoise>,
}

/// The noise of some gates or qubits, which is all they have: that of the model is not for them.
///
/// ```
/// use qrace_sdk_simulator::{LocalNoise, NoiseModel};
///
/// let bad_qubit = NoiseModel { depolarizing: 0.01, ..NoiseModel::default() };
/// let local = LocalNoise { gate: None, qubits: vec![3], noise: bad_qubit };
/// let noise = NoiseModel { depolarizing: 0.001, local: vec![local], ..NoiseModel::default() };
/// ```
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LocalNoise {
    /// The name of the gates it is for, such as `cx`. With `None` it is for every gate, and for
    /// qubits that wait or are read.
    pub gate: Option<String>,
    /// The qubits it is for. None listed is every one, and one is that qubit, whatever is done to
    /// it. Several are the gates on exactly those qubits, in any order.
    pub qubits: Vec<usize>,
    pub noise: NoiseModel,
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
    check_chance("depolarizing a pair", noise.depolarizing_pair)?;
    check_chance("reading a 0 as 1", noise.readout_0_as_1)?;
    check_chance("reading a 1 as 0", noise.readout_1_as_0)?;
    if let Some(relaxation) = &noise.relaxation {
        check_relaxation(relaxation)?;
    }
    for local in &noise.local {
        check_local(local)?;
    }
    Ok(())
}

fn check_local(local: &LocalNoise) -> Result<()> {
    if !local.noise.local.is_empty() {
        let message = "the noise of some gates or qubits has none within it for others";
        return Err(get_invalid(message.to_owned()));
    }
    for (place, qubit) in local.qubits.iter().enumerate() {
        if local.qubits[..place].contains(qubit) {
            let message = format!("noise is for qubit {qubit} twice");
            return Err(get_invalid(message));
        }
    }
    check_noise(&local.noise)
}

/// Whether nothing ever goes wrong.
pub(crate) fn is_quiet(noise: &NoiseModel) -> bool {
    *noise == NoiseModel::default()
}

/// Whether a qubit loses its state as time passes, any at all.
pub(crate) fn has_relaxation(noise: &NoiseModel) -> bool {
    noise.relaxation.is_some()
        || noise
            .local
            .iter()
            .any(|local| local.noise.relaxation.is_some())
}

/// The same noise where the qubits have new numbers. A qubit without one is not in use, and nothing
/// is done to it.
pub(crate) fn renumber_noise(noise: &NoiseModel, numbers: &BTreeMap<usize, usize>) -> NoiseModel {
    let mut renumbered = noise.clone();
    renumbered
        .local
        .retain(|local| local.qubits.iter().all(|qubit| numbers.contains_key(qubit)));
    for local in &mut renumbered.local {
        for qubit in &mut local.qubits {
            *qubit = numbers[qubit];
        }
    }
    renumbered
}

/// What goes wrong with the qubits of a gate, after the gate.
pub(crate) fn disturb(noise: &NoiseModel, qubits: &mut Qubits, gate: &Gate, random: &mut Random) {
    let gate_qubits: Vec<usize> = get_qubits(gate).collect();
    for qubit in &gate_qubits {
        let noise = find_noise(noise, Some(gate), *qubit);
        disturb_qubit(noise, qubits, *qubit, gate_qubits.len(), random);
    }
    if let [first, second] = gate_qubits[..] {
        let chance = find_pair_noise(noise, gate).depolarizing_pair;
        if should_happen(chance, random) {
            apply_random_pair(qubits, first, second, random);
        }
    }
}

/// The noise of a qubit after a gate, or as it waits or is read if there is none.
fn find_noise<'a>(noise: &'a NoiseModel, gate: Option<&Gate>, qubit: usize) -> &'a NoiseModel {
    let fits = |local: &LocalNoise| match local.qubits[..] {
        [] => is_for_gate(local, gate),
        [only] => only == qubit && is_for_gate(local, gate),
        _ => gate.is_some_and(|gate| is_on(gate, &local.qubits)) && is_for_gate(local, gate),
    };
    find_last(noise, fits)
}

/// The noise of a gate on two qubits as a pair, which noise of one of them is not.
fn find_pair_noise<'a>(noise: &'a NoiseModel, gate: &Gate) -> &'a NoiseModel {
    let fits = |local: &LocalNoise| {
        let is_for_qubits = local.qubits.is_empty() || is_on(gate, &local.qubits);
        is_for_qubits && is_for_gate(local, Some(gate))
    };
    find_last(noise, fits)
}

/// The last local noise that fits, or else that of the model.
fn find_last(noise: &NoiseModel, fits: impl Fn(&LocalNoise) -> bool) -> &NoiseModel {
    let last = noise.local.iter().rfind(|local| fits(local));
    last.map_or(noise, |local| &local.noise)
}

fn is_for_gate(local: &LocalNoise, gate: Option<&Gate>) -> bool {
    match (&local.gate, gate) {
        (None, _) => true,
        (Some(name), Some(gate)) => *name == gate.name,
        (Some(_), None) => false,
    }
}

/// Whether a gate is on exactly some qubits, in any order.
fn is_on(gate: &Gate, qubits: &[usize]) -> bool {
    let gate_qubits: Vec<usize> = get_qubits(gate).collect();
    gate_qubits.len() == qubits.len() && qubits.iter().all(|qubit| gate_qubits.contains(qubit))
}

/// What goes wrong with one qubit of a gate. `gate_size` is how many qubits the gate is on.
fn disturb_qubit(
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
    if let Some(relaxation) = &find_noise(noise, None, qubit).relaxation {
        relax_for(relaxation, qubits, qubit, seconds, random);
    }
}

/// What a qubit is read as, when it is 1 or is not.
pub(crate) fn read_qubit(
    noise: &NoiseModel,
    qubit: usize,
    is_one: bool,
    random: &mut Random,
) -> bool {
    let noise = find_noise(noise, None, qubit);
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
    if !is_misread(noise) && !noise.local.iter().any(|local| is_misread(&local.noise)) {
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

fn is_misread(noise: &NoiseModel) -> bool {
    noise.readout_0_as_1 != 0.0 || noise.readout_1_as_0 != 0.0
}

/// A Pauli string and its number, as one shot reads them. A letter measures 1 for a qubit read as
/// 0, and -1 for one read as 1.
fn misread_string(
    noise: &NoiseModel,
    label: &str,
    mut coefficient: f64,
    random: &mut Random,
) -> (String, f64) {
    let mut misread = String::with_capacity(label.len());
    for (place, letter) in label.chars().enumerate() {
        // Qubit 0 is the last letter.
        let noise = find_noise(noise, None, label.len() - 1 - place);
        // Either value is misread with the smaller chance. With the rest of the larger one, the
        // qubit is read as the same value whatever it is, which is an I.
        let either_chance = noise.readout_0_as_1.min(noise.readout_1_as_0);
        let larger_chance = noise.readout_0_as_1.max(noise.readout_1_as_0);
        let is_mostly_read_as_1 = noise.readout_0_as_1 > noise.readout_1_as_0;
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
    // The lot is cast into the lap, but its every decision is from Yahweh. (Proverbs 16:33)
    chance > 0.0 && random.get_fraction() < chance
}

/// An X, a Y or a Z, each as likely.
fn apply_random_pauli(qubits: &mut Qubits, qubit: usize, random: &mut Random) {
    let place = (random.get_fraction() * 3.0) as usize;
    apply_pauli(qubits, qubit, place + 1);
}

/// One of the 15 errors on a pair of qubits, each as likely.
fn apply_random_pair(qubits: &mut Qubits, first: usize, second: usize, random: &mut Random) {
    let place = (random.get_fraction() * 15.0) as usize + 1;
    apply_pauli(qubits, first, place % 4);
    apply_pauli(qubits, second, place / 4);
}

/// Nothing, an X, a Y or a Z: 0, 1, 2 or 3.
fn apply_pauli(qubits: &mut Qubits, qubit: usize, place: usize) {
    match place {
        0 => {}
        1 => qubits.apply_matrix(&X, qubit),
        2 => {
            // A Y is a Z then an X, up to a phase of the whole state, which no measurement sees.
            qubits.apply_matrix(&Z, qubit);
            qubits.apply_matrix(&X, qubit);
        }
        _ => qubits.apply_matrix(&Z, qubit),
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
