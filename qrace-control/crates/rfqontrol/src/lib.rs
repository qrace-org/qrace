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
//! [`compile`] takes a program, a device configuration and a hardware
//! configuration to instructions for a Qblox cluster, which a [`qblox::Cluster`] runs with its
//! `prepare`, `start`, `wait_done` and `get_results`.
//!
//! Each stage is a function of its own: [`qasm::parse`], [`schedule::convert_to_schedule`],
//! [`schedule::compile_to_device`] and [`qblox::compile`]. A caller that builds schedules
//! itself starts at the third.
//!
//! A [`spirack::SpiRack`] sets what does not change while a program runs: the currents and
//! voltages of a Qblox SPI rack.

pub use rfqontrol_error::{Error, ErrorKind, Position, Result};

/// OpenQASM 3: the parser and the syntax tree.
pub mod qasm {
    pub use rfqontrol_qasm::*;
}

/// Schedules: gates and pulses, the device configuration, and what is played and acquired, on
/// which port and clock, and when.
pub mod schedule {
    pub use rfqontrol_schedule::*;
}

/// Qblox clusters: the hardware configuration, the compiler and the instrument itself.
pub mod qblox {
    pub use rfqontrol_qblox::compile::*;
    pub use rfqontrol_qblox::config::*;
    pub use rfqontrol_qblox::results::*;
    pub use rfqontrol_qblox::transport::*;
}

/// Qblox SPI racks: currents on S4g modules and voltages on D5a modules.
pub mod spirack {
    pub use rfqontrol_spirack::*;
}

/// Compiles an OpenQASM 3 program to instructions for the instruments of a hardware
/// configuration, to be run `repetitions` times.
///
/// It parses the program, converts it to a schedule, compiles that to a timed schedule with
/// the device configuration, and compiles that for the hardware.
pub fn compile(
    program: &str,
    repetitions: u32,
    device: &schedule::QuantumDevice,
    hardware: &qblox::HardwareConfig,
) -> Result<qblox::CompiledInstructions> {
    let options = schedule::ConversionOptions::default();
    compile_with(program, repetitions, device, hardware, &options)
}

/// Compiles an OpenQASM 3 program as [`compile`] does, with the values of its inputs and the
/// files it includes.
pub fn compile_with(
    program: &str,
    repetitions: u32,
    device: &schedule::QuantumDevice,
    hardware: &qblox::HardwareConfig,
    options: &schedule::ConversionOptions,
) -> Result<qblox::CompiledInstructions> {
    let tree = qasm::parse(program)?;
    let converted = schedule::convert_to_schedule_with(&tree, options)?;
    let has_loop = converted
        .operations
        .iter()
        .any(|operation| matches!(operation.operation, schedule::Operation::Loop(_)));
    let compiled = compile_converted(converted, repetitions, device, hardware);
    // A loop has limits that the same written out does not: a pulse with crosstalk in it is
    // one. It is then written out.
    if compiled.is_err() && has_loop {
        let mut options = options.clone();
        options.loop_strategy = Some(schedule::LoopStrategy::Unrolled);
        let converted = schedule::convert_to_schedule_with(&tree, &options)?;
        return compile_converted(converted, repetitions, device, hardware);
    }
    compiled
}

/// Compiles the schedule that a program was converted to.
fn compile_converted(
    mut schedule: schedule::Schedule,
    repetitions: u32,
    device: &schedule::QuantumDevice,
    hardware: &qblox::HardwareConfig,
) -> Result<qblox::CompiledInstructions> {
    if schedule.operations.is_empty() {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            "the program has nothing to run: no gate, reset, delay or measurement",
        ));
    }
    schedule.repetitions = repetitions;
    let timed = schedule::compile_to_device(&schedule, device)?;
    let compiled = qblox::compile(&timed, hardware)?;
    if compiled.clusters.is_empty() {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            "the program has nothing to run: it plays no pulse and measures nothing",
        ));
    }
    Ok(compiled)
}
