// This code is part of rfqontrol-tuner.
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

//! A node's program, compiled for the instruments.

use std::time::Duration;

use rfqontrol::qblox::CompiledInstructions;
use rfqontrol::schedule::{ConversionOptions, Input, QuantumDevice, TimedSchedule, get_duration};
use serde_json::{Value, json};

use crate::Error;
use crate::config::SessionConfig;
use crate::device_file;
use crate::nodes::Node;

use super::sweeps::{Sweeps, get_point_count};

/// A program compiled, and how long it plays on the instruments.
pub(super) struct Program {
    pub(super) instructions: CompiledInstructions,
    pub(super) duration: Duration,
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
    // Every gate of a node has a defcal in the device file, so rfqontrol is given no gates of its own.
    let device = QuantumDevice::from_json(r#"{"elements": {}}"#)?;
    // As `rfqontrol::compile_with`, keeping the timed schedule for how long the program plays.
    let tree = rfqontrol::qasm::parse(node.program)?;
    let mut schedule = rfqontrol::schedule::convert_to_schedule_with(&tree, &options)?;
    if schedule.operations.is_empty() {
        return Err(Error::invalid_input(
            "the program has nothing to run: no gate, reset, delay or measurement",
        ));
    }
    schedule.repetitions = repetitions;
    let timed = rfqontrol::schedule::compile_to_device(&schedule, &device)?;
    let instructions = rfqontrol::qblox::compile(&timed, &config.hardware)?;
    if instructions.clusters.is_empty() {
        return Err(Error::invalid_input(
            "the program has nothing to run: it plays no pulse and measures nothing",
        ));
    }
    Ok(Program {
        instructions,
        duration: get_play_time(&timed),
    })
}

/// What the program includes and takes: the device file, how many elements and points, each sweep's points of
/// each element, and the `extra` inputs.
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
    for (name, value) in inputs {
        let input: Input = serde_json::from_value(value)
            .map_err(|error| Error::invalid_input(format!("the input {name}: {error}")))?;
        options.inputs.insert(name, input);
    }
    Ok(options)
}

/// How long a timed schedule plays: its repetitions, each to the end of its last operation.
fn get_play_time(timed: &TimedSchedule) -> Duration {
    let mut repetition: f64 = 0.0;
    for operation in &timed.operations {
        let end = operation.time + get_duration(&operation.operation);
        repetition = repetition.max(end);
    }
    Duration::from_secs_f64((repetition * f64::from(timed.repetitions)).max(0.0))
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
