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
use std::thread;

use clap::Parser;
use rfqontrol_emulator::qblox::{ClusterConfig, ClusterEmulator, DEFAULT_IDN, ModuleType};
use rfqontrol_twin::{Chip, Twin, Wiring};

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
    /// A module as SLOT=TYPE, where TYPE is qcm, qcm-rf, qrm, qrm-rf or qtm. May be repeated.
    /// The slots of the wiring that are not given are a QRM-RF if a feedline reaches them, and
    /// a QCM-RF if not.
    #[arg(long = "module", value_name = "SLOT=TYPE", value_parser = parse_module)]
    modules: Vec<(u32, ModuleType)>,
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
        modules: get_modules(&wiring, arguments.modules),
    };
    let twin = match Twin::new(chip, wiring, &arguments.cluster, &config) {
        Ok(twin) => twin,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(USAGE_ERROR);
        }
    };
    match ClusterEmulator::start(&config) {
        Ok(emulator) => {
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

/// The modules given, and for each other slot the wiring names the RF module it needs.
fn get_modules(wiring: &Wiring, given: Vec<(u32, ModuleType)>) -> BTreeMap<u32, ModuleType> {
    let mut modules = BTreeMap::new();
    for line in &wiring.feedlines {
        modules.insert(line.source.slot, ModuleType::QrmRf);
        modules.insert(line.sink.slot, ModuleType::QrmRf);
    }
    for drive in wiring.drives.values() {
        modules.entry(drive.slot).or_insert(ModuleType::QcmRf);
    }
    modules.extend(given);
    modules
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
        "qtm" => ModuleType::Qtm,
        other => {
            return Err(format!(
                "'{other}' is not one of qcm, qcm-rf, qrm, qrm-rf, qtm"
            ));
        }
    };
    Ok((slot, module_type))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_slot_of_the_wiring_is_the_rf_module_it_needs_unless_given() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/wiring.toml");
        let wiring = Wiring::read(std::path::Path::new(path)).unwrap();

        let modules = get_modules(&wiring, vec![(6, ModuleType::Qcm)]);
        assert_eq!(
            modules,
            BTreeMap::from([
                (2, ModuleType::QcmRf),
                (4, ModuleType::QrmRf),
                (6, ModuleType::Qcm)
            ])
        );
        let given = get_modules(&wiring, vec![(2, ModuleType::QrmRf)]);
        assert_eq!(given[&2], ModuleType::QrmRf);
    }
}
