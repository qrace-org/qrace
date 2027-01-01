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

//! Runs the digital twin, its Qblox clusters, SPI racks, wiring and chip, until it is stopped.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::thread;

use clap::Parser;
use qrace_twin::emulator::qblox::{ClusterConfig, ClusterEmulator, DEFAULT_IDN, ModuleType};
use qrace_twin::emulator::spirack::{RackConfig, TcpRackEmulator};
use qrace_twin::{Chip, Dacs, SpiRack, Twin, Wiring};

const DEFAULT_PORT: u16 = 5025;
const DEFAULT_CLUSTER: &str = "cluster";
const USAGE_ERROR: u8 = 2;

/// The configs of the twin's clusters by their names, the first cluster's first.
type ClusterConfigs = Vec<(String, ClusterConfig)>;

/// What a running twin holds: its instruments listen until these are dropped.
struct Running {
    _racks: Vec<Arc<TcpRackEmulator>>,
    _clusters: Vec<ClusterEmulator>,
}

/// Why the twin was not started.
enum Failure {
    /// The chip, the wiring or an argument is refused.
    Usage(String),
    /// An instrument could not listen.
    Listen(String),
}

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
    /// Another cluster the wiring names, as NAME=PORT; 0 picks a free port. May be repeated.
    #[arg(long = "other-cluster", value_name = "NAME=PORT", value_parser = parse_named_port)]
    other_clusters: Vec<(String, u16)>,
    /// The local port to listen on; 0 picks a free one.
    #[arg(long, default_value_t = DEFAULT_PORT)]
    port: u16,
    /// Also listen on port 25000 plus its slot for each module, as the driver of
    /// `qblox-instruments` needs.
    #[arg(long)]
    module_ports: bool,
    /// A module as SLOT=TYPE, or NAME:SLOT=TYPE of another cluster, where TYPE is qcm, qcm-rf,
    /// qrm, qrm-rf or qtm. May be repeated. The slots of the wiring that are not given are a QRM-RF if a feedline reaches them, and
    /// a QCM-RF if not.
    #[arg(long = "module", value_name = "[NAME:]SLOT=TYPE", value_parser = parse_module)]
    modules: Vec<(Option<String>, u32, ModuleType)>,
    /// The local port of an SPI rack the wiring names, as NAME=PORT; 0, a free one, if not
    /// given. May be repeated.
    #[arg(long = "rack", value_name = "NAME=PORT", value_parser = parse_named_port)]
    racks: Vec<(String, u16)>,
    /// The answer to `*IDN?`.
    #[arg(long, default_value = DEFAULT_IDN)]
    idn: String,
}

fn main() -> ExitCode {
    let arguments = Arguments::parse();
    match start(&arguments) {
        // The instruments serve from threads of their own, while `_running` keeps them.
        Ok(_running) => loop {
            thread::park();
        },
        Err(Failure::Usage(message)) => {
            eprintln!("error: {message}");
            ExitCode::from(USAGE_ERROR)
        }
        Err(Failure::Listen(message)) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

/// Reads the chip and the wiring, checks them against the arguments, and starts the
/// instruments, printing where each listens.
fn start(arguments: &Arguments) -> Result<Running, Failure> {
    let (chip, wiring) = read_files(arguments)?;
    let configs = get_cluster_configs(arguments, &wiring)?;
    let ports = get_rack_ports(&arguments.racks)?;
    check_twin(&chip, &wiring, &configs, &ports)?;
    let (racks, rack_emulators) = start_racks(&wiring, &ports)?;
    let clusters = start_clusters(chip, wiring, &configs, racks, arguments.module_ports)?;
    Ok(Running {
        _racks: rack_emulators,
        _clusters: clusters,
    })
}

/// The chip and the wiring of the files the arguments name.
fn read_files(arguments: &Arguments) -> Result<(Chip, Wiring), Failure> {
    let chip = Chip::read(&arguments.chip).map_err(refuse)?;
    let wiring = Wiring::read(&arguments.wiring).map_err(refuse)?;
    Ok((chip, wiring))
}

/// The config of each cluster the arguments name, with the modules given and those the wiring
/// needs besides.
fn get_cluster_configs(arguments: &Arguments, wiring: &Wiring) -> Result<ClusterConfigs, Failure> {
    let mut others = BTreeMap::new();
    for (name, port) in &arguments.other_clusters {
        if *name == arguments.cluster || others.insert(name, port).is_some() {
            return Err(Failure::Usage(format!("two clusters are named {name}")));
        }
    }
    let first = (&arguments.cluster, &arguments.port);
    let mut configs = Vec::new();
    for (name, port) in std::iter::once(first).chain(others) {
        let is_first = *name == arguments.cluster;
        let mut given = BTreeMap::new();
        for (of, slot, module) in &arguments.modules {
            // A module of no named cluster is the first one's.
            let is_of_this = match of {
                Some(of) => of == name,
                None => is_first,
            };
            if is_of_this {
                given.insert(*slot, *module);
            }
        }
        let config = ClusterConfig {
            port: *port,
            idn: arguments.idn.clone(),
            modules: wiring.get_modules(name, &given),
        };
        configs.push((name.clone(), config));
    }
    check_module_clusters(&arguments.modules, &configs)?;
    Ok(configs)
}

/// Requires each cluster a `--module` names to be one of the twin's.
fn check_module_clusters(
    modules: &[(Option<String>, u32, ModuleType)],
    configs: &ClusterConfigs,
) -> Result<(), Failure> {
    for (of, ..) in modules {
        let Some(of) = of else {
            continue;
        };
        if !configs.iter().any(|(name, _)| name == of) {
            return Err(Failure::Usage(format!(
                "--module names {of}, which is no cluster of the twin"
            )));
        }
    }
    Ok(())
}

/// The port given for each SPI rack.
fn get_rack_ports(racks: &[(String, u16)]) -> Result<BTreeMap<String, u16>, Failure> {
    let mut ports = BTreeMap::new();
    for (name, port) in racks {
        if ports.insert(name.clone(), *port).is_some() {
            return Err(Failure::Usage(format!("--rack names {name} twice")));
        }
    }
    Ok(ports)
}

/// Requires the wiring to fit the chip and the clusters, and each `--rack` to be a rack of its.
fn check_twin(
    chip: &Chip,
    wiring: &Wiring,
    configs: &ClusterConfigs,
    ports: &BTreeMap<String, u16>,
) -> Result<(), Failure> {
    let modules = configs
        .iter()
        .map(|(name, config)| (name.as_str(), &config.modules))
        .collect();
    wiring.check_clusters(chip, &modules).map_err(refuse)?;
    let racks = wiring.get_racks();
    wiring.check_biases(&racks).map_err(refuse)?;
    if let Some(name) = ports.keys().find(|name| !racks.contains_key(*name)) {
        return Err(Failure::Usage(format!(
            "--rack names {name}, which no bias of the wiring is on"
        )));
    }
    Ok(())
}

/// What the twin reads each SPI rack by, and the emulators.
type StartedRacks = (BTreeMap<String, SpiRack>, Vec<Arc<TcpRackEmulator>>);

/// Starts an emulated SPI rack for each rack of the wiring, on its port or a free one.
fn start_racks(wiring: &Wiring, ports: &BTreeMap<String, u16>) -> Result<StartedRacks, Failure> {
    let mut racks = BTreeMap::new();
    let mut emulators = Vec::new();
    for (name, modules) in wiring.get_racks() {
        let port = ports.get(&name).copied().unwrap_or(0);
        let rack_config = RackConfig {
            modules: modules.clone(),
            ..RackConfig::default()
        };
        let started = TcpRackEmulator::start(&rack_config, port);
        let emulator = started.map_err(|error| {
            Failure::Listen(format!(
                "could not listen on port {port} for the SPI rack {name}: {error}"
            ))
        })?;
        // `Arc`: the twin reads the currents of the emulator that stays running here.
        let emulator = Arc::new(emulator);
        println!(
            "Emulated SPI rack {name} for the twin on {}",
            emulator.get_port()
        );
        let dacs: Arc<dyn Dacs> = emulator.clone();
        racks.insert(name, SpiRack { modules, dacs });
        emulators.push(emulator);
    }
    Ok((racks, emulators))
}

/// Starts the emulated clusters with the twin behind them.
fn start_clusters(
    chip: Chip,
    wiring: Wiring,
    configs: &ClusterConfigs,
    racks: BTreeMap<String, SpiRack>,
    has_module_ports: bool,
) -> Result<Vec<ClusterEmulator>, Failure> {
    let synq = get_synq_indices(&wiring, configs);
    let named: Vec<(&str, &ClusterConfig)> = configs
        .iter()
        .map(|(name, config)| (name.as_str(), config))
        .collect();
    let twin = Twin::new_with_clusters(chip, wiring, &named, racks).map_err(refuse)?;
    let cluster_configs: Vec<ClusterConfig> =
        configs.iter().map(|(_, config)| config.clone()).collect();
    let mut emulators = ClusterEmulator::start_together(&cluster_configs, &synq)
        .map_err(|error| Failure::Listen(format!("could not listen: {error}")))?;
    if has_module_ports {
        emulators[0]
            .open_module_ports()
            .map_err(|error| Failure::Listen(format!("could not listen on {error}")))?;
    }
    // `Box`: the cluster owns the twin from here on, as any kind of link.
    emulators[0].set_link(Box::new(twin));
    print_addresses(configs, &emulators);
    Ok(emulators)
}

/// The indices, among the clusters, of those the wiring's `synq` names.
fn get_synq_indices(wiring: &Wiring, configs: &ClusterConfigs) -> Vec<usize> {
    let mut indices = Vec::new();
    for joined in &wiring.synq {
        if let Some(index) = configs.iter().position(|(name, _)| name == joined) {
            indices.push(index);
        }
    }
    indices
}

/// Prints where each emulated cluster listens.
fn print_addresses(configs: &ClusterConfigs, emulators: &[ClusterEmulator]) {
    println!(
        "Emulated Qblox cluster with a twin listening on {}",
        emulators[0].get_address()
    );
    for ((name, _), emulator) in configs.iter().zip(emulators).skip(1) {
        println!(
            "Emulated Qblox cluster {name} of the twin listening on {}",
            emulator.get_address()
        );
    }
}

/// The failure of arguments or files that the twin refuses.
fn refuse(error: qrace_twin::Error) -> Failure {
    Failure::Usage(error.to_string())
}

/// A `--rack` argument, `NAME=PORT`, as the name and the port.
fn parse_named_port(text: &str) -> Result<(String, u16), String> {
    let (name, port) = text
        .split_once('=')
        .ok_or_else(|| format!("'{text}' is not NAME=PORT"))?;
    let port = port
        .parse()
        .map_err(|_| format!("'{port}' is not a port number"))?;
    Ok((name.to_owned(), port))
}

fn parse_module(text: &str) -> Result<(Option<String>, u32, ModuleType), String> {
    let (cluster, text) = match text.split_once(':') {
        Some((cluster, rest)) => (Some(cluster.to_owned()), rest),
        None => (None, text),
    };
    let (slot, module_type) = text
        .split_once('=')
        .ok_or_else(|| format!("'{text}' is not SLOT=TYPE"))?;
    let slot = slot
        .parse()
        .map_err(|_| format!("'{slot}' is not a slot number"))?;
    Ok((cluster, slot, module_type.parse()?))
}
