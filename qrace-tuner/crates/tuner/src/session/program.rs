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

//! A node's program, compiled for the instruments.

use std::time::Duration;

use qrace_control::qblox::CompiledInstructions;
use qrace_control::schedule::{
    ConversionOptions, Input, QuantumDevice, TimedSchedule, get_duration,
};
use serde_json::{Value, json};

use crate::Error;
use crate::config::SessionConfig;
use crate::device_file;
use crate::nodes::Node;

use super::limits::{Usage, check_program};
use super::sweeps::{Sweeps, get_point_count};

/// A program compiled, how long it plays on the instruments, and what it comes to where there are limits.
pub(super) struct Program {
    pub(super) instructions: CompiledInstructions,
    pub(super) duration: Duration,
    pub(super) usage: Usage,
}

/// Compiles a node's program for the `sweeps` of one run, with the run's device file and its `extra` inputs.
pub(super) fn compile(
    node: &Node,
    sweeps: &[Sweeps],
    extra: &[(String, Value)],
    device_file: &str,
    repetitions: u32,
    config: &SessionConfig,
) -> Result<Program, Error> {
    let options = get_conversion_options(node, sweeps, extra, device_file)?;
    let timed = get_timed_schedule(node.program, &options, repetitions)?;
    let usage = match &config.limits {
        Some(limits) => check_program(limits, &timed, get_shot_duration(&timed))?,
        None => Usage::default(),
    };
    let instructions = get_instructions(&timed, config)?;
    Ok(Program {
        instructions,
        usage,
        duration: get_play_time(&timed),
    })
}

/// What the program includes and takes: the device file, and each of its inputs.
fn get_conversion_options(
    node: &Node,
    sweeps: &[Sweeps],
    extra: &[(String, Value)],
    device_file: &str,
) -> Result<ConversionOptions, Error> {
    let mut options = ConversionOptions::default();
    options
        .includes
        .insert(device_file::FILE_NAME.into(), device_file.into());
    for (name, value) in get_program_inputs(node, sweeps, extra) {
        let input: Input = serde_json::from_value(value)
            .map_err(|error| Error::invalid_input(format!("the input {name}: {error}")))?;
        options.inputs.insert(name, input);
    }
    Ok(options)
}

/// The program's inputs by name: how many elements and points, each sweep's points of each element, and the
/// `extra` ones.
fn get_program_inputs(
    node: &Node,
    sweeps: &[Sweeps],
    extra: &[(String, Value)],
) -> Vec<(String, Value)> {
    let mut inputs = vec![
        ("elements".to_string(), json!(sweeps.len())),
        ("points".to_string(), json!(get_point_count(sweeps))),
    ];
    for (index, name) in node.sweeps.iter().enumerate() {
        let values: Vec<&Vec<f64>> = sweeps.iter().map(|(_, points)| &points[index]).collect();
        inputs.push((name.to_string(), json!(values)));
        if node.sweeps.len() > 1 {
            inputs.push((format!("{name}_points"), json!(values[0].len())));
        }
    }
    inputs.extend_from_slice(extra);
    inputs
}

/// The program as a schedule with the time of each operation, repeated `repetitions` times.
fn get_timed_schedule(
    program: &str,
    options: &ConversionOptions,
    repetitions: u32,
) -> Result<TimedSchedule, Error> {
    // Every gate of a node has a defcal in the device file, so qrace-control is given no gates of its own.
    let device = QuantumDevice::from_json(r#"{"elements": {}}"#)?;
    // As `qrace_control::compile_with`, keeping the timed schedule for how long the program plays.
    let tree = qrace_control::qasm::parse(program)?;
    let mut schedule = qrace_control::schedule::convert_to_schedule_with(&tree, options)?;
    if schedule.operations.is_empty() {
        return Err(Error::invalid_input(
            "the program has nothing to run: no gate, reset, delay or measurement",
        ));
    }
    schedule.repetitions = repetitions;
    Ok(qrace_control::schedule::compile_to_device(
        &schedule, &device,
    )?)
}

/// The instructions of each cluster that plays the schedule.
fn get_instructions(
    timed: &TimedSchedule,
    config: &SessionConfig,
) -> Result<CompiledInstructions, Error> {
    let instructions = qrace_control::qblox::compile(timed, &config.hardware)?;
    if instructions.clusters.is_empty() {
        return Err(Error::invalid_input(
            "the program has nothing to run: it plays no pulse and measures nothing",
        ));
    }
    Ok(instructions)
}

/// How long a timed schedule plays: its repetitions, one after the other.
fn get_play_time(timed: &TimedSchedule) -> Duration {
    let duration = get_shot_duration(timed) * f64::from(timed.repetitions);
    Duration::from_secs_f64(duration.max(0.0))
}

/// How long a repetition of a timed schedule lasts, in seconds: to the end of its last operation.
fn get_shot_duration(timed: &TimedSchedule) -> f64 {
    let mut repetition: f64 = 0.0;
    for operation in &timed.operations {
        let end = operation.time + get_duration(&operation.operation);
        repetition = repetition.max(end);
    }
    repetition
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_plays_its_repetitions_each_to_its_last_operation_s_end() {
        let timed = TimedSchedule::from_json(
            r#"{"repetitions": 1000, "clocks": {"q0.01": 5e7}, "operations": [
                {"time": 0, "name": "IdlePulse", "duration": 2e-4},
                {"time": 2e-4, "name": "SquarePulse", "amplitude": 0.5, "duration": 4e-8,
                 "port": "q0:mw", "clock": "q0.01"},
                {"time": 1e-4, "name": "IdlePulse", "duration": 1e-6}
            ]}"#,
        )
        .unwrap();

        let duration = get_play_time(&timed);

        assert!(
            (duration.as_secs_f64() - 0.20004).abs() < 1e-9,
            "{duration:?}"
        );
    }
}
