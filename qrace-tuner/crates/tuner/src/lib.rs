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

//! Tunes up a chip of transmons and tunable couplers: it measures, fits and keeps what it finds, node by
//! node, until the device is calibrated.
//!
//! A [`Session`] runs a node through qrace-control: it writes the device file from the device state, compiles the
//! node's program with its sweep as an `input`, runs it, analyses what it measured, and stores the fits. The
//! fitting layer, which knows nothing of nodes, is [`fit`].

mod calibration_seed;
pub mod clifford;
pub mod config;
pub mod device_file;
mod error;
pub mod fit;
pub mod limits;
pub mod nodes;
mod session;
pub mod state;

use std::collections::BTreeMap;

pub use clifford::two_qubit as two_qubit_clifford;
pub use config::{
    DeviceConfig, Format, NodeConfig, SessionConfig, parse_spi_config, read_spi_config,
};
pub use error::{Error, ErrorKind};
pub use fit::Fit;
pub use limits::Limits;
pub use session::{NodeRun, Progress, Session, Stopper};
pub use state::{DeviceState, Status};

/// The program of the README, which is compiled as a test.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;

/// What an analysis found of one element, by name: tergite-tuner's names.
pub type Fits = BTreeMap<String, Fit>;
