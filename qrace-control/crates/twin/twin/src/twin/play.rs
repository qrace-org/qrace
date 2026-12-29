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

//! Playing what the instruments send through the chip: tones cut into pulses, and stretches
//! kept and played again.

use std::collections::BTreeMap;
use std::f64::consts::TAU;

use num_complex::Complex64;
use qrace_control_emulator::qblox::link::get_turns;
use qrace_control_emulator::qblox::{Outputs, Tone};
use rand::rngs::SmallRng;

use super::readout::{draw, get_group_state, get_populations, keep_coherent};
use super::{
    Dressed, LEAST_COHERENCE, MAX_STRETCH_ELEMENTS, MAX_STRETCHES, STRETCH_PHASE_BINS, Twin,
};
use crate::Result;
use crate::cell::{Cell, Pulse, States, get_digest};
use crate::chip::{KeptCell, Stretch, StretchKey};
use crate::config::PhaseDirection;
use crate::wiring::{Connector, Crosstalk, FluxLine};

/// What stands for all the drive lines of a cell, where they share one phase reference.
const ALL_DRIVES: usize = usize::MAX;

/// The tones on one line of the chip.
pub(super) struct Line {
    /// The transmon the drive line reaches, or the coupler of the flux line.
    name: String,
    tones: Vec<Tone>,
    is_flux: bool,
}

impl Twin {
    /// Plays a group from its last reading to a time: the wait before its first pulse, which
    /// leaves a mixture of what the reading left, then a mixture drawn from that, on through its
    /// pulses. A long wait, as between shots, leaves one state more often than a reading does,
    /// most often the ground state, so the pulses after it are played on fewer.
    pub(super) fn play_group(
        &mut self,
        outputs: &dyn Outputs,
        index: usize,
        time: i64,
    ) -> Result<()> {
        let group = &self.run.groups[index];
        let from = group.time;
        let lines = self.get_lines(outputs, &group.transmons, &group.couplers, from, time);
        let kept = self
            .chip
            .get_cell(&group.transmons, &group.couplers, &self.run.active)?;
        let before = get_group_state(group, &kept.cell);
        let mut played = cut_lines(&kept.cell, &lines, from, time);
        let pulses = get_pulses(&mut played);
        let state = play_from_reading(&mut self.mixtures, kept, &before, &pulses, from, time);
        let group = &mut self.run.groups[index];
        group.state = Some(state);
        group.time = time;
        Ok(())
    }

    /// The tones on the drive lines of transmons and the flux lines of couplers from `start`
    /// until `stop`, at the chip, line by line.
    pub(super) fn get_lines(
        &self,
        outputs: &dyn Outputs,
        transmons: &[String],
        couplers: &[String],
        start: i64,
        stop: i64,
    ) -> Vec<Line> {
        let mut lines = Vec::new();
        for name in transmons {
            if self.wiring.drives.contains_key(name) {
                lines.push(Line {
                    name: name.clone(),
                    tones: self.get_drive_tones(outputs, name, start, stop),
                    is_flux: false,
                });
            }
            for crosstalk in &self.wiring.crosstalk {
                if crosstalk.transmon == *name {
                    lines.push(Line {
                        name: name.clone(),
                        tones: self.get_crosstalk_tones(outputs, crosstalk, start, stop),
                        is_flux: false,
                    });
                }
            }
        }
        for name in couplers {
            if let Some(line) = self.wiring.fluxes.get(name) {
                lines.push(Line {
                    name: name.clone(),
                    tones: self.get_flux_tones(outputs, line, start, stop),
                    is_flux: true,
                });
            }
        }
        lines
    }

    /// A drive line's tones at the chip, the way its transmon turns by a set phase.
    fn get_drive_tones(
        &self,
        outputs: &dyn Outputs,
        line: &str,
        start: i64,
        stop: i64,
    ) -> Vec<Tone> {
        let drive = &self.wiring.drives[line];
        let sent = outputs.get_tones(drive.get_port(&self.clusters), start, stop);
        let mut tones = get_scaled(sent, drive);
        let transmon = &self.chip.get_chip().transmons[line];
        if transmon.phase_direction == PhaseDirection::Behind {
            for tone in &mut tones {
                tone.phase = (tone.phase - 2.0 * tone.set_phase).rem_euclid(1.0);
            }
        }
        tones
    }

    /// The tones of another drive line as they reach a transmon by crosstalk.
    fn get_crosstalk_tones(
        &self,
        outputs: &dyn Outputs,
        crosstalk: &Crosstalk,
        start: i64,
        stop: i64,
    ) -> Vec<Tone> {
        let mut tones = self.get_drive_tones(outputs, &crosstalk.line, start, stop);
        for tone in &mut tones {
            for sample in &mut tone.envelope {
                *sample *= crosstalk.gain;
            }
            // The crosstalk's phase is in degrees, a tone's in turns.
            tone.phase = (tone.phase + crosstalk.phase / 360.0).rem_euclid(1.0);
        }
        tones
    }

    /// A flux line's tones at the chip, after its mixer if it has one.
    fn get_flux_tones(
        &self,
        outputs: &dyn Outputs,
        line: &FluxLine,
        start: i64,
        stop: i64,
    ) -> Vec<Tone> {
        let sent = outputs.get_tones(line.port.get_port(&self.clusters), start, stop);
        let tones = get_scaled(sent, &line.port);
        let Some(mixer) = line.mixer_frequency else {
            return tones;
        };
        tones
            .into_iter()
            .map(|tone| get_mixed_down(tone, mixer))
            .collect()
    }
}

/// The cut tones of the lines that a cell has, each by the mode of its line.
fn cut_lines(cell: &Cell, lines: &[Line], from: i64, to: i64) -> Vec<(usize, Cut)> {
    let frame = cell.get_frame_frequency();
    let mut played = Vec::new();
    for line in lines {
        let Some(mode) = cell.get_mode(&line.name) else {
            continue;
        };
        let frame = if line.is_flux { None } else { Some(frame) };
        for cut in get_cut(&line.tones, from, to, frame) {
            played.push((mode, cut));
        }
    }
    played
}

/// Plays a group's pulses from its last reading to a time, on the state that reading left. A
/// wait before the first pulse is played on its own, and one of the mixtures it leaves drawn.
fn play_from_reading(
    mixtures: &mut SmallRng,
    kept: &mut KeptCell,
    before: &Dressed,
    pulses: &[Pulse],
    from: i64,
    to: i64,
) -> Dressed {
    let start = match pulses.first() {
        Some(pulse) => pulse.start,
        None => to,
    };
    let is_waiting_first = from < start && start < to;
    if !is_waiting_first {
        return play_stretch(kept, before, pulses, from, to);
    }
    let mut waited = play_stretch(kept, before, &[], from, start);
    let drawn = draw(mixtures, &get_populations(&waited));
    keep_coherent(&mut waited, drawn);
    play_stretch(kept, &waited, pulses, start, to)
}

/// Plays the pulses of a stretch between readings on the state the first reading left, and gives
/// the state at the second. What the stretch does to each operator |k><l| of dressed states it is
/// played on is kept, and what it does to a density matrix is the sum of what it does to its
/// elements, but for coherences smaller than `LEAST_COHERENCE`. A phase common to its drive
/// tones only turns what it leaves, so that is kept without it, and turned by it when used.
///
/// A reading leaves few dressed states, so the repetitions of a program play each stretch on few
/// operators: on one, for each state its readings find that holds no superposition, and on each
/// once.
pub(super) fn play_stretch(
    kept: &mut KeptCell,
    state: &Dressed,
    pulses: &[Pulse],
    from: i64,
    to: i64,
) -> Dressed {
    let binned = get_binned(&kept.cell, pulses);
    let (key, references) = get_stretch_key(&kept.cell, &binned, from, to);
    forget_if_full(kept, &key);
    let play = StretchPlay {
        pulses: binned,
        from,
        to,
        factors: get_phase_factors(&kept.cell, &references),
    };
    let elements = get_held_elements(state);
    // The stretch is borrowed from `kept.stretches` while `kept.cell` plays what it lacks.
    let stretch = kept.stretches.entry(key).or_default();
    kept.operators += play_missing(&mut kept.cell, stretch, &elements, &play);
    let mut left = sum_operators(stretch, state, &elements, &play.factors);
    if !references.is_empty() {
        turn_back(&mut left, &play.factors);
    }
    let total: f64 = left.diagonal().iter().map(|value| value.re).sum();
    left / Complex64::new(total, 0.0)
}

/// What a stretch between readings plays, from its start to its end, and how the common phases
/// of its pulses turn each dressed state.
///
/// The `'a` says the pulses borrow their samples.
struct StretchPlay<'a> {
    pulses: Vec<Pulse<'a>>,
    from: i64,
    to: i64,
    factors: Vec<Complex64>,
}

/// Forgets all the stretches of a cell if a new one would be one too many, or if they keep too
/// many operators.
fn forget_if_full(kept: &mut KeptCell, key: &StretchKey) {
    let size = kept.cell.get_size();
    let is_new_one_too_many =
        kept.stretches.len() >= MAX_STRETCHES && !kept.stretches.contains_key(key);
    if is_new_one_too_many || kept.operators * size * size > MAX_STRETCH_ELEMENTS {
        kept.stretches.clear();
        kept.operators = 0;
    }
}

/// How the common phases turn each dressed state: by its excitations, of all modes or of the
/// mode of each phase.
fn get_phase_factors(cell: &Cell, references: &BTreeMap<usize, f64>) -> Vec<Complex64> {
    let mut factors = Vec::with_capacity(cell.get_size());
    for index in 0..cell.get_size() {
        let turns: f64 = references
            .iter()
            .map(|(group, phase)| {
                let excitations = if *group == ALL_DRIVES {
                    cell.get_total(index)
                } else {
                    cell.get_level(index, *group)
                };
                phase * excitations as f64
            })
            .sum();
        factors.push(Complex64::cis(TAU * turns));
    }
    factors
}

/// The elements (row, column), row not after column, that a density matrix holds enough of to be
/// played on.
fn get_held_elements(state: &Dressed) -> Vec<(usize, usize)> {
    let size = state.nrows();
    let mut elements = Vec::new();
    for row in 0..size {
        for column in row..size {
            let value = state[(row, column)];
            let is_held = if row == column {
                value.re > 0.0
            } else {
                value.norm() > LEAST_COHERENCE
            };
            if is_held {
                elements.push((row, column));
            }
        }
    }
    elements
}

/// Plays the pulses on the operators of `elements` that the stretch does not have yet, and keeps
/// what each leaves, without the common phases. Gives how many it added.
fn play_missing(
    cell: &mut Cell,
    stretch: &mut Stretch,
    elements: &[(usize, usize)],
    play: &StretchPlay,
) -> usize {
    let unplayed: Vec<(usize, usize)> = elements
        .iter()
        .copied()
        .filter(|element| !stretch.contains_key(element))
        .collect();
    if unplayed.is_empty() {
        return 0;
    }
    let size = cell.get_size();
    let dressed = cell.get_dressed();
    let operators = States::from_fn(size * size, unplayed.len(), |element, column| {
        let (first, second) = unplayed[column];
        let value = dressed[(element / size, first)] * dressed[(element % size, second)];
        Complex64::new(value, 0.0)
    });
    let dressed = dressed.map(|value| Complex64::new(value, 0.0));
    let played = play_through(cell, &operators, &play.pulses, play.from, play.to);
    for (column, element) in unplayed.iter().enumerate() {
        let bare = Dressed::from_fn(size, size, |row, other| {
            played[(row * size + other, column)]
        });
        let mut left = dressed.transpose() * bare * &dressed;
        for row in 0..size {
            for other in 0..size {
                left[(row, other)] /= get_turn(&play.factors, *element, row, other);
            }
        }
        stretch.insert(*element, left);
    }
    unplayed.len()
}

/// What the common phases do to the element (row, column) of what a stretch leaves of |k><l|,
/// where (k, l) is `operator`.
fn get_turn(
    factors: &[Complex64],
    operator: (usize, usize),
    row: usize,
    column: usize,
) -> Complex64 {
    let (first, second) = operator;
    factors[first] * factors[second].conj() * factors[row].conj() * factors[column]
}

/// What a stretch does to a density matrix: the sum over its elements of what it does to each
/// operator, turned by the common phases of its k and l. The lower triangle is the upper one's
/// adjoint.
fn sum_operators(
    stretch: &Stretch,
    state: &Dressed,
    elements: &[(usize, usize)],
    factors: &[Complex64],
) -> Dressed {
    let size = state.nrows();
    let mut populations = Dressed::zeros(size, size);
    let mut coherences = Dressed::zeros(size, size);
    for &(first, second) in elements {
        let weight = state[(first, second)] * factors[first] * factors[second].conj();
        let operator = &stretch[&(first, second)];
        let sum = if first == second {
            &mut populations
        } else {
            &mut coherences
        };
        for (sum, value) in sum.iter_mut().zip(operator.iter()) {
            *sum += weight * value;
        }
    }
    populations + coherences.adjoint() + coherences
}

/// Turns each element of a density matrix by the common phases of its row and column.
fn turn_back(state: &mut Dressed, factors: &[Complex64]) {
    for row in 0..state.nrows() {
        for column in 0..state.ncols() {
            state[(row, column)] *= factors[row].conj() * factors[column];
        }
    }
}

/// Pulses with each drive line's phase against the line the cell's drives are reckoned from
/// rounded to the cell's bins, if it rounds the phases of flux pulses: the phase between two
/// lines runs on from shot to shot, as their carriers' frequencies differ, and the stretch is then
/// played once for each bin of it. A line's pulses keep their phases against each other, which
/// repeat each shot. In a cell whose modes each keep their excitations, each line is reckoned
/// from itself, and nothing changes.
///
/// The `'a` says the pulses that come back borrow what the given ones borrow.
pub(super) fn get_binned<'a>(cell: &Cell, pulses: &[Pulse<'a>]) -> Vec<Pulse<'a>> {
    if cell.is_each_number_kept() {
        return pulses.to_vec();
    }
    let mut reference = None;
    // By drive mode, how far its first pulse's phase is moved into its bin.
    let mut shifts: BTreeMap<usize, f64> = BTreeMap::new();
    let mut binned = Vec::with_capacity(pulses.len());
    for pulse in pulses {
        if cell.is_coupler(pulse.mode) {
            binned.push(*pulse);
            continue;
        }
        let reference = *reference.get_or_insert(pulse.phase);
        // The first pulse of a mode sets the shift of them all.
        let shift = *shifts.entry(pulse.mode).or_insert_with(|| {
            let offset = (pulse.phase - reference).rem_euclid(1.0);
            cell.get_flux_phase(offset) - offset
        });
        binned.push(Pulse {
            phase: pulse.phase + shift,
            ..*pulse
        });
    }
    binned
}

/// What decides what a stretch between readings does to each operator of dressed states: its
/// length, and its pulses, each from its start, with its phase on a drive line relative to a
/// phase common to them that only turns what it leaves. And those common phases: of all the
/// drive lines, by `ALL_DRIVES`, or in a cell whose modes each keep their excitations, of each
/// mode's.
pub(super) fn get_stretch_key(
    cell: &Cell,
    pulses: &[Pulse],
    from: i64,
    to: i64,
) -> (StretchKey, BTreeMap<usize, f64>) {
    let mut references: BTreeMap<usize, f64> = BTreeMap::new();
    let mut parts = Vec::with_capacity(pulses.len());
    for pulse in pulses {
        let turns = if cell.is_coupler(pulse.mode) {
            cell.get_flux_phase(pulse.phase)
        } else {
            let group = if cell.is_each_number_kept() {
                pulse.mode
            } else {
                ALL_DRIVES
            };
            // The first pulse of a group sets the phase the group is reckoned from.
            pulse.phase - *references.entry(group).or_insert(pulse.phase)
        };
        let bins =
            (turns.rem_euclid(1.0) * STRETCH_PHASE_BINS).round() as u64 % STRETCH_PHASE_BINS as u64;
        parts.push((
            pulse.mode,
            pulse.start - from,
            get_digest(pulse.envelope),
            pulse.frequency.round() as i64,
            bins,
        ));
    }
    ((to - from, parts), references)
}

/// Plays pulses, in order of their starts, on states from a time to another, and gives them
/// then. A drive tone alone is played as one; pulses that overlap, and flux pulses, step by
/// step.
pub(super) fn play_through(
    cell: &mut Cell,
    states: &States,
    pulses: &[Pulse],
    from: i64,
    to: i64,
) -> States {
    let mut states = states.clone();
    let mut now = from;
    let mut index = 0;
    while index < pulses.len() {
        let start = pulses[index].start;
        let (end, stop) = find_overlap_end(pulses, index);
        let overlapping = &pulses[index..end];
        states = cell.idle(&states, start - now);
        states = if overlapping.len() == 1 && !cell.is_coupler(overlapping[0].mode) {
            cell.play_tone(&states, &overlapping[0])
        } else {
            cell.play_stepped(&states, overlapping, start, stop)
        };
        now = stop;
        index = end;
    }
    cell.idle(&states, to - now)
}

/// Of the pulses that overlap the one at an index, directly or through others: the index after
/// the last of them, and when they end.
fn find_overlap_end(pulses: &[Pulse], index: usize) -> (usize, i64) {
    let mut stop = pulses[index].get_stop();
    let mut end = index + 1;
    while end < pulses.len() && pulses[end].start < stop {
        stop = stop.max(pulses[end].get_stop());
        end += 1;
    }
    (end, stop)
}

/// The tones of an output at the chip, scaled by the cable's gain.
pub(super) fn get_scaled(tones: Vec<Tone>, connector: &Connector) -> Vec<Tone> {
    let gain = connector.get_amplitude_gain();
    tones
        .into_iter()
        .map(|tone| Tone {
            envelope: tone.envelope.iter().map(|sample| sample * gain).collect(),
            ..tone
        })
        .collect()
}

/// A tone cut to what is played of it from `from` until `to`, without its silence: its start,
/// samples, frequency and phase at its start.
pub(super) type Cut = (i64, Vec<Complex64>, f64, f64);

/// The tones of a line cut to what is played of them from `from` until `to`, each its phase
/// at its start: on a drive line, by how far it leads a frame that turns at a frequency.
pub(super) fn get_cut(tones: &[Tone], from: i64, to: i64, frame: Option<f64>) -> Vec<Cut> {
    let mut cut = Vec::new();
    for tone in tones {
        let Some((start, envelope)) = get_played(tone, from) else {
            continue;
        };
        let start = start.min(to);
        let envelope = &envelope[..envelope.len().min((to - start) as usize)];
        if envelope.is_empty() {
            continue;
        }
        let frame_turns = match frame {
            Some(frame) => get_turns(frame, start),
            None => 0.0,
        };
        let phase = tone.phase + get_turns(tone.frequency, start - tone.start) - frame_turns;
        cut.push((start, envelope.to_vec(), tone.frequency, phase));
    }
    cut
}

/// The pulses of cut tones on lines of a cell, by their modes, in order of their starts.
pub(super) fn get_pulses(played: &mut [(usize, Cut)]) -> Vec<Pulse<'_>> {
    played.sort_by_key(|(_, (start, ..))| *start);
    played
        .iter()
        .map(|(mode, (start, envelope, frequency, phase))| Pulse {
            mode: *mode,
            start: *start,
            envelope,
            frequency: *frequency,
            phase: *phase,
        })
        .collect()
}

/// What of a tone is played from a time on, without the silence before and after it: when it
/// starts, and its samples. None if nothing is.
pub(super) fn get_played(tone: &Tone, from: i64) -> Option<(i64, &[Complex64])> {
    let skipped = (from - tone.start).clamp(0, tone.envelope.len() as i64) as usize;
    let samples = &tone.envelope[skipped..];
    let first = samples
        .iter()
        .position(|sample| *sample != Complex64::ZERO)?;
    let last = samples
        .iter()
        .rposition(|sample| *sample != Complex64::ZERO)?;
    Some((
        tone.start + (skipped + first) as i64,
        &samples[first..=last],
    ))
}

/// A tone after a mixer of a local oscillator at a frequency in Hz brings it down: the tone at
/// the difference of the frequencies, which may be negative, with half its amplitude.
pub(super) fn get_mixed_down(tone: Tone, mixer_frequency: f64) -> Tone {
    Tone {
        envelope: tone.envelope.iter().map(|sample| sample / 2.0).collect(),
        frequency: tone.frequency - mixer_frequency,
        phase: (tone.phase - get_turns(mixer_frequency, tone.start)).rem_euclid(1.0),
        ..tone
    }
}
