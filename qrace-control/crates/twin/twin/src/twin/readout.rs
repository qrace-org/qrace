// This code is part of rfqontrol.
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

//! Reading the transmons out: what a feedline passes, and the levels a reading draws and
//! leaves.

use num_complex::Complex64;
use rand::Rng;
use rand::rngs::SmallRng;
use rfqontrol_emulator::qblox::{Outputs, Tone};

use super::{Dressed, Group, LEAST_COHERENCE, LEAST_CONTRAST, Twin};
use crate::Result;
use crate::cell::{Cell, LEVELS};
use crate::resonator::{DressedResonator, get_transmission};
use crate::wiring::Feedline;

impl Twin {
    /// Reads a transmon at a time: the level it is found in. A time read before gives the
    /// level it found; one before the last reading of its group, which a run does not ask for,
    /// the level of the reading before it.
    pub(super) fn read(&mut self, outputs: &dyn Outputs, name: &str, time: i64) -> Result<usize> {
        if let Some(level) = self.get_reading(name, time) {
            return Ok(level);
        }
        self.update_groups(outputs);
        let index = self.get_group_index(name);
        let level = self.find_level(outputs, index, name, time)?;
        // `entry`: the readings of a transmon read for the first time are added.
        let readings = self.run.readings.entry(name.to_owned()).or_default();
        readings.insert(time, level);
        Ok(level)
    }

    /// The level a transmon was found in at a time, if it was read then.
    fn get_reading(&self, name: &str, time: i64) -> Option<usize> {
        let levels = self.run.readings.get(name)?;
        levels.get(&time).copied()
    }

    fn get_group_index(&self, name: &str) -> usize {
        self.run
            .groups
            .iter()
            .position(|group| group.transmons.iter().any(|transmon| transmon == name))
            .expect("each transmon is in a group")
    }

    /// The level of a transmon at a time it has not been read at, from the group of an index:
    /// as the group has drawn it, or by a new reading.
    fn find_level(
        &mut self,
        outputs: &dyn Outputs,
        index: usize,
        name: &str,
        time: i64,
    ) -> Result<usize> {
        let group = &self.run.groups[index];
        if let Some(levels) = group.levels.get(&time) {
            let level = get_level(levels, name);
            if time == group.time {
                self.condition(index, &[(name.to_owned(), level)])?;
            }
            return Ok(level);
        }
        if time < group.time {
            return Ok(self.get_last_level(name, time));
        }
        let levels = self.read_group(outputs, index, name, time)?;
        Ok(get_level(&levels, name))
    }

    /// Reads a transmon of a group at a time: plays the group there, again through the readings
    /// it had in another group, each leaving it as it found it, and draws one of its dressed
    /// states. The group is left projected onto the transmon's level in that state, and its
    /// couplers' levels; a transmon of it read at the same time projects it onto its own. Gives
    /// each transmon's level in that state.
    ///
    /// A coupler is not read, but is left in its level: what it would keep of coherences is of
    /// the order of its small excitation, and would cost the stretch after the reading a play for
    /// each operator it adds.
    pub(super) fn read_group(
        &mut self,
        outputs: &dyn Outputs,
        index: usize,
        name: &str,
        time: i64,
    ) -> Result<Vec<(String, usize)>> {
        self.replay_readings(outputs, index, time)?;
        self.play_group(outputs, index, time)?;
        self.condition_on_readings(index, time)?;
        self.draw_reading(index, name, time)
    }

    /// Plays a group through the times before a time that it has yet to play again, each leaving
    /// it as it found it.
    fn replay_readings(&mut self, outputs: &dyn Outputs, index: usize, time: i64) -> Result<()> {
        // Copied out, as playing the group changes it.
        let replayed: Vec<i64> = self.run.groups[index]
            .replayed
            .range(..time)
            .copied()
            .collect();
        for earlier in replayed {
            self.play_group(outputs, index, earlier)?;
            self.condition_on_readings(index, earlier)?;
            let state = self.run.groups[index].state.as_mut();
            let state = state.expect("the group is played");
            let drawn = draw(&mut self.mixtures, &get_populations(state));
            keep_coherent(state, drawn);
        }
        let group = &mut self.run.groups[index];
        group.replayed.retain(|replayed| *replayed > time);
        Ok(())
    }

    /// Draws one of the dressed states of a group played to a time, projects the group onto it,
    /// and keeps and gives each transmon's level in it.
    fn draw_reading(
        &mut self,
        index: usize,
        name: &str,
        time: i64,
    ) -> Result<Vec<(String, usize)>> {
        let group = &mut self.run.groups[index];
        let state = group.state.as_mut().expect("the group is played");
        let drawn = draw(&mut self.random, &get_populations(state));
        let cell = &self
            .chip
            .get_cell(&group.transmons, &group.couplers, &self.run.active)?
            .cell;
        let levels: Vec<(String, usize)> = cell
            .get_levels(drawn)
            .into_iter()
            .map(|(name, level)| (name.to_owned(), level))
            .collect();
        project_onto_drawn(cell, state, name, drawn);
        keep_coherent(state, drawn);
        group.levels.insert(time, levels.clone());
        Ok(levels)
    }

    /// Projects a group's state onto the levels its transmons were read in at a time, in the
    /// groups they were in before, where it was last played to.
    pub(super) fn condition_on_readings(&mut self, index: usize, time: i64) -> Result<()> {
        let mut read = Vec::new();
        for name in &self.run.groups[index].transmons {
            if let Some(level) = self.get_reading(name, time) {
                read.push((name.clone(), level));
            }
        }
        self.condition(index, &read)
    }

    /// Projects a group's state onto the levels some of its transmons were read in, at the time
    /// it was last played to.
    pub(super) fn condition(&mut self, index: usize, read: &[(String, usize)]) -> Result<()> {
        let group = &mut self.run.groups[index];
        if read.is_empty() {
            return Ok(());
        }
        let Some(state) = &mut group.state else {
            return Ok(());
        };
        let kept = self
            .chip
            .get_cell(&group.transmons, &group.couplers, &self.run.active)?;
        condition(&kept.cell, state, read);
        Ok(())
    }

    /// Whether the tones a feedline's output sends tell the levels of each
    /// of its transmons apart: a transmon whose resonator passes it alike in every level is not
    /// read by it.
    pub(super) fn get_probed(&self, line: &Feedline, sent: &[Tone]) -> Vec<bool> {
        let source = line.source.get_amplitude_gain();
        line.transmons
            .iter()
            .map(|name| {
                let resonator = &self.resonators[name];
                sent.iter().any(|tone| is_probing(resonator, tone, source))
            })
            .collect()
    }

    /// The level a transmon was last read in up to a time: its ground state if it was not.
    pub(super) fn get_last_level(&self, name: &str, time: i64) -> usize {
        let Some(levels) = self.run.readings.get(name) else {
            return 0;
        };
        match levels.range(..=time).next_back() {
            Some((_, level)) => *level,
            None => 0,
        }
    }

    /// What comes back to a feedline's input of the tones its output sent, its transmons in their
    /// levels.
    pub(super) fn get_passed(
        &self,
        line: &Feedline,
        levels: &[usize],
        sent: Vec<Tone>,
    ) -> Vec<Tone> {
        let resonators: Vec<&DressedResonator> = line
            .transmons
            .iter()
            .map(|name| &self.resonators[name])
            .collect();
        sent.into_iter()
            .map(|tone| get_passed_tone(line, &resonators, levels, tone))
            .collect()
    }
}

/// Whether a tone, scaled by a gain on its way to the chip, comes back from a resonator
/// differently for some level of its transmon than for the ground state.
fn is_probing(resonator: &DressedResonator, tone: &Tone, gain: f64) -> bool {
    let amplitude = get_peak(&tone.envelope) * gain;
    if amplitude == 0.0 {
        return false;
    }
    let ground = get_transmission(resonator, tone.frequency, 0, amplitude);
    (1..LEVELS).any(|level| {
        let passed = get_transmission(resonator, tone.frequency, level, amplitude);
        (passed - ground).norm() > LEAST_CONTRAST
    })
}

/// A tone as it comes back through the resonators of a feedline, its transmons in their levels.
fn get_passed_tone(
    line: &Feedline,
    resonators: &[&DressedResonator],
    levels: &[usize],
    tone: Tone,
) -> Tone {
    let source = line.source.get_amplitude_gain();
    let sink = line.sink.get_amplitude_gain();
    // A pulse is mostly runs of equal samples: each run's transmission is worked out once.
    let mut envelope = Vec::with_capacity(tone.envelope.len());
    for run in tone.envelope.chunk_by(|first, second| first == second) {
        let at_chip = run[0] * source;
        let amplitude = at_chip.norm();
        let factor: Complex64 = resonators
            .iter()
            .zip(levels)
            .map(|(resonator, level)| {
                get_transmission(resonator, tone.frequency, *level, amplitude)
            })
            .product();
        envelope.resize(envelope.len() + run.len(), at_chip * factor * sink);
    }
    Tone {
        start: tone.start + line.delay,
        envelope,
        ..tone
    }
}

/// Projects a state of a cell onto the levels that the transmon read and the couplers have in the
/// dressed state drawn.
fn project_onto_drawn(cell: &Cell, state: &mut Dressed, name: &str, drawn: usize) {
    let modes: Vec<usize> = (0..cell.get_mode_count())
        .filter(|mode| cell.is_coupler(*mode) || cell.get_mode(name) == Some(*mode))
        .collect();
    project(state, |other| {
        modes
            .iter()
            .all(|mode| cell.get_level(other, *mode) == cell.get_level(drawn, *mode))
    });
}

/// The greatest magnitude of samples.
pub(super) fn get_peak(samples: &[Complex64]) -> f64 {
    let mut greatest_squared = 0.0_f64;
    for sample in samples {
        greatest_squared = greatest_squared.max(sample.norm_sqr());
    }
    greatest_squared.sqrt()
}

pub(super) fn get_level(levels: &[(String, usize)], name: &str) -> usize {
    for (transmon, level) in levels {
        if transmon == name {
            return *level;
        }
    }
    0
}

/// A group's state at its last reading: the state its cell rests in before the first.
pub(super) fn get_group_state(group: &Group, cell: &Cell) -> Dressed {
    if let Some(state) = &group.state {
        return state.clone();
    }
    let populations = cell.get_resting_populations();
    Dressed::from_fn(populations.len(), populations.len(), |row, column| {
        if row == column {
            Complex64::new(populations[row], 0.0)
        } else {
            Complex64::ZERO
        }
    })
}

/// The population of each dressed state of a density matrix, clipped to be a distribution.
pub(super) fn get_populations(state: &Dressed) -> Vec<f64> {
    let populations: Vec<f64> = state
        .diagonal()
        .iter()
        .map(|value| value.re.max(0.0))
        .collect();
    let total: f64 = populations.iter().sum();
    populations
        .iter()
        .map(|population| population / total)
        .collect()
}

/// Draws a dressed state from populations, by its index.
pub(super) fn draw(random: &mut SmallRng, populations: &[f64]) -> usize {
    let drawn: f64 = random.random();
    let mut cumulative = 0.0;
    for (index, population) in populations.iter().enumerate() {
        cumulative += population;
        if drawn < cumulative {
            return index;
        }
    }
    populations.len() - 1
}

/// Projects a density matrix onto the dressed states kept, and renormalises it, as a projective
/// measurement that finds them leaves a shot. One with no population in them, which a reading
/// cannot have found, is left as it was.
pub(super) fn project(state: &mut Dressed, is_kept: impl Fn(usize) -> bool) {
    let size = state.nrows();
    let kept: Vec<bool> = (0..size).map(is_kept).collect();
    let total: f64 = (0..size)
        .filter(|index| kept[*index])
        .map(|index| state[(index, index)].re)
        .sum();
    if total <= 0.0 {
        return;
    }
    for row in 0..size {
        for column in 0..size {
            state[(row, column)] = if kept[row] && kept[column] {
                state[(row, column)] / total
            } else {
                Complex64::ZERO
            };
        }
    }
}

/// Projects a density matrix of the dressed states of a cell onto the levels that transmons of it
/// were read in: the elements among the states in which each is in its level are kept,
/// renormalised, and the others lost, so the transmons not read keep their coherences. A matrix
/// with no population in those states, which a reading cannot have found, is left as it was.
///
/// The projection is onto dressed states, the states a reading is drawn from: those of the
/// cell's Hamiltonian, so what it leaves does not move between them as the cell idles, and the
/// chance of the levels is what it keeps of the populations.
pub(super) fn condition(cell: &Cell, state: &mut Dressed, read: &[(String, usize)]) {
    let mut modes = Vec::new();
    for (name, level) in read {
        if let Some(mode) = cell.get_mode(name) {
            modes.push((mode, *level));
        }
    }
    project(state, |index| {
        modes
            .iter()
            .all(|(mode, level)| cell.get_level(index, *mode) == *level)
    });
}

/// Keeps of a density matrix the dressed states that a state drawn from it is coherent with,
/// through others or not, and renormalises it: one of the mixtures it is the sum of, drawn by its
/// weight when the state is drawn from the populations. Over the shots that is the same
/// ensemble, and a shot plays only the states it holds: one, when a reading leaves no
/// superposition.
pub(super) fn keep_coherent(state: &mut Dressed, drawn: usize) {
    let size = state.nrows();
    let mut kept = vec![false; size];
    kept[drawn] = true;
    let mut next = vec![drawn];
    while let Some(index) = next.pop() {
        for other in 0..size {
            if !kept[other] && state[(index, other)].norm() > LEAST_COHERENCE {
                kept[other] = true;
                next.push(other);
            }
        }
    }
    project(state, |index| kept[index]);
}
