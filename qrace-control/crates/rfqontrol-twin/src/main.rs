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

//! Runs an emulated Qblox cluster with a chip behind it, until it is stopped.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::thread;

use clap::Parser;
use rfqontrol_emulator::qblox::{ClusterConfig, ClusterEmulator, DEFAULT_IDN, ModuleType};
use rfqontrol_emulator::spirack::{RackConfig, TcpRackEmulator};
use rfqontrol_twin::{Chip, Dacs, SpiRack, Twin, Wiring};

const DEFAULT_PORT: u16 = 5025;
const DEFAULT_CLUSTER: &str = "cluster";
const USAGE_ERROR: u8 = 2;

#[derive(Parser)]
#[command(version, about)]
struct Arguments {
    /// The chip: its transmons and resonators, in TOML, JSON or YAML.
    #[arg(long)]
    chip: PathBuf,
    /// Which output and input of the cluster reaches which line of the chip.
    #[arg(long)]
    wiring: PathBuf,
    /// The name the wiring gives the cluster.
    #[arg(long, default_value = DEFAULT_CLUSTER)]
    cluster: String,
    /// The local port to listen on; 0 picks a free one.
    #[arg(long, default_value_t = DEFAULT_PORT)]
    port: u16,
    /// Also listen on port 25000 plus its slot for each module, as the driver of
    /// `qblox-instruments` needs.
    #[arg(long)]
    module_ports: bool,
    /// A module as SLOT=TYPE, where TYPE is qcm, qcm-rf, qrm, qrm-rf or qtm. May be repeated.
    /// The slots of the wiring that are not given are a QRM-RF if a feedline reaches them, and
    /// a QCM-RF if not.
    #[arg(long = "module", value_name = "SLOT=TYPE", value_parser = parse_module)]
    modules: Vec<(u32, ModuleType)>,
    /// The local port of an SPI rack the wiring names, as NAME=PORT; 0, a free one, if not
    /// given. May be repeated.
    #[arg(long = "rack", value_name = "NAME=PORT", value_parser = parse_rack)]
    racks: Vec<(String, u16)>,
    /// The answer to `*IDN?`.
    #[arg(long, default_value = DEFAULT_IDN)]
    idn: String,
}

fn main() -> ExitCode {
    let arguments = Arguments::parse();
    let read = Chip::read(&arguments.chip).and_then(|chip| {
        let wiring = Wiring::read(&arguments.wiring)?;
        Ok((chip, wiring))
    });
    let (chip, wiring) = match read {
        Ok(read) => read,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(USAGE_ERROR);
        }
    };
    let config = ClusterConfig {
        port: arguments.port,
        idn: arguments.idn,
        modules: wiring.get_modules(&arguments.modules.into_iter().collect()),
    };
    let mut ports = BTreeMap::new();
    for (name, port) in arguments.racks {
        if ports.insert(name.clone(), port).is_some() {
            eprintln!("error: --rack names {name} twice");
            return ExitCode::from(USAGE_ERROR);
        }
    }
    let checked = wiring
        .check(&chip, &arguments.cluster, &config.modules)
        .and_then(|()| wiring.check_biases(&wiring.get_racks()))
        .map_err(|error| error.to_string())
        .and_then(|()| {
            let racks = wiring.get_racks();
            match ports.keys().find(|name| !racks.contains_key(*name)) {
                Some(name) => Err(format!(
                    "--rack names {name}, which no bias of the wiring is on"
                )),
                None => Ok(()),
            }
        });
    if let Err(message) = checked {
        eprintln!("error: {message}");
        return ExitCode::from(USAGE_ERROR);
    }
    let mut racks = BTreeMap::new();
    let mut emulators = Vec::new();
    for (name, modules) in wiring.get_racks() {
        let port = ports.get(&name).copied().unwrap_or(0);
        let rack_config = RackConfig {
            modules: modules.clone(),
            ..RackConfig::default()
        };
        match TcpRackEmulator::start(&rack_config, port) {
            Ok(emulator) => {
                let emulator = Arc::new(emulator);
                println!(
                    "Emulated SPI rack {name} for the twin on {}",
                    emulator.get_port()
                );
                let dacs: Arc<dyn Dacs> = emulator.clone();
                racks.insert(name, SpiRack { modules, dacs });
                emulators.push(emulator);
            }
            Err(error) => {
                eprintln!("could not listen on port {port} for the SPI rack {name}: {error}");
                return ExitCode::FAILURE;
            }
        }
    }
    let twin = match Twin::new(chip, wiring, &arguments.cluster, &config, racks) {
        Ok(twin) => twin,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(USAGE_ERROR);
        }
    };
    match ClusterEmulator::start(&config) {
        Ok(mut emulator) => {
            if arguments.module_ports
                && let Err(error) = emulator.open_module_ports()
            {
                eprintln!("could not listen on {error}");
                return ExitCode::FAILURE;
            }
            emulator.set_link(Box::new(twin));
            println!(
                "Emulated Qblox cluster with a twin listening on {}",
                emulator.get_address()
            );
            loop {
                thread::park();
            }
        }
        Err(error) => {
            eprintln!("could not listen on port {}: {error}", config.port);
            ExitCode::FAILURE
        }
    }
}

fn parse_rack(text: &str) -> Result<(String, u16), String> {
    let (name, port) = text
        .split_once('=')
        .ok_or_else(|| format!("'{text}' is not NAME=PORT"))?;
    let port = port
        .parse()
        .map_err(|_| format!("'{port}' is not a port number"))?;
    Ok((name.to_owned(), port))
}

fn parse_module(text: &str) -> Result<(u32, ModuleType), String> {
    let (slot, module_type) = text
        .split_once('=')
        .ok_or_else(|| format!("'{text}' is not SLOT=TYPE"))?;
    let slot = slot
        .parse()
        .map_err(|_| format!("'{slot}' is not a slot number"))?;
    Ok((slot, module_type.parse()?))
}
