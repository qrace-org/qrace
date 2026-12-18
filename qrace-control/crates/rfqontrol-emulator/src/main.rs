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

//! Runs an emulated instrument until it is interrupted.

use std::collections::BTreeMap;
use std::process::ExitCode;
use std::thread;

use clap::{Parser, Subcommand};
use rfqontrol_emulator::qblox::{ClusterConfig, ClusterEmulator, ModuleType, DEFAULT_IDN};

const DEFAULT_QBLOX_PORT: u16 = 5025;
const DEFAULT_MODULES: [&str; 2] = ["2=qcm", "4=qrm"];

#[derive(Parser)]
#[command(version, about)]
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
        /// A module as SLOT=TYPE, where TYPE is qcm, qcm-rf, qrm or qrm-rf. May be repeated.
        #[arg(long = "module", value_name = "SLOT=TYPE", value_parser = parse_module,
              default_values = DEFAULT_MODULES)]
        modules: Vec<(u32, ModuleType)>,
        /// The answer to `*IDN?`.
        #[arg(long, default_value = DEFAULT_IDN)]
        idn: String,
    },
}

fn main() -> ExitCode {
    let Instrument::Qblox { port, modules, idn } = Arguments::parse().instrument;
    let config = ClusterConfig {
        port,
        idn,
        modules: BTreeMap::from_iter(modules),
    };
    match ClusterEmulator::start(&config) {
        Ok(emulator) => {
            println!(
                "Emulated Qblox cluster listening on {}",
                emulator.get_address()
            );
            loop {
                thread::park();
            }
        }
        Err(error) => {
            eprintln!("could not listen on port {port}: {error}");
            ExitCode::FAILURE
        }
    }
}

fn parse_module(text: &str) -> Result<(u32, ModuleType), String> {
    let (slot, module_type) = text
        .split_once('=')
        .ok_or_else(|| format!("'{text}' is not SLOT=TYPE"))?;
    let slot = slot
        .parse()
        .map_err(|_| format!("'{slot}' is not a slot number"))?;
    let module_type = match module_type.to_ascii_lowercase().as_str() {
        "qcm" => ModuleType::Qcm,
        "qcm-rf" => ModuleType::QcmRf,
        "qrm" => ModuleType::Qrm,
        "qrm-rf" => ModuleType::QrmRf,
        other => return Err(format!("'{other}' is not one of qcm, qcm-rf, qrm, qrm-rf")),
    };
    Ok((slot, module_type))
}
