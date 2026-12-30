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

//! A schedule of gates, from its file to what a cluster measured.

use std::collections::BTreeMap;

use crate::utils::{TIMEOUT, start_emulator};
use qrace_control::ErrorKind;
use qrace_control::qblox::{AcquisitionValues, Cluster, HardwareConfig, compile};
use qrace_control::schedule::{PulseOperation, QuantumDevice, Schedule, compile_to_device};
use qrace_control_emulator::qblox::{ClusterConfig, ModuleType, RawBin};

const GATES: &str = include_str!("../../examples/data/gates.json");
const DEVICE: &str = include_str!("../../examples/data/device_config.yaml");
const HARDWARE: &str = include_str!("../../examples/data/hardware_config.json");
const QCM_SLOT: u32 = 2;
const QRM_SLOT: u32 = 4;
/// A full-scale integration: a full-scale input against a weight of ones is 2048 * 2048 a sample.
const FULL_SCALE_SUM: i64 = 2048 * 2048;

#[test]
fn gates_compile_and_run_on_a_cluster() {
    let schedule = Schedule::from_json(GATES).unwrap();
    let device = QuantumDevice::from_json_or_yaml(DEVICE).unwrap();
    let hardware = HardwareConfig::from_json_or_yaml(HARDWARE).unwrap();

    let timed = compile_to_device(&schedule, &device).unwrap();
    let compiled = compile(&timed, &hardware).unwrap();

    assert_eq!(timed.repetitions, 1024);
    assert_eq!(timed.clocks["q0.01"], 5.1e9);
    assert_eq!(timed.clocks["q0.ro"], 7.2e9);
    let names: Vec<&str> = timed
        .operations
        .iter()
        .map(|timed| match &timed.operation {
            PulseOperation::IdlePulse { .. } => "IdlePulse",
            PulseOperation::ShiftClockPhase { .. } => "ShiftClockPhase",
            PulseOperation::DragPulse { .. } => "DRAGPulse",
            PulseOperation::ResetClockPhase { .. } => "ResetClockPhase",
            PulseOperation::SquarePulse { .. } => "SquarePulse",
            PulseOperation::IqIntegration { .. } => "IQIntegration",
            other => panic!("{other:?} is not in this schedule"),
        })
        .collect();
    assert_eq!(
        names,
        [
            "IdlePulse",
            "ShiftClockPhase",
            "DRAGPulse",
            "ShiftClockPhase",
            "DRAGPulse",
            "ResetClockPhase",
            "SquarePulse",
            "IQIntegration"
        ]
    );
    let instructions = &compiled.clusters["cluster0"];
    let drive = &instructions.modules[&QCM_SLOT].sequencers[&0]
        .sequence
        .program;
    let count = |instruction: &str| {
        let lines = drive.lines().map(str::trim_start);
        lines.filter(|line| line.starts_with(instruction)).count()
    };
    assert_eq!(count("play "), 2, "{drive}");
    assert_eq!(count("set_ph_delta "), 2, "{drive}");

    let emulator = start_emulator(&ClusterConfig {
        modules: BTreeMap::from([(QCM_SLOT, ModuleType::QcmRf), (QRM_SLOT, ModuleType::QrmRf)]),
        ..ClusterConfig::default()
    });
    let mut cluster = Cluster::connect(&emulator.get_address(), TIMEOUT).unwrap();
    cluster.prepare(instructions).unwrap();
    // A quarter of full scale on path 0, for each of the 1000 ns the device integrates over,
    // in each of the 1024 repetitions.
    let bin = RawBin {
        is_valid: true,
        path0: 1024 * 1000 * FULL_SCALE_SUM / 4,
        path1: 0,
        threshold: 0,
        avg_cnt: 1024,
    };
    emulator.set_next_bins(QRM_SLOT, 0, "0", vec![bin]);
    cluster.start(instructions).unwrap();
    cluster.wait_done(instructions, TIMEOUT).unwrap();

    let results = cluster.get_results(instructions).unwrap();

    let AcquisitionValues::Iq(points) = &results["q0"].values else {
        panic!("{:?}", results["q0"]);
    };
    assert!((points[0].re - 0.25).abs() < 1e-12, "{points:?}");
    assert!(points[0].im.abs() < 1e-12, "{points:?}");
}

#[test]
fn gates_the_hardware_has_no_line_for_are_refused_by_the_hardware_compiler() {
    let schedule = Schedule::from_json(&GATES.replace("q0", "q1")).unwrap();
    let device = QuantumDevice::from_json_or_yaml(&DEVICE.replace("q0", "q1")).unwrap();
    let hardware = HardwareConfig::from_json_or_yaml(HARDWARE).unwrap();
    let timed = compile_to_device(&schedule, &device).unwrap();

    let error = compile(&timed, &hardware).unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
    assert!(error.message.contains("q1:"), "{error}");
}
