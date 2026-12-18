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

//! What the cluster tests share: a cluster to talk to, and sequences to give it.

// Each test file is its own crate and uses only some of this.
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::env;
use std::time::Duration;

use rfqontrol::qblox::{AcquisitionSpec, Cluster, Sequence, Waveform};
use rfqontrol_emulator::qblox::{ClusterConfig, ClusterEmulator, ModuleType};

/// Set to a `host:port` to run the tests against that cluster instead of the emulator.
pub const ADDRESS_VARIABLE: &str = "RFQONTROL_TEST_QBLOX_ADDRESS";
pub const TIMEOUT: Duration = Duration::from_secs(5);
/// The slots the tests expect a QCM and a QRM in.
pub const QCM_SLOT: u32 = 2;
pub const QRM_SLOT: u32 = 4;
pub const EMPTY_SLOT: u32 = 7;
pub const SEQUENCER: u32 = 0;
pub const BIN_COUNT: u32 = 10;

/// A cluster for one test. An emulated one stops when this is dropped.
pub struct TestCluster {
    pub address: String,
    _emulator: Option<ClusterEmulator>,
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
        modules: BTreeMap::from([(QCM_SLOT, ModuleType::Qcm), (QRM_SLOT, ModuleType::Qrm)]),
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
