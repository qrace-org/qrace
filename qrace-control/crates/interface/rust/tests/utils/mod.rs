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

//! What the cluster tests share: a cluster to talk to, and sequences to give it.

// Each test file is its own crate and uses only some of this.
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::env;
use std::time::Duration;

use qrace_control::qblox::{
    AcquisitionSpec, Cluster, ClusterInstructions, HardwareConfig, Sequence, Waveform, compile,
};
use qrace_control::schedule::TimedSchedule;
use qrace_control_emulator::qblox::{ClusterConfig, ClusterEmulator, ModuleType};

/// Set to a `host:port` to run the tests against that cluster instead of the emulator.
pub const ADDRESS_VARIABLE: &str = "QRACE_CONTROL_TEST_QBLOX_ADDRESS";
pub const TIMEOUT: Duration = Duration::from_secs(5);
/// The slots the tests expect a QCM, a QRM and a QTM in.
pub const QCM_SLOT: u32 = 2;
pub const QRM_SLOT: u32 = 4;
pub const QTM_SLOT: u32 = 5;
pub const EMPTY_SLOT: u32 = 7;
pub const SEQUENCER: u32 = 0;
pub const BIN_COUNT: u32 = 10;

/// A cluster for one test. An emulated one stops when this is dropped.
pub struct TestCluster {
    pub address: String,
    _emulator: Option<ClusterEmulator>,
}

impl TestCluster {
    /// A cluster that is already listening.
    pub fn at(address: String) -> Self {
        Self {
            address,
            _emulator: None,
        }
    }
}

pub fn start_cluster() -> TestCluster {
    if let Ok(address) = env::var(ADDRESS_VARIABLE) {
        return TestCluster {
            address,
            _emulator: None,
        };
    }
    let emulator = start_emulator(&get_cluster_config());
    TestCluster {
        address: emulator.get_address(),
        _emulator: Some(emulator),
    }
}

pub fn start_emulator(config: &ClusterConfig) -> ClusterEmulator {
    ClusterEmulator::start(config).expect("the emulator should find a free local port")
}

pub fn get_cluster_config() -> ClusterConfig {
    ClusterConfig {
        modules: BTreeMap::from([
            (QCM_SLOT, ModuleType::Qcm),
            (QRM_SLOT, ModuleType::Qrm),
            (QTM_SLOT, ModuleType::Qtm),
        ]),
        ..ClusterConfig::default()
    }
}

pub fn connect(cluster: &TestCluster) -> Cluster {
    Cluster::connect(&cluster.address, TIMEOUT)
        .expect("the test cluster should accept a connection")
}

/// Plays a block and a ramp, a thousand times.
pub fn get_playing_sequence() -> Sequence {
    Sequence {
        program: "
                  move    1000, R0      # shots
            shot: play    0, 1, 20      # block on path 0, ramp on path 1
                  wait    980
                  loop    R0, @shot
                  stop
        "
        .to_owned(),
        waveforms: BTreeMap::from([
            ("block".to_owned(), get_waveform(vec![0.5; 20], 0)),
            ("ramp".to_owned(), get_waveform(get_ramp(20), 1)),
        ]),
        ..Sequence::default()
    }
}

/// Plays a block and integrates the input against a weight, once per bin.
pub fn get_acquiring_sequence() -> Sequence {
    Sequence {
        program: format!(
            "
                  move    0, R0             # bin
                  move    {BIN_COUNT}, R1   # bins left
                  move    0, R2             # weight
            shot: play    0, 0, 4
                  acquire_weighed 0, R0, R2, R2, 100
                  add     R0, 1, R0
                  wait    1000
                  loop    R1, @shot
                  stop
            "
        ),
        waveforms: BTreeMap::from([("block".to_owned(), get_waveform(vec![0.5; 100], 0))]),
        weights: BTreeMap::from([("flat".to_owned(), get_waveform(vec![1.0; 100], 0))]),
        acquisitions: BTreeMap::from([
            (
                "averaged".to_owned(),
                AcquisitionSpec {
                    num_bins: BIN_COUNT,
                    index: Some(0),
                },
            ),
            (
                "single".to_owned(),
                AcquisitionSpec {
                    num_bins: 1,
                    index: Some(1),
                },
            ),
        ]),
    }
}

pub fn get_waveform(data: Vec<f64>, index: u32) -> Waveform {
    Waveform {
        data,
        index: Some(index),
    }
}

fn get_ramp(length: u32) -> Vec<f64> {
    (0..length)
        .map(|sample| f64::from(sample) / f64::from(length))
        .collect()
}

pub const CLUSTER_NAME: &str = "cluster0";
/// A pulse on the qubit, then a readout pulse and an integration labelled `m0`.
pub const READOUT: &str = r#"
    {"time": 0, "name": "IdlePulse", "duration": 1e-6},
    {"time": 1e-6, "name": "DRAGPulse", "amplitude": 0.5, "beta": 1e-10, "duration": 2e-8, "port": "q0:mw", "clock": "q0.01"},
    {"time": 1.02e-6, "name": "SquarePulse", "amplitude": 0.25, "duration": 3e-7, "port": "q0:res", "clock": "q0.ro"},
    {"time": 1.12e-6, "name": "IQIntegration", "duration": 3e-7, "acq_label": "m0", "port": "q0:res", "clock": "q0.ro"}
"#;

/// Compiles operations, as JSON, for a control module in `control_slot` and a readout module.
pub fn compile_for(operations: &str, control_slot: u32, options: &str) -> ClusterInstructions {
    let schedule = TimedSchedule::from_json(&format!(
        r#"{{"name": "test", "repetitions": 8, "clocks": {{"q0.01": 5e7, "q0.ro": 3e7}}, "operations": [{operations}]}}"#
    ))
    .unwrap();
    let config = HardwareConfig::from_json(&format!(
        r#"{{
            "hardware_description": {{"{CLUSTER_NAME}": {{"instrument_type": "Cluster", "ref": "internal", "modules": {{
                "{control_slot}": {{"instrument_type": "QCM"}}, "{QRM_SLOT}": {{"instrument_type": "QRM"}}
            }}}}}},
            "hardware_options": {options},
            "connectivity": {{"graph": [
                ["{CLUSTER_NAME}.module{control_slot}.complex_output_1", "q0:mw"],
                ["{CLUSTER_NAME}.module{QRM_SLOT}.complex_output_0", "q0:res"],
                ["{CLUSTER_NAME}.module{QRM_SLOT}.complex_input_0", "q0:res"]
            ]}}
        }}"#
    ))
    .unwrap();
    compile(&schedule, &config)
        .unwrap()
        .clusters
        .remove(CLUSTER_NAME)
        .unwrap()
}
