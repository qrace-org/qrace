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

//! Sets the flux bias of each qubit on an SPI rack, then runs an OpenQASM 3 program on a
//! cluster and counts what each bit measured.
//!
//! ```text
//! cargo run -p rfqontrol-emulator -- spirack --module 2=s4g
//! cargo run -p rfqontrol-emulator -- qblox --module 2=qcm-rf --module 4=qrm-rf --module 6=qcm
//! cargo run --example run_two_qubits -- 127.0.0.1:5025 /dev/ttys004 2 \
//!     crates/interface/rust/examples/data/two_qubits.qasm \
//!     crates/interface/rust/examples/data/two_qubits_device_config.json \
//!     crates/interface/rust/examples/data/two_qubits_hardware_config.json 1.5e-3 -0.5e-3
//! ```
//!
//! The arguments are the address of the cluster, the serial port of the rack, the address of
//! its S4g module, the three files, and a current in amperes for each DAC of the module from
//! 0 up: the bias of the flux line of each qubit.

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::process::ExitCode;
use std::time::Duration;

use rfqontrol::qblox::{
    AcquisitionResult, AcquisitionValues, Cluster, ClusterInstructions, HardwareConfig,
};
use rfqontrol::schedule::QuantumDevice;
use rfqontrol::spirack::{ModuleType, Ramp, SpiRack};
use rfqontrol::{Error, ErrorKind, Result, compile};

const CLUSTER_TIMEOUT: Duration = Duration::from_secs(10);
const RACK_TIMEOUT: Duration = Duration::from_secs(1);
const SHOTS: u32 = 1024;
/// A flux bias goes to its value at 10 mA a second, in steps of 0.1 mA.
const RAMP: Ramp = Ramp {
    rate: 10e-3,
    max_step: 0.1e-3,
};
const USAGE: &str = "usage: run_two_qubits <cluster address> <rack port> <S4g address> \
                     <program file> <device configuration file> <hardware configuration file> \
                     <current>...";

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

/// Compiles the program, sets the biases, runs the program and prints the counts.
fn run(arguments: &[String]) -> Result<()> {
    // `currents @ ..` takes the arguments left over, as `*currents` does in Python.
    let [
        address,
        port,
        module,
        program,
        device,
        hardware,
        currents @ ..,
    ] = arguments
    else {
        return Err(get_usage_error());
    };
    let module: u8 = module.parse().map_err(|_| get_usage_error())?;
    let currents = parse_currents(currents)?;
    let program = read_file(program)?;
    let device = QuantumDevice::from_json_or_yaml(&read_file(device)?)?;
    let hardware = HardwareConfig::from_json_or_yaml(&read_file(hardware)?)?;

    // Compile first: a program that cannot run changes no bias.
    let compiled = compile(&program, SHOTS, &device, &hardware)?;
    let (name, instructions) = get_only_cluster(compiled.clusters)?;

    // Reach the cluster next: one that is not there changes no bias either.
    let mut cluster = Cluster::connect(address, CLUSTER_TIMEOUT)?;
    set_biases(port, module, &currents)?;

    println!("{SHOTS} shots on {name}");
    cluster.prepare(&instructions)?;
    cluster.start(&instructions)?;
    cluster.wait_done(&instructions, CLUSTER_TIMEOUT)?;
    print_bit_counts(cluster.get_results(&instructions)?);
    Ok(())
}

/// The current of each DAC, from 0 up: one at least, and no more than an S4g has DACs.
fn parse_currents(arguments: &[String]) -> Result<Vec<f64>> {
    let currents: Vec<f64> = arguments
        .iter()
        .map(|argument| argument.parse().map_err(|_| get_usage_error()))
        .collect::<Result<_>>()?;
    let dac_count = usize::from(ModuleType::S4g.get_dac_count());
    if currents.is_empty() || currents.len() > dac_count {
        return Err(get_usage_error());
    }
    Ok(currents)
}

/// The one cluster that was compiled for, refusing none or several.
fn get_only_cluster(
    clusters: BTreeMap<String, ClusterInstructions>,
) -> Result<(String, ClusterInstructions)> {
    let mut clusters = clusters.into_iter();
    let (Some(cluster), None) = (clusters.next(), clusters.next()) else {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            "this example runs a program that uses exactly one cluster",
        ));
    };
    Ok(cluster)
}

/// Ramps each DAC of an S4g to its current and prints what it reads back.
fn set_biases(port: &str, module: u8, currents: &[f64]) -> Result<()> {
    let mut rack = SpiRack::connect(port, RACK_TIMEOUT)?;
    rack.add_spi_module(module, ModuleType::S4g)?;
    ramp_to_currents(&mut rack, module, currents)?;
    print_biases(&mut rack, module, currents.len())
}

/// Ramps the DACs, from 0 up, to their currents. If one cannot be set, those before it are
/// ramped back to what they were.
fn ramp_to_currents(rack: &mut SpiRack, module: u8, currents: &[f64]) -> Result<()> {
    let mut previous = Vec::new();
    // `0..` counts up without end; `zip` stops with the currents, as Python's `enumerate` does.
    for (dac, current) in (0..).zip(currents) {
        rack.set_ramp(module, dac, Some(RAMP))?;
        previous.push(rack.get_current(module, dac)?);
        if let Err(error) = rack.set_current(module, dac, *current) {
            for (dac, current) in (0..).zip(&previous) {
                rack.set_current(module, dac, *current)?;
            }
            return Err(error);
        }
    }
    Ok(())
}

/// Prints the current that each of the first `dac_count` DACs outputs.
fn print_biases(rack: &mut SpiRack, module: u8, dac_count: usize) -> Result<()> {
    for dac in (0..).take(dac_count) {
        let bias = rack.get_current(module, dac)?;
        println!("flux bias {dac}: {bias} A");
    }
    Ok(())
}

/// The text of a file, with its path in the error if it cannot be read.
fn read_file(path: &str) -> Result<String> {
    fs::read_to_string(path).map_err(|error| {
        Error::new(
            ErrorKind::InvalidInput,
            format!("'{path}' cannot be read: {error}"),
        )
    })
}

/// Prints how often each bit was measured as 0 and as 1.
fn print_bit_counts(results: BTreeMap<String, AcquisitionResult>) {
    for (label, result) in results {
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
}

/// The error of arguments that are not those of the usage line.
fn get_usage_error() -> Error {
    Error::new(ErrorKind::InvalidInput, USAGE)
}
