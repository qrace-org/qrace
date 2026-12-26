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

//! Running a circuit, and what is asked of a run and what it gives.

use alqontrol_evaluator::{Evaluation, Instruction, get_size};
use num_complex::Complex64;
use rfqontrol_error::{Error, ErrorKind, Result};

use crate::counts::Counts;
use crate::random::{Random, get_fresh_seed};
use crate::shots;

const DEFAULT_SHOTS: u64 = 1024;
/// A state of 28 qubits takes 4 GiB.
const DEFAULT_MAX_QUBITS: usize = 28;
/// More qubits than this have more amplitudes than memory has addresses.
const MAX_ADDRESSABLE_QUBITS: usize = 58;

/// What is asked of a simulation.
///
/// ```
/// use alqontrol_simulator::SimulationOptions;
///
/// let options = SimulationOptions { shots: 100, ..SimulationOptions::default() };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimulationOptions {
    /// How many times the circuit is run. 1024 unless set.
    pub shots: u64,
    /// What the random numbers start from: the same seed gives the same counts. With `None`,
    /// each run has a seed of its own, which its result names.
    pub seed: Option<u64>,
    /// The most qubits a circuit may have. A state takes 16 bytes times 2 to the power of its
    /// qubits, so each qubit more doubles it. 28 unless set, which is 4 GiB.
    pub max_qubits: usize,
}

/// What a simulation gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimulationResult {
    /// How many shots measured each value of the bits.
    pub counts: Counts,
    pub shots: u64,
    /// The seed the run used: given again, it gives these counts again.
    pub seed: u64,
}

impl Default for SimulationOptions {
    fn default() -> Self {
        Self {
            shots: DEFAULT_SHOTS,
            seed: None,
            max_qubits: DEFAULT_MAX_QUBITS,
        }
    }
}

/// Runs a circuit `shots` times with exact gates, and counts what its bits measured.
///
/// A circuit that only measures at its end is played once, and its shots are drawn from the
/// state it leaves. A bit that nothing is measured into is 0.
pub fn simulate(evaluation: &Evaluation, options: &SimulationOptions) -> Result<SimulationResult> {
    check_has_clbits(evaluation)?;
    check_has_shots(options.shots)?;
    check_fits(evaluation, options.max_qubits)?;
    let seed = options.seed.unwrap_or_else(get_fresh_seed);
    let mut random = Random::new(seed);
    let counts = if shots::is_measured_only_at_end(&evaluation.instructions) {
        shots::sample_final_state(evaluation, options.shots, &mut random)?
    } else {
        shots::run_every_shot(evaluation, options.shots, &mut random)?
    };
    Ok(SimulationResult {
        counts,
        shots: options.shots,
        seed,
    })
}

/// The state a circuit leaves: the amplitude of each value of its qubits, by the number the
/// value is, where bit `q` of the number is qubit `q`.
///
/// It is for a circuit of at most 28 qubits that neither measures nor resets: one that does
/// leaves a different state from shot to shot.
pub fn get_statevector(evaluation: &Evaluation) -> Result<Vec<Complex64>> {
    check_has_one_state(evaluation)?;
    check_fits(evaluation, DEFAULT_MAX_QUBITS)?;
    let state = shots::play_gates(evaluation)?;
    Ok(state.into_amplitudes())
}

fn check_has_clbits(evaluation: &Evaluation) -> Result<()> {
    if get_size(&evaluation.cregs) > 0 {
        return Ok(());
    }
    let message = "the circuit has no bits to count: measure its qubits into bits, or all of \
                   them with measure_all";
    Err(Error::new(ErrorKind::InvalidInput, message))
}

fn check_has_shots(shots: u64) -> Result<()> {
    if shots > 0 {
        return Ok(());
    }
    Err(Error::new(
        ErrorKind::InvalidInput,
        "a simulation needs 1 shot or more",
    ))
}

fn check_fits(evaluation: &Evaluation, max_qubits: usize) -> Result<()> {
    let num_qubits = get_size(&evaluation.qregs);
    let allowed = max_qubits.min(MAX_ADDRESSABLE_QUBITS);
    if num_qubits <= allowed {
        return Ok(());
    }
    let message = format!(
        "the circuit has {num_qubits} qubits, and at most {allowed} are simulated: a state takes \
         16 bytes times 2 to the power of its qubits"
    );
    Err(Error::new(ErrorKind::Unsupported, message))
}

fn check_has_one_state(evaluation: &Evaluation) -> Result<()> {
    for instruction in &evaluation.instructions {
        let is_random = matches!(
            instruction,
            Instruction::Measure { .. } | Instruction::Reset { .. }
        );
        if is_random {
            let message = "a circuit that measures or resets leaves no one state";
            return Err(Error::new(ErrorKind::InvalidInput, message));
        }
    }
    Ok(())
}
