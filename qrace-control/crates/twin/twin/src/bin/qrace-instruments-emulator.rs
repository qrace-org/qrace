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

//! Runs an emulated instrument until it is interrupted, or assembles a Q1 program as one does.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Read};
use std::process::ExitCode;
use std::thread;

use clap::{Parser, Subcommand};
use qrace_twin::emulator::qblox::{
    Cable, Cables, ClusterConfig, ClusterEmulator, DEFAULT_IDN, ModuleType, Port, get_input_count,
    get_max_instruction_count, get_output_count, q1asm,
};
use qrace_twin::emulator::spirack::{self, DEFAULT_FIRMWARE_VERSION, RackConfig};

const DEFAULT_QBLOX_PORT: u16 = 5025;
const DEFAULT_MODULES: [&str; 2] = ["2=qcm", "4=qrm"];
const DEFAULT_SPI_MODULES: [&str; 2] = ["2=s4g", "4=d5a"];
const MAX_SPI_ADDRESS: u8 = 15;
const MAX_FIRMWARE_LENGTH: usize = 64;
/// What clap exits with for arguments it cannot take.
const USAGE_ERROR: u8 = 2;
/// The name of a file that stands for the standard input.
const STANDARD_INPUT: &str = "-";

#[derive(Parser)]
#[command(
    name = "qrace-instruments-emulator",
    version,
    about = "Emulates a Qblox cluster or an SPI rack without a chip, or assembles a Q1 program"
)]
struct Arguments {
    #[command(subcommand)]
    instrument: Instrument,
}

#[derive(Subcommand)]
enum Instrument {
    /// A Qblox cluster, answering SCPI on a local TCP port.
    Qblox {
        /// The local port to listen on; 0 picks a free one.
        #[arg(long, default_value_t = DEFAULT_QBLOX_PORT)]
        port: u16,
        /// Also listen on port 25000 plus its slot for each module, as the driver of
        /// `qblox-instruments` needs.
        #[arg(long)]
        module_ports: bool,
        /// A module as SLOT=TYPE, where TYPE is qcm, qcm-rf, qrm, qrm-rf or qtm. May be repeated.
        #[arg(long = "module", value_name = "SLOT=TYPE", value_parser = parse_module,
              default_values = DEFAULT_MODULES)]
        modules: Vec<(u32, ModuleType)>,
        /// The answer to `*IDN?`.
        #[arg(long, default_value = DEFAULT_IDN)]
        idn: String,
        /// A cable from an output to an input, as SLOT.OUTPUT=SLOT.INPUT[:GAIN[:DELAY]]: the
        /// factor on the amplitude, 1 if left out, and the delay in ns, 0 if left out. On an RF
        /// module the output and the input are counted as its RF connectors. May be repeated.
        #[arg(long = "cable", value_name = "SLOT.OUTPUT=SLOT.INPUT[:GAIN[:DELAY]]",
              value_parser = parse_cable)]
        cables: Vec<Cable>,
    },
    /// A Qblox SPI rack, on a serial port that is a pseudo-terminal or, where there is none,
    /// on a local TCP port.
    Spirack {
        /// Serve on this local TCP port, 0 for a free one, to open as
        /// `socket://127.0.0.1:PORT`. Without it the rack is on a pseudo-terminal on Unix,
        /// and on a free TCP port elsewhere.
        #[arg(long, value_name = "PORT")]
        tcp_port: Option<u16>,
        /// A module as ADDRESS=TYPE, where TYPE is s4g or d5a. May be repeated.
        #[arg(long = "module", value_name = "ADDRESS=TYPE", value_parser = parse_spi_module,
              default_values = DEFAULT_SPI_MODULES)]
        modules: Vec<(u8, spirack::ModuleType)>,
        /// The firmware version the controller answers with.
        #[arg(long, default_value = DEFAULT_FIRMWARE_VERSION, value_parser = parse_firmware)]
        firmware: String,
    },
    /// Assemble a Q1 program as a Qblox cluster does: print the instructions it is assembled
    /// to, or the log of the assembler and fail.
    Q1asm {
        /// The file of the program; `-` for the standard input.
        file: String,
        /// The type of the module it is for: qcm, qcm-rf, qrm, qrm-rf or qtm.
        #[arg(long = "module", value_name = "TYPE", value_parser = parse_module_type,
              default_value = "qcm")]
        module_type: ModuleType,
    },
}

/// Runs what the command line asks for.
fn main() -> ExitCode {
    match Arguments::parse().instrument {
        Instrument::Qblox {
            port,
            module_ports,
            modules,
            idn,
            cables,
        } => {
            let config = ClusterConfig {
                port,
                idn,
                modules: BTreeMap::from_iter(modules),
            };
            if let Err(message) = check_cables(&cables, &config.modules) {
                eprintln!("error: {message}");
                return ExitCode::from(USAGE_ERROR);
            }
            run_cluster(&config, module_ports, cables)
        }
        Instrument::Spirack {
            tcp_port,
            modules,
            firmware,
        } => run_rack(tcp_port, modules, firmware),
        Instrument::Q1asm { file, module_type } => assemble(&file, module_type),
    }
}

/// Prints what a program assembles to, or the log of its errors.
fn assemble(file: &str, module_type: ModuleType) -> ExitCode {
    let source = match read_program(file) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("could not read {file}: {error}");
            return ExitCode::FAILURE;
        }
    };
    match q1asm::assemble(&source, get_max_instruction_count(module_type)) {
        Ok(program) => {
            println!("{}", q1asm::get_listing(&program).join("\n"));
            ExitCode::SUCCESS
        }
        Err(errors) => {
            eprint!("{}", q1asm::get_log(&source, &errors));
            ExitCode::FAILURE
        }
    }
}

/// Reads a program: a byte that is no UTF-8 is read as a character that is no ASCII.
fn read_program(file: &str) -> io::Result<String> {
    let bytes = if file == STANDARD_INPUT {
        let mut bytes = Vec::new();
        io::stdin().read_to_end(&mut bytes)?;
        bytes
    } else {
        fs::read(file)?
    };
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// Serves a cluster until interrupted.
fn run_cluster(config: &ClusterConfig, module_ports: bool, cables: Vec<Cable>) -> ExitCode {
    let port = config.port;
    match ClusterEmulator::start(config) {
        Ok(mut emulator) => {
            if module_ports && let Err(error) = emulator.open_module_ports() {
                eprintln!("could not listen on {error}");
                return ExitCode::FAILURE;
            }
            emulator.set_link(Box::new(Cables(cables)));
            println!(
                "Emulated Qblox cluster listening on {}",
                emulator.get_address()
            );
            serve_until_interrupted()
        }
        Err(error) => {
            eprintln!("could not listen on port {port}: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Serves a rack until interrupted.
fn run_rack(
    tcp_port: Option<u16>,
    modules: Vec<(u8, spirack::ModuleType)>,
    firmware_version: String,
) -> ExitCode {
    if let Some(address) = find_repeated_address(&modules) {
        eprintln!("error: address {address} is given to two modules");
        return ExitCode::from(USAGE_ERROR);
    }
    let config = RackConfig {
        modules: BTreeMap::from_iter(modules),
        firmware_version,
        ..RackConfig::default()
    };
    match tcp_port {
        Some(port) => run_rack_on_socket(&config, port),
        None => run_rack_on_terminal(&config),
    }
}

/// The first address that two modules are given.
fn find_repeated_address(modules: &[(u8, spirack::ModuleType)]) -> Option<u8> {
    let mut addresses = BTreeSet::new();
    for (address, _) in modules {
        if !addresses.insert(*address) {
            return Some(*address);
        }
    }
    None
}

/// Serves a rack on a TCP port until interrupted.
fn run_rack_on_socket(config: &RackConfig, port: u16) -> ExitCode {
    match spirack::TcpRackEmulator::start(config, port) {
        Ok(emulator) => {
            println!("Emulated SPI rack on {}", emulator.get_port());
            serve_until_interrupted()
        }
        Err(error) => {
            eprintln!("could not listen on port {port}: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Serves a rack on a pseudo-terminal until interrupted.
#[cfg(unix)]
fn run_rack_on_terminal(config: &RackConfig) -> ExitCode {
    match spirack::RackEmulator::start(config) {
        Ok(emulator) => {
            println!("Emulated SPI rack on serial port {}", emulator.get_port());
            serve_until_interrupted()
        }
        Err(error) => {
            eprintln!("could not open a pseudo-terminal: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Only Unix has pseudo-terminals.
#[cfg(not(unix))]
fn run_rack_on_terminal(config: &RackConfig) -> ExitCode {
    run_rack_on_socket(config, 0)
}

/// Waits for ever, while the threads of an emulator serve. `!` says it never returns.
fn serve_until_interrupted() -> ! {
    loop {
        thread::park();
    }
}

/// Reads a firmware version from the command line.
fn parse_firmware(text: &str) -> Result<String, String> {
    if text.is_empty() || text.len() > MAX_FIRMWARE_LENGTH || !text.is_ascii() {
        return Err(format!(
            "a firmware version is 1 to {MAX_FIRMWARE_LENGTH} ASCII characters"
        ));
    }
    Ok(text.to_owned())
}

/// Reads SLOT=TYPE.
fn parse_module(text: &str) -> Result<(u32, ModuleType), String> {
    let Some((slot, module_type)) = text.split_once('=') else {
        return Err(format!("'{text}' is not SLOT=TYPE"));
    };
    let Ok(slot) = slot.parse() else {
        return Err(format!("'{slot}' is not a slot number"));
    };
    Ok((slot, parse_module_type(module_type)?))
}

/// Reads SLOT.OUTPUT=SLOT.INPUT[:GAIN[:DELAY]].
fn parse_cable(text: &str) -> Result<Cable, String> {
    let mut parts = text.split(':');
    let ends = parts.next().unwrap_or_default();
    let Some((output, input)) = ends.split_once('=') else {
        return Err(format!(
            "'{text}' is not SLOT.OUTPUT=SLOT.INPUT[:GAIN[:DELAY]]"
        ));
    };
    let gain = match parts.next() {
        Some(gain) => parse_gain(gain)?,
        None => 1.0,
    };
    let delay = match parts.next() {
        Some(delay) => parse_delay(delay)?,
        None => 0,
    };
    if parts.next().is_some() {
        return Err(format!("'{text}' has more than a gain and a delay"));
    }
    Ok(Cable {
        output: parse_port(output)?,
        input: parse_port(input)?,
        gain,
        delay,
    })
}

/// Reads the factor of a cable.
fn parse_gain(text: &str) -> Result<f64, String> {
    match text.parse::<f64>() {
        Ok(gain) if gain.is_finite() => Ok(gain),
        _ => Err(format!("'{text}' is not a gain")),
    }
}

/// Reads the delay of a cable, in ns.
fn parse_delay(text: &str) -> Result<i64, String> {
    match text.parse() {
        Ok(delay) if delay >= 0 => Ok(delay),
        _ => Err(format!("'{text}' is not a delay in whole nanoseconds")),
    }
}

/// Requires each cable to leave an output and reach an input that a module has.
fn check_cables(cables: &[Cable], modules: &BTreeMap<u32, ModuleType>) -> Result<(), String> {
    for cable in cables {
        check_cable_end(cable.output, "output", modules, get_output_count)?;
        check_cable_end(cable.input, "input", modules, get_input_count)?;
    }
    Ok(())
}

/// Requires one end of a cable to be on a module; `get_count` gives how many such ends a module
/// has.
fn check_cable_end(
    port: Port,
    kind: &str,
    modules: &BTreeMap<u32, ModuleType>,
    get_count: fn(ModuleType) -> u32,
) -> Result<(), String> {
    let Some(module_type) = modules.get(&port.slot) else {
        return Err(format!(
            "a cable takes slot {}, which has no module",
            port.slot
        ));
    };
    if port.index >= get_count(*module_type) {
        return Err(format!(
            "a cable takes {kind} {} of slot {}, which its module does not have",
            port.index, port.slot
        ));
    }
    Ok(())
}

/// Reads SLOT.INDEX.
fn parse_port(text: &str) -> Result<Port, String> {
    if let Some((slot, index)) = text.split_once('.')
        && let (Ok(slot), Ok(index)) = (slot.parse(), index.parse())
    {
        return Ok(Port {
            cluster: 0,
            slot,
            index,
        });
    }
    Err(format!("'{text}' is not SLOT.INDEX"))
}

/// Reads the type of a module.
fn parse_module_type(text: &str) -> Result<ModuleType, String> {
    text.parse()
}

/// Reads ADDRESS=TYPE of a module of a rack.
fn parse_spi_module(text: &str) -> Result<(u8, spirack::ModuleType), String> {
    let Some((address, module_type)) = text.split_once('=') else {
        return Err(format!("'{text}' is not ADDRESS=TYPE"));
    };
    let address = match address.parse() {
        Ok(address) if (1..=MAX_SPI_ADDRESS).contains(&address) => address,
        _ => {
            return Err(format!(
                "'{address}' is not an address from 1 to {MAX_SPI_ADDRESS}"
            ));
        }
    };
    let module_type = match module_type.to_ascii_lowercase().as_str() {
        "s4g" => spirack::ModuleType::S4g,
        "d5a" => spirack::ModuleType::D5a,
        other => return Err(format!("'{other}' is not one of s4g, d5a")),
    };
    Ok((address, module_type))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(cable: &str) -> Result<(), String> {
        let modules = BTreeMap::from([(2, ModuleType::Qcm), (4, ModuleType::QrmRf)]);
        check_cables(&[parse_cable(cable)?], &modules)
    }

    #[test]
    fn a_cable_from_an_output_to_an_input_is_taken() {
        assert_eq!(check("2.3=4.0:0.5:13"), Ok(()));
        assert_eq!(check("4.0=4.0"), Ok(()));
    }

    #[test]
    fn a_cable_to_what_a_cluster_does_not_have_is_refused() {
        let refused = [
            "9.0=4.0", "2.0=9.0", "2.4=4.0", "4.1=4.0", "2.0=4.1", "4.0=2.0",
        ];
        for cable in refused {
            assert!(check(cable).is_err(), "{cable}");
        }
    }
}
