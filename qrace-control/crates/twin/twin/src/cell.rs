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
//
// Modified from tergite_twin/chip/cell.py of tergite-twin,
// (C) Copyright Chalmers Next Labs AB 2026, licensed under the Apache License, Version 2.0.

//! A cell of the chip: transmons, and the couplers between them, evolving together.
//!
//! H/h = sum(f_j n_j + alpha_j n_j (n_j - 1) / 2) + sum(g_ij (a_i' a_j + a_j' a_i)), each coupler
//! at the frequency of its flux, each mode relaxing and dephasing at its T1 and T2. The state is
//! a density matrix flattened by rows, in a frame that turns every excitation at the cell's
//! frame frequency. Idling is exact. A drive tone is exact in a small cell; in a larger one,
//! and for flux pulses and pulses that overlap, the cell is stepped by unitaries, its loss
//! applied between them.

mod digests;
mod hamiltonian;
mod loss;
mod stepping;

use std::collections::HashMap;
use std::sync::Arc;

use nalgebra::DMatrix;
use num_complex::Complex64;

use self::digests::get_runs;
pub(crate) use self::digests::{get_bits, get_digest};
use self::hamiltonian::{
    StaticPair, check_modes, get_basis, get_blocks, get_coherences, get_collapses, get_differences,
    get_dressed, get_lowering,
};
pub(crate) use self::hamiltonian::{get_parked_energies, get_static_energies};
use self::loss::{apply_blocked, apply_sparse, get_liouvillian, get_turned, get_turned_by};
use self::stepping::{SampleTable, get_unitary};
use crate::Result;
use crate::config::{Coupler, Transmon};

pub(crate) const LEVELS: usize = 3;
/// A drive's envelope is sampled once a nanosecond, as the instruments play it.
pub(crate) const SAMPLE: f64 = 1e-9;
/// How many superoperators of a kind a cell keeps before it forgets them all.
const MAX_KEPT: usize = 50_000;
/// The excitations a cell keeps in all, so the transmons it may hold: each can be excited at
/// once, and a pair swap to the second level of one.
const MAX_EXCITATIONS: usize = 3;
const MAX_MODES: usize = 5;
const FIT_ITERATIONS: usize = 20;
/// A cell of more states than this plays a drive tone a nanosecond at a time, its loss between
/// the steps; a smaller one by the tone's superoperator.
const MAX_EXACT_STATES: usize = 10;
/// The loss of a stepped pulse is applied around each chunk of its unitary, this long in ns.
const DAMPING_CHUNK: usize = 1;
/// How often a sample of stepped pulses is stepped through before its unitary is taken as a
/// function of its phase: the same on any machine, so that a seeded twin reads the same.
const TABLE_AFTER: usize = 16;
/// The fewest and most phases a sample's unitary is stepped through at to take it as a function
/// of its phase, the count doubling until it is known.
const TABLE_PHASES: std::ops::RangeInclusive<usize> = 16..=512;
/// How far, entry by entry, a sample's unitary taken as a function of its phase may be from
/// stepping through it, halfway between the phases it is known at.
const TABLE_TOLERANCE: f64 = 1e-10;
/// The smallest Fourier coefficient of a sample's unitary that is kept: far below the tolerance
/// the function is taken within.
const MIN_COEFFICIENT: f64 = 1e-14;
/// The smallest element of a superoperator of loss that is kept: far below what a population
/// is told apart by.
const MIN_ELEMENT: f64 = 1e-18;
/// A flux pulse folded into one superoperator has its loss applied around each chunk of its
/// unitary this long in ns, which is far longer than a nanosecond to keep a fold cheap.
const FLUX_CHUNK: usize = 20;
/// A cell of more states than this does not fold flux pulses: a fold is a matrix of the square
/// of its states on each side.
const MAX_FOLDED_STATES: usize = 24;
/// The most bytes of folded flux pulses a cell keeps; it forgets them all past it.
const MAX_FOLDED_BYTES: usize = 1 << 30;

type Matrix = DMatrix<Complex64>;
/// Density matrices flattened by rows, one a column.
pub(crate) type States = DMatrix<Complex64>;
/// The population of each dressed state, one column for each state.
#[cfg(test)]
pub(crate) type Populations = DMatrix<f64>;
/// A superoperator split by how many more excitations an element's row has than its column,
/// which idling and loss keep.
type Blocked = Vec<Matrix>;
/// A superoperator by the elements of each row that count: their columns and values.
type Sparse = Vec<Vec<(usize, Complex64)>>;
/// What tells a tone apart: its mode, its samples' bits and its frequency, rounded.
type ToneKey = (usize, Vec<[u64; 2]>, i64);
/// What tells stepped pulses apart: their length, and each pulse's mode, start, samples,
/// frequency and phase.
type PulsesKey = (i64, Vec<(usize, i64, Vec<[u64; 2]>, u64, u64)>);
/// What tells a sample of stepped pulses apart, but for their phases: the steps it is played
/// in, and each pulse's mode, its value's bits and its frequency's, by mode.
type SampleKey = (usize, Vec<(usize, [u64; 2], u64)>);
/// What tells a folded flux pulse apart: its mode, the digest of its samples, its frequency's
/// bits and the bin of its phase.
type FoldKey = (usize, [u64; 2], u64, usize);
/// A pulse within a sample: its mode, value, frequency in Hz, and phase in turns at the sample's
/// start, of its carrier on a flux line and against the cell's frame on a drive line.
type InSample = (usize, Complex64, f64, f64);

/// A tone, or a pulse, on a line of a cell.
///
/// The `'a` says it borrows its samples from what was played rather than copying them.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Pulse<'a> {
    pub(crate) mode: usize,
    pub(crate) start: i64,
    /// At the chip, a sample a nanosecond.
    pub(crate) envelope: &'a [Complex64],
    pub(crate) frequency: f64,
    /// On a drive line, the turns by which the tone leads the cell's frame at its start; on a
    /// flux line, its carrier's phase at its start.
    pub(crate) phase: f64,
}

impl Pulse<'_> {
    pub(crate) fn get_stop(&self) -> i64 {
        self.start + self.envelope.len() as i64
    }
}

/// What a drive tone does: its superoperator, or the unitary of a nanosecond of each run of its
/// equal samples and the run's length.
enum ToneEffect {
    Exact(Matrix),
    Stepped(Vec<(Matrix, usize)>),
}

/// Transmons, and the couplers between them, whose idling and pulses evolve their state.
pub(crate) struct Cell {
    modes: Vec<String>,
    transmon_count: usize,
    couplers: Vec<Coupler>,
    fluxes: Vec<f64>,
    rabi_frequencies: Vec<f64>,
    basis: Vec<Vec<usize>>,
    totals: Vec<usize>,
    lowerings: Vec<DMatrix<f64>>,
    hamiltonian: DMatrix<f64>,
    dressed: DMatrix<f64>,
    frame_frequency: f64,
    is_each_number_kept: bool,
    collapses: Vec<DMatrix<f64>>,
    /// Of each mode, the ratio of the populations of each level and the one below it that its
    /// bath leaves it in: 0 for one that relaxes to its ground state.
    ratios: Vec<f64>,
    /// The elements of a flattened density matrix, by how many more excitations their row
    /// has than their column.
    differences: Vec<Vec<usize>>,
    /// That difference for each element.
    coherences: Vec<f64>,
    /// The basis states, by their excitations, which the Hamiltonian keeps apart.
    blocks: Vec<Vec<usize>>,
    idles: HashMap<i64, Blocked>,
    /// `Arc` in the maps below: a caller keeps using a matrix while the cell, which is
    /// changed to work out others, holds on to it too, and no copy of it is made.
    dampings: HashMap<i64, Arc<Sparse>>,
    tones: HashMap<ToneKey, ToneEffect>,
    pulses: HashMap<PulsesKey, Vec<(f64, Matrix)>>,
    samples: HashMap<SampleKey, SampleTable>,
    /// How many bins a turn of a flux pulse's carrier phase is rounded to, if it is.
    flux_bins: Option<usize>,
    /// The flux pulses, each at a bin of its phase, as one superoperator of the cell's states.
    folds: HashMap<FoldKey, Arc<Matrix>>,
}

impl Cell {
    /// Models the cell of the transmons, the couplers between them at their fluxes in flux
    /// quanta, and the energies in Hz, by their levels, that parked couplers outside the cell
    /// add to pairs of its transmons.
    pub(crate) fn new(
        transmons: &[(String, Transmon)],
        couplers: &[(String, Coupler, f64)],
        statics: &[([String; 2], [[f64; LEVELS]; LEVELS])],
    ) -> Result<Self> {
        let modes = get_mode_names(transmons, couplers);
        check_modes(&modes, transmons.len(), couplers)?;
        let basis = get_basis(modes.len(), MAX_EXCITATIONS);
        let totals: Vec<usize> = basis.iter().map(|state| state.iter().sum()).collect();
        let lowerings: Vec<DMatrix<f64>> = (0..modes.len())
            .map(|mode| get_lowering(&basis, mode))
            .collect();
        let size = basis.len();
        let statics = find_static_pairs(&modes, statics);
        let mut cell = Self {
            transmon_count: transmons.len(),
            couplers: couplers
                .iter()
                .map(|(_, coupler, _)| coupler.clone())
                .collect(),
            fluxes: couplers.iter().map(|(_, _, flux)| *flux).collect(),
            rabi_frequencies: get_rabi_frequencies(transmons, couplers.len()),
            frame_frequency: get_mean_frequency(transmons),
            collapses: get_collapses(transmons, couplers, &lowerings),
            ratios: get_bath_ratios(transmons, couplers.len()),
            differences: get_differences(&totals),
            coherences: get_coherences(&totals),
            blocks: get_blocks(&totals),
            modes,
            basis,
            totals,
            lowerings,
            hamiltonian: DMatrix::zeros(size, size),
            dressed: DMatrix::identity(size, size),
            is_each_number_kept: true,
            idles: HashMap::new(),
            dampings: HashMap::new(),
            tones: HashMap::new(),
            pulses: HashMap::new(),
            samples: HashMap::new(),
            flux_bins: None,
            folds: HashMap::new(),
        };
        cell.fit_hamiltonian(transmons, &statics);
        Ok(cell)
    }

    /// Sets the Hamiltonian that gives the transmons their frequencies, and its dressed states.
    fn fit_hamiltonian(&mut self, transmons: &[(String, Transmon)], statics: &[StaticPair]) {
        let bare = self.fit_bare(transmons, statics);
        self.hamiltonian = self.get_hamiltonian(&bare, &self.fluxes, statics);
        self.dressed = get_dressed(&self.hamiltonian);
        let size = self.get_size();
        self.is_each_number_kept = (0..size).all(|row| {
            (0..size).all(|column| row == column || self.hamiltonian[(row, column)] == 0.0)
        });
    }

    /// Rounds a flux pulse's carrier phase to a number of bins a turn, and plays each pulse at a
    /// bin as one superoperator kept for the pulses that repeat it, whose phases run on from
    /// shot to shot. A cell of more than `MAX_FOLDED_STATES` states plays them as it did.
    pub(crate) fn set_flux_bins(&mut self, bins: Option<u32>) {
        self.flux_bins = bins
            .filter(|_| self.get_size() <= MAX_FOLDED_STATES)
            .map(|bins| bins.max(1) as usize);
        self.folds.clear();
    }

    /// A flux pulse's carrier phase in turns as the cell plays it, in its bin if it rounds them.
    pub(crate) fn get_flux_phase(&self, phase: f64) -> f64 {
        match self.flux_bins {
            Some(bins) => self.get_flux_bin(phase) as f64 / bins as f64,
            None => phase,
        }
    }

    fn get_flux_bin(&self, phase: f64) -> usize {
        let bins = self.flux_bins.unwrap_or(1);
        (phase.rem_euclid(1.0) * bins as f64).round() as usize % bins
    }

    /// Its basis: each mode's level in each state.
    #[cfg(test)]
    pub(crate) fn get_basis(&self) -> &[Vec<usize>] {
        &self.basis
    }

    pub(crate) fn get_size(&self) -> usize {
        self.basis.len()
    }

    /// The frequency its frame turns every excitation at, in Hz.
    pub(crate) fn get_frame_frequency(&self) -> f64 {
        self.frame_frequency
    }

    /// Whether, with no exchange between its modes, each keeps its own excitations.
    pub(crate) fn is_each_number_kept(&self) -> bool {
        self.is_each_number_kept
    }

    /// The index of a transmon or coupler among its modes.
    pub(crate) fn get_mode(&self, name: &str) -> Option<usize> {
        self.modes.iter().position(|mode| mode == name)
    }

    pub(crate) fn is_coupler(&self, mode: usize) -> bool {
        mode >= self.transmon_count
    }

    /// Each transmon's level in a dressed state, by the state's index in the basis.
    pub(crate) fn get_levels(&self, index: usize) -> Vec<(&str, usize)> {
        (0..self.transmon_count)
            .map(|mode| (self.modes[mode].as_str(), self.basis[index][mode]))
            .collect()
    }

    /// The level of a mode in a dressed state, by the state's index in the basis.
    pub(crate) fn get_level(&self, index: usize, mode: usize) -> usize {
        self.basis[index][mode]
    }

    /// How many excitations a dressed state has in all, by its index in the basis.
    pub(crate) fn get_total(&self, index: usize) -> usize {
        self.totals[index]
    }

    /// How many modes it has: its transmons, then its couplers.
    pub(crate) fn get_mode_count(&self) -> usize {
        self.modes.len()
    }

    /// Its dressed states, a column each, in the basis.
    pub(crate) fn get_dressed(&self) -> &DMatrix<f64> {
        &self.dressed
    }

    /// The populations of its dressed states that it rests in, undriven, as its baths leave each
    /// mode: its ground state but for the transmons that their bath excites. A level's population
    /// is the one below's times the mode's ratio, as a bath at a temperature leaves it.
    pub(crate) fn get_resting_populations(&self) -> Vec<f64> {
        let weights: Vec<f64> = self
            .basis
            .iter()
            .map(|levels| get_weight(levels, &self.ratios))
            .collect();
        let total: f64 = weights.iter().sum();
        weights.iter().map(|weight| weight / total).collect()
    }

    /// Its ground state.
    #[cfg(test)]
    pub(crate) fn get_ground_state(&self) -> States {
        let ground = self.dressed.column(0);
        let size = self.get_size();
        States::from_fn(size * size, 1, |element, _| {
            Complex64::new(ground[element / size] * ground[element % size], 0.0)
        })
    }

    /// Idles the cell, undriven, for a duration in ns.
    pub(crate) fn idle(&mut self, states: &States, duration: i64) -> States {
        if duration == 0 {
            return states.clone();
        }
        if !self.idles.contains_key(&duration) {
            let frame = self.get_frame_hamiltonian(self.frame_frequency);
            let liouvillian = get_liouvillian(&frame, &self.collapses);
            let blocked = self.get_blocked(&liouvillian, duration as f64 * SAMPLE);
            keep(&mut self.idles, duration, blocked);
        }
        apply_blocked(&self.idles[&duration], &self.differences, states)
    }

    /// Plays a drive tone of a constant frequency in Hz on a transmon, its phase the turns by
    /// which it leads the cell's frame at its start.
    pub(crate) fn play_tone(&mut self, states: &States, pulse: &Pulse) -> States {
        let key = (
            pulse.mode,
            get_bits(pulse.envelope),
            pulse.frequency.round() as i64,
        );
        if !self.tones.contains_key(&key) {
            let effect = self.get_tone_effect(pulse.mode, pulse.envelope, pulse.frequency);
            keep(&mut self.tones, key.clone(), effect);
        }
        let turns = (pulse.frequency - self.frame_frequency) * pulse.envelope.len() as f64 * SAMPLE
            + pulse.phase;
        let turned = get_turned(states, &self.coherences, pulse.phase);
        let played = match &self.tones[&key] {
            ToneEffect::Exact(propagator) => propagator * turned,
            ToneEffect::Stepped(runs) => {
                // A copy, as playing changes the cell that keeps the runs.
                let runs: Vec<(Matrix, usize)> = runs.clone();
                self.play_runs(&turned, &runs)
            }
        };
        get_turned(&played, &self.coherences, -turns)
    }

    /// Plays the runs of a stepped tone, a nanosecond at a time.
    fn play_runs(&mut self, states: &States, runs: &[(Matrix, usize)]) -> States {
        let mut steps: Vec<(f64, &Matrix)> = Vec::new();
        for (unitary, length) in runs {
            steps.extend(std::iter::repeat_n((SAMPLE, unitary), *length));
        }
        self.play_damped(states, &steps)
    }

    /// Plays pulses that overlap, or a flux pulse, from a start to a stop in ns, a step at a
    /// time: drives in the cell's frame, and each coupler's frequency following its flux, carrier
    /// and all. Its loss is applied around each chunk of the steps.
    pub(crate) fn play_stepped(
        &mut self,
        states: &States,
        pulses: &[Pulse],
        start: i64,
        stop: i64,
    ) -> States {
        if let Some(fold) = self.get_lone_flux_fold(pulses, stop - start) {
            // `fold` is shared with the cell (`Arc`): `&*fold` is the matrix in it.
            return &*fold * states;
        }
        if let Some(chunks) = self.get_sampled_unitaries(pulses, start, stop, DAMPING_CHUNK) {
            return self.play_damped(states, &borrow_unitaries(&chunks));
        }
        let key = get_pulses_key(pulses, start, stop);
        if !self.pulses.contains_key(&key) {
            let chunks = self.get_stepped_unitaries(pulses, start, stop);
            keep(&mut self.pulses, key.clone(), chunks);
        }
        // A copy, as playing changes the cell that keeps the chunks.
        let chunks: Vec<(f64, Matrix)> = self.pulses[&key].clone();
        self.play_damped(states, &borrow_unitaries(&chunks))
    }

    /// The folded superoperator of pulses that are a flux pulse alone, if the cell folds them.
    fn get_lone_flux_fold(&mut self, pulses: &[Pulse], length: i64) -> Option<Arc<Matrix>> {
        let [pulse] = pulses else {
            return None;
        };
        if self.flux_bins.is_none() || !self.is_coupler(pulse.mode) {
            return None;
        }
        self.get_folded(pulse, length)
    }

    /// Plays unitaries, each its length in seconds, each between halves of the cell's loss over
    /// its length.
    fn play_damped(&mut self, states: &States, chunks: &[(f64, &Matrix)]) -> States {
        let Some((first, _)) = chunks.first() else {
            return states.clone();
        };
        let mut states = apply_sparse(&self.get_damping(first / 2.0), states);
        for (index, (length, unitary)) in chunks.iter().enumerate() {
            states = get_turned_by(&states, unitary, &self.totals);
            // The halves of the loss of neighbouring chunks are applied at once.
            let next = match chunks.get(index + 1) {
                Some((next, _)) => *next,
                None => 0.0,
            };
            let damping = self.get_damping((length + next) / 2.0);
            states = apply_sparse(&damping, &states);
        }
        states
    }

    /// The population of each dressed state, clipped to be a distribution; a column of them
    /// for each state.
    #[cfg(test)]
    pub(crate) fn get_populations(&self, states: &States) -> Populations {
        let size = self.get_size();
        let mut populations = Populations::zeros(size, states.ncols());
        for (column, state) in states.column_iter().enumerate() {
            let real = DMatrix::from_fn(size, size, |row, other| state[row * size + other].re);
            let projected = self.dressed.transpose() * real * &self.dressed;
            let mut total = 0.0;
            for index in 0..size {
                let population = projected[(index, index)].max(0.0);
                populations[(index, column)] = population;
                total += population;
            }
            for index in 0..size {
                populations[(index, column)] /= total;
            }
        }
        populations
    }

    /// The mixture of dressed states of populations, as a measurement leaves the ensemble; one
    /// column for each column of populations.
    #[cfg(test)]
    pub(crate) fn get_mixture(&self, populations: &Populations) -> States {
        let size = self.get_size();
        let mut states = States::zeros(size * size, populations.ncols());
        for (column, weights) in populations.column_iter().enumerate() {
            let scaled = DMatrix::from_fn(size, size, |row, index| {
                self.dressed[(row, index)] * weights[index]
            });
            let mixed = scaled * self.dressed.transpose();
            for row in 0..size {
                for other in 0..size {
                    states[(row * size + other, column)] = Complex64::new(mixed[(row, other)], 0.0);
                }
            }
        }
        states
    }

    /// The dressed energies of its states, in Hz, as its Hamiltonian has them.
    fn get_dressed_energies(&self) -> Vec<f64> {
        let projected = self.dressed.transpose() * &self.hamiltonian * &self.dressed;
        (0..self.get_size())
            .map(|index| projected[(index, index)])
            .collect()
    }

    /// What a drive tone of a frequency in Hz does to the states, the tone on a mode's line: its
    /// superoperator, or for a cell of many states the unitaries of its runs of equal samples.
    fn get_tone_effect(&self, mode: usize, envelope: &[Complex64], frequency: f64) -> ToneEffect {
        let frame = self.get_frame_hamiltonian(frequency);
        let lowering = self.lowerings[mode].map(|value| Complex64::new(value, 0.0));
        let raising = lowering.transpose();
        let half = Complex64::new(self.rabi_frequencies[mode] / 2.0, 0.0);
        // The mixers send the envelope's upper sideband, so the transmon's raising takes its
        // conjugate.
        let get_hamiltonian =
            |value: Complex64| &frame + (&raising * value.conj() + &lowering * value) * half;
        let runs = get_runs(envelope);
        if self.get_size() <= MAX_EXACT_STATES {
            let size = self.get_size() * self.get_size();
            let mut propagator = Matrix::identity(size, size);
            for (value, length) in runs {
                let liouvillian = get_liouvillian(&get_hamiltonian(value), &self.collapses);
                propagator =
                    (liouvillian * Complex64::new(length as f64 * SAMPLE, 0.0)).exp() * propagator;
            }
            ToneEffect::Exact(propagator)
        } else {
            ToneEffect::Stepped(
                runs.into_iter()
                    .map(|(value, length)| (get_unitary(&get_hamiltonian(value), SAMPLE), length))
                    .collect(),
            )
        }
    }
}

/// The names of the modes: the transmons, then the couplers.
fn get_mode_names(
    transmons: &[(String, Transmon)],
    couplers: &[(String, Coupler, f64)],
) -> Vec<String> {
    let mut names = Vec::new();
    for (name, _) in transmons {
        names.push(name.clone());
    }
    for (name, _, _) in couplers {
        names.push(name.clone());
    }
    names
}

/// The static energies of pairs of transmons by their modes, leaving out pairs not of the cell.
fn find_static_pairs(
    modes: &[String],
    statics: &[([String; 2], [[f64; LEVELS]; LEVELS])],
) -> Vec<StaticPair> {
    let find_mode = |name: &str| modes.iter().position(|mode| mode == name);
    let mut pairs = Vec::new();
    for ([first, second], energies) in statics {
        if let (Some(first), Some(second)) = (find_mode(first), find_mode(second)) {
            pairs.push(([first, second], *energies));
        }
    }
    pairs
}

/// The Rabi frequency of each mode: 0 for a coupler, which is not driven.
fn get_rabi_frequencies(transmons: &[(String, Transmon)], coupler_count: usize) -> Vec<f64> {
    transmons
        .iter()
        .map(|(_, transmon)| transmon.rabi_frequency)
        .chain(std::iter::repeat_n(0.0, coupler_count))
        .collect()
}

/// The mean of the transmons' frequencies in Hz, which a cell's frame turns at.
fn get_mean_frequency(transmons: &[(String, Transmon)]) -> f64 {
    let total: f64 = transmons
        .iter()
        .map(|(_, transmon)| transmon.frequency)
        .sum();
    total / transmons.len() as f64
}

/// The `ratios` of the modes: of the transmons by their residual populations, and 0 for the
/// couplers.
fn get_bath_ratios(transmons: &[(String, Transmon)], coupler_count: usize) -> Vec<f64> {
    transmons
        .iter()
        .map(|(_, transmon)| transmon.residual_population / (1.0 - transmon.residual_population))
        .chain(std::iter::repeat_n(0.0, coupler_count))
        .collect()
}

/// The weight of a basis state in what the baths leave: the product, over the modes, of each
/// mode's ratio once for each of its levels.
fn get_weight(levels: &[usize], ratios: &[f64]) -> f64 {
    levels
        .iter()
        .zip(ratios)
        .map(|(level, ratio)| {
            if *level == 0 {
                1.0
            } else {
                ratio.powi(*level as i32)
            }
        })
        .product()
}

/// What tells stepped pulses apart, each placed from the start.
fn get_pulses_key(pulses: &[Pulse], start: i64, stop: i64) -> PulsesKey {
    let parts = pulses
        .iter()
        .map(|pulse| {
            (
                pulse.mode,
                pulse.start - start,
                get_bits(pulse.envelope),
                pulse.frequency.to_bits(),
                pulse.phase.rem_euclid(1.0).to_bits(),
            )
        })
        .collect();
    (stop - start, parts)
}

/// Chunks of unitaries as `play_damped` takes them, borrowing each rather than copying it.
fn borrow_unitaries(chunks: &[(f64, Matrix)]) -> Vec<(f64, &Matrix)> {
    chunks
        .iter()
        .map(|(length, unitary)| (*length, unitary))
        .collect()
}

/// Keeps a value by its key, forgetting all once there are too many. Generic over the key `K`
/// and value `V`, for any of the cell's maps.
fn keep<K: std::hash::Hash + Eq, V>(kept: &mut HashMap<K, V>, key: K, value: V) {
    if kept.len() >= MAX_KEPT {
        kept.clear();
    }
    kept.insert(key, value);
}

/// The populations of the levels of a state of one column, as a vector.
#[cfg(test)]
pub(crate) fn get_column(populations: &Populations) -> Vec<f64> {
    populations.column(0).iter().copied().collect()
}

#[cfg(test)]
mod tests;
