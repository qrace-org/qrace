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

//! A transmon of three levels, whose idling and drives evolve its state.
//!
//! H/h = f n + alpha n (n - 1) / 2, relaxing at its T1 and dephasing at its T2. The state is a
//! density matrix flattened by rows, in a frame that turns at the transmon's frequency;
//! idling and drive tones act on it as superoperators, kept for reuse.

use std::collections::HashMap;
use std::f64::consts::TAU;

use nalgebra::{DMatrix, DVector};
use num_complex::Complex64;

use crate::config::Transmon;

pub(crate) const LEVELS: usize = 3;
/// A drive's envelope is sampled once a nanosecond, as the instruments play it.
const SAMPLE: f64 = 1e-9;
/// How many superoperators a cell keeps before it forgets them all.
const MAX_KEPT: usize = 50_000;

type Matrix = DMatrix<Complex64>;
/// A density matrix flattened by rows.
pub(crate) type State = DVector<Complex64>;
/// What tells a tone's superoperator apart: its samples' bits and its frequency, rounded.
type ToneKey = (Vec<[u64; 2]>, i64);

/// A transmon, and what its idling and its drives do to it.
pub(crate) struct Cell {
    rabi_frequency: f64,
    frame_frequency: f64,
    hamiltonian: Matrix,
    lowering: Matrix,
    collapses: Vec<Matrix>,
    /// How many excitations each element of a density matrix is off the diagonal, by rows.
    coherences: Vec<f64>,
    idles: HashMap<i64, Matrix>,
    tones: HashMap<ToneKey, Matrix>,
}

impl Cell {
    pub(crate) fn new(transmon: &Transmon) -> Self {
        let levels: Vec<f64> = (0..LEVELS).map(|level| level as f64).collect();
        let energies = levels.iter().map(|level| {
            transmon.frequency * level + transmon.anharmonicity / 2.0 * level * (level - 1.0)
        });
        let hamiltonian = Matrix::from_diagonal(&DVector::from_iterator(
            LEVELS,
            energies.map(|energy| Complex64::new(energy, 0.0)),
        ));
        let mut lowering = Matrix::zeros(LEVELS, LEVELS);
        for level in 1..LEVELS {
            lowering[(level - 1, level)] = Complex64::new((level as f64).sqrt(), 0.0);
        }
        let number = lowering.adjoint() * &lowering;
        let mut collapses =
            vec![lowering.clone() * Complex64::new((1.0 / transmon.t1).sqrt(), 0.0)];
        let dephasing = 1.0 / transmon.t2 - 1.0 / (2.0 * transmon.t1);
        if dephasing > 0.0 {
            collapses.push(number * Complex64::new((2.0 * dephasing).sqrt(), 0.0));
        }
        let coherences = (0..LEVELS * LEVELS)
            .map(|index| levels[index / LEVELS] - levels[index % LEVELS])
            .collect();
        Self {
            rabi_frequency: transmon.rabi_frequency,
            frame_frequency: transmon.frequency,
            hamiltonian,
            lowering,
            collapses,
            coherences,
            idles: HashMap::new(),
            tones: HashMap::new(),
        }
    }

    /// The frequency its frame turns at, in Hz.
    pub(crate) fn get_frame_frequency(&self) -> f64 {
        self.frame_frequency
    }

    #[cfg(test)]
    pub(crate) fn get_ground_state() -> State {
        let mut state = State::zeros(LEVELS * LEVELS);
        state[0] = Complex64::ONE;
        state
    }

    /// Idles the transmon, undriven, for a duration in ns.
    pub(crate) fn idle(&mut self, state: &State, duration: i64) -> State {
        if duration == 0 {
            return state.clone();
        }
        if self.idles.len() >= MAX_KEPT {
            self.idles.clear();
        }
        let static_part = self.get_static(self.frame_frequency);
        let collapses = &self.collapses;
        let propagator = self.idles.entry(duration).or_insert_with(|| {
            (get_liouvillian(&static_part, collapses)
                * Complex64::new(duration as f64 * SAMPLE, 0.0))
            .exp()
        });
        &*propagator * state
    }

    /// Plays a drive tone of a constant frequency in Hz, its complex envelope at the chip a
    /// sample a nanosecond, and its phase the turns by which it leads the frame at its start.
    pub(crate) fn play_tone(
        &mut self,
        state: &State,
        envelope: &[Complex64],
        frequency: f64,
        phase: f64,
    ) -> State {
        if self.tones.len() >= MAX_KEPT {
            self.tones.clear();
        }
        let key = (
            envelope
                .iter()
                .map(|sample| [sample.re.to_bits(), sample.im.to_bits()])
                .collect(),
            frequency.round() as i64,
        );
        if !self.tones.contains_key(&key) {
            let propagator = self.get_tone_propagator(envelope, frequency);
            self.tones.insert(key.clone(), propagator);
        }
        let turns = (frequency - self.frame_frequency) * envelope.len() as f64 * SAMPLE + phase;
        let before = self.get_turned(state, phase);
        let played = &self.tones[&key] * before;
        self.get_turned(&played, -turns)
    }

    /// The population of each level.
    pub(crate) fn get_populations(state: &State) -> [f64; LEVELS] {
        let mut populations = [0.0; LEVELS];
        for (level, population) in populations.iter_mut().enumerate() {
            *population = state[level * LEVELS + level].re.max(0.0);
        }
        let total: f64 = populations.iter().sum();
        populations.map(|population| population / total)
    }

    /// The mixture of the levels' populations, as a measurement leaves the ensemble.
    pub(crate) fn get_mixture(populations: &[f64; LEVELS]) -> State {
        let mut state = State::zeros(LEVELS * LEVELS);
        for (level, population) in populations.iter().enumerate() {
            state[level * LEVELS + level] = Complex64::new(*population, 0.0);
        }
        state
    }

    /// Turns each element of a state by its coherence times a phase, in turns.
    fn get_turned(&self, state: &State, phase: f64) -> State {
        let mut turned = state.clone();
        for (element, coherence) in turned.iter_mut().zip(&self.coherences) {
            *element *= Complex64::cis(TAU * phase * coherence);
        }
        turned
    }

    /// The Hamiltonian in a frame that turns at a frequency, in Hz.
    fn get_static(&self, frequency: f64) -> Matrix {
        let mut turned = self.hamiltonian.clone();
        for level in 0..LEVELS {
            turned[(level, level)] -= Complex64::new(frequency * level as f64, 0.0);
        }
        turned
    }

    /// The superoperator of a tone in its own frame, its phase 0; each run of equal samples at
    /// once.
    fn get_tone_propagator(&self, envelope: &[Complex64], frequency: f64) -> Matrix {
        let static_part = self.get_static(frequency);
        let raising = self.lowering.transpose();
        let mut propagator = Matrix::identity(LEVELS * LEVELS, LEVELS * LEVELS);
        for (value, length) in get_runs(envelope) {
            // The mixers send the envelope's upper sideband, so the transmon's raising takes
            // its conjugate.
            let half = Complex64::new(self.rabi_frequency / 2.0, 0.0);
            let drive = (&raising * value.conj() + &self.lowering * value) * half;
            let liouvillian = get_liouvillian(&(&static_part + drive), &self.collapses);
            let step = (liouvillian * Complex64::new(length as f64 * SAMPLE, 0.0)).exp();
            propagator = step * propagator;
        }
        propagator
    }
}

/// The Lindblad superoperator, the Hamiltonian in Hz, on density matrices flattened by rows.
fn get_liouvillian(hamiltonian: &Matrix, collapses: &[Matrix]) -> Matrix {
    let size = hamiltonian.nrows();
    let identity = Matrix::identity(size, size);
    let commutator =
        hamiltonian.kronecker(&identity) - identity.kronecker(&hamiltonian.transpose());
    let mut liouvillian = commutator * Complex64::new(0.0, -TAU);
    for collapse in collapses {
        let decay = collapse.adjoint() * collapse;
        liouvillian += collapse.kronecker(&collapse.conjugate());
        liouvillian -= (decay.kronecker(&identity) + identity.kronecker(&decay.transpose()))
            * Complex64::new(0.5, 0.0);
    }
    liouvillian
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

#[cfg(test)]
mod tests {
    use super::*;

    const RABI_FREQUENCY: f64 = 25e6;

    fn get_transmon(t1: f64, t2: f64) -> Transmon {
        Transmon {
            frequency: 4.8e9,
            anharmonicity: -230e6,
            rabi_frequency: RABI_FREQUENCY,
            t1,
            t2,
            phase_direction: Default::default(),
        }
    }

    /// A square pulse that turns the transmon by half a turn: 20 ns at 1/(2 x 25 MHz x 20 ns).
    fn get_pi_pulse() -> Vec<Complex64> {
        let amplitude = 1.0 / (2.0 * RABI_FREQUENCY * 20e-9);
        vec![Complex64::new(amplitude, 0.0); 20]
    }

    #[test]
    fn a_resonant_pi_pulse_excites_the_transmon() {
        let mut cell = Cell::new(&get_transmon(1.0, 2.0));
        let excited = cell.play_tone(&Cell::get_ground_state(), &get_pi_pulse(), 4.8e9, 0.0);
        let populations = Cell::get_populations(&excited);
        // The third level takes a little, as the pulse is short against the anharmonicity.
        assert!(populations[1] > 0.95, "{populations:?}");
    }

    #[test]
    fn an_excited_transmon_relaxes_at_its_t1() {
        let mut cell = Cell::new(&get_transmon(10e-6, 20e-6));
        let excited = Cell::get_mixture(&[0.0, 1.0, 0.0]);
        let relaxed = Cell::get_populations(&cell.idle(&excited, 10_000));
        assert!((relaxed[1] - (-1.0_f64).exp()).abs() < 1e-9, "{relaxed:?}");
    }

    #[test]
    fn a_superposition_loses_its_coherence_at_its_t2() {
        let mut cell = Cell::new(&get_transmon(1.0, 10e-6));
        let half = cell.play_tone(&Cell::get_ground_state(), &get_pi_pulse()[..10], 4.8e9, 0.0);
        let coherence = |state: &State| state[1].norm();
        let before = coherence(&half);
        let after = coherence(&cell.idle(&half, 10_000));
        assert!(
            (after / before - (-1.0_f64).exp()).abs() < 1e-3,
            "{before} {after}"
        );
    }

    #[test]
    fn a_detuned_drive_excites_less() {
        let mut cell = Cell::new(&get_transmon(1.0, 2.0));
        let excited = |cell: &mut Cell, frequency| {
            let state = cell.play_tone(&Cell::get_ground_state(), &get_pi_pulse(), frequency, 0.0);
            Cell::get_populations(&state)[1]
        };
        let resonant = excited(&mut cell, 4.8e9);
        let detuned = excited(&mut cell, 4.85e9);
        assert!(detuned < resonant / 2.0, "{detuned} {resonant}");
    }

    #[test]
    fn the_phase_of_a_second_pulse_turns_its_axis() {
        // Two half pulses along one axis excite; the second a half turn later undoes the first.
        let mut cell = Cell::new(&get_transmon(1.0, 2.0));
        let pulse = &get_pi_pulse()[..10];
        let half = cell.play_tone(&Cell::get_ground_state(), pulse, 4.8e9, 0.0);
        let along = cell.play_tone(&half, pulse, 4.8e9, 0.0);
        let against = cell.play_tone(&half, pulse, 4.8e9, 0.5);
        assert!(
            Cell::get_populations(&along)[1] > 0.95,
            "{:?}",
            Cell::get_populations(&along)
        );
        assert!(
            Cell::get_populations(&against)[0] > 0.98,
            "{:?}",
            Cell::get_populations(&against)
        );
    }
}
