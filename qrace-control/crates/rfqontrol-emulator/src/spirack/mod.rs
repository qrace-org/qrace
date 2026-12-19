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

//! An emulated SPI rack: the controller, and S4g and D5a modules, behind a serial port.
//!
//! [`Rack`] is the rack itself: it takes the bytes a controller is sent and gives the bytes it
//! answers. [`RackEmulator`] puts one behind a pseudo-terminal, which a client opens as it
//! would a serial port. That half needs Unix. [`TcpRackEmulator`] puts one behind a local
//! TCP port, which a client opens as `socket://127.0.0.1:<port>`, on any system.
//!
//! The DACs are LTC2758 chips, and follow the datasheet: a value that is written goes to an
//! input register, and reaches the output when the DAC is updated.

mod chip;
#[cfg(unix)]
mod pty;
mod rack;
mod tcp;

use std::collections::BTreeMap;

#[cfg(unix)]
pub use pty::RackEmulator;
pub use rack::Rack;
pub use tcp::TcpRackEmulator;

/// What the emulated controller answers when asked for its firmware version.
pub const DEFAULT_FIRMWARE_VERSION: &str = "v1.0";
/// The code of a DAC at power-up: the middle of its span.
pub const POWER_UP_CODE: u32 = 1 << 17;
/// The span of a DAC at power-up: `range_max_bi` on an S4g and `range_4V_bi` on a D5a.
pub const POWER_UP_SPAN: u8 = 2;

/// The kind of module at an address of the rack.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModuleType {
    /// Four current sources.
    S4g,
    /// Sixteen voltage sources.
    D5a,
}

/// What an emulated rack holds and reports.
#[derive(Debug, Clone, PartialEq)]
pub struct RackConfig {
    /// The modules by address, 1 to 15. Address 0 is the controller.
    pub modules: BTreeMap<u8, ModuleType>,
    pub firmware_version: String,
    /// In degrees Celsius.
    pub temperature: f64,
    /// The positive and the negative battery voltage, in volts.
    pub battery_voltages: [f64; 2],
}

impl Default for RackConfig {
    fn default() -> Self {
        Self {
            modules: BTreeMap::new(),
            firmware_version: DEFAULT_FIRMWARE_VERSION.to_owned(),
            temperature: 25.0,
            battery_voltages: [6.0, -6.0],
        }
    }
}

/// The span and the code a DAC outputs: its DAC registers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DacState {
    /// The span as the LTC2758 numbers it.
    pub span: u8,
    /// The 18-bit code.
    pub code: u32,
}
