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

//! Pulses played by stepping through their unitaries: kept for each sample, and taken as a
//! function of the phase where the same sample comes back.
//!
//! This file is written for speed first.

use std::f64::consts::TAU;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use nalgebra::{DMatrix, SymmetricEigen};
use num_complex::Complex64;

use super::{
    Cell, DAMPING_CHUNK, FLUX_CHUNK, FoldKey, InSample, MAX_FOLDED_BYTES, MIN_COEFFICIENT, Matrix,
    Pulse, SAMPLE, SampleKey, Sparse, States, TABLE_AFTER, TABLE_PHASES, TABLE_TOLERANCE,
    apply_sparse, get_digest, get_turned_by, keep,
};
use crate::flux::{get_coupler_frequency, get_steps_per_sample};

impl Cell {
    /// The unitaries of stepped pulses, chunk by chunk, each with its length in seconds, as
    /// stepping through them gives them, sample by sample; none if a sample holds more than a
    /// flux pulse alone or two drives. A pulse's phase runs on from shot to shot, so that pulses
    /// seldom play twice alike, but a sample does the same as a function of one phase: of a flux
    /// pulse's carrier, or of a drive against another, the cell turned by the other's, which its
    /// frame, keeping the number of excitations, leaves as it is. Once a sample repeats, its
    /// unitary is taken as that function.
    pub(super) fn get_sampled_unitaries(
        &mut self,
        pulses: &[Pulse],
        start: i64,
        stop: i64,
        chunk: usize,
    ) -> Option<Vec<(f64, Matrix)>> {
        let steps = self.get_steps(pulses);
        let mut samples = Vec::with_capacity((stop - start) as usize);
        for time in start..stop {
            let played = self.get_in_sample(pulses, time);
            let (phase, turn) = self.split_phases(&played)?;
            let key = get_sample_key(steps, &played);
            let unitary = self.get_sample(key, &played, phase.rem_euclid(1.0));
            samples.push(if turn == 0.0 {
                unitary
            } else {
                self.get_turned_unitary(&unitary, turn)
            });
        }
        Some(multiply_chunks(&samples, chunk))
    }

    /// What of the pulses is played in the sample at a time in ns, by mode, without silence.
    fn get_in_sample(&self, pulses: &[Pulse], time: i64) -> Vec<InSample> {
        let mut played: Vec<InSample> = Vec::new();
        for pulse in pulses {
            // Not of this pulse if before its start.
            let Ok(index) = usize::try_from(time - pulse.start) else {
                continue;
            };
            let Some(&value) = pulse.envelope.get(index) else {
                continue;
            };
            if value == Complex64::ZERO {
                continue;
            }
            let phase = pulse.phase + self.get_turning_frequency(pulse) * index as f64 * SAMPLE;
            played.push((pulse.mode, value, pulse.frequency, phase));
        }
        played.sort_by_key(|(mode, ..)| *mode);
        played
    }

    /// The phase a sample's unitary is a function of, and the phase the cell is then turned by,
    /// in turns; none if the sample holds more than a flux pulse alone or two drives.
    fn split_phases(&self, played: &[InSample]) -> Option<(f64, f64)> {
        let fluxes = (played.iter())
            .filter(|(mode, ..)| self.is_coupler(*mode))
            .count();
        match (fluxes, played) {
            (0, []) => Some((0.0, 0.0)),
            (1, [(.., phase)]) => Some((*phase, 0.0)),
            (0, [(.., phase)]) => Some((0.0, *phase)),
            (0, [(.., first), (.., second)]) => Some((second - first, *first)),
            _ => None,
        }
    }

    /// A flux pulse as one superoperator of the cell's states, its carrier phase rounded to a bin,
    /// its loss applied around each chunk of `FLUX_CHUNK` ns: kept for the pulses that repeat it.
    pub(super) fn get_folded(&mut self, pulse: &Pulse, length: i64) -> Option<Arc<Matrix>> {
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
        let dampings = self.get_chunk_dampings(&chunks)?;
        // `Arc`: the cell keeps the matrix and the caller uses it, without a copy.
        let fold = Arc::new(self.fold_chunks(&dampings, &chunks));
        self.keep_fold(key, Arc::clone(&fold));
        Some(fold)
    }

    /// The loss to apply around chunks of unitaries: before the first, then after each; none if
    /// there is no chunk.
    fn get_chunk_dampings(&mut self, chunks: &[(f64, Matrix)]) -> Option<Vec<Arc<Sparse>>> {
        let (first, _) = chunks.first()?;
        let mut dampings = Vec::with_capacity(chunks.len() + 1);
        dampings.push(self.get_damping(first / 2.0));
        for (index, (length, _)) in chunks.iter().enumerate() {
            let next = match chunks.get(index + 1) {
                Some((next, _)) => *next,
                None => 0.0,
            };
            dampings.push(self.get_damping((length + next) / 2.0));
        }
        Some(dampings)
    }

    /// Chunks of unitaries and the loss around them as one superoperator, its columns worked out
    /// in parts on several threads.
    fn fold_chunks(&self, dampings: &[Arc<Sparse>], chunks: &[(f64, Matrix)]) -> Matrix {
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
        fold
    }

    /// Keeps a folded flux pulse, forgetting all first if it would be past `MAX_FOLDED_BYTES`.
    fn keep_fold(&mut self, key: FoldKey, fold: Arc<Matrix>) {
        let bytes = fold.len() * std::mem::size_of::<Complex64>();
        if (self.folds.len() + 1) * bytes > MAX_FOLDED_BYTES {
            self.folds.clear();
        }
        self.folds.insert(key, fold);
    }

    /// How many steps a sample of pulses is played in: as many as the pulse whose frequency
    /// against the cell's frame, or of its carrier on a flux line, needs most.
    pub(super) fn get_steps(&self, pulses: &[Pulse]) -> usize {
        (pulses.iter())
            .map(|pulse| get_steps_per_sample(self.get_turning_frequency(pulse), SAMPLE))
            .max()
            .unwrap_or(1)
    }

    /// The frequency a pulse's phase turns at, in Hz: its carrier's on a flux line, and against
    /// the cell's frame on a drive line.
    fn get_turning_frequency(&self, pulse: &Pulse) -> f64 {
        if self.is_coupler(pulse.mode) {
            pulse.frequency
        } else {
            pulse.frequency - self.frame_frequency
        }
    }

    /// A unitary of the cell turned by a phase in turns, as the cell's frame turns it: `R U R'`,
    /// `R` turning each state by the phase times its number of excitations.
    pub(super) fn get_turned_unitary(&self, unitary: &Matrix, turns: f64) -> Matrix {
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
    pub(super) fn get_sample(&mut self, key: SampleKey, played: &[InSample], phase: f64) -> Matrix {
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
    pub(super) fn step_sample(&self, steps: usize, played: &[InSample], phase: f64) -> Matrix {
        let envelopes: Vec<[Complex64; 1]> = played.iter().map(|(_, value, ..)| [*value]).collect();
        let pulses: Vec<Pulse> = (played.iter().zip(&envelopes).enumerate())
            .map(|(index, ((mode, _, frequency, _), envelope))| {
                // The phase is the flux carrier's, or the second drive's against the first's.
                let is_second_drive = index + 1 == played.len() && played.len() > 1;
                let takes_phase = is_second_drive || self.is_coupler(*mode);
                Pulse {
                    mode: *mode,
                    start: 0,
                    envelope,
                    frequency: *frequency,
                    phase: if takes_phase { phase } else { 0.0 },
                }
            })
            .collect();
        let mut chunks = self.step_through(&pulses, 0, 1, steps);
        chunks.pop().expect("a sample is a chunk").1
    }

    /// A sample of pulses as a function of its phase: stepped through at evenly spaced phases,
    /// more each time, until its Fourier sum gives it within the tolerance halfway between them.
    pub(super) fn get_table(&self, steps: usize, played: &[InSample]) -> SampleTable {
        let mut count = *TABLE_PHASES.start();
        while count <= *TABLE_PHASES.end() {
            let samples = get_mapped(count, |index| {
                self.step_sample(steps, played, index as f64 / count as f64)
            });
            let fourier = Fourier::new(&samples);
            let errors = get_mapped(count, |index| {
                let phase = (index as f64 + 0.5) / count as f64;
                let stepped = self.step_sample(steps, played, phase);
                get_greatest_magnitude(&(fourier.get(phase) - stepped))
            });
            if errors.iter().all(|error| *error < TABLE_TOLERANCE) {
                return SampleTable::Smooth(fourier);
            }
            count *= 2;
        }
        SampleTable::Rough
    }

    /// The unitaries of stepped pulses, chunk by chunk, each with its length in seconds.
    pub(super) fn get_stepped_unitaries(
        &self,
        pulses: &[Pulse],
        start: i64,
        stop: i64,
    ) -> Vec<(f64, Matrix)> {
        self.step_through(pulses, start, stop, self.get_steps(pulses))
    }

    /// The unitaries of stepped pulses, chunk by chunk, each with its length in seconds, in a
    /// number of steps a sample.
    pub(super) fn step_through(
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
    pub(super) fn get_step_hamiltonian(
        &self,
        frame: &Matrix,
        pulses: &[Pulse],
        time: f64,
    ) -> Matrix {
        let (signals, drives) = self.get_signals(pulses, time);
        let mut hamiltonian = frame.clone();
        self.add_flux_shifts(&mut hamiltonian, &signals);
        self.add_drives(&mut hamiltonian, &drives);
        hamiltonian
    }

    /// What the pulses put on each mode at a time in ns: the signal on a coupler's flux line,
    /// and the drive on a transmon, in Hz.
    fn get_signals(&self, pulses: &[Pulse], time: f64) -> (Vec<f64>, Vec<Complex64>) {
        let modes = self.modes.len();
        let mut signals = vec![0.0; modes];
        let mut drives = vec![Complex64::ZERO; modes];
        for pulse in pulses {
            let elapsed = time - pulse.start as f64;
            if elapsed < 0.0 {
                continue;
            }
            let Some(value) = pulse.envelope.get(elapsed.floor() as usize) else {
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
        (signals, drives)
    }

    /// Moves each coupler's frequency by what the signal on its flux line does to its flux.
    fn add_flux_shifts(&self, hamiltonian: &mut Matrix, signals: &[f64]) {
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
    }

    /// Adds the exchange of each driven mode with its drive.
    fn add_drives(&self, hamiltonian: &mut Matrix, drives: &[Complex64]) {
        for (mode, drive) in drives.iter().enumerate() {
            if *drive == Complex64::ZERO {
                continue;
            }
            let lowering = self.lowerings[mode].map(|value| Complex64::new(value, 0.0));
            *hamiltonian += lowering.transpose() * drive.conj() + lowering * *drive;
        }
    }

    /// The unitary of a Hamiltonian that keeps each number of excitations, over a step in
    /// seconds, block by block.
    pub(super) fn get_block_unitary(&self, hamiltonian: &Matrix, step: f64) -> Matrix {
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
}

/// A matrix as a function of a phase in turns, by the Fourier coefficients of each of its
/// entries that is not zero.
pub(super) struct Fourier {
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
    pub(super) fn new(values: &[Matrix]) -> Self {
        let count = values.len();
        let (rows, columns) = values[0].shape();
        let lowest = -((count / 2) as i64);
        let roots: Vec<Complex64> = (0..count)
            .map(|index| Complex64::cis(TAU * index as f64 / count as f64))
            .collect();
        let entries = (0..rows * columns)
            .filter(|entry| values.iter().any(|value| value[*entry] != Complex64::ZERO))
            .map(|entry| {
                let coefficients = get_coefficients(values, entry, lowest, &roots);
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
    pub(super) fn get(&self, phase: f64) -> Matrix {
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
pub(super) enum SampleTable {
    /// Stepped through so many times.
    Seen(usize),
    /// Its unitary, a smooth function of the phase in turns.
    Smooth(Fourier),
    /// Stepped through each time: no number of phases tells its unitary within the tolerance.
    Rough,
}

/// exp(-2 pi i H t) of a Hermitian Hamiltonian in Hz over a time in seconds.
pub(super) fn get_unitary(hamiltonian: &Matrix, time: f64) -> Matrix {
    let eigen = SymmetricEigen::new(hamiltonian.clone());
    let vectors = &eigen.eigenvectors;
    let phases = eigen
        .eigenvalues
        .map(|energy| Complex64::cis(-TAU * energy * time));
    let mut scaled = vectors.clone();
    for (column, phase) in phases.iter().enumerate() {
        for value in scaled.column_mut(column).iter_mut() {
            *value *= *phase;
        }
    }
    scaled * vectors.adjoint()
}

/// How many threads the work of a table is shared among.
pub(super) fn get_threads() -> usize {
    match std::thread::available_parallelism() {
        Ok(threads) => threads.get(),
        Err(_) => 1,
    }
}

/// The results of a function of each index below a count, in order, from as many threads as
/// there are cores.
pub(super) fn get_mapped<T: Send>(count: usize, work: impl Fn(usize) -> T + Sync) -> Vec<T> {
    // `Send` and `Sync` let the results cross threads and the threads share `work`.
    let threads = get_threads().min(count);
    if threads <= 1 {
        return (0..count).map(work).collect();
    }
    let next = AtomicUsize::new(0);
    // A scope's threads are joined before it ends, so they may borrow `work` and `next`.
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
        let mut results = Vec::with_capacity(count);
        for worker in workers {
            results.extend(worker.join().expect("a worker of a table panicked"));
        }
        results
    });
    results.sort_by_key(|(index, _)| *index);
    results.into_iter().map(|(_, result)| result).collect()
}

/// What tells a sample of pulses apart, but for their phases.
fn get_sample_key(steps: usize, played: &[InSample]) -> SampleKey {
    let parts = (played.iter())
        .map(|(mode, value, frequency, _)| {
            (
                *mode,
                [value.re.to_bits(), value.im.to_bits()],
                frequency.to_bits(),
            )
        })
        .collect();
    (steps, parts)
}

/// The unitaries of samples multiplied into chunks of them, each with its length in seconds.
fn multiply_chunks(samples: &[Matrix], chunk: usize) -> Vec<(f64, Matrix)> {
    (samples.chunks(chunk))
        .map(|chunk| {
            let mut net = chunk[0].clone();
            for sample in &chunk[1..] {
                net = sample * net;
            }
            (chunk.len() as f64 * SAMPLE, net)
        })
        .collect()
}

/// The greatest magnitude of a matrix's entries.
fn get_greatest_magnitude(matrix: &Matrix) -> f64 {
    let mut greatest = 0.0_f64;
    for entry in matrix.iter() {
        greatest = greatest.max(entry.norm());
    }
    greatest
}

/// The Fourier coefficients of one entry of a matrix from its values at evenly spaced phases,
/// from the lowest frequency up, with `roots` the unit roots at those phases.
fn get_coefficients(
    values: &[Matrix],
    entry: usize,
    lowest: i64,
    roots: &[Complex64],
) -> Vec<Complex64> {
    let count = values.len();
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
    coefficients
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
