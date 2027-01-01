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

//! A digital twin of a quantum computer: its Qblox clusters, SPI racks, wiring and superconducting chip, for tests.
//!
//! The clusters play their programs; the chip turns what their outputs send into what their inputs
//! receive: drives evolve transmons, and readouts come back through their resonators, moved by
//! the levels the transmons are found in. A calibration can then be run against it as against
//! a chip in the lab, and what it finds checked against the true parameters.

mod cell;
mod chip;
pub mod config;
pub mod emulator;
mod flux;
mod options;
mod resonator;
mod twin;
pub mod wiring;

pub use config::{Chip, Coupler, Format, PhaseDirection, Resonator, Transmon};
pub use options::{ClusterOptions, Options};
pub use twin::{Dacs, Emulators, SpiRack, Twin};
pub use wiring::{BiasLine, Clusters, Connector, Crosstalk, Feedline, FluxLine, Wiring};

/// The program of the README, which is compiled as a test.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;

/// Why a chip, its wiring or the twin was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    message: String,
    is_listening: bool,
}

impl Error {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            is_listening: false,
        }
    }

    /// An instrument of the twin could not listen on a port.
    pub(crate) fn listening(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            is_listening: true,
        }
    }

    /// Whether an instrument could not listen, rather than the twin being refused.
    pub fn is_listening(&self) -> bool {
        self.is_listening
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;
