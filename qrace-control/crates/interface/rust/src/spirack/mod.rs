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

//! Qblox SPI racks: currents on S4g modules and voltages on D5a modules.
//!
//! An SPI rack holds what does not change while a schedule runs, such as the current that
//! biases a qubit's flux. It is spoken to over a serial port, in the bytes that the Python
//! packages `spirack` and `qblox-instruments` send.
//!
//! ```no_run
//! use std::time::Duration;
//!
//! use qrace_control::spirack::{ModuleType, SpiRack};
//!
//! # fn main() -> qrace_control::Result<()> {
//! let mut rack = SpiRack::connect("/dev/ttyACM0", Duration::from_secs(1))?;
//! rack.add_spi_module(2, ModuleType::S4g)?;
//! rack.set_current(2, 0, 1.5e-3)?; // module 2, dac 0, in amperes
//! println!("{} A", rack.get_current(2, 0)?);
//! # Ok(())
//! # }
//! ```

mod config;
mod controller;
mod dac;
mod module;
mod rack;
#[cfg(not(target_family = "wasm"))]
mod serial_port;

pub use config::{SpiConfig, SpiDac};
pub use controller::Stream;
pub use module::{ModuleType, Span};
pub use rack::{Ramp, RampControl, SpiRack};
