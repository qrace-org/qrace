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

//! Compiles an OpenQASM 3 program for a cluster, runs it and counts what each bit measured.
//!
//! ```text
//! cargo run -p rfqontrol-emulator -- qblox --module 2=qcm-rf --module 4=qrm-rf
//! cargo run --example run_program -- 127.0.0.1:5025 \
//!     crates/interface/rust/examples/data/program.qasm crates/interface/rust/examples/data/device_config.yaml \
//!     crates/interface/rust/examples/data/hardware_config.json 1024
//! ```
//!
//! The last argument is how many times the program is run; 1024 if left out.

use std::env;
use std::fs;
use std::process::ExitCode;
use std::time::Duration;

use rfqontrol::qblox::{AcquisitionValues, Cluster, HardwareConfig};
use rfqontrol::schedule::QuantumDevice;
use rfqontrol::{Error, ErrorKind, Result, compile};

const TIMEOUT: Duration = Duration::from_secs(10);
const DEFAULT_SHOTS: u32 = 1024;
const USAGE: &str = "usage: run_program <address> <program file> <device configuration file> \
                     <hardware configuration file> [shots]";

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
    let invalid = |message: &str| Error::new(ErrorKind::InvalidInput, message);
    let (paths, shots) = match arguments {
        [_, _, _, _] => (arguments, DEFAULT_SHOTS),
        [paths @ .., shots] if paths.len() == 4 => {
            let shots = shots.parse().map_err(|_| invalid(USAGE))?;
            (paths, shots)
        }
        _ => return Err(invalid(USAGE)),
    };
    let address = &paths[0];
    let program = read_file(&paths[1])?;
    let device = QuantumDevice::from_json_or_yaml(&read_file(&paths[2])?)?;
    let hardware = HardwareConfig::from_json_or_yaml(&read_file(&paths[3])?)?;

    let compiled = compile(&program, shots, &device, &hardware)?;
    let mut clusters = compiled.clusters.into_iter();
    let (Some((name, instructions)), None) = (clusters.next(), clusters.next()) else {
        return Err(invalid(
            "this example runs a program that uses exactly one cluster",
        ));
    };
    println!("{shots} shots on {name}");

    let mut cluster = Cluster::connect(address, TIMEOUT)?;
    cluster.prepare(&instructions)?;
    cluster.start(&instructions)?;
    cluster.wait_done(&instructions, TIMEOUT)?;
    for (label, result) in cluster.get_results(&instructions)? {
        // A bit is 0 or 1 in each shot; a shot nothing was acquired in is NaN.
        let AcquisitionValues::Thresholded(values) = result.values else {
            println!("{label}: not a bit");
            continue;
        };
        let count = |bit: f64| values.iter().filter(|value| **value == bit).count();
        let (zeros, ones) = (count(0.0), count(1.0));
        let missing = values.len() - zeros - ones;
        println!("{label}: {zeros} zeros, {ones} ones, {missing} not measured");
    }
    Ok(())
}

fn read_file(path: &str) -> Result<String> {
    fs::read_to_string(path)
        .map_err(|error| Error::new(ErrorKind::InvalidInput, format!("{path}: {error}")))
}
