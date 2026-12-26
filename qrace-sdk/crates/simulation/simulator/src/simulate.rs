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

use alqontrol_evaluator::{
    Evaluation, Instruction, Register, evaluate, evaluate_static, get_registers, get_size,
};
use rfqontrol_error::{Error, ErrorKind, Result};
use rfqontrol_qasm::ast::Program;

use crate::counts::Counts;
use crate::device::SimulatedDevice;
use crate::noise::{NoiseModel, check_noise, is_quiet};
use crate::random::{Random, get_fresh_seed};
use crate::shots;
use crate::statevector::Statevector;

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
#[derive(Debug, Clone, PartialEq)]
pub struct SimulationOptions {
    /// How many times the circuit is run. 1024 unless set.
    pub shots: u64,
    /// What the random numbers start from: the same seed gives the same counts. With `None`,
    /// each run has a seed of its own, which its result names.
    pub seed: Option<u64>,
    /// The most qubits a circuit may have. A state takes 16 bytes times 2 to the power of its
    /// qubits, so each qubit more doubles it. 28 unless set, which is 4 GiB.
    pub max_qubits: usize,
    /// What goes wrong with the qubits. Nothing unless set: gates are exact.
    pub noise: NoiseModel,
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
            noise: NoiseModel::default(),
        }
    }
}

/// Runs a program `shots` times, and counts what its bits were at its end. Gates are exact
/// unless the options have noise.
///
/// A program without noise that only measures at its end is played once, and its shots are
/// drawn from the state it leaves. Any other is run anew for every shot. A bit that is given
/// nothing is 0.
pub fn simulate(program: &Program, options: &SimulationOptions) -> Result<SimulationResult> {
    check_has_shots(options.shots)?;
    check_noise(&options.noise)?;
    let seed = options.seed.unwrap_or_else(get_fresh_seed);
    let random = Random::new(seed);
    let counts = match evaluate_static(program)? {
        Some(evaluation) => count_circuit(&evaluation, options, random)?,
        None => count_program(program, options, random)?,
    };
    Ok(SimulationResult {
        counts,
        shots: options.shots,
        seed,
    })
}

/// The state a program leaves, with exact gates.
///
/// It is for a program of at most 28 qubits that neither measures nor resets a qubit it has
/// used: one that does leaves a different state from shot to shot.
pub fn get_statevector(program: &Program) -> Result<Statevector> {
    let evaluation = evaluate(program)?;
    check_has_state(&evaluation)?;
    let state = shots::play_gates(&evaluation)?;
    Ok(Statevector::new(state.into_amplitudes()))
}

/// Refuses a circuit that does not leave one state, or one too large to simulate.
pub(crate) fn check_has_state(evaluation: &Evaluation) -> Result<()> {
    check_has_one_state(evaluation)?;
    check_fits(&evaluation.qregs, DEFAULT_MAX_QUBITS)
}

/// Counts the shots of a circuit that does the same gates in every shot.
fn count_circuit(
    evaluation: &Evaluation,
    options: &SimulationOptions,
    mut random: Random,
) -> Result<Counts> {
    check_has_clbits(&evaluation.cregs)?;
    check_fits(&evaluation.qregs, options.max_qubits)?;
    let has_one_state =
        is_quiet(&options.noise) && shots::is_measured_only_at_end(&evaluation.instructions);
    if has_one_state {
        return shots::sample_final_state(evaluation, options.shots, &mut random);
    }
    let num_qubits = get_size(&evaluation.qregs);
    let mut device = SimulatedDevice::new(num_qubits, random, options.noise)?;
    shots::run_every_shot(evaluation, options.shots, &mut device)
}

/// Counts the shots of a program whose gates depend on what it measures.
fn count_program(program: &Program, options: &SimulationOptions, random: Random) -> Result<Counts> {
    let registers = get_registers(program)?;
    check_has_clbits(&registers.cregs)?;
    check_fits(&registers.qregs, options.max_qubits)?;
    let num_qubits = get_size(&registers.qregs);
    let mut device = SimulatedDevice::new(num_qubits, random, options.noise)?;
    shots::run_program_every_shot(program, &registers, options.shots, &mut device)
}

fn check_has_clbits(cregs: &[Register]) -> Result<()> {
    if get_size(cregs) > 0 {
        return Ok(());
    }
    let message = "the circuit has no bits to count: measure its qubits into bits first";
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

fn check_fits(qregs: &[Register], max_qubits: usize) -> Result<()> {
    let num_qubits = get_size(qregs);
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
    let instructions = &evaluation.instructions;
    let measures = |instruction| matches!(instruction, &Instruction::Measure { .. });
    if !instructions.iter().any(measures) && shots::is_measured_only_at_end(instructions) {
        return Ok(());
    }
    let message = "a circuit that measures, or resets a qubit it has used, leaves no one state";
    Err(Error::new(ErrorKind::InvalidInput, message))
}
