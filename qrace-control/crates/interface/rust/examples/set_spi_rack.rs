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

//! Sets a current or a voltage on an SPI rack and reads it back.
//!
//! ```text
//! cargo run -p qrace-twin --bin qrace-instruments-emulator -- spirack --module 2=s4g --module 4=d5a
//! cargo run --example set_spi_rack -- /dev/ttys004 2 S4g 0 1.5e-3
//! ```
//!
//! The arguments are the serial port, the address of the module, its type, the DAC and the
//! value: amperes for an S4g, volts for a D5a.

use std::env;
use std::process::ExitCode;
use std::time::Duration;

use qrace_control::spirack::{ModuleType, SpiRack};
use qrace_control::{Error, ErrorKind, Result};

const TIMEOUT: Duration = Duration::from_secs(1);
const USAGE: &str = "usage: set_spi_rack <port> <module address> <S4g or D5a> <dac> <value>";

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

/// Sets the DAC that the arguments name and prints what it reads back.
fn run(arguments: &[String]) -> Result<()> {
    let usage = || Error::new(ErrorKind::InvalidInput, USAGE);
    let [port, module, module_type, dac, value] = arguments else {
        return Err(usage());
    };
    let module: u8 = module.parse().map_err(|_| usage())?;
    let module_type = ModuleType::from_name(module_type)?;
    let dac: u8 = dac.parse().map_err(|_| usage())?;
    let value: f64 = value.parse().map_err(|_| usage())?;

    let mut rack = SpiRack::connect(port, TIMEOUT)?;
    println!(
        "firmware {}, {} °C",
        rack.get_firmware_version()?,
        rack.get_temperature()?
    );
    rack.add_spi_module(module, module_type)?;
    let unit = module_type.get_unit();
    let span = rack.get_span(module, dac)?;
    println!(
        "span {}, in steps of {} {unit}",
        span.get_name(),
        span.get_stepsize()
    );
    let (before, after) = set_output(&mut rack, module_type, module, dac, value)?;
    println!("dac {dac} of module {module}: {before} {unit} -> {after} {unit}");
    Ok(())
}

/// Sets what a DAC outputs, a current or a voltage by its module's type, and returns what it
/// output before and what it outputs now.
fn set_output(
    rack: &mut SpiRack,
    module_type: ModuleType,
    module: u8,
    dac: u8,
    value: f64,
) -> Result<(f64, f64)> {
    match module_type {
        ModuleType::S4g => {
            let before = rack.get_current(module, dac)?;
            rack.set_current(module, dac, value)?;
            Ok((before, rack.get_current(module, dac)?))
        }
        ModuleType::D5a => {
            let before = rack.get_voltage(module, dac)?;
            rack.set_voltage(module, dac, value)?;
            Ok((before, rack.get_voltage(module, dac)?))
        }
    }
}
