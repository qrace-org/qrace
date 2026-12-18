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

//! Compiles a timed schedule for a cluster, runs it and prints what each acquisition measured.
//!
//! ```text
//! cargo run -p rfqontrol-emulator -- qblox --module 2=qcm-rf --module 4=qrm-rf
//! cargo run --example run_schedule -- 127.0.0.1:5025 \
//!     crates/rfqontrol/examples/data/schedule.json crates/rfqontrol/examples/data/hardware_config.json
//! ```

use std::env;
use std::fs;
use std::process::ExitCode;
use std::time::Duration;

use rfqontrol::qblox::{Cluster, ClusterInstructions, HardwareConfig, compile};
use rfqontrol::schedule::TimedSchedule;
use rfqontrol::{Error, ErrorKind, Result};

const TIMEOUT: Duration = Duration::from_secs(10);
const USAGE: &str = "usage: run_schedule <address> <schedule file> <hardware configuration file>";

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
    let [address, schedule_path, config_path] = arguments else {
        return Err(Error::new(ErrorKind::InvalidInput, USAGE));
    };
    let schedule = TimedSchedule::from_json(&read_file(schedule_path)?)?;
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
    print_acquisitions(&mut cluster, &instructions)
}

/// Prints the first bin of each acquisition. A bin nothing was acquired into is NaN.
fn print_acquisitions(cluster: &mut Cluster, instructions: &ClusterInstructions) -> Result<()> {
    for (slot, module) in &instructions.modules {
        for (index, sequencer) in &module.sequencers {
            if sequencer.acq_hardware_mapping.is_empty() {
                continue;
            }
            let acquired = cluster.get_acquisitions(*slot, *index)?;
            for mapping in &sequencer.acq_hardware_mapping {
                let bins = acquired
                    .get(&mapping.qblox_acq_index.to_string())
                    .map(|acquisition| &acquisition.acquisition.bins);
                let bin = mapping.qblox_acq_bin as usize;
                let path0 = bins.and_then(|bins| bins.integration.path0.get(bin));
                let path1 = bins.and_then(|bins| bins.integration.path1.get(bin));
                println!(
                    "{}: I = {}, Q = {}",
                    mapping.acq_label,
                    path0.copied().unwrap_or(f64::NAN),
                    path1.copied().unwrap_or(f64::NAN)
                );
            }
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
