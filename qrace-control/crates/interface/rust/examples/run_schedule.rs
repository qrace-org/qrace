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

//! Compiles a schedule for a cluster, runs it and prints what each acquisition measured.
//!
//! ```text
//! cargo run -p rfqontrol-emulator -- qblox --module 2=qcm-rf --module 4=qrm-rf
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

use std::env;
use std::fs;
use std::process::ExitCode;
use std::time::Duration;

use rfqontrol::qblox::{AcquisitionValues, Cluster, ClusterInstructions, HardwareConfig, compile};
use rfqontrol::schedule::{QuantumDevice, Schedule, TimedSchedule, compile_to_device};
use rfqontrol::{Error, ErrorKind, Result};

const TIMEOUT: Duration = Duration::from_secs(10);
const USAGE: &str = "usage: run_schedule <address> <schedule file> <hardware configuration file> \
                     [device configuration file]";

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

fn run(arguments: &[String]) -> Result<()> {
    let (address, schedule) = match arguments {
        [address, schedule_path, _] => (
            address,
            TimedSchedule::from_json(&read_file(schedule_path)?)?,
        ),
        [address, schedule_path, _, device_path] => {
            let gates = Schedule::from_json(&read_file(schedule_path)?)?;
            let device = QuantumDevice::from_json_or_yaml(&read_file(device_path)?)?;
            let schedule = compile_to_device(&gates, &device)?;
            for timed in &schedule.operations {
                println!("{:>12.1} ns  {:?}", timed.time * 1e9, timed.operation);
            }
            (address, schedule)
        }
        _ => return Err(Error::new(ErrorKind::InvalidInput, USAGE)),
    };
    let config_path = &arguments[2];
    let config = HardwareConfig::from_json_or_yaml(&read_file(config_path)?)?;

    let compiled = compile(&schedule, &config)?;
    let (name, instructions) = get_only_cluster(compiled.clusters)?;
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

    let mut cluster = Cluster::connect(address, TIMEOUT)?;
    cluster.prepare(&instructions)?;
    cluster.start(&instructions)?;
    cluster.wait_done(&instructions, TIMEOUT)?;
    // A value nothing was acquired for is NaN.
    for (label, result) in cluster.get_results(&instructions)? {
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
    Ok(())
}

fn get_only_cluster(
    clusters: impl IntoIterator<Item = (String, ClusterInstructions)>,
) -> Result<(String, ClusterInstructions)> {
    let mut clusters = clusters.into_iter();
    match (clusters.next(), clusters.next()) {
        (Some(cluster), None) => Ok(cluster),
        _ => Err(Error::new(
            ErrorKind::InvalidInput,
            "this example runs a schedule that uses exactly one cluster",
        )),
    }
}

fn read_file(path: &str) -> Result<String> {
    fs::read_to_string(path)
        .map_err(|error| Error::new(ErrorKind::InvalidInput, format!("{path}: {error}")))
}
