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

//! Schedules, as qrace-control passes them between its stages. Names are qblox-scheduler's.
//!
//! A schedule is gates and pulse-level operations, each placed against another: built by the
//! caller, or converted from the syntax tree of an OpenQASM 3 program. With a device
//! configuration it compiles to a timed schedule: pulses and acquisitions, each with its time.
//! Neither names an instrument.

mod compile;
mod complex;
mod convert;
mod deferred;
pub mod device;
mod gate;
mod label;
mod linear;
mod pulse;
mod schedule;
mod stepped;
mod timed;

pub use compile::compile_to_device;
pub use convert::{
    CalibrationSummary, ConversionOptions, ExternSummary, Input, OutputResult, OutputType,
    OutputValues, Outputs, ProgramSummary, RegisterSummary, convert_to_schedule,
    convert_to_schedule_with, convert_to_schedule_with_outputs, inspect_program,
};
pub use deferred::DeferredOperation;
pub use device::QuantumDevice;
pub use gate::{DeviceOverrides, GateOperation, QubitGate, QubitsGate, TwoQubitGate};
pub use num_complex::Complex64;
pub use pulse::{
    BASEBAND_CLOCK, DIGITAL_CLOCK, HARDWARE_BUFFER_TIME, Interpolation, PulseOperation,
    TRIGGER_DELAY, TimeRef, TimeSource, TriggerCondition, TriggerOperator, get_acq_label,
    get_clock, get_duration, get_feedback_trigger_label, get_port, get_trigger_protocol,
    is_acquisition,
};
pub use schedule::{
    Acquisition, CalibrationBlock, ConditionalOperation, LoopOperation, LoopStrategy, Operation,
    ReferencePoint, Schedulable, Schedule, TimingConstraint,
};
pub use stepped::get_operation_of_pass;
pub use timed::{TimedOperation, TimedSchedule, check_timed_schedule};
