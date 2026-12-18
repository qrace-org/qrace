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

//! Turns OpenQASM 3 programs into instructions for radio frequency controllers, and runs them.
//!
//! So far it compiles a [`schedule::TimedSchedule`] of pulses for a Qblox cluster with
//! [`qblox::compile`], and runs the result with [`qblox::prepare`], [`qblox::start`] and
//! [`qblox::wait_done`] on a [`qblox::Cluster`].

pub use rfqontrol_error::{Error, ErrorKind, Result};

/// Schedules: what is played and acquired, on which port and clock, and when.
pub mod schedule {
    pub use rfqontrol_schedule::*;
}

/// Qblox clusters: the hardware configuration, the compiler and the instrument itself.
pub mod qblox {
    pub use rfqontrol_qblox::compile::*;
    pub use rfqontrol_qblox::config::*;
    pub use rfqontrol_qblox::run::*;
    pub use rfqontrol_qblox::transport::*;
}
