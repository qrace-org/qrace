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

//! A chip driven from one cluster and read from another.

mod pair;

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use num_complex::Complex64;
use qrace_control::qblox::{
    AcquisitionValues, Cluster, CompiledInstructions, HardwareConfig, ModuleParameter,
};
use qrace_control::schedule::QuantumDevice;
use qrace_twin::emulator::qblox::{ClusterConfig, DEFAULT_IDN, ModuleType};
use qrace_twin::{Chip, Emulators, Twin, Wiring};

use pair::{DATA, RUN_TIMEOUT, TIMEOUT, get_program, get_wiring, run, start};

const SHOTS: u32 = 100;
const READOUT: f64 = 6.4995e9;
const PI_PULSE: &str = "play(q0_01, constant(0.5, 40ns));";

/// The wiring of the pair with its drive and flux lines on the cluster `drive`, and its
/// feedline on the cluster `readout`.
fn get_split_wiring(synq: &[&str]) -> Wiring {
    let mut wiring = get_wiring();
    for drive in wiring.drives.values_mut() {
        drive.component = "drive".to_owned();
    }
    for line in wiring.fluxes.values_mut() {
        line.port.component = "drive".to_owned();
    }
    for line in &mut wiring.feedlines {
        line.source.component = "readout".to_owned();
        line.sink.component = "readout".to_owned();
    }
    wiring.synq = synq.iter().map(|name| (*name).to_owned()).collect();
    wiring
}

fn start_split(synq: &[&str]) -> Emulators {
    let chip = Chip::read(&Path::new(DATA).join("pair_chip.toml")).unwrap();
    let config = |modules: &[(u32, ModuleType)]| ClusterConfig {
        port: 0,
        idn: DEFAULT_IDN.to_owned(),
        modules: modules.iter().copied().collect(),
    };
    let drive = config(&[(2, ModuleType::QcmRf), (6, ModuleType::Qcm)]);
    let readout = config(&[(4, ModuleType::QrmRf)]);
    let clusters = [("drive", &drive), ("readout", &readout)];
    Twin::start_clusters(chip, get_split_wiring(synq), &clusters).unwrap()
}

/// The pair's hardware configuration with its modules on two clusters, which take their
/// reference from `reference`.
fn compile(program: &str, reference: &str) -> CompiledInstructions {
    let read = |name: &str| std::fs::read_to_string(Path::new(DATA).join(name)).unwrap();
    let device = QuantumDevice::from_json_or_yaml(&read("device_config.yaml")).unwrap();
    let mut hardware: serde_json::Value =
        serde_json::from_str(&read("pair_hardware_config.json")).unwrap();
    let cluster = |modules: serde_json::Value| {
        serde_json::json!({
            "instrument_type": "Cluster",
            "ref": reference,
            "modules": modules,
        })
    };
    hardware["hardware_description"] = serde_json::json!({
        "drive": cluster(serde_json::json!({
            "2": {"instrument_type": "QCM_RF"},
            "6": {"instrument_type": "QCM"},
        })),
        "readout": cluster(serde_json::json!({"4": {"instrument_type": "QRM_RF"}})),
    });
    let graph = hardware["connectivity"]["graph"].as_array_mut().unwrap();
    for edge in graph {
        let port = edge[0].as_str().unwrap();
        let name = if port.contains("module4") {
            "readout"
        } else {
            "drive"
        };
        edge[0] = port.replacen("cluster", name, 1).into();
    }
    let hardware = HardwareConfig::from_json_or_yaml(&hardware.to_string()).unwrap();
    qrace_control::compile(program, SHOTS, &device, &hardware).unwrap()
}

fn connect(emulators: &Emulators) -> BTreeMap<&'static str, Cluster> {
    let addresses = [
        ("drive", emulators.cluster.get_address()),
        ("readout", emulators.others["readout"].get_address()),
    ];
    addresses
        .into_iter()
        .map(|(name, address)| (name, Cluster::connect(&address, RUN_TIMEOUT).unwrap()))
        .collect()
}

/// Prepares each cluster that has instructions, and arms its sequencers, so that none is started
/// before all those it is synchronized with are armed.
fn arm(clusters: &mut BTreeMap<&'static str, Cluster>, compiled: &CompiledInstructions) {
    // A program that drives nothing has no instructions for the drive's cluster.
    clusters.retain(|name, _| compiled.clusters.contains_key(*name));
    for (name, cluster) in clusters {
        let instructions = &compiled.clusters[*name];
        cluster.prepare(instructions).unwrap();
        cluster.arm(instructions).unwrap();
    }
}

/// Runs a program of one capture on the two clusters, the drive's started first, and gives its
/// mean over the shots.
fn run_split(emulators: &Emulators, program: &str, reference: &str) -> Complex64 {
    let compiled = compile(program, reference);
    let mut clusters = connect(emulators);
    arm(&mut clusters, &compiled);
    for cluster in clusters.values_mut() {
        cluster.start_all_sequencers().unwrap();
    }
    for (name, cluster) in &mut clusters {
        cluster
            .wait_done(&compiled.clusters[*name], RUN_TIMEOUT)
            .unwrap();
    }
    let readout = clusters.get_mut("readout").unwrap();
    let results = readout.get_results(&compiled.clusters["readout"]).unwrap();
    let AcquisitionValues::Iq(points) = results.into_values().next().unwrap().values else {
        panic!("a capture is a point in the IQ plane");
    };
    points.iter().sum::<Complex64>() / points.len() as f64
}

fn get_readout(before: &str) -> String {
    get_program(1, "q0", READOUT, before, "")
}

/// The offset of a flux line moves a resonator, read at its dip, whichever cluster holds it.
#[test]
fn a_cluster_that_plays_nothing_holds_its_offsets() {
    let program = get_program(1, "q0", 6.5e9, "", "");
    let split = start_split(&[]);
    let one = start();
    let before = run_split(&split, &program, "internal");
    for address in [split.cluster.get_address(), one.cluster.get_address()] {
        let mut cluster = Cluster::connect(&address, TIMEOUT).unwrap();
        cluster
            .set_module_parameter(6, ModuleParameter::DacOffset(0), 2.0)
            .unwrap();
    }

    let held = run_split(&split, &program, "internal");

    let expected = run(&one, &program, SHOTS)[0];
    assert!((held - expected).norm() < 0.1 * (before - expected).norm());
}

#[test]
fn clusters_that_synq_joins_read_what_one_cluster_reads() {
    let one = start();
    let excited = run(&one, &get_readout(PI_PULSE), SHOTS)[0];
    let ground = run(&start(), &get_readout(""), SHOTS)[0];
    assert!((excited - ground).norm() > 0.01, "{excited} {ground}");

    let two = start_split(&["drive", "readout"]);

    assert_eq!(run_split(&two, &get_readout(PI_PULSE), "external"), excited);
}

/// What a cluster drives has long relaxed by the time one that is not synchronized with it
/// reads it: it reads the ground state.
#[test]
fn clusters_that_are_not_synchronized_play_on_their_own() {
    for (synq, reference) in [
        (&[][..], "external"),
        // On their own clocks, the cables of SYNQ do not make them one.
        (&["drive", "readout"][..], "internal"),
    ] {
        let ground = run_split(&start_split(synq), &get_readout(""), reference);

        let driven = run_split(&start_split(synq), &get_readout(PI_PULSE), reference);

        assert_eq!(driven, ground, "{synq:?} {reference}");
    }
}

/// `wait_sync` waits for the armed sequencers with `sync_en` on every cluster that SYNQ joins.
#[test]
fn a_synchronized_cluster_waits_for_the_others_that_are_armed() {
    let emulators = start_split(&["drive", "readout"]);
    let compiled = compile(&get_readout(PI_PULSE), "external");
    let mut clusters = connect(&emulators);
    arm(&mut clusters, &compiled);
    let drive = clusters.get_mut("drive").unwrap();
    drive.start_all_sequencers().unwrap();

    let waited = drive.wait_done(&compiled.clusters["drive"], Duration::from_millis(200));

    assert!(waited.is_err(), "the drive did not wait for the readout");
    let readout = clusters.get_mut("readout").unwrap();
    readout.start_all_sequencers().unwrap();
    for (name, cluster) in &mut clusters {
        cluster
            .wait_done(&compiled.clusters[*name], TIMEOUT)
            .unwrap();
    }
    // Stopped since that run, the readout's sequencers keep `sync_en`, and hold no one up.
    let drive = clusters.get_mut("drive").unwrap();
    drive.start(&compiled.clusters["drive"]).unwrap();
    drive
        .wait_done(&compiled.clusters["drive"], TIMEOUT)
        .unwrap();
}
