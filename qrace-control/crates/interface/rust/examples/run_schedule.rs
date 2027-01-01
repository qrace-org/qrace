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

//! Compiles a schedule for a cluster, runs it and prints what each acquisition measured.
//!
//! ```text
//! cargo run -p qrace-twin --bin qrace-instruments-emulator -- qblox --module 2=qcm-rf --module 4=qrm-rf
//! cargo run --example run_schedule -- 127.0.0.1:5025 \
//!     crates/interface/rust/examples/data/schedule.json crates/interface/rust/examples/data/hardware_config.json
//! ```
//!
//! The schedule is a timed schedule. With a device configuration as a last argument it is a
//! schedule of gates:
//!
//! ```text
//! cargo run --example run_schedule -- 127.0.0.1:5025 \
//!     crates/interface/rust/examples/data/gates.json crates/interface/rust/examples/data/hardware_config.json \
//!     crates/interface/rust/examples/data/device_config.yaml
//! ```

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::process::ExitCode;
use std::time::Duration;

use qrace_control::qblox::{
    AcquisitionResult, AcquisitionValues, Cluster, ClusterInstructions, HardwareConfig, compile,
};
use qrace_control::schedule::{QuantumDevice, Schedule, TimedSchedule, compile_to_device};
use qrace_control::{Error, ErrorKind, Result};

const TIMEOUT: Duration = Duration::from_secs(10);
const USAGE: &str = "usage: run_schedule <address> <schedule file> <hardware configuration file> \
                     [device configuration file]";

/// Runs the example and prints why it failed, if it did.
fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    match run(&arguments) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

/// Compiles the schedule, runs it and prints what was measured.
fn run(arguments: &[String]) -> Result<()> {
    let (address, schedule, config_path) = match arguments {
        [address, schedule_path, config_path] => {
            let schedule = TimedSchedule::from_json(&read_file(schedule_path)?)?;
            (address, schedule, config_path)
        }
        [address, schedule_path, config_path, device_path] => {
            let schedule = compile_gates(schedule_path, device_path)?;
            (address, schedule, config_path)
        }
        _ => return Err(Error::new(ErrorKind::InvalidInput, USAGE)),
    };
    let config = HardwareConfig::from_json_or_yaml(&read_file(config_path)?)?;

    let compiled = compile(&schedule, &config)?;
    let (name, instructions) = get_only_cluster(compiled.clusters)?;
    print_sequencers(&name, &instructions);

    let mut cluster = Cluster::connect(address, TIMEOUT)?;
    cluster.prepare(&instructions)?;
    cluster.start(&instructions)?;
    cluster.wait_done(&instructions, TIMEOUT)?;
    print_results(cluster.get_results(&instructions)?);
    Ok(())
}

/// Reads a schedule of gates and a device, times the gates and prints when each plays.
fn compile_gates(schedule_path: &str, device_path: &str) -> Result<TimedSchedule> {
    let gates = Schedule::from_json(&read_file(schedule_path)?)?;
    let device = QuantumDevice::from_json_or_yaml(&read_file(device_path)?)?;
    let schedule = compile_to_device(&gates, &device)?;
    for timed in &schedule.operations {
        println!("{:>12.1} ns  {:?}", timed.time * 1e9, timed.operation);
    }
    Ok(schedule)
}

/// The one cluster that was compiled for, refusing none or several.
fn get_only_cluster(
    clusters: BTreeMap<String, ClusterInstructions>,
) -> Result<(String, ClusterInstructions)> {
    let mut clusters = clusters.into_iter();
    let (Some(cluster), None) = (clusters.next(), clusters.next()) else {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            "this example runs a schedule that uses exactly one cluster",
        ));
    };
    Ok(cluster)
}

/// Prints what each sequencer of a cluster plays on and how long its program is.
fn print_sequencers(name: &str, instructions: &ClusterInstructions) {
    for (slot, module) in &instructions.modules {
        for (index, sequencer) in &module.sequencers {
            println!(
                "{name}, slot {slot}, sequencer {index}: {} on {}, {} lines of Q1ASM",
                sequencer.settings.port,
                sequencer.settings.clock,
                sequencer.sequence.program.lines().count()
            );
        }
    }
}

/// Prints what each acquisition label measured.
fn print_results(results: BTreeMap<String, AcquisitionResult>) {
    // A value nothing was acquired for is NaN.
    for (label, result) in results {
        match result.values {
            AcquisitionValues::Iq(points) => {
                let points: Vec<String> = points
                    .iter()
                    .map(|point| format!("({}, {})", point.re, point.im))
                    .collect();
                println!("{label}: {}", points.join(" "));
            }
            AcquisitionValues::Thresholded(values)
            | AcquisitionValues::Counts(values)
            | AcquisitionValues::Times(values) => {
                println!("{label}: {values:?}");
            }
            AcquisitionValues::TimeTraces(traces) => println!("{label}: {traces:?}"),
            AcquisitionValues::Distribution {
                counts,
                occurrences,
            } => println!("{label}: {occurrences:?} times {counts:?} triggers"),
        }
    }
}

/// The text of a file, with its path in the error if it cannot be read.
fn read_file(path: &str) -> Result<String> {
    fs::read_to_string(path)
        .map_err(|error| Error::new(ErrorKind::InvalidInput, format!("{path}: {error}")))
}
