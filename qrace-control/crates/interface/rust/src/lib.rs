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

//! Turns OpenQASM 3 programs into instructions for radio frequency controllers, and runs them.
//!
//! [`compile`] takes a program, a device configuration and a hardware
//! configuration to instructions for a Qblox cluster, which a [`qblox::Cluster`] runs with its
//! `prepare`, `start`, `wait_done` and `get_results`.
//!
//! Each stage is a function of its own: [`qasm::parse`], [`schedule::convert_to_schedule`],
//! [`schedule::compile_to_device`] and [`qblox::compile`]. A caller that builds schedules
//! itself starts at the third.
//!
//! What a program declares as `output` is worked out after a run, from the bits that were
//! measured, by [`compute_outputs`].
//!
//! A [`spirack::SpiRack`] sets what does not change while a program runs: the currents and
//! voltages of a Qblox SPI rack.

use std::collections::BTreeMap;

pub use qrace_control_error::{Detail, Error, ErrorKind, Position, Result, ValueFault};

/// Measured values over named axes, in files that numpy reads.
pub mod dataset {
    pub use qrace_control_dataset::*;
}

/// OpenQASM 3: the parser and the syntax tree.
pub mod qasm {
    pub use qrace_control_qasm::*;
}

/// The maths of gates: their matrices, and the gates a matrix is taken apart into.
pub mod gates {
    pub use qrace_control_gates::*;
}

/// Schedules: gates and pulses, the device configuration, and what is played and acquired, on
/// which port and clock, and when.
pub mod schedule {
    pub use qrace_control_schedule::*;
}

/// Qblox clusters: the hardware configuration, the compiler and the instrument itself.
pub mod qblox {
    pub use qrace_control_qblox::compile::*;
    pub use qrace_control_qblox::config::*;
    pub use qrace_control_qblox::results::*;
    pub use qrace_control_qblox::transport::*;
}

/// Qblox SPI racks: currents on S4g modules and voltages on D5a modules.
pub mod spirack {
    pub use qrace_control_spirack::*;
}

/// Compiles an OpenQASM 3 program to instructions for the instruments of a hardware
/// configuration, to be run `repetitions` times.
///
/// It parses the program, converts it to a schedule, compiles that to a timed schedule with
/// the device configuration, and compiles that for the hardware.
pub fn compile(
    program: &str,
    repetitions: u32,
    device: &schedule::QuantumDevice,
    hardware: &qblox::HardwareConfig,
) -> Result<qblox::CompiledInstructions> {
    let options = schedule::ConversionOptions::default();
    compile_with(program, repetitions, device, hardware, &options)
}

/// Compiles an OpenQASM 3 program as [`compile`] does, with the values of its inputs and the
/// files it includes.
pub fn compile_with(
    program: &str,
    repetitions: u32,
    device: &schedule::QuantumDevice,
    hardware: &qblox::HardwareConfig,
    options: &schedule::ConversionOptions,
) -> Result<qblox::CompiledInstructions> {
    let tree = qasm::parse(program)?;

    // What a gate takes, for a `durationof` or a `stretch`, is what this device makes of it.
    let mut options = options.clone();
    options.device = Some(device.clone());
    options.should_check_edges = true;

    let converted = schedule::convert_to_schedule_with(&tree, &options)?;
    let has_loop = is_looping(&converted);
    let compiled = compile_converted(converted, repetitions, device, hardware);

    // A loop has limits that the same written out does not: a pulse with crosstalk in it is
    // one. It is then written out.
    if compiled.is_err() && has_loop {
        return compile_unrolled(&tree, options, repetitions, device, hardware);
    }
    compiled
}

/// Works out the `output` variables of a program from what a run of it measured: each is what
/// the program makes it for the bits of each repetition, by its name.
///
/// `results` are what [`Cluster::get_results`](qblox::Cluster::get_results) returned, of all
/// the clusters that ran the program together, `repetitions` is what the program was
/// compiled for, and `options` are those it was compiled with.
///
/// Fails as [`compile_with`] does for a program that is not converted, and with
/// `InvalidInput` if the results do not hold a bit that an output depends on for every
/// repetition (an average over the repetitions does not), or if a value cannot be worked out
/// in one.
pub fn compute_outputs(
    program: &str,
    results: &BTreeMap<String, qblox::AcquisitionResult>,
    repetitions: u32,
    options: &schedule::ConversionOptions,
) -> Result<BTreeMap<String, schedule::OutputResult>> {
    let tree = qasm::parse(program)?;
    let (_, outputs) = schedule::convert_to_schedule_with_outputs(&tree, options)?;

    // The schedule crate knows nothing of Qblox results, so it asks for each bit it needs
    // through this closure.
    outputs.compute(repetitions, |label, index, count, repetition| {
        get_bit(results, repetitions, label, index, count, repetition)
    })
}

/// Whether a schedule has a loop that the instrument is to run.
fn is_looping(schedule: &schedule::Schedule) -> bool {
    let mut operations = schedule.operations.iter();
    operations.any(|operation| matches!(operation.operation, schedule::Operation::Loop(_)))
}

/// Compiles a program with every loop written out, pass after pass.
fn compile_unrolled(
    tree: &qasm::Program,
    mut options: schedule::ConversionOptions,
    repetitions: u32,
    device: &schedule::QuantumDevice,
    hardware: &qblox::HardwareConfig,
) -> Result<qblox::CompiledInstructions> {
    options.loop_strategy = Some(schedule::LoopStrategy::Unrolled);
    let unrolled = schedule::convert_to_schedule_with(tree, &options)?;
    compile_converted(unrolled, repetitions, device, hardware)
}

/// Compiles the schedule that a program was converted to.
fn compile_converted(
    mut schedule: schedule::Schedule,
    repetitions: u32,
    device: &schedule::QuantumDevice,
    hardware: &qblox::HardwareConfig,
) -> Result<qblox::CompiledInstructions> {
    if schedule.operations.is_empty() {
        return Err(get_invalid_input(
            "the program has nothing to run: no gate, reset, delay or measurement".to_owned(),
        ));
    }
    schedule.repetitions = repetitions;
    let timed = schedule::compile_to_device(&schedule, device)?;
    let compiled = qblox::compile(&timed, hardware)?;
    if compiled.clusters.is_empty() {
        return Err(get_invalid_input(
            "the program has nothing to run: it plays no pulse and measures nothing".to_owned(),
        ));
    }
    Ok(compiled)
}

/// What acquisition `index` of the `count` that a repetition has of a label came to.
fn get_bit(
    results: &BTreeMap<String, qblox::AcquisitionResult>,
    repetitions: u32,
    label: &str,
    index: u32,
    count: u32,
    repetition: u32,
) -> Result<bool> {
    let values = get_bit_values(results, repetitions, label, count)?;
    let position = repetition as usize * count as usize + index as usize;
    match values[position] {
        0.0 => Ok(false),
        1.0 => Ok(true),
        value => Err(get_invalid_input(format!(
            "'{label}' is {value} in repetition {repetition}, not 0 or 1: was it acquired?"
        ))),
    }
}

/// The values of a label that holds bits: `count` of them for each repetition, one repetition
/// after the other.
// `'a`: the values are borrowed from `results`, not copied, so they live as long as it does.
fn get_bit_values<'a>(
    results: &'a BTreeMap<String, qblox::AcquisitionResult>,
    repetitions: u32,
    label: &str,
    count: u32,
) -> Result<&'a [f64]> {
    let Some(result) = results.get(label) else {
        let message = format!("the results have no bit '{label}'");
        return Err(get_invalid_input(message));
    };
    let qblox::AcquisitionValues::Thresholded(values) = &result.values else {
        let message = format!("the result '{label}' is not a bit");
        return Err(get_invalid_input(message));
    };
    if result.bin_mode != qblox::BinMode::Append {
        return Err(get_invalid_input(format!(
            "'{label}' is averaged over the repetitions: an output is worked out from the bit \
             of each repetition"
        )));
    }
    let (count, repetitions) = (count as usize, repetitions as usize);
    if result.repetitions as usize != repetitions
        || Some(values.len()) != count.checked_mul(repetitions)
    {
        return Err(get_invalid_input(format!(
            "'{label}' has {} values of {} repetitions, where the program has {count} in each \
             of {repetitions}",
            values.len(),
            result.repetitions
        )));
    }
    Ok(values)
}

/// An error of kind `InvalidInput`.
fn get_invalid_input(message: String) -> Error {
    Error::new(ErrorKind::InvalidInput, message)
}
