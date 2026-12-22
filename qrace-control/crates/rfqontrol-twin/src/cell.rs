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

use std::collections::HashMap;
use std::f64::consts::TAU;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use nalgebra::{DMatrix, SymmetricEigen};
use num_complex::Complex64;

use crate::config::{Coupler, Transmon};
use crate::flux::{get_coupler_frequency, get_steps_per_sample};
use crate::{Error, Result};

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

/// A matrix as a function of a phase in turns, by the Fourier coefficients of each of its
/// entries that is not zero.
struct Fourier {
    rows: usize,
    columns: usize,
    /// The frequency of each entry's first coefficient; the others follow, one up each.
    lowest: i64,
    /// The entries, by their index in the matrix, how many frequencies above `lowest` the first
    /// of their coefficients that matters is, and those coefficients.
    entries: Vec<(usize, usize, Vec<Complex64>)>,
    /// How many frequencies there are from the lowest to the highest.
    frequencies: usize,
}

impl Fourier {
    /// From a matrix's values at evenly spaced phases from 0; of an even count, the highest
    /// frequency split evenly between it and its negative, so that the sum is real where the
    /// values are.
    fn new(values: &[Matrix]) -> Self {
        let count = values.len();
        let (rows, columns) = values[0].shape();
        let lowest = -((count / 2) as i64);
        let roots: Vec<Complex64> = (0..count)
            .map(|index| Complex64::cis(TAU * index as f64 / count as f64))
            .collect();
        let entries = (0..rows * columns)
            .filter(|entry| values.iter().any(|value| value[*entry] != Complex64::ZERO))
            .map(|entry| {
                let mut coefficients: Vec<Complex64> = (0..count as i64)
                    .map(|offset| {
                        let frequency = lowest + offset;
                        (values.iter().enumerate())
                            .map(|(index, value)| {
                                let root = (-(frequency * index as i64)).rem_euclid(count as i64);
                                value[entry] * roots[root as usize]
                            })
                            .sum::<Complex64>()
                            / count as f64
                    })
                    .collect();
                if count.is_multiple_of(2) {
                    coefficients[0] /= 2.0;
                    coefficients.push(coefficients[0]);
                }
                // The coefficients of the highest frequencies of a smooth function are far
                // below what a matrix is told apart by.
                let matters = |coefficient: &Complex64| coefficient.norm() > MIN_COEFFICIENT;
                let first = coefficients.iter().position(matters).unwrap_or(0);
                let last = coefficients.iter().rposition(matters).unwrap_or(0);
                (entry, first, coefficients[first..=last].to_vec())
            })
            .collect();
        Self {
            rows,
            columns,
            lowest,
            entries,
            frequencies: count + usize::from(count.is_multiple_of(2)),
        }
    }

    /// The matrix at a phase in turns.
    fn get(&self, phase: f64) -> Matrix {
        if self.entries.is_empty() {
            return Matrix::zeros(self.rows, self.columns);
        }
        let step = Complex64::cis(TAU * phase);
        let mut turn = Complex64::cis(TAU * self.lowest as f64 * phase);
        let turns: Vec<Complex64> = (0..self.frequencies)
            .map(|_| {
                let this = turn;
                turn *= step;
                this
            })
            .collect();
        let mut matrix = Matrix::zeros(self.rows, self.columns);
        for (entry, first, coefficients) in &self.entries {
            matrix[*entry] = (coefficients.iter().zip(&turns[*first..]))
                .map(|(c, t)| c * t)
                .sum();
        }
        matrix
    }
}

/// What a sample of stepped pulses does, by its phase: the carrier's of a flux pulse alone, or
/// of two drives, the second's against the first's, the cell turned by the first's.
enum SampleTable {
    /// Stepped through so many times.
    Seen(usize),
    /// Its unitary, a smooth function of the phase in turns.
    Smooth(Fourier),
    /// Stepped through each time: no number of phases tells its unitary within the tolerance.
    Rough,
}

/// A tone, or a pulse, on a line of a cell.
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
enum Played {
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
    dampings: HashMap<i64, Arc<Sparse>>,
    tones: HashMap<ToneKey, Played>,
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
        let modes: Vec<String> = transmons
            .iter()
            .map(|(name, _)| name.clone())
            .chain(couplers.iter().map(|(name, _, _)| name.clone()))
            .collect();
        check_modes(&modes, transmons.len(), couplers)?;
        let basis = get_basis(modes.len(), MAX_EXCITATIONS);
        let totals: Vec<usize> = basis.iter().map(|state| state.iter().sum()).collect();
        let lowerings: Vec<DMatrix<f64>> = (0..modes.len())
            .map(|mode| get_lowering(&basis, mode))
            .collect();
        let size = basis.len();
        let differences = get_differences(&totals);
        let coherences = (0..size * size)
            .map(|element| totals[element / size] as f64 - totals[element % size] as f64)
            .collect();
        let most = totals.iter().copied().max().unwrap_or(0);
        let blocks = (0..=most)
            .map(|total| (0..size).filter(|index| totals[*index] == total).collect())
            .collect();
        let mode_index = |name: &str| modes.iter().position(|mode| mode == name);
        let statics = statics
            .iter()
            .filter_map(|(pair, energies)| {
                Some(([mode_index(&pair[0])?, mode_index(&pair[1])?], *energies))
            })
            .collect();
        let mut cell = Self {
            transmon_count: transmons.len(),
            couplers: couplers
                .iter()
                .map(|(_, coupler, _)| coupler.clone())
                .collect(),
            fluxes: couplers.iter().map(|(_, _, flux)| *flux).collect(),
            rabi_frequencies: transmons
                .iter()
                .map(|(_, transmon)| transmon.rabi_frequency)
                .chain(couplers.iter().map(|_| 0.0))
                .collect(),
            frame_frequency: transmons
                .iter()
                .map(|(_, transmon)| transmon.frequency)
                .sum::<f64>()
                / transmons.len() as f64,
            collapses: get_collapses(transmons, couplers, &lowerings),
            ratios: transmons
                .iter()
                .map(|(_, transmon)| {
                    transmon.residual_population / (1.0 - transmon.residual_population)
                })
                .chain(couplers.iter().map(|_| 0.0))
                .collect(),
            modes,
            basis,
            totals,
            lowerings,
            hamiltonian: DMatrix::zeros(size, size),
            dressed: DMatrix::identity(size, size),
            is_each_number_kept: true,
            differences,
            coherences,
            blocks,
            idles: HashMap::new(),
            dampings: HashMap::new(),
            tones: HashMap::new(),
            pulses: HashMap::new(),
            samples: HashMap::new(),
            flux_bins: None,
            folds: HashMap::new(),
        };
        let bare = cell.fit_bare(transmons, &statics);
        let fluxes = cell.fluxes.clone();
        cell.hamiltonian = cell.get_hamiltonian(&bare, &fluxes, &statics);
        cell.dressed = get_dressed(&cell.hamiltonian);
        cell.is_each_number_kept = (0..size).all(|row| {
            (0..size).all(|column| row == column || cell.hamiltonian[(row, column)] == 0.0)
        });
        Ok(cell)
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
            .map(|levels| {
                levels
                    .iter()
                    .zip(&self.ratios)
                    .map(|(level, ratio)| {
                        if *level == 0 {
                            1.0
                        } else {
                            ratio.powi(*level as i32)
                        }
                    })
                    .product()
            })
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
            let played = self.get_played(pulse.mode, pulse.envelope, pulse.frequency);
            keep(&mut self.tones, key.clone(), played);
        }
        let turns = (pulse.frequency - self.frame_frequency) * pulse.envelope.len() as f64 * SAMPLE
            + pulse.phase;
        let mut states = get_turned(states, &self.coherences, pulse.phase);
        states = match &self.tones[&key] {
            Played::Exact(propagator) => propagator * states,
            Played::Stepped(runs) => {
                let runs: Vec<(Matrix, usize)> = runs.clone();
                let steps = runs
                    .iter()
                    .flat_map(|(unitary, length)| std::iter::repeat_n(unitary, *length));
                let steps: Vec<(f64, &Matrix)> = steps.map(|unitary| (SAMPLE, unitary)).collect();
                self.play_damped(&states, &steps)
            }
        };
        get_turned(&states, &self.coherences, -turns)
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
        if let [pulse] = pulses
            && self.flux_bins.is_some()
            && self.is_coupler(pulse.mode)
            && let Some(fold) = self.get_folded(pulse, stop - start)
        {
            return &*fold * states;
        }
        if let Some(chunks) = self.get_sampled_unitaries(pulses, start, stop, DAMPING_CHUNK) {
            let chunks: Vec<(f64, &Matrix)> = chunks
                .iter()
                .map(|(length, unitary)| (*length, unitary))
                .collect();
            return self.play_damped(states, &chunks);
        }
        let key = (
            stop - start,
            pulses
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
                .collect(),
        );
        if !self.pulses.contains_key(&key) {
            let chunks = self.get_stepped_unitaries(pulses, start, stop);
            keep(&mut self.pulses, key.clone(), chunks);
        }
        let chunks: Vec<(f64, Matrix)> = self.pulses[&key].clone();
        let chunks: Vec<(f64, &Matrix)> = chunks
            .iter()
            .map(|(length, unitary)| (*length, unitary))
            .collect();
        self.play_damped(states, &chunks)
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
            let next = chunks.get(index + 1).map_or(0.0, |(next, _)| *next);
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

    fn get_played(&self, mode: usize, envelope: &[Complex64], frequency: f64) -> Played {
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
            Played::Exact(propagator)
        } else {
            Played::Stepped(
                runs.into_iter()
                    .map(|(value, length)| (get_unitary(&get_hamiltonian(value), SAMPLE), length))
                    .collect(),
            )
        }
    }

    /// The unitaries of stepped pulses, chunk by chunk, each with its length in seconds, as
    /// stepping through them gives them, sample by sample; none if a sample holds more than a
    /// flux pulse alone or two drives. A pulse's phase runs on from shot to shot, so that pulses
    /// seldom play twice alike, but a sample does the same as a function of one phase: of a flux
    /// pulse's carrier, or of a drive against another, the cell turned by the other's, which its
    /// frame, keeping the number of excitations, leaves as it is. Once a sample repeats, its
    /// unitary is taken as that function.
    fn get_sampled_unitaries(
        &mut self,
        pulses: &[Pulse],
        start: i64,
        stop: i64,
        chunk: usize,
    ) -> Option<Vec<(f64, Matrix)>> {
        let steps = self.get_steps(pulses);
        let mut samples = Vec::with_capacity((stop - start) as usize);
        for time in start..stop {
            let mut played: Vec<InSample> = (pulses.iter())
                .filter_map(|pulse| {
                    let index = usize::try_from(time - pulse.start).ok()?;
                    let value = *pulse
                        .envelope
                        .get(index)
                        .filter(|value| **value != Complex64::ZERO)?;
                    let relative = if self.is_coupler(pulse.mode) {
                        pulse.frequency
                    } else {
                        pulse.frequency - self.frame_frequency
                    };
                    let phase = pulse.phase + relative * index as f64 * SAMPLE;
                    Some((pulse.mode, value, pulse.frequency, phase))
                })
                .collect();
            played.sort_by_key(|(mode, ..)| *mode);
            let fluxes = (played.iter())
                .filter(|(mode, ..)| self.is_coupler(*mode))
                .count();
            let (phase, turn) = match (fluxes, played.as_slice()) {
                (0, []) => (0.0, 0.0),
                (1, [(.., phase)]) => (*phase, 0.0),
                (0, [(.., phase)]) => (0.0, *phase),
                (0, [(.., first), (.., second)]) => (second - first, *first),
                _ => return None,
            };
            let key: SampleKey = (
                steps,
                (played.iter())
                    .map(|(mode, value, frequency, _)| {
                        (
                            *mode,
                            [value.re.to_bits(), value.im.to_bits()],
                            frequency.to_bits(),
                        )
                    })
                    .collect(),
            );
            let unitary = self.get_sample(key, &played, phase.rem_euclid(1.0));
            samples.push(if turn == 0.0 {
                unitary
            } else {
                self.get_turned_unitary(&unitary, turn)
            });
        }
        let chunks = (samples.chunks(chunk))
            .map(|chunk| {
                let mut net = chunk[0].clone();
                for sample in &chunk[1..] {
                    net = sample * net;
                }
                (chunk.len() as f64 * SAMPLE, net)
            })
            .collect();
        Some(chunks)
    }

    /// A flux pulse as one superoperator of the cell's states, its carrier phase rounded to a bin,
    /// its loss applied around each chunk of `FLUX_CHUNK` ns: kept for the pulses that repeat it.
    fn get_folded(&mut self, pulse: &Pulse, length: i64) -> Option<Arc<Matrix>> {
        let bin = self.get_flux_bin(pulse.phase);
        let key = (
            pulse.mode,
            get_digest(pulse.envelope),
            pulse.frequency.to_bits(),
            bin,
        );
        if let Some(fold) = self.folds.get(&key) {
            return Some(Arc::clone(fold));
        }
        let rounded = Pulse {
            start: 0,
            phase: self.get_flux_phase(pulse.phase),
            ..*pulse
        };
        let chunks = self.get_sampled_unitaries(&[rounded], 0, length, FLUX_CHUNK)?;
        let mut dampings = Vec::with_capacity(chunks.len() + 1);
        dampings.push(self.get_damping(chunks.first()?.0 / 2.0));
        for (index, (length, _)) in chunks.iter().enumerate() {
            let next = chunks.get(index + 1).map_or(0.0, |(next, _)| *next);
            dampings.push(self.get_damping((length + next) / 2.0));
        }
        let size = self.get_size();
        let elements = size * size;
        let totals = &self.totals;
        let width = elements.div_ceil(get_threads() * 2).max(1);
        let parts = get_mapped(elements.div_ceil(width), |part| {
            let first = part * width;
            let last = (first + width).min(elements);
            let columns = States::from_fn(elements, last - first, |row, column| {
                if row == first + column {
                    Complex64::ONE
                } else {
                    Complex64::ZERO
                }
            });
            let mut states = apply_sparse(&dampings[0], &columns);
            for (index, (_, unitary)) in chunks.iter().enumerate() {
                states = get_turned_by(&states, unitary, totals);
                states = apply_sparse(&dampings[index + 1], &states);
            }
            states
        });
        let mut fold = Matrix::zeros(elements, elements);
        for (part, columns) in parts.iter().enumerate() {
            fold.columns_mut(part * width, columns.ncols())
                .copy_from(columns);
        }
        let fold = Arc::new(fold);
        let bytes = elements * elements * std::mem::size_of::<Complex64>();
        if (self.folds.len() + 1) * bytes > MAX_FOLDED_BYTES {
            self.folds.clear();
        }
        self.folds.insert(key, Arc::clone(&fold));
        Some(fold)
    }

    /// How many steps a sample of pulses is played in: as many as the pulse whose frequency
    /// against the cell's frame, or of its carrier on a flux line, needs most.
    fn get_steps(&self, pulses: &[Pulse]) -> usize {
        (pulses.iter())
            .map(|pulse| {
                let frequency = if self.is_coupler(pulse.mode) {
                    pulse.frequency
                } else {
                    pulse.frequency - self.frame_frequency
                };
                get_steps_per_sample(frequency, SAMPLE)
            })
            .max()
            .unwrap_or(1)
    }

    /// A unitary of the cell turned by a phase in turns, as the cell's frame turns it: `R U R'`,
    /// `R` turning each state by the phase times its number of excitations.
    fn get_turned_unitary(&self, unitary: &Matrix, turns: f64) -> Matrix {
        if turns == 0.0 {
            return unitary.clone();
        }
        Matrix::from_fn(unitary.nrows(), unitary.ncols(), |row, column| {
            let difference = self.totals[row] as f64 - self.totals[column] as f64;
            unitary[(row, column)] * Complex64::cis(-TAU * turns * difference)
        })
    }

    /// The unitary of a sample of pulses at a phase in turns: the carrier's of a flux pulse, or
    /// the second drive's against the first's, the first's at 0.
    fn get_sample(&mut self, key: SampleKey, played: &[InSample], phase: f64) -> Matrix {
        let seen = match self.samples.get(&key) {
            Some(SampleTable::Smooth(fourier)) => return fourier.get(phase),
            Some(SampleTable::Rough) => return self.step_sample(key.0, played, phase),
            Some(SampleTable::Seen(seen)) => *seen + 1,
            None => 1,
        };
        let table = if seen < TABLE_AFTER {
            SampleTable::Seen(seen)
        } else {
            self.get_table(key.0, played)
        };
        let unitary = match &table {
            SampleTable::Smooth(fourier) => fourier.get(phase),
            _ => self.step_sample(key.0, played, phase),
        };
        keep(&mut self.samples, key, table);
        unitary
    }

    /// The unitary of a sample of pulses at a phase, stepped through.
    fn step_sample(&self, steps: usize, played: &[InSample], phase: f64) -> Matrix {
        let envelopes: Vec<[Complex64; 1]> = played.iter().map(|(_, value, ..)| [*value]).collect();
        let pulses: Vec<Pulse> = (played.iter().zip(&envelopes).enumerate())
            .map(|(index, ((mode, _, frequency, _), envelope))| Pulse {
                mode: *mode,
                start: 0,
                envelope,
                frequency: *frequency,
                phase: if index + 1 == played.len() && played.len() > 1 || self.is_coupler(*mode) {
                    phase
                } else {
                    0.0
                },
            })
            .collect();
        let mut chunks = self.step_through(&pulses, 0, 1, steps);
        chunks.pop().expect("a sample is a chunk").1
    }

    /// A sample of pulses as a function of its phase: stepped through at evenly spaced phases,
    /// more each time, until its Fourier sum gives it within the tolerance halfway between them.
    fn get_table(&self, steps: usize, played: &[InSample]) -> SampleTable {
        let mut count = *TABLE_PHASES.start();
        while count <= *TABLE_PHASES.end() {
            let samples = get_mapped(count, |index| {
                self.step_sample(steps, played, index as f64 / count as f64)
            });
            let fourier = Fourier::new(&samples);
            let errors = get_mapped(count, |index| {
                let phase = (index as f64 + 0.5) / count as f64;
                let stepped = self.step_sample(steps, played, phase);
                (fourier.get(phase) - stepped)
                    .iter()
                    .map(|entry| entry.norm())
                    .fold(0.0, f64::max)
            });
            if errors.iter().all(|error| *error < TABLE_TOLERANCE) {
                return SampleTable::Smooth(fourier);
            }
            count *= 2;
        }
        SampleTable::Rough
    }

    /// The unitaries of stepped pulses, chunk by chunk, each with its length in seconds.
    fn get_stepped_unitaries(&self, pulses: &[Pulse], start: i64, stop: i64) -> Vec<(f64, Matrix)> {
        self.step_through(pulses, start, stop, self.get_steps(pulses))
    }

    /// The unitaries of stepped pulses, chunk by chunk, each with its length in seconds, in a
    /// number of steps a sample.
    fn step_through(
        &self,
        pulses: &[Pulse],
        start: i64,
        stop: i64,
        steps: usize,
    ) -> Vec<(f64, Matrix)> {
        let step = SAMPLE / steps as f64;
        let frame = self.get_frame_hamiltonian(self.frame_frequency);
        let is_driven = pulses.iter().any(|pulse| !self.is_coupler(pulse.mode));
        let count = (stop - start) as usize * steps;
        let chunk = DAMPING_CHUNK * steps;
        let size = self.get_size();
        let mut chunks = Vec::new();
        for first in (0..count).step_by(chunk) {
            let last = (first + chunk).min(count);
            let mut unitary = Matrix::identity(size, size);
            for index in first..last {
                let time = start as f64 + (index as f64 + 0.5) / steps as f64;
                let hamiltonian = self.get_step_hamiltonian(&frame, pulses, time);
                let stepped = if is_driven {
                    get_unitary(&hamiltonian, step)
                } else {
                    self.get_block_unitary(&hamiltonian, step)
                };
                unitary = stepped * unitary;
            }
            chunks.push(((last - first) as f64 * step, unitary));
        }
        chunks
    }

    /// The Hamiltonian in the cell's frame at a time in ns: its couplers at their fluxes and
    /// its transmons driven.
    fn get_step_hamiltonian(&self, frame: &Matrix, pulses: &[Pulse], time: f64) -> Matrix {
        let modes = self.modes.len();
        let mut signals = vec![0.0; modes];
        let mut drives = vec![Complex64::ZERO; modes];
        for pulse in pulses {
            let elapsed = time - pulse.start as f64;
            let Some(value) = pulse
                .envelope
                .get(elapsed.floor() as usize)
                .filter(|_| elapsed >= 0.0)
            else {
                continue;
            };
            let seconds = elapsed * SAMPLE;
            if self.is_coupler(pulse.mode) {
                let turns = pulse.phase + pulse.frequency * seconds;
                signals[pulse.mode] += (value * Complex64::cis(TAU * turns)).re;
            } else {
                let turns = pulse.phase + (pulse.frequency - self.frame_frequency) * seconds;
                drives[pulse.mode] +=
                    value * Complex64::cis(TAU * turns) * self.rabi_frequencies[pulse.mode] / 2.0;
            }
        }
        let mut hamiltonian = frame.clone();
        for (coupler, signal) in signals.iter().enumerate().skip(self.transmon_count) {
            if *signal == 0.0 {
                continue;
            }
            let config = &self.couplers[coupler - self.transmon_count];
            let flux = self.fluxes[coupler - self.transmon_count];
            let shift = get_coupler_frequency(config, flux + config.flux_per_amplitude * signal)
                - get_coupler_frequency(config, flux);
            for (index, state) in self.basis.iter().enumerate() {
                hamiltonian[(index, index)] += shift * state[coupler] as f64;
            }
        }
        for (mode, drive) in drives.iter().enumerate() {
            if *drive == Complex64::ZERO {
                continue;
            }
            let lowering = self.lowerings[mode].map(|value| Complex64::new(value, 0.0));
            hamiltonian += lowering.transpose() * drive.conj() + lowering * *drive;
        }
        hamiltonian
    }

    /// The unitary of a Hamiltonian that keeps each number of excitations, over a step in
    /// seconds, block by block.
    fn get_block_unitary(&self, hamiltonian: &Matrix, step: f64) -> Matrix {
        let size = self.get_size();
        let mut unitary = Matrix::zeros(size, size);
        for block in &self.blocks {
            let part = DMatrix::from_fn(block.len(), block.len(), |row, column| {
                hamiltonian[(block[row], block[column])].re
            });
            let turned = get_unitary(&part.map(|value| Complex64::new(value, 0.0)), step);
            for (row, from) in block.iter().enumerate() {
                for (column, to) in block.iter().enumerate() {
                    unitary[(*from, *to)] = turned[(row, column)];
                }
            }
        }
        unitary
    }

    /// The superoperator of the cell's loss alone over a duration in seconds.
    /// The cell's loss over a duration in seconds, which is so close to nothing over a
    /// nanosecond that it is kept by its elements above `MIN_ELEMENT`.
    fn get_damping(&mut self, duration: f64) -> Arc<Sparse> {
        let key = (duration * 1e15).round() as i64;
        if !self.dampings.contains_key(&key) {
            let size = self.get_size();
            let liouvillian = get_liouvillian(&Matrix::zeros(size, size), &self.collapses);
            let blocked = self.get_blocked(&liouvillian, duration);
            let mut sparse: Sparse = vec![Vec::new(); size * size];
            for (block, elements) in blocked.iter().zip(&self.differences) {
                for (row, element) in elements.iter().enumerate() {
                    for (column, other) in elements.iter().enumerate() {
                        let value = block[(row, column)];
                        if value.norm() > MIN_ELEMENT {
                            sparse[*element].push((*other, value));
                        }
                    }
                }
            }
            keep(&mut self.dampings, key, Arc::new(sparse));
        }
        Arc::clone(&self.dampings[&key])
    }

    /// The exponential of a superoperator over a duration in seconds, block by block, for one
    /// that keeps the differences of excitations apart.
    fn get_blocked(&self, liouvillian: &Matrix, duration: f64) -> Blocked {
        self.differences
            .iter()
            .map(|elements| {
                let block = DMatrix::from_fn(elements.len(), elements.len(), |row, column| {
                    liouvillian[(elements[row], elements[column])]
                });
                (block * Complex64::new(duration, 0.0)).exp()
            })
            .collect()
    }

    /// The Hamiltonian in a frame that turns every excitation at a frequency, in Hz.
    fn get_frame_hamiltonian(&self, frequency: f64) -> Matrix {
        let mut frame = self.hamiltonian.map(|value| Complex64::new(value, 0.0));
        for (index, total) in self.totals.iter().enumerate() {
            frame[(index, index)] -= Complex64::new(frequency * *total as f64, 0.0);
        }
        frame
    }

    /// Finds each transmon's bare frequency and anharmonicity, so that the cell, its couplers
    /// at their flux offsets, gives the transmons theirs.
    fn fit_bare(
        &self,
        transmons: &[(String, Transmon)],
        statics: &Vec<([usize; 2], [[f64; LEVELS]; LEVELS])>,
    ) -> Vec<(f64, f64)> {
        let offsets: Vec<f64> = self
            .couplers
            .iter()
            .map(|coupler| coupler.flux_offset)
            .collect();
        let targets: Vec<(f64, f64)> = transmons
            .iter()
            .map(|(_, transmon)| {
                (
                    transmon.frequency,
                    transmon.frequency + transmon.anharmonicity,
                )
            })
            .collect();
        let mut bare: Vec<(f64, f64)> = targets
            .iter()
            .map(|(first, second)| (*first, second - first))
            .collect();
        for _ in 0..FIT_ITERATIONS {
            let found = self.get_transitions(&self.get_hamiltonian(&bare, &offsets, statics));
            bare = bare
                .iter()
                .zip(&targets)
                .zip(&found)
                .map(
                    |(
                        ((frequency, anharmonicity), (first, second)),
                        (found_first, found_second),
                    )| {
                        (
                            frequency + first - found_first,
                            anharmonicity + (second - found_second) - (first - found_first),
                        )
                    },
                )
                .collect();
        }
        bare
    }

    /// Each transmon's dressed transitions from |0> to |1> and |1> to |2>, in Hz.
    fn get_transitions(&self, hamiltonian: &DMatrix<f64>) -> Vec<(f64, f64)> {
        let eigen = SymmetricEigen::new(hamiltonian.clone());
        let assignment = get_assignment(&eigen.eigenvectors);
        let energies: Vec<f64> = assignment
            .iter()
            .map(|column| eigen.eigenvalues[*column])
            .collect();
        let ground = energies[0];
        (0..self.transmon_count)
            .map(|mode| {
                let first = energies[self.get_index(&get_label(self.modes.len(), mode, 1))];
                let second = energies[self.get_index(&get_label(self.modes.len(), mode, 2))];
                (first - ground, second - first)
            })
            .collect()
    }

    fn get_index(&self, state: &[usize]) -> usize {
        self.basis
            .iter()
            .position(|other| other == state)
            .expect("a state of one excitation or two of one mode is in the basis")
    }

    /// The Hamiltonian in Hz, from the transmons' bare parameters and the couplers' fluxes.
    fn get_hamiltonian(
        &self,
        bare: &[(f64, f64)],
        fluxes: &[f64],
        statics: &Vec<([usize; 2], [[f64; LEVELS]; LEVELS])>,
    ) -> DMatrix<f64> {
        let parameters: Vec<(f64, f64)> = bare
            .iter()
            .copied()
            .chain(self.couplers.iter().zip(fluxes).map(|(coupler, flux)| {
                (get_coupler_frequency(coupler, *flux), coupler.anharmonicity)
            }))
            .collect();
        let size = self.get_size();
        let mut hamiltonian = DMatrix::zeros(size, size);
        for (index, state) in self.basis.iter().enumerate() {
            let mut energy = 0.0;
            for (mode, (frequency, anharmonicity)) in parameters.iter().enumerate() {
                let level = state[mode] as f64;
                energy += frequency * level + anharmonicity / 2.0 * level * (level - 1.0);
            }
            for ([first, second], energies) in statics {
                energy += energies[state[*first]][state[*second]];
            }
            hamiltonian[(index, index)] = energy;
        }
        for (offset, coupler) in self.couplers.iter().enumerate() {
            let mode = self.transmon_count + offset;
            for (transmon, coupling) in coupler.transmons.iter().zip(coupler.couplings) {
                let Some(other) = self.get_mode(transmon) else {
                    continue;
                };
                let exchange = self.lowerings[other].transpose() * &self.lowerings[mode];
                hamiltonian += (&exchange + exchange.transpose()) * coupling;
            }
            let [Some(first), Some(second)] =
                coupler.transmons.each_ref().map(|t| self.get_mode(t))
            else {
                continue;
            };
            let exchange = self.lowerings[first].transpose() * &self.lowerings[second];
            hamiltonian += (&exchange + exchange.transpose()) * coupler.direct_coupling;
        }
        hamiltonian
    }
}

/// The energies of two transmons with a coupler between them parked in its ground state at a
/// flux: of each pair of their levels above their ground state, in Hz.
pub(crate) fn get_parked_energies(
    first: &Transmon,
    second: &Transmon,
    coupler: &Coupler,
    flux: f64,
) -> Result<[[f64; LEVELS]; LEVELS]> {
    let [one, other] = &coupler.transmons;
    let cell = Cell::new(
        &[(one.clone(), *first), (other.clone(), *second)],
        &[("coupler".to_owned(), coupler.clone(), flux)],
        &[],
    )?;
    let energies = cell.get_dressed_energies();
    let mut found = [[None; LEVELS]; LEVELS];
    for (index, state) in cell.basis.iter().enumerate() {
        if state[2] == 0 {
            found[state[0]][state[1]] = Some(energies[index] - energies[0]);
        }
    }
    let singles = |level: usize, side: usize| {
        let pair = if side == 0 { [level, 0] } else { [0, level] };
        found[pair[0]][pair[1]].expect("single excitations are in the basis")
    };
    // The levels the cell's basis leaves out pick up no energy of the pair's own.
    let mut table = [[0.0; LEVELS]; LEVELS];
    for (first_level, row) in table.iter_mut().enumerate() {
        for (second_level, energy) in row.iter_mut().enumerate() {
            *energy = found[first_level][second_level]
                .unwrap_or_else(|| singles(first_level, 0) + singles(second_level, 1));
        }
    }
    Ok(table)
}

/// What a parked coupler adds to its transmons' pair beyond each transmon's own energies, from
/// the pair's energies: nought where either is in |0>.
pub(crate) fn get_static_energies(parked: &[[f64; LEVELS]; LEVELS]) -> [[f64; LEVELS]; LEVELS] {
    let mut table = [[0.0; LEVELS]; LEVELS];
    for (first, row) in table.iter_mut().enumerate() {
        for (second, energy) in row.iter_mut().enumerate() {
            *energy = parked[first][second] - parked[first][0] - parked[0][second];
        }
    }
    table
}

fn check_modes(
    modes: &[String],
    transmon_count: usize,
    couplers: &[(String, Coupler, f64)],
) -> Result<()> {
    if modes.len() > MAX_MODES {
        return Err(Error::new(format!(
            "the twin plays at most {MAX_MODES} coupled transmons and couplers at once, not {modes:?}"
        )));
    }
    if transmon_count > MAX_EXCITATIONS {
        return Err(Error::new(format!(
            "the twin plays at most {MAX_EXCITATIONS} coupled transmons at once, not those of \
             {modes:?}; a chip with static_zz = false plays driven transmons apart"
        )));
    }
    for (name, coupler, _) in couplers {
        if let Some(outside) = coupler
            .transmons
            .iter()
            .find(|transmon| !modes.contains(transmon))
        {
            return Err(Error::new(format!(
                "the coupler {name} couples transmon {outside} outside its cell"
            )));
        }
    }
    Ok(())
}

/// The states of the modes, each of three levels, with at most a number of excitations in all,
/// in the order of their levels, the first mode's the slowest.
fn get_basis(modes: usize, excitations: usize) -> Vec<Vec<usize>> {
    (0..LEVELS.pow(modes as u32))
        .map(|number| {
            (0..modes)
                .map(|mode| number / LEVELS.pow((modes - 1 - mode) as u32) % LEVELS)
                .collect::<Vec<usize>>()
        })
        .filter(|state| state.iter().sum::<usize>() <= excitations)
        .collect()
}

/// A mode's lowering operator on the basis.
fn get_lowering(basis: &[Vec<usize>], mode: usize) -> DMatrix<f64> {
    let mut lowering = DMatrix::zeros(basis.len(), basis.len());
    for (column, state) in basis.iter().enumerate() {
        if state[mode] > 0 {
            let mut lower = state.clone();
            lower[mode] -= 1;
            let row = basis
                .iter()
                .position(|other| *other == lower)
                .expect("a state with one excitation less is in the basis");
            lowering[(row, column)] = (state[mode] as f64).sqrt();
        }
    }
    lowering
}

/// The basis state of one mode at a level and the rest in their ground states.
fn get_label(modes: usize, mode: usize, level: usize) -> Vec<usize> {
    (0..modes)
        .map(|index| if index == mode { level } else { 0 })
        .collect()
}

/// The elements of a flattened density matrix by how many more excitations their row has than
/// their column.
fn get_differences(totals: &[usize]) -> Vec<Vec<usize>> {
    let size = totals.len();
    let most = totals.iter().copied().max().unwrap_or(0) as i64;
    (-most..=most)
        .map(|difference| {
            (0..size * size)
                .filter(|element| {
                    totals[element / size] as i64 - totals[element % size] as i64 == difference
                })
                .collect::<Vec<usize>>()
        })
        .filter(|elements| !elements.is_empty())
        .collect()
}

/// The collapse operators of each mode's relaxation, its excitation by its bath, and its pure
/// dephasing. A transmon's residual population p splits its relaxation rate 1/t1 into (1 - p)/t1
/// down and p/t1 up, so that t1 is still the time it relaxes in.
fn get_collapses(
    transmons: &[(String, Transmon)],
    couplers: &[(String, Coupler, f64)],
    lowerings: &[DMatrix<f64>],
) -> Vec<DMatrix<f64>> {
    let times = transmons
        .iter()
        .map(|(_, transmon)| Some((transmon.t1, transmon.t2, transmon.residual_population)))
        .chain(
            couplers
                .iter()
                .map(|(_, coupler, _)| coupler.t1.zip(coupler.t2).map(|(t1, t2)| (t1, t2, 0.0))),
        );
    let mut collapses = Vec::new();
    for (lowering, times) in lowerings.iter().zip(times) {
        let Some((t1, t2, residual)) = times else {
            continue;
        };
        let number = lowering.transpose() * lowering;
        let dephasing = 1.0 / t2 - 1.0 / (2.0 * t1);
        collapses.push(lowering * ((1.0 - residual) / t1).sqrt());
        if residual > 0.0 {
            collapses.push(lowering.transpose() * (residual / t1).sqrt());
        }
        if dephasing > 0.0 {
            collapses.push(number * (2.0 * dephasing).sqrt());
        }
    }
    collapses
}

/// The Hamiltonian's eigenvectors, each in the column of the basis state it is most of.
fn get_dressed(hamiltonian: &DMatrix<f64>) -> DMatrix<f64> {
    let eigen = SymmetricEigen::new(hamiltonian.clone());
    let assignment = get_assignment(&eigen.eigenvectors);
    DMatrix::from_fn(hamiltonian.nrows(), hamiltonian.ncols(), |row, column| {
        eigen.eigenvectors[(row, assignment[column])]
    })
}

/// The eigenvector each basis state is most of, so that each is given one: by the Hungarian
/// method, on the squares of the vectors' components.
pub(crate) fn get_assignment(vectors: &DMatrix<f64>) -> Vec<usize> {
    let size = vectors.nrows();
    let cost = |row: usize, column: usize| -vectors[(row, column)].powi(2);
    let mut row_potentials = vec![0.0; size + 1];
    let mut column_potentials = vec![0.0; size + 1];
    let mut matched = vec![0; size + 1];
    let mut way = vec![0; size + 1];
    for row in 1..=size {
        matched[0] = row;
        let mut column = 0;
        let mut least = vec![f64::INFINITY; size + 1];
        let mut used = vec![false; size + 1];
        loop {
            used[column] = true;
            let current = matched[column];
            let mut delta = f64::INFINITY;
            let mut next = 0;
            for other in 1..=size {
                if used[other] {
                    continue;
                }
                let reduced = cost(current - 1, other - 1)
                    - row_potentials[current]
                    - column_potentials[other];
                if reduced < least[other] {
                    least[other] = reduced;
                    way[other] = column;
                }
                if least[other] < delta {
                    delta = least[other];
                    next = other;
                }
            }
            for other in 0..=size {
                if used[other] {
                    row_potentials[matched[other]] += delta;
                    column_potentials[other] -= delta;
                } else {
                    least[other] -= delta;
                }
            }
            column = next;
            if matched[column] == 0 {
                break;
            }
        }
        loop {
            let previous = way[column];
            matched[column] = matched[previous];
            column = previous;
            if column == 0 {
                break;
            }
        }
    }
    let mut assignment = vec![0; size];
    for column in 1..=size {
        if matched[column] != 0 {
            assignment[matched[column] - 1] = column - 1;
        }
    }
    assignment
}

/// exp(-2 pi i H t) of a Hermitian Hamiltonian in Hz over a time in seconds.
fn get_unitary(hamiltonian: &Matrix, time: f64) -> Matrix {
    let eigen = SymmetricEigen::new(hamiltonian.clone());
    let vectors = &eigen.eigenvectors;
    let phases = eigen
        .eigenvalues
        .map(|energy| Complex64::cis(-TAU * energy * time));
    let mut scaled = vectors.clone();
    for (column, phase) in phases.iter().enumerate() {
        scaled.column_mut(column).scale_mut_complex(*phase);
    }
    scaled * vectors.adjoint()
}

trait ScaleComplex {
    fn scale_mut_complex(&mut self, factor: Complex64);
}

impl<S: nalgebra::StorageMut<Complex64, nalgebra::Dyn, nalgebra::U1>> ScaleComplex
    for nalgebra::Matrix<Complex64, nalgebra::Dyn, nalgebra::U1, S>
{
    fn scale_mut_complex(&mut self, factor: Complex64) {
        for value in self.iter_mut() {
            *value *= factor;
        }
    }
}

/// How many threads the work of a table is shared among.
fn get_threads() -> usize {
    std::thread::available_parallelism().map_or(1, std::num::NonZero::get)
}

/// The results of a function of each index below a count, in order, from as many threads as
/// there are cores.
fn get_mapped<T: Send>(count: usize, work: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let threads = get_threads().min(count);
    if threads <= 1 {
        return (0..count).map(work).collect();
    }
    let next = AtomicUsize::new(0);
    let mut results: Vec<(usize, T)> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut done = Vec::new();
                    loop {
                        let index = next.fetch_add(1, Ordering::Relaxed);
                        if index >= count {
                            return done;
                        }
                        done.push((index, work(index)));
                    }
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| worker.join().expect("a worker of a table panicked"))
            .collect()
    });
    results.sort_by_key(|(index, _)| *index);
    results.into_iter().map(|(_, result)| result).collect()
}

/// The Lindblad superoperator, the Hamiltonian in Hz, on density matrices flattened by rows.
fn get_liouvillian(hamiltonian: &Matrix, collapses: &[DMatrix<f64>]) -> Matrix {
    let size = hamiltonian.nrows();
    let identity = Matrix::identity(size, size);
    let commutator =
        hamiltonian.kronecker(&identity) - identity.kronecker(&hamiltonian.transpose());
    let mut liouvillian = commutator * Complex64::new(0.0, -TAU);
    for collapse in collapses {
        let collapse = collapse.map(|value| Complex64::new(value, 0.0));
        let decay = collapse.adjoint() * &collapse;
        liouvillian += collapse.kronecker(&collapse.conjugate());
        liouvillian -= (decay.kronecker(&identity) + identity.kronecker(&decay.transpose()))
            * Complex64::new(0.5, 0.0);
    }
    liouvillian
}

/// Applies a superoperator split by differences of excitations to states.
fn apply_sparse(sparse: &Sparse, states: &States) -> States {
    let mut applied = States::zeros(states.nrows(), states.ncols());
    for column in 0..states.ncols() {
        let state = states.column(column);
        for (row, elements) in sparse.iter().enumerate() {
            applied[(row, column)] = elements
                .iter()
                .map(|(other, value)| value * state[*other])
                .sum();
        }
    }
    applied
}

fn apply_blocked(blocked: &Blocked, differences: &[Vec<usize>], states: &States) -> States {
    let mut applied = States::zeros(states.nrows(), states.ncols());
    for (block, elements) in blocked.iter().zip(differences) {
        let part = DMatrix::from_fn(elements.len(), states.ncols(), |row, column| {
            states[(elements[row], column)]
        });
        let moved = block * part;
        for (row, element) in elements.iter().enumerate() {
            for column in 0..states.ncols() {
                applied[(*element, column)] = moved[(row, column)];
            }
        }
    }
    applied
}

/// Turns each element of states by its difference of excitations times a phase, in turns.
fn get_turned(states: &States, coherences: &[f64], phase: f64) -> States {
    let mut turned = states.clone();
    for (row, coherence) in coherences.iter().enumerate() {
        let factor = Complex64::cis(TAU * phase * coherence);
        for value in turned.row_mut(row).iter_mut() {
            *value *= factor;
        }
    }
    turned
}

/// U rho U' of each state; block by block where U keeps the total number of excitations, which
/// each state's elements are given by.
fn get_turned_by(states: &States, unitary: &Matrix, totals: &[usize]) -> States {
    let size = unitary.nrows();
    let is_kept = (0..size).all(|row| {
        (0..size).all(|column| {
            totals[row] == totals[column] || unitary[(row, column)] == Complex64::ZERO
        })
    });
    let mut turned = States::zeros(states.nrows(), states.ncols());
    if is_kept {
        let most = totals.iter().copied().max().unwrap_or_default();
        let blocks: Vec<Vec<usize>> = (0..=most)
            .map(|total| (0..size).filter(|index| totals[*index] == total).collect())
            .filter(|block: &Vec<usize>| !block.is_empty())
            .collect();
        let widest = blocks.iter().map(Vec::len).max().unwrap_or_default();
        let mut middle = vec![Complex64::ZERO; widest * widest];
        for (column, state) in states.column_iter().enumerate() {
            for rows in &blocks {
                for others in &blocks {
                    // The block of the state, times the adjoint of the unitary's block of its
                    // columns: `middle[row][other] = sum(state[row][k] * conj(U[other][k]))`.
                    for (row, first) in rows.iter().enumerate() {
                        for (other, second) in others.iter().enumerate() {
                            middle[row * others.len() + other] = (others.iter())
                                .map(|k| state[first * size + k] * unitary[(*second, *k)].conj())
                                .sum();
                        }
                    }
                    // Then the unitary's block of the rows times that.
                    for first in rows {
                        for (other, second) in others.iter().enumerate() {
                            turned[(first * size + second, column)] = (rows.iter().enumerate())
                                .map(|(row, k)| {
                                    unitary[(*first, *k)] * middle[row * others.len() + other]
                                })
                                .sum();
                        }
                    }
                }
            }
        }
        return turned;
    }
    let adjoint = unitary.adjoint();
    for (column, state) in states.column_iter().enumerate() {
        let density = Matrix::from_fn(size, size, |row, other| state[row * size + other]);
        let moved = unitary * density * &adjoint;
        for row in 0..size {
            for other in 0..size {
                turned[(row * size + other, column)] = moved[(row, other)];
            }
        }
    }
    turned
}

/// The runs of equal samples, each its value and length.
fn get_runs(samples: &[Complex64]) -> Vec<(Complex64, usize)> {
    let mut runs: Vec<(Complex64, usize)> = Vec::new();
    for sample in samples {
        match runs.last_mut() {
            Some((value, length)) if value == sample => *length += 1,
            _ => runs.push((*sample, 1)),
        }
    }
    runs
}

/// The bits of samples, which tell an envelope apart.
pub(crate) fn get_bits(samples: &[Complex64]) -> Vec<[u64; 2]> {
    samples
        .iter()
        .map(|sample| [sample.re.to_bits(), sample.im.to_bits()])
        .collect()
}

/// A digest of samples, 128 bits of their bits, which two lists of samples share only by chance
/// of one in 2^128: a key to tell them apart at a cost of a few cycles a sample, where their
/// bits themselves are a list to build and hash.
pub(crate) fn get_digest(samples: &[Complex64]) -> [u64; 2] {
    const KEYS: [u64; 2] = [0x9e37_79b9_7f4a_7c15, 0xd6e8_feb8_6659_fd93];
    let fold = |hash: u64, word: u64, key: u64| {
        let product = u128::from(hash ^ word) * u128::from(key);
        (product as u64) ^ ((product >> 64) as u64)
    };
    let mut hashes = [samples.len() as u64, !(samples.len() as u64)];
    // A pulse is mostly runs of equal samples: each run is taken once, with its length.
    let mut runs = samples.chunk_by(|first, second| {
        (first.re.to_bits(), first.im.to_bits()) == (second.re.to_bits(), second.im.to_bits())
    });
    for run in &mut runs {
        let (re, im) = (run[0].re.to_bits(), run[0].im.to_bits());
        let length = run.len() as u64;
        hashes[0] = fold(
            fold(fold(hashes[0], re, KEYS[0]), im, KEYS[1]),
            length,
            KEYS[0],
        );
        hashes[1] = fold(
            fold(fold(hashes[1], im, KEYS[0]), re, KEYS[1]),
            length,
            KEYS[1],
        );
    }
    hashes
}

/// Keeps a value by its key, forgetting all once there are too many.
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
mod tests {
    use super::*;

    #[test]
    fn samples_with_a_digest_of_their_own_are_told_apart() {
        let constant = vec![Complex64::new(0.5, 0.0); 40];
        let mut other = constant.clone();
        other[39] = Complex64::new(0.5, 1e-12);
        let mut shifted = constant.clone();
        shifted.push(Complex64::new(0.5, 0.0));
        let swapped: Vec<Complex64> = constant.iter().map(|sample| sample.conj() * -1.0).collect();
        let all = [constant, other, shifted, swapped];
        let digests = all.clone().map(|samples| get_digest(&samples));
        for (index, samples) in all.iter().enumerate() {
            assert_eq!(digests[index], get_digest(samples));
            assert!(
                digests[index + 1..]
                    .iter()
                    .all(|other| *other != digests[index])
            );
        }
    }

    const RABI_FREQUENCY: f64 = 25e6;

    fn get_transmon(frequency: f64, t1: f64, t2: f64) -> Transmon {
        Transmon {
            frequency,
            anharmonicity: -230e6,
            rabi_frequency: RABI_FREQUENCY,
            t1,
            t2,
            phase_direction: Default::default(),
            residual_population: 0.0,
            frequency_drift: 0.0,
        }
    }

    fn get_cell(t1: f64, t2: f64) -> Cell {
        Cell::new(&[("q0".into(), get_transmon(4.8e9, t1, t2))], &[], &[]).unwrap()
    }

    #[test]
    fn a_transmon_relaxes_to_its_residual_population_in_its_t1() {
        let transmon = Transmon {
            residual_population: 0.05,
            ..get_transmon(4.8e9, 20e-6, 30e-6)
        };
        let mut cell = Cell::new(&[("q0".into(), transmon)], &[], &[]).unwrap();
        let size = cell.get_size();
        let resting = cell.get_resting_populations();
        let excited = |states: &States| states[(size + 1, 0)].re;
        assert!(
            (resting[1] - 0.05 / 0.95 / (1.0 + 0.05 / 0.95 + (0.05f64 / 0.95).powi(2))).abs()
                < 1e-12
        );

        let ground = cell.get_ground_state();
        // After t1, |1> has come 1 - 1/e of the way to where it rests.
        let once = cell.idle(&ground, 20_000);
        let expected = resting[1] * (1.0 - (-1.0f64).exp());
        assert!(
            (excited(&once) - expected).abs() < 2e-3,
            "{}",
            excited(&once)
        );
        let rested = cell.idle(&ground, 400_000);
        for (level, population) in resting.iter().enumerate() {
            let element = level * size + level;
            assert!((rested[(element, 0)].re - population).abs() < 1e-9);
        }
        let trace: f64 = (0..size)
            .map(|level| rested[(level * size + level, 0)].re)
            .sum();
        assert!((trace - 1.0).abs() < 1e-12);
    }

    /// A square pulse that turns the transmon by half a turn: 20 ns at 1/(2 x 25 MHz x 20 ns).
    fn get_pi_pulse() -> Vec<Complex64> {
        let amplitude = 1.0 / (2.0 * RABI_FREQUENCY * 20e-9);
        vec![Complex64::new(amplitude, 0.0); 20]
    }

    fn get_pulse(envelope: &[Complex64], frequency: f64, phase: f64) -> Pulse<'_> {
        Pulse {
            mode: 0,
            start: 0,
            envelope,
            frequency,
            phase,
        }
    }

    fn get_excited(cell: &mut Cell, states: &States, pulse: &Pulse) -> Vec<f64> {
        let played = cell.play_tone(states, pulse);
        get_column(&cell.get_populations(&played))
    }

    #[test]
    fn a_resonant_pi_pulse_excites_the_transmon() {
        let mut cell = get_cell(1.0, 2.0);
        let ground = cell.get_ground_state();
        let populations = get_excited(&mut cell, &ground, &get_pulse(&get_pi_pulse(), 4.8e9, 0.0));
        // The third level takes a little, as the pulse is short against the anharmonicity.
        assert!(populations[1] > 0.95, "{populations:?}");
    }

    #[test]
    fn an_excited_transmon_relaxes_at_its_t1() {
        let mut cell = get_cell(10e-6, 20e-6);
        let excited = cell.get_mixture(&Populations::from_column_slice(3, 1, &[0.0, 1.0, 0.0]));
        let idled = cell.idle(&excited, 10_000);
        let relaxed = get_column(&cell.get_populations(&idled));
        assert!((relaxed[1] - (-1.0_f64).exp()).abs() < 1e-9, "{relaxed:?}");
    }

    #[test]
    fn a_superposition_loses_its_coherence_at_its_t2() {
        let mut cell = get_cell(1.0, 10e-6);
        let ground = cell.get_ground_state();
        let half = cell.play_tone(&ground, &get_pulse(&get_pi_pulse()[..10], 4.8e9, 0.0));
        let coherence = |states: &States| states[(1, 0)].norm();
        let before = coherence(&half);
        let after = coherence(&cell.idle(&half, 10_000));
        assert!(
            (after / before - (-1.0_f64).exp()).abs() < 1e-3,
            "{before} {after}"
        );
    }

    #[test]
    fn a_detuned_drive_excites_less() {
        let mut cell = get_cell(1.0, 2.0);
        let ground = cell.get_ground_state();
        let pulse = get_pi_pulse();
        let resonant = get_excited(&mut cell, &ground, &get_pulse(&pulse, 4.8e9, 0.0))[1];
        let detuned = get_excited(&mut cell, &ground, &get_pulse(&pulse, 4.85e9, 0.0))[1];
        assert!(detuned < resonant / 2.0, "{detuned} {resonant}");
    }

    #[test]
    fn the_phase_of_a_second_pulse_turns_its_axis() {
        // Two half pulses along one axis excite; the second a half turn later undoes the first.
        let mut cell = get_cell(1.0, 2.0);
        let pulse = &get_pi_pulse()[..10];
        let ground = cell.get_ground_state();
        let half = cell.play_tone(&ground, &get_pulse(pulse, 4.8e9, 0.0));
        let along = get_excited(&mut cell, &half, &get_pulse(pulse, 4.8e9, 0.0));
        let against = get_excited(&mut cell, &half, &get_pulse(pulse, 4.8e9, 0.5));
        assert!(along[1] > 0.95, "{along:?}");
        assert!(against[0] > 0.98, "{against:?}");
    }

    #[test]
    fn a_stepped_tone_plays_as_the_exact_one() {
        let mut cell = get_cell(10e-6, 15e-6);
        let ground = cell.get_ground_state();
        let envelope = get_pi_pulse();
        let pulse = get_pulse(&envelope, 4.81e9, 0.1);
        let exact = cell.play_tone(&ground, &pulse);
        let stepped = cell.play_stepped(&ground, &[pulse], 0, 20);
        let (exact, stepped) = (cell.get_populations(&exact), cell.get_populations(&stepped));
        assert!((&exact - &stepped).abs().max() < 1e-5, "{exact} {stepped}");
    }

    fn get_coupler(transmons: [&str; 2]) -> Coupler {
        Coupler {
            transmons: transmons.map(str::to_owned),
            max_frequency: 8e9,
            asymmetry: 0.0,
            anharmonicity: -100e6,
            couplings: [50e6, 50e6],
            direct_coupling: 0.0,
            t1: None,
            t2: None,
            flux_offset: 0.0,
            flux_per_current: 0.0,
            flux_per_amplitude: 1.0,
        }
    }

    #[test]
    fn three_coupled_transmons_are_each_excited_at_once() {
        let frequencies = [4.8e9, 5.0e9, 5.2e9];
        let transmons: Vec<(String, Transmon)> = frequencies
            .iter()
            .enumerate()
            .map(|(index, frequency)| (format!("q{index}"), get_transmon(*frequency, 1.0, 2.0)))
            .collect();
        let couplers = [("c01".to_owned(), get_coupler(["q0", "q1"]), 0.0)];
        let mut cell = Cell::new(&transmons, &couplers, &[]).unwrap();
        let envelope = get_pi_pulse();
        let mut states = cell.get_ground_state();
        for (mode, frequency) in frequencies.into_iter().enumerate() {
            let pulse = Pulse {
                mode,
                ..get_pulse(&envelope, frequency, 0.0)
            };
            states = cell.play_tone(&states, &pulse);
        }

        let populations = get_column(&cell.get_populations(&states));
        let excited = cell
            .get_basis()
            .iter()
            .position(|state| state == &[1, 1, 1, 0]);
        assert!(populations[excited.unwrap()] > 0.9, "{populations:?}");
    }

    /// The ZZ of two transmons with a parked coupler between them, at each of its fluxes, in Hz.
    fn get_zz(coupler: &Coupler, fluxes: &[f64]) -> Vec<f64> {
        let [first, second] = [get_transmon(4.8e9, 1.0, 2.0), get_transmon(5.0e9, 1.0, 2.0)];
        fluxes
            .iter()
            .map(|flux| {
                let energies = get_parked_energies(&first, &second, coupler, *flux).unwrap();
                energies[1][1] - energies[1][0] - energies[0][1]
            })
            .collect()
    }

    #[test]
    fn a_direct_coupling_cancels_the_coupler_s_zz_where_it_idles() {
        // The coupler from 8 GHz down to about 6 GHz, well above the transmons.
        let fluxes: Vec<f64> = (0..34).map(|index| f64::from(index) * 0.01).collect();
        let mut coupler = get_coupler(["q0", "q1"]);
        let alone = get_zz(&coupler, &fluxes);
        coupler.direct_coupling = 1.5e6;
        let cancelled = get_zz(&coupler, &fluxes);

        // Without it, the ZZ falls as the coupler moves away, and never changes sign.
        assert!(
            alone.iter().all(|zz| zz.signum() == alone[0].signum()),
            "{alone:?}"
        );
        assert!(alone[0].abs() < alone[33].abs(), "{alone:?}");
        // With it, the ZZ crosses zero where the coupler is far enough above.
        let crossing = cancelled
            .windows(2)
            .position(|pair| pair[0].signum() != pair[1].signum());
        assert!(crossing.is_some_and(|index| index > 10), "{cancelled:?}");
        // The transmons' frequencies are still as given where the coupler is offset.
        let [first, second] = [get_transmon(4.8e9, 1.0, 2.0), get_transmon(5.0e9, 1.0, 2.0)];
        let energies = get_parked_energies(&first, &second, &coupler, 0.0).unwrap();
        assert!((energies[1][0] - 4.8e9).abs() < 1.0 && (energies[0][1] - 5.0e9).abs() < 1.0);
    }

    #[test]
    fn a_cell_of_four_transmons_is_refused() {
        let transmons: Vec<(String, Transmon)> = (0..4)
            .map(|index| {
                (
                    format!("q{index}"),
                    get_transmon(4.8e9 + f64::from(index) * 1e8, 1.0, 2.0),
                )
            })
            .collect();
        let error = Cell::new(&transmons, &[], &[]).err().unwrap();
        assert!(error.to_string().contains("static_zz = false"), "{error}");
    }

    #[test]
    fn the_hungarian_method_gives_each_row_its_largest_column() {
        let vectors = DMatrix::from_row_slice(3, 3, &[0.1, 0.9, 0.0, 0.8, 0.3, 0.1, 0.0, 0.1, 0.9]);
        assert_eq!(get_assignment(&vectors), [1, 0, 2]);
    }

    #[test]
    fn a_flux_pulse_plays_as_stepping_through_it_at_any_phase_of_its_carrier() {
        // Two transmons and a coupler above them, driven at |11>-|20> as for a CZ, its envelope
        // ramped at its ends.
        let transmons = [
            ("q0".to_owned(), get_transmon(4.8e9, 50e-6, 60e-6)),
            ("q1".to_owned(), get_transmon(5.1e9, 50e-6, 60e-6)),
        ];
        let coupler = Coupler {
            max_frequency: 7.3e9,
            anharmonicity: -75e6,
            couplings: [77e6, 80e6],
            flux_offset: 0.25,
            flux_per_amplitude: 0.25,
            ..get_coupler(["q0", "q1"])
        };
        let mut cell = Cell::new(&transmons, &[("c".to_owned(), coupler, 0.25)], &[]).unwrap();
        let envelope: Vec<Complex64> = (0..200)
            .map(|index: i32| {
                let ramp = f64::from(index.min(199 - index).min(4) + 1) / 5.0;
                Complex64::new(0.2 * ramp, 0.0)
            })
            .collect();
        let size = cell.get_size();
        let dressed = cell.get_mixture(&DMatrix::identity(size, size));
        for phase in [0.0, 0.123_456_789, 0.5, 0.987_654_321] {
            let pulse = Pulse {
                mode: 2,
                start: 0,
                envelope: &envelope,
                frequency: 182e6,
                phase,
            };
            let stepped = cell.get_stepped_unitaries(&[pulse], 0, 200);
            let stepped: Vec<(f64, &Matrix)> = stepped.iter().map(|(l, u)| (*l, u)).collect();
            let stepped = cell.play_damped(&dressed, &stepped);
            let played = cell.play_stepped(&dressed, &[pulse], 0, 200);
            let (stepped, played) = (
                cell.get_populations(&stepped),
                cell.get_populations(&played),
            );
            assert!(
                (&stepped - &played).abs().max() < 1e-9,
                "{stepped} {played}"
            );
        }
        // The flat top's samples were taken as functions of the phase, the ramps' stepped.
        let smooth = (cell.samples.values())
            .filter(|played| matches!(played, SampleTable::Smooth(_)))
            .count();
        assert_eq!(smooth, 1);
    }

    #[test]
    fn a_folded_flux_pulse_plays_as_stepping_through_it_within_its_bin() {
        let transmons = [
            ("q0".to_owned(), get_transmon(4.8e9, 50e-6, 60e-6)),
            ("q1".to_owned(), get_transmon(5.1e9, 50e-6, 60e-6)),
        ];
        let coupler = Coupler {
            max_frequency: 7.3e9,
            anharmonicity: -75e6,
            couplings: [77e6, 80e6],
            flux_offset: 0.25,
            flux_per_amplitude: 0.25,
            ..get_coupler(["q0", "q1"])
        };
        let mut cell = Cell::new(&transmons, &[("c".to_owned(), coupler, 0.25)], &[]).unwrap();
        let envelope: Vec<Complex64> = (0..200)
            .map(|index: i32| {
                let ramp = f64::from(index.min(199 - index).min(4) + 1) / 5.0;
                Complex64::new(0.2 * ramp, 0.0)
            })
            .collect();
        let size = cell.get_size();
        let dressed = cell.get_mixture(&DMatrix::identity(size, size));
        let get_pulse = |phase| Pulse {
            mode: 2,
            start: 0,
            envelope: &envelope,
            frequency: 182e6,
            phase,
        };
        let phases = [0.0, 0.123_456_789, 0.5, 0.987_654_321, 0.3 + 1.0 / 128.0];
        for phase in phases {
            cell.set_flux_bins(None);
            let exact = cell.play_stepped(&dressed, &[get_pulse(phase)], 0, 200);
            let exact = cell.get_populations(&exact);
            cell.set_flux_bins(Some(64));
            let rounded = cell.get_flux_phase(phase);
            assert!((rounded - phase).abs() <= 1.0 / 128.0 + 1e-12);
            let folded = cell.play_stepped(&dressed, &[get_pulse(phase)], 0, 200);
            let folded = cell.get_populations(&folded);
            cell.set_flux_bins(None);
            let at_bin = cell.play_stepped(&dressed, &[get_pulse(rounded)], 0, 200);
            let at_bin = cell.get_populations(&at_bin);
            // Of its loss in chunks of 20 ns, and then of its phase in its bin.
            assert!((&at_bin - &folded).abs().max() < 2e-4, "{at_bin} {folded}");
            assert!((&exact - &folded).abs().max() < 1e-3, "{exact} {folded}");
        }
        // Two pulses at one bin are one fold; a bin is not another's.
        cell.set_flux_bins(Some(64));
        let size = cell.folds.len();
        cell.play_stepped(&dressed, &[get_pulse(0.5 + 1.0 / 256.0)], 0, 200);
        cell.play_stepped(&dressed, &[get_pulse(0.5 - 1.0 / 256.0)], 0, 200);
        assert_eq!(cell.folds.len(), size + 1);
        cell.play_stepped(&dressed, &[get_pulse(0.5 + 1.0 / 64.0)], 0, 200);
        assert_eq!(cell.folds.len(), size + 2);
    }

    #[test]
    fn work_shared_among_threads_comes_back_in_order() {
        let squares = get_mapped(1000, |index| index * index);
        assert_eq!(
            squares,
            (0..1000).map(|index| index * index).collect::<Vec<_>>()
        );
    }

    #[test]
    fn a_fourier_sum_keeps_only_the_coefficients_that_matter() {
        let get = |phase: f64| {
            let mut matrix = Matrix::zeros(2, 2);
            matrix[(0, 0)] = Complex64::cis(TAU * 3.0 * phase) * 0.5 + Complex64::new(0.25, 0.0);
            matrix[(1, 1)] = Complex64::new((TAU * phase).cos(), 0.0);
            matrix
        };
        let count = 64;
        let values: Vec<Matrix> = (0..count)
            .map(|index| get(f64::from(index) / f64::from(count)))
            .collect();
        let fourier = Fourier::new(&values);
        // Entries that are zero are left out, and the others keep the few coefficients they have.
        assert_eq!(fourier.entries.len(), 2);
        assert!(fourier.entries.iter().all(|(.., kept)| kept.len() <= 7));
        for phase in [0.0, 0.123_456_789, 0.5, 0.987_654_321] {
            assert!(
                (fourier.get(phase) - get(phase))
                    .iter()
                    .all(|entry| entry.norm() < 1e-13)
            );
        }
    }

    #[test]
    fn two_drives_play_as_stepping_through_them_at_any_phases() {
        // Two coupled transmons each driven by a pi pulse, the second's starting 5 ns later.
        let transmons = [
            ("q0".to_owned(), get_transmon(4.8e9, 50e-6, 60e-6)),
            ("q1".to_owned(), get_transmon(5.1e9, 50e-6, 60e-6)),
        ];
        let coupler = Coupler {
            max_frequency: 7.3e9,
            couplings: [77e6, 80e6],
            flux_offset: 0.25,
            ..get_coupler(["q0", "q1"])
        };
        let mut cell = Cell::new(&transmons, &[("c".to_owned(), coupler, 0.25)], &[]).unwrap();
        let envelope = get_pi_pulse();
        let size = cell.get_size();
        let dressed = cell.get_mixture(&DMatrix::identity(size, size));
        let phases = [(0.0, 0.0), (0.1, 0.7), (0.9, 0.35), (0.123_456, 0.654_321)];
        for _ in 0..20 {
            for (first, second) in phases {
                let pulses = [
                    get_pulse(&envelope, 4.8e9, first),
                    Pulse {
                        mode: 1,
                        start: 5,
                        ..get_pulse(&envelope, 5.1e9, second)
                    },
                ];
                let stepped = cell.get_stepped_unitaries(&pulses, 0, 25);
                let stepped: Vec<(f64, &Matrix)> = stepped.iter().map(|(l, u)| (*l, u)).collect();
                let stepped = cell.play_damped(&dressed, &stepped);
                let played = cell.play_stepped(&dressed, &pulses, 0, 25);
                let (stepped, played) = (
                    cell.get_populations(&stepped),
                    cell.get_populations(&played),
                );
                assert!(
                    (&stepped - &played).abs().max() < 1e-9,
                    "{stepped} {played}"
                );
            }
        }
        // The samples where both play, alike, were taken as one function of their phases.
        let both: Vec<&SampleTable> = (cell.samples.iter())
            .filter(|((_, pulses), _)| pulses.len() == 2)
            .map(|(_, played)| played)
            .collect();
        assert!(matches!(both.as_slice(), [SampleTable::Smooth(_)]));
    }
}
