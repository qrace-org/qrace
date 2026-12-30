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

//! Counts of a circuit that ran somewhere else: on hardware, or on a twin of it.

use std::collections::BTreeMap;

use qrace_control::{Error, ErrorKind, Result};

use crate::evaluator::{Evaluation, Instruction, get_names, get_size};
use crate::simulator::counts::{Counts, add_shot, get_key};

/// What a bit is at the end of a shot.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Ending {
    /// A value the circuit gave it, or the 0 it started with.
    Fixed(bool),
    /// The last of its measurements.
    Measured,
}

/// Counts what the bits of a circuit were at the end of each shot, from what was measured into
/// each.
///
/// `measured` has under the name of a bit, `c[0]`, a 0 or a 1 for every measurement into it,
/// shot by shot, as qrace-control gives it. What is under any other name is passed over.
pub(crate) fn get_counts_of_shots(
    evaluation: &Evaluation,
    measured: &BTreeMap<String, Vec<f64>>,
) -> Result<Counts> {
    check_gives_every_bit_in_every_shot(&evaluation.instructions)?;
    let names = get_names(&evaluation.cregs);
    let endings = get_endings(evaluation);
    let measurement_counts = count_measurements(evaluation);
    let mut shots: Vec<Vec<bool>> = Vec::new();
    for (clbit, name) in names.iter().enumerate() {
        if measurement_counts[clbit] == 0 {
            continue;
        }
        let values = get_last_values(name, measured, measurement_counts[clbit])?;
        if shots.is_empty() {
            shots = vec![get_fixed_bits(&endings); values.len()];
        }
        if values.len() != shots.len() {
            let message = format!(
                "the bit '{name}' was measured in {} shots, and those before it in {}",
                values.len(),
                shots.len()
            );
            return Err(get_invalid(message));
        }
        if endings[clbit] == Ending::Measured {
            for (bits, value) in shots.iter_mut().zip(values) {
                bits[clbit] = value;
            }
        }
    }
    let mut counts = Counts::new();
    for bits in &shots {
        add_shot(&mut counts, get_key(bits, &evaluation.cregs));
    }
    Ok(counts)
}

/// Refuses a circuit that measures into a bit, or sets one, in some shots only: what the bit is
/// at the end of the others is not told apart.
fn check_gives_every_bit_in_every_shot(instructions: &[Instruction]) -> Result<()> {
    for instruction in instructions {
        if let Instruction::Branch(branch) = instruction
            && (gives_a_bit(&branch.if_block) || gives_a_bit(&branch.else_block))
        {
            let message = "the shots of a circuit that measures into a bit, or sets one, in an \
                           'if' on what is measured are not counted yet";
            return Err(Error::new(ErrorKind::Unsupported, message));
        }
    }
    Ok(())
}

fn gives_a_bit(instructions: &[Instruction]) -> bool {
    instructions.iter().any(|instruction| match instruction {
        Instruction::Measure { clbit, .. } => clbit.is_some(),
        Instruction::SetClbit { .. } => true,
        Instruction::Branch(branch) => {
            gives_a_bit(&branch.if_block) || gives_a_bit(&branch.else_block)
        }
        _ => false,
    })
}

/// How each bit ends, by its number.
fn get_endings(evaluation: &Evaluation) -> Vec<Ending> {
    let mut endings = vec![Ending::Fixed(false); get_size(&evaluation.cregs)];
    for instruction in &evaluation.instructions {
        match instruction {
            Instruction::Measure {
                clbit: Some(clbit), ..
            } => endings[*clbit] = Ending::Measured,
            Instruction::SetClbit { clbit, value } => endings[*clbit] = Ending::Fixed(*value),
            _ => {}
        }
    }
    endings
}

/// How often each bit is measured into in one shot.
fn count_measurements(evaluation: &Evaluation) -> Vec<usize> {
    let mut counts = vec![0; get_size(&evaluation.cregs)];
    for instruction in &evaluation.instructions {
        if let Instruction::Measure {
            clbit: Some(clbit), ..
        } = instruction
        {
            counts[*clbit] += 1;
        }
    }
    counts
}

/// What the last of a bit's measurements gave in each shot.
fn get_last_values(
    name: &str,
    measured: &BTreeMap<String, Vec<f64>>,
    measurement_count: usize,
) -> Result<Vec<bool>> {
    let Some(values) = measured.get(name) else {
        let message = format!("the circuit measures into the bit '{name}', and it has no values");
        return Err(get_invalid(message));
    };
    if values.is_empty() || !values.len().is_multiple_of(measurement_count) {
        let message = format!(
            "the bit '{name}' has {} values, and is measured into {measurement_count} times a shot",
            values.len()
        );
        return Err(get_invalid(message));
    }
    let mut last_values = Vec::with_capacity(values.len() / measurement_count);
    for shot in values.chunks(measurement_count) {
        last_values.push(read_bit(name, shot[measurement_count - 1])?);
    }
    Ok(last_values)
}

/// A bit as qrace-control gives it: 0 or 1, or no number if nothing was acquired.
fn read_bit(name: &str, value: f64) -> Result<bool> {
    if value == 0.0 {
        return Ok(false);
    }
    if value == 1.0 {
        return Ok(true);
    }
    let message = format!("the bit '{name}' has the value {value}, which is neither 0 nor 1");
    Err(get_invalid(message))
}

/// The bits of a shot before what is measured is put in them.
fn get_fixed_bits(endings: &[Ending]) -> Vec<bool> {
    endings
        .iter()
        .map(|ending| *ending == Ending::Fixed(true))
        .collect()
}

/// The error for measured values that cannot be counted.
fn get_invalid(message: String) -> Error {
    Error::new(ErrorKind::InvalidInput, message)
}
