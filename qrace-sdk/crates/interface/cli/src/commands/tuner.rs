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

//! `qrace tuner`: calibrates a chip node by node, and prints what each finds.

use std::collections::BTreeMap;
use std::io::{self, Write};
use std::path::Path;
use std::process;
use std::sync::atomic::{AtomicBool, Ordering};

use qrace::control::qblox::{HardwareConfig, InstrumentDescription};
use qrace::tuner::nodes::Graph;
use qrace::tuner::{
    DeviceConfig, DeviceState, ErrorKind, Fits, NodeConfig, Progress, Session, SessionConfig,
    Status, Stopper, read_spi_config,
};
use qrace::twin::{Emulators, Options, Twin};

use crate::arguments::TunerArguments;

/// The files of a chip's folder.
const DEVICE_FILE: &str = "device_config.toml";
const NODE_FILE: &str = "node_config.toml";
const HARDWARE_FILE: &str = "hardware.json";
const SPI_FILE: &str = "spi_config.toml";
const CHIP_FILE: &str = "chip.toml";
const WIRING_FILE: &str = "wiring.toml";

/// The fields of a coupler in the device configuration that name its qubits.
const COUPLER_ROLES: [&str; 2] = ["control_qubit", "target_qubit"];

/// What a session keeps in its output folder, and goes on from.
const RESULTS_FILE: &str = "results.json";

/// The status of a program that Ctrl+C ended, as shells have it.
const INTERRUPTED: i32 = 130;

/// Calibrates a chip for a node, and prints each node as it starts and what it found as it ends.
///
/// Ctrl+C stops it before its next node, or a coupler's node before its next current. What the nodes before found
/// is kept. Ctrl+C once more ends the program at once, and leaves a coupler at the current it is at.
///
/// # Errors
///
/// A file of the chip cannot be used, an instrument fails, it is stopped, or a qubit or a coupler is not calibrated
/// for the node in the end.
pub(crate) fn calibrate(arguments: &TunerArguments) -> Result<String, String> {
    let mut config = read_config(arguments)?;
    // A twin runs for as long as this has it.
    let _twin = if arguments.twin {
        Some(start_twin(&arguments.chip, &mut config)?)
    } else {
        None
    };
    let elements = get_elements(&arguments.node, &config)?;
    let mut session = Session::open(config).map_err(|error| error.to_string())?;
    stop_on_interrupt(session.get_stopper())?;
    let output = arguments.output.display();
    match session.tune_with(&arguments.node, print_progress) {
        Ok(_) => {}
        Err(error) if error.kind == ErrorKind::Stopped => {
            return Err(format!("stopped. Go on from {output} with --resume"));
        }
        Err(error) => return Err(error.to_string()),
    }
    check_is_calibrated(session.get_state(), &elements, &arguments.node)?;
    Ok(format!("The results are in {output}\n"))
}

/// Reads what a session needs from the chip's folder and the arguments.
fn read_config(arguments: &TunerArguments) -> Result<SessionConfig, String> {
    let chip = &arguments.chip;
    let device = DeviceConfig::read(&chip.join(DEVICE_FILE)).map_err(|error| error.to_string())?;
    let nodes = NodeConfig::read(&chip.join(NODE_FILE)).map_err(|error| error.to_string())?;
    let hardware_file = chip.join(HARDWARE_FILE);
    let hardware = HardwareConfig::from_json(&read_file(&hardware_file)?)
        .map_err(|error| format!("{}: {error}", hardware_file.display()))?;
    let spi = if arguments.couplers.is_empty() {
        None
    } else {
        Some(read_spi_config(&chip.join(SPI_FILE)).map_err(|error| error.to_string())?)
    };
    let qubits = get_qubits(arguments, &device);
    let clusters = (arguments.clusters.iter())
        .map(|cluster| (cluster.name.clone(), cluster.address.clone()))
        .collect();
    Ok(SessionConfig {
        qubits,
        couplers: arguments.couplers.clone(),
        spi,
        spi_port: arguments.spi_port.clone(),
        device,
        nodes,
        hardware,
        clusters,
        start: read_earlier_results(arguments)?,
        output: Some(arguments.output.clone()),
        timeout: SessionConfig::DEFAULT_TIMEOUT,
        depends_on: BTreeMap::new(),
        limits: None,
    })
}

/// The qubits to calibrate: those given and those of the couplers given, or all of the chip.
fn get_qubits(arguments: &TunerArguments, device: &DeviceConfig) -> Vec<String> {
    if arguments.qubits.is_empty() {
        return device.qubits.keys().cloned().collect();
    }
    let mut qubits = arguments.qubits.clone();
    for coupler in &arguments.couplers {
        // A coupler that the chip does not have is refused by the session.
        let Some(record) = device.couplers.get(coupler) else {
            continue;
        };
        for role in COUPLER_ROLES {
            let qubit = record.get(role).and_then(|name| name.as_str());
            if let Some(qubit) = qubit
                && !qubits.iter().any(|other| other == qubit)
            {
                qubits.push(qubit.to_owned());
            }
        }
    }
    qubits
}

/// Reads the results to go on from, and refuses to write over results that are not gone on from.
fn read_earlier_results(arguments: &TunerArguments) -> Result<Option<DeviceState>, String> {
    let results = arguments.output.join(RESULTS_FILE);
    if !arguments.resume && !results.exists() {
        return Ok(None);
    }
    let state = DeviceState::read(&results).map_err(|error| error.to_string())?;
    if arguments.resume {
        return Ok(Some(state));
    }
    if has_calibrated(&state) {
        return Err(format!(
            "{} has results already. Go on from them with --resume, or give another folder with --output",
            arguments.output.display()
        ));
    }
    Ok(None)
}

/// Whether anything is calibrated in a state: a session writes its state as it opens, before it finds anything.
fn has_calibrated(state: &DeviceState) -> bool {
    (state.cs.values()).any(|nodes| nodes.values().any(|status| *status == Status::Calibrated))
}

/// Starts a twin of the chip, and has the session use it as its instruments.
fn start_twin(chip: &Path, config: &mut SessionConfig) -> Result<Emulators, String> {
    let options = Options {
        cluster: get_cluster_name(&config.hardware)?,
        ..Options::default()
    };
    let chip_text = read_file(&chip.join(CHIP_FILE))?;
    let wiring_text = read_file(&chip.join(WIRING_FILE))?;
    let twin = Twin::start_from_text(&chip_text, &wiring_text, &options)
        .map_err(|error| format!("{}: {error}", chip.display()))?;
    let (address, racks) = twin.get_addresses();
    config.clusters = twin.get_other_addresses();
    config.clusters.insert(options.cluster, address);
    if config.spi.is_some() {
        config.spi_port = racks.into_values().next();
    }
    Ok(twin)
}

/// The name of the first cluster of a hardware configuration.
fn get_cluster_name(hardware: &HardwareConfig) -> Result<String, String> {
    for (name, instrument) in &hardware.hardware_description {
        if matches!(instrument, InstrumentDescription::Cluster(_)) {
            return Ok(name.clone());
        }
    }
    Err(format!("{HARDWARE_FILE} has no cluster"))
}

/// The qubits that a node calibrates, or the couplers if it is a node of couplers.
fn get_elements(node: &str, config: &SessionConfig) -> Result<Vec<String>, String> {
    let graph = Graph::default();
    let node = graph.get_node(node).map_err(|error| error.to_string())?;
    if !node.element.is_coupler() {
        return Ok(config.qubits.clone());
    }
    if config.couplers.is_empty() {
        return Err(format!(
            "{} is of a coupler: name one with --coupler",
            node.name
        ));
    }
    Ok(config.couplers.clone())
}

/// Has Ctrl+C stop the calibration before its next node, and the program if it comes again.
fn stop_on_interrupt(stopper: Stopper) -> Result<(), String> {
    let is_stopping = AtomicBool::new(false);
    ctrlc::set_handler(move || {
        if is_stopping.swap(true, Ordering::Relaxed) {
            process::exit(INTERRUPTED);
        }
        eprintln!(
            "Stopping. Ctrl+C again ends at once, and leaves the couplers at the currents they are at."
        );
        stopper.stop();
    })
    .map_err(|error| format!("Ctrl+C cannot be listened for: {error}"))
}

/// Prints a node as it starts, and what it found as it ends.
fn print_progress(progress: Progress<'_>) {
    match progress {
        Progress::Started { node, elements } => {
            print_line(&format!("{node}: {}", elements.join(", ")));
        }
        Progress::Finished { run, .. } => {
            for (element, fits) in &run.fits {
                let found = match fits {
                    Ok(fits) => describe_fits(fits),
                    Err(error) => format!("not calibrated, {error}"),
                };
                print_line(&format!("  {element}: {found}"));
            }
        }
    }
}

/// Prints a line, unless what reads the output has stopped reading, which does not end a calibration.
fn print_line(text: &str) {
    let _ = writeln!(io::stdout(), "{text}");
}

/// The values a node found, as `frequency = 4.8e9, t1 = 5.2e-5`, in SI units.
fn describe_fits(fits: &Fits) -> String {
    let mut found = Vec::with_capacity(fits.len());
    for (name, fit) in fits {
        found.push(format!("{name} = {:.6e}", fit.value));
    }
    found.join(", ")
}

/// Refuses the results if an element is not calibrated for the node, and names each.
fn check_is_calibrated(state: &DeviceState, elements: &[String], node: &str) -> Result<(), String> {
    let mut missing = Vec::new();
    for element in elements {
        let status = (state.cs.get(element)).and_then(|statuses| statuses.get(node));
        if status != Some(&Status::Calibrated) {
            missing.push(element.as_str());
        }
    }
    if missing.is_empty() {
        return Ok(());
    }
    Err(format!("not calibrated for {node}: {}", missing.join(", ")))
}

/// Reads a file of the chip's folder.
fn read_file(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path)
        .map_err(|error| format!("{} cannot be read: {error}", path.display()))
}
