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

//! The ways the shots of a circuit are run: the circuit played once and each shot drawn from
//! the state it leaves, every shot played from its start, or, for a program whose gates depend
//! on what it measures, the program itself run for every shot.

use std::collections::BTreeSet;

use qrace_control::Result;
use qrace_control::qasm::ast::Program;

use crate::evaluator::{
    Condition, Device, Evaluation, Gate, Instruction, Registers, Runner, get_size,
};
use crate::simulator::counts::{Counts, add_shot, get_key};
use crate::simulator::device::SimulatedDevice;
use crate::simulator::random::Random;
use crate::simulator::stabilizers::StabilizerState;
use crate::simulator::state::State;

/// Where the value of a bit comes from at the end of a circuit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Source {
    /// A value the circuit gave it, or the 0 it started with.
    Fixed(bool),
    /// The measurement of a qubit.
    Qubit(usize),
}

/// Whether every shot of a circuit leaves the same state before it is measured: no gate comes
/// after a measurement of its qubits, and no qubit is reset once it has been used.
pub(crate) fn is_measured_only_at_end(instructions: &[Instruction]) -> bool {
    let mut used = BTreeSet::new();
    let mut measured = BTreeSet::new();
    for instruction in instructions {
        match instruction {
            Instruction::Gate(gate) if is_on_any(gate, &measured) => return false,
            Instruction::Gate(gate) => used.extend(get_qubits(gate)),
            Instruction::Reset { qubit } if used.contains(qubit) => return false,
            Instruction::Branch(_) => return false,
            Instruction::Measure { qubit, .. } => {
                measured.insert(*qubit);
                used.insert(*qubit);
            }
            Instruction::Reset { .. }
            | Instruction::GlobalPhase { .. }
            | Instruction::Barrier { .. }
            | Instruction::Delay { .. }
            | Instruction::SetClbit { .. } => {}
        }
    }
    true
}

/// Plays the gates of a circuit once, and draws each shot from what the state it leaves makes
/// likely. It is for a circuit that [`is_measured_only_at_end`].
pub(crate) fn sample_final_state(
    evaluation: &Evaluation,
    shots: u64,
    random: &mut Random,
) -> Result<Counts> {
    let state = play_gates(evaluation)?;
    let running_totals = accumulate(&state.get_probabilities());
    let sources = get_sources(&evaluation.instructions, get_size(&evaluation.cregs));
    let mut counts = Counts::new();
    for _ in 0..shots {
        let value = pick(&running_totals, random);
        // Bit `q` of the number is what qubit `q` is.
        let bits = read_bits(|qubit| value >> qubit & 1 == 1, &sources);
        add_shot(&mut counts, get_key(&bits, &evaluation.cregs));
    }
    Ok(counts)
}

/// Does as [`sample_final_state`] for a circuit of Clifford gates alone.
pub(crate) fn sample_final_stabilizers(
    evaluation: &Evaluation,
    shots: u64,
    random: &mut Random,
) -> Counts {
    let state = play_clifford_gates(evaluation);
    let sources = get_sources(&evaluation.instructions, get_size(&evaluation.cregs));
    let sampler = state.into_sampler(random);
    let mut counts = Counts::new();
    for _ in 0..shots {
        let values = sampler.draw(random);
        let bits = read_bits(|qubit| values[qubit], &sources);
        add_shot(&mut counts, get_key(&bits, &evaluation.cregs));
    }
    counts
}

/// Plays a circuit from its start for each shot, measuring and resetting as it goes.
pub(crate) fn run_every_shot(
    evaluation: &Evaluation,
    shots: u64,
    device: &mut SimulatedDevice,
) -> Result<Counts> {
    let mut counts = Counts::new();
    for _ in 0..shots {
        device.clear();
        let bits = run_shot(device, evaluation);
        add_shot(&mut counts, get_key(&bits, &evaluation.cregs));
    }
    Ok(counts)
}

/// Runs a program from its start for each shot, measuring as it goes, so that what it does
/// next can depend on what it measured.
pub(crate) fn run_program_every_shot(
    program: &Program,
    registers: &Registers,
    shots: u64,
    device: &mut SimulatedDevice,
) -> Result<Counts> {
    let runner = Runner::new(program)?;
    let mut counts = Counts::new();
    for _ in 0..shots {
        device.clear();
        let bits = runner.run(device)?;
        add_shot(&mut counts, get_key(&bits, &registers.cregs));
    }
    Ok(counts)
}

/// The state the gates of a circuit leave, its measurements and resets passed over.
pub(crate) fn play_gates(evaluation: &Evaluation) -> Result<State> {
    let mut state = State::new(get_size(&evaluation.qregs))?;
    play_gates_on(&mut state, evaluation);
    Ok(state)
}

/// Does as [`play_gates`] from a state that is there already.
pub(crate) fn play_gates_on(state: &mut State, evaluation: &Evaluation) {
    for instruction in &evaluation.instructions {
        match instruction {
            Instruction::Gate(gate) => state.apply(gate),
            Instruction::GlobalPhase { angle } => state.add_phase(*angle),
            _ => {}
        }
    }
}

/// Does as [`play_gates`] for a circuit of Clifford gates alone.
pub(crate) fn play_clifford_gates(evaluation: &Evaluation) -> StabilizerState {
    let mut state = StabilizerState::new(get_size(&evaluation.qregs));
    for instruction in &evaluation.instructions {
        if let Instruction::Gate(gate) = instruction {
            state.apply(gate);
        }
    }
    state
}

/// Runs one shot on a device with every qubit at 0, and gives what its bits were measured as.
pub(crate) fn run_shot(device: &mut SimulatedDevice, evaluation: &Evaluation) -> Vec<bool> {
    let mut bits = vec![false; get_size(&evaluation.cregs)];
    run_instructions(device, &evaluation.instructions, &mut bits);
    bits
}

fn run_instructions(device: &mut SimulatedDevice, instructions: &[Instruction], bits: &mut [bool]) {
    for instruction in instructions {
        match instruction {
            Instruction::Gate(gate) => device.apply(gate),
            Instruction::GlobalPhase { angle } => device.add_phase(*angle),
            Instruction::Measure { qubit, clbit } => {
                let is_one = device.measure(*qubit);
                if let Some(clbit) = clbit {
                    bits[*clbit] = is_one;
                }
            }
            Instruction::Reset { qubit } => device.reset(*qubit),
            Instruction::Delay { qubits, seconds } => device.delay(qubits, *seconds),
            Instruction::SetClbit { clbit, value } => bits[*clbit] = *value,
            Instruction::Barrier { .. } => {}
            Instruction::Branch(branch) => {
                let block = if is_met(&branch.condition, bits) {
                    &branch.if_block
                } else {
                    &branch.else_block
                };
                run_instructions(device, block, bits);
            }
        }
    }
}

fn is_met(condition: &Condition, bits: &[bool]) -> bool {
    let mut number = 0;
    for (place, clbit) in condition.clbits.iter().enumerate() {
        number |= usize::from(bits[*clbit]) << place;
    }
    condition.holds[number]
}

fn is_on_any(gate: &Gate, qubits: &BTreeSet<usize>) -> bool {
    get_qubits(gate).any(|qubit| qubits.contains(&qubit))
}

/// The qubits of a gate, its controls first. `impl Iterator` is any type that gives the
/// qubits one by one: the caller loops over it without a list being made.
pub(crate) fn get_qubits(gate: &Gate) -> impl Iterator<Item = usize> {
    let controls = gate.controls.iter().chain(&gate.open_controls);
    controls.chain(&gate.targets).copied()
}

/// The sum of the probabilities up to and with each one.
pub(crate) fn accumulate(probabilities: &[f64]) -> Vec<f64> {
    let mut running_totals = Vec::with_capacity(probabilities.len());
    let mut total = 0.0;
    for probability in probabilities {
        total += probability;
        running_totals.push(total);
    }
    running_totals
}

/// Picks a value of the qubits, each as likely as its probability: the first whose running
/// total is past a random point of the whole.
pub(crate) fn pick(running_totals: &[f64], random: &mut Random) -> usize {
    let last = running_totals.len() - 1;
    let point = random.get_fraction() * running_totals[last];
    let value = running_totals.partition_point(|total| *total <= point);
    value.min(last)
}

/// What each bit is at the end of a circuit: the last thing the circuit gave it.
fn get_sources(instructions: &[Instruction], num_clbits: usize) -> Vec<Source> {
    let mut sources = vec![Source::Fixed(false); num_clbits];
    for instruction in instructions {
        match instruction {
            Instruction::Measure {
                qubit,
                clbit: Some(clbit),
            } => sources[*clbit] = Source::Qubit(*qubit),
            Instruction::SetClbit { clbit, value } => sources[*clbit] = Source::Fixed(*value),
            _ => {}
        }
    }
    sources
}

/// The bits after a shot in which `is_one` says what each qubit was.
fn read_bits(is_one: impl Fn(usize) -> bool, sources: &[Source]) -> Vec<bool> {
    let mut bits = Vec::with_capacity(sources.len());
    for source in sources {
        bits.push(match source {
            Source::Fixed(value) => *value,
            Source::Qubit(qubit) => is_one(*qubit),
        });
    }
    bits
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::simulator::noise::NoiseModel;
    use crate::simulator::qubits::Qubits;

    const SHOTS: u64 = 4000;

    fn evaluate(text: &str) -> Evaluation {
        let program = qrace_control::qasm::parse(text).expect("a program that parses");
        crate::evaluator::evaluate(&program).expect("a program that evaluates")
    }

    #[test]
    fn a_gate_after_a_measurement_or_a_late_reset_needs_every_shot_played() {
        let cases = [
            (
                "qubit[2] q; bit[2] c; h q[0]; cx q[0], q[1]; c = measure q;",
                true,
            ),
            (
                "qubit[2] q; bit[2] c; reset q; h q[0]; c[0] = measure q[0]; x q[1];",
                true,
            ),
            ("qubit q; bit c; c = measure q; c = measure q;", true),
            ("qubit q; bit c; c = measure q; x q;", false),
            ("qubit[2] q; bit c; c = measure q[0]; cx q[0], q[1];", false),
            (
                "qubit[2] q; bit c; c = measure q[0]; negctrl @ x q[0], q[1];",
                false,
            ),
            ("qubit q; bit c; h q; reset q;", false),
            ("qubit q; bit c; c = measure q; reset q;", false),
        ];

        for (program, expected) in cases {
            let evaluation = evaluate(program);

            assert_eq!(
                is_measured_only_at_end(&evaluation.instructions),
                expected,
                "{program}"
            );
        }
    }

    #[test]
    fn both_ways_count_the_same_within_chance() {
        let evaluation =
            evaluate("qubit[2] q; bit[2] c; ry(1.0) q[0]; cx q[0], q[1]; h q[1]; c = measure q;");

        let sampled = sample_final_state(&evaluation, SHOTS, &mut Random::new(3)).unwrap();
        let qubits = Qubits::Amplitudes(State::new(2).unwrap());
        let mut device = SimulatedDevice::new(qubits, Random::new(4), NoiseModel::default());
        let played = run_every_shot(&evaluation, SHOTS, &mut device).unwrap();

        assert_eq!(sampled.len(), 4);
        for (key, count) in &sampled {
            let other = played.get(key).copied().unwrap_or(0);
            // Each count is within about 100 of the other, five times the spread of chance.
            assert!(count.abs_diff(other) < 200, "{key}: {count} and {other}");
        }
    }
}
