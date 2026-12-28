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

//! An emulated Qblox cluster.

mod cluster;
pub mod link;
mod message;
mod module;
pub mod q1asm;
mod run;
mod settings;

pub use cluster::{ClusterConfig, ClusterEmulator, DEFAULT_IDN, MODULE_PORT_OFFSET};
pub use link::{Cable, Cables, Link, Outputs, Port, Silence, Tone};
pub use module::{
    MixerCalibration, ModuleType, RawBin, get_input_count, get_max_instruction_count,
    get_output_count,
};
