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

//! Running a circuit, and what is asked of a run and what it gives.

use qrace_control::qasm::ast::Program;
use qrace_control::{Error, ErrorKind, Result};

use crate::evaluator::{
    Evaluation, Instruction, Register, evaluate, evaluate_static, evaluate_within, get_registers,
    get_size,
};
use crate::simulator::counts::Counts;
use crate::simulator::device::SimulatedDevice;
use crate::simulator::idle::drop_idle_qubits;
use crate::simulator::noise::{NoiseModel, check_noise, has_relaxation, is_quiet, renumber_noise};
use crate::simulator::qubits::Qubits;
use crate::simulator::random::{Random, get_fresh_seed};
use crate::simulator::shots;
use crate::simulator::stabilizers::{StabilizerState, has_clifford_gates_only};
use crate::simulator::state::State;
use crate::simulator::statevector::Statevector;

const DEFAULT_SHOTS: u64 = 1024;
/// A state of 28 qubits takes 4 GiB.
pub(crate) const DEFAULT_MAX_QUBITS: usize = 28;
/// More qubits than this have more amplitudes than memory has addresses.
const MAX_ADDRESSABLE_QUBITS: usize = 58;
/// How long a circuit with an `if` on what it measures may be for each of its shots, to be
/// worked out once and not run anew for each.
const INSTRUCTIONS_PER_SHOT: usize = 10;
/// How long such a circuit may be for any number of shots, so that it takes little memory.
const MAX_INSTRUCTIONS: usize = 100_000;
/// On more qubits than this, a gate takes longer to run once than to be worked out.
const MAX_FEW_QUBITS: usize = 12;
/// How long such a circuit may be on more qubits, whose state takes more memory too.
const MAX_INSTRUCTIONS_ON_MANY_QUBITS: usize = 1_000_000;
/// Stabilizers of this many qubits take 50 MB.
const MAX_STABILIZER_QUBITS: usize = 10_000;

/// What is asked of a simulation.
///
/// ```
/// use qrace::SimulationOptions;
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
    /// The most qubits a circuit may use, unless its gates are Clifford gates alone. A state takes
    /// 16 bytes times 2 to the power of its qubits, so each qubit more doubles it. 28 unless set,
    /// which is 4 GiB.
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
/// nothing is 0. Qubits that the program declares and does not use take no memory, unless a
/// loop, an angle or a variable of it depends on what it measured.
pub(crate) fn simulate(program: &Program, options: &SimulationOptions) -> Result<SimulationResult> {
    check_has_shots(options.shots)?;
    check_noise(&options.noise)?;
    let seed = options.seed.unwrap_or_else(get_fresh_seed);
    let random = Random::new(seed);
    let counts = match get_circuit(program, options)? {
        Some(circuit) => count_used_qubits(circuit, options, random)?,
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
pub(crate) fn get_statevector(program: &Program) -> Result<Statevector> {
    let evaluation = evaluate(program)?;
    check_has_state(&evaluation)?;
    let state = shots::play_gates(&evaluation)?;
    Ok(Statevector::new(state.into_amplitudes()))
}

/// What a program comes to, with an `if` on what it measures among it. None if it is run anew for
/// every shot: where what it does next depends on what it measured in any other way, as in a
/// `while`, and where that is faster.
pub(crate) fn get_circuit(
    program: &Program,
    options: &SimulationOptions,
) -> Result<Option<Evaluation>> {
    if let Some(evaluation) = evaluate_static(program)? {
        return Ok(Some(evaluation));
    }
    let num_declared = get_size(&get_registers(program)?.qregs);
    if num_declared > options.max_qubits.min(MAX_ADDRESSABLE_QUBITS) {
        // It may fit without its idle qubits, which only a circuit shows.
        return Ok(evaluate(program).ok());
    }
    let max_instructions = get_max_instructions(num_declared, options.shots);
    Ok(evaluate_within(program, max_instructions).ok())
}

/// How long a circuit with an `if` on what it measures may be, to be worked out once.
fn get_max_instructions(num_qubits: usize, shots: u64) -> usize {
    if num_qubits > MAX_FEW_QUBITS {
        return MAX_INSTRUCTIONS_ON_MANY_QUBITS;
    }
    // Working out both sides of each `if` takes longer than running the program a few times.
    let shots = usize::try_from(shots).unwrap_or(usize::MAX);
    shots
        .saturating_mul(INSTRUCTIONS_PER_SHOT)
        .min(MAX_INSTRUCTIONS)
}

/// Refuses a circuit that does not leave one state, or one too large to simulate.
pub(crate) fn check_has_state(evaluation: &Evaluation) -> Result<()> {
    check_has_one_state(evaluation)?;
    check_fits(&evaluation.qregs, DEFAULT_MAX_QUBITS)
}

/// Counts the shots of a circuit on the qubits it uses alone.
fn count_used_qubits(
    circuit: Evaluation,
    options: &SimulationOptions,
    random: Random,
) -> Result<Counts> {
    let (circuit, new_numbers) = drop_idle_qubits(circuit);
    let Some(numbers) = new_numbers else {
        return count_circuit(&circuit, options, random);
    };
    let mut options = options.clone();
    options.noise = renumber_noise(&options.noise, &numbers);
    count_circuit(&circuit, &options, random)
}

/// Counts the shots of a circuit that does the same gates in every shot.
fn count_circuit(
    evaluation: &Evaluation,
    options: &SimulationOptions,
    mut random: Random,
) -> Result<Counts> {
    check_has_clbits(&evaluation.cregs)?;
    let has_one_state =
        is_quiet(&options.noise) && shots::is_measured_only_at_end(&evaluation.instructions);
    if has_one_state && is_for_stabilizers(evaluation, options) {
        let counts = shots::sample_final_stabilizers(evaluation, options.shots, &mut random);
        return Ok(counts);
    }
    if has_one_state {
        check_fits(&evaluation.qregs, options.max_qubits)?;
        return shots::sample_final_state(evaluation, options.shots, &mut random);
    }
    let mut device = get_device(evaluation, options, random)?;
    shots::run_every_shot(evaluation, options.shots, &mut device)
}

/// The device that plays the shots of a circuit, on as many qubits as it has.
pub(crate) fn get_device(
    evaluation: &Evaluation,
    options: &SimulationOptions,
    random: Random,
) -> Result<SimulatedDevice> {
    if !is_for_stabilizers(evaluation, options) {
        return get_device_of_amplitudes(&evaluation.qregs, options, random);
    }
    let state = StabilizerState::new(get_size(&evaluation.qregs));
    let qubits = Qubits::Stabilizers(state);
    Ok(SimulatedDevice::new(qubits, random, options.noise.clone()))
}

/// A device that plays any gate, with an amplitude for each value of its qubits.
pub(crate) fn get_device_of_amplitudes(
    qregs: &[Register],
    options: &SimulationOptions,
    random: Random,
) -> Result<SimulatedDevice> {
    check_fits(qregs, options.max_qubits)?;
    let qubits = Qubits::Amplitudes(State::new(get_size(qregs))?);
    Ok(SimulatedDevice::new(qubits, random, options.noise.clone()))
}

/// Whether a circuit has too many qubits for amplitudes, and only what stabilizers can do.
pub(crate) fn is_for_stabilizers(evaluation: &Evaluation, options: &SimulationOptions) -> bool {
    let num_qubits = get_size(&evaluation.qregs);
    num_qubits > options.max_qubits.min(MAX_ADDRESSABLE_QUBITS)
        && num_qubits <= MAX_STABILIZER_QUBITS
        && !has_relaxation(&options.noise)
        && has_clifford_gates_only(&evaluation.instructions)
}

/// Counts the shots of a program whose gates depend on what it measures.
fn count_program(program: &Program, options: &SimulationOptions, random: Random) -> Result<Counts> {
    let registers = get_registers(program)?;
    check_has_clbits(&registers.cregs)?;
    let mut device = get_device_of_amplitudes(&registers.qregs, options, random)?;
    shots::run_program_every_shot(program, &registers, options.shots, &mut device)
}

fn check_has_clbits(cregs: &[Register]) -> Result<()> {
    if get_size(cregs) > 0 {
        return Ok(());
    }
    let message = "the circuit has no bits to count: measure its qubits into bits first";
    Err(Error::new(ErrorKind::InvalidInput, message))
}

pub(crate) fn check_has_shots(shots: u64) -> Result<()> {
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
        "the circuit needs a state of {num_qubits} qubits, and at most {allowed} are simulated: a \
         state takes 16 bytes times 2 to the power of its qubits. A circuit may have up to \
         {MAX_STABILIZER_QUBITS} qubits, to be simulated or for an expectation value, if every gate \
         is a Clifford gate, as h, s and cx are, nothing relaxes, and only an if depends on what is \
         measured"
    );
    Err(Error::new(ErrorKind::Unsupported, message))
}

pub(crate) fn check_has_one_state(evaluation: &Evaluation) -> Result<()> {
    let instructions = &evaluation.instructions;
    let measures = |instruction| matches!(instruction, &Instruction::Measure { .. });
    if !instructions.iter().any(measures) && shots::is_measured_only_at_end(instructions) {
        return Ok(());
    }
    let message = "a circuit that measures, or resets a qubit it has used, leaves no one state";
    Err(Error::new(ErrorKind::InvalidInput, message))
}
