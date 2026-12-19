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

//! OpenQASM 3 programs over the C ABI.

use std::ffi::c_char;

use rfqontrol::qasm::parse;
use rfqontrol::qblox::HardwareConfig;
use rfqontrol::schedule::{
    ConversionOptions, QuantumDevice, convert_to_schedule, convert_to_schedule_with,
};

use crate::error::{RfqStatus, run};
use crate::text::{get_text, set_json};

/// Parses an OpenQASM 3 program.
///
/// `*json` becomes the syntax tree, in the shape of the Python package `openqasm3`: each node
/// an object with its type under `node`. Free it with `rfq_free_string`.
///
/// # Safety
///
/// `qasm` must be a zero-terminated string. `json` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_qasm_parse(qasm: *const c_char, json: *mut *mut c_char) -> RfqStatus {
    run(|| {
        // SAFETY: the caller guarantees it is a zero-terminated string.
        let program = unsafe { get_text(qasm, "qasm")? };
        let tree = parse(program)?;
        // SAFETY: the caller guarantees `json` can be written to.
        unsafe { set_json(json, "json", &tree) }
    })
}

/// Converts an OpenQASM 3 program to a schedule of gates that is run once.
///
/// `*json` becomes the schedule, which `rfq_compile_to_device` takes. Free it with
/// `rfq_free_string`.
///
/// # Safety
///
/// `qasm` must be a zero-terminated string. `json` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_convert_to_schedule(
    qasm: *const c_char,
    json: *mut *mut c_char,
) -> RfqStatus {
    run(|| {
        // SAFETY: the caller guarantees it is a zero-terminated string.
        let program = unsafe { get_text(qasm, "qasm")? };
        let schedule = convert_to_schedule(&parse(program)?)?;
        // SAFETY: the caller guarantees `json` can be written to.
        unsafe { set_json(json, "json", &schedule) }
    })
}

/// Converts an OpenQASM 3 program to a schedule of gates, with the values of its inputs and
/// the files it includes.
///
/// `options` is JSON: `{"inputs": {"theta": 0.5}, "includes": {"my.inc": "gate ..."},
/// "time_step": 1e-9}`, any of which may be left out. An input is a number, `true` or `false`,
/// or a list of these for an array; a duration is a number of seconds. `time_step` is how long `1dt` is, in seconds. `*json` becomes the schedule, as with `rfq_convert_to_schedule`. Free it with
/// `rfq_free_string`.
///
/// # Safety
///
/// `qasm` and `options` must be zero-terminated strings. `json` must point to memory a
/// pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_convert_to_schedule_with(
    qasm: *const c_char,
    options: *const c_char,
    json: *mut *mut c_char,
) -> RfqStatus {
    run(|| {
        // SAFETY: the caller guarantees both are zero-terminated strings.
        let (program, options) =
            unsafe { (get_text(qasm, "qasm")?, get_text(options, "options")?) };
        let options = ConversionOptions::from_json(options)?;
        let schedule = convert_to_schedule_with(&parse(program)?, &options)?;
        // SAFETY: the caller guarantees `json` can be written to.
        unsafe { set_json(json, "json", &schedule) }
    })
}

/// Compiles an OpenQASM 3 program to instructions, to be run `repetitions` times.
///
/// `device_config` and `hardware_config` are the texts of a qblox-scheduler device
/// configuration file and hardware configuration file, each JSON or YAML. `*json` becomes an
/// object from cluster name to that cluster's instructions, each of which `rfq_qblox_prepare`
/// takes. Free it with `rfq_free_string`.
///
/// # Safety
///
/// `qasm`, `device_config` and `hardware_config` must be zero-terminated strings. `json` must
/// point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_compile(
    qasm: *const c_char,
    device_config: *const c_char,
    hardware_config: *const c_char,
    repetitions: u32,
    json: *mut *mut c_char,
) -> RfqStatus {
    run(|| {
        // SAFETY: the caller guarantees all three are zero-terminated strings.
        let (program, device, hardware) = unsafe {
            (
                get_text(qasm, "qasm")?,
                get_text(device_config, "device_config")?,
                get_text(hardware_config, "hardware_config")?,
            )
        };
        let device = QuantumDevice::from_json_or_yaml(device)?;
        let hardware = HardwareConfig::from_json_or_yaml(hardware)?;
        let compiled = rfqontrol::compile(program, repetitions, &device, &hardware)?;
        // SAFETY: the caller guarantees `json` can be written to.
        unsafe { set_json(json, "json", &compiled) }
    })
}

/// Compiles an OpenQASM 3 program to instructions, with the values of its inputs and the
/// files it includes.
///
/// `options` is as for `rfq_convert_to_schedule_with`, and the rest as for `rfq_compile`.
///
/// # Safety
///
/// `qasm`, `device_config`, `hardware_config` and `options` must be zero-terminated strings.
/// `json` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_compile_with(
    qasm: *const c_char,
    device_config: *const c_char,
    hardware_config: *const c_char,
    repetitions: u32,
    options: *const c_char,
    json: *mut *mut c_char,
) -> RfqStatus {
    run(|| {
        // SAFETY: the caller guarantees all four are zero-terminated strings.
        let (program, device, hardware, options) = unsafe {
            (
                get_text(qasm, "qasm")?,
                get_text(device_config, "device_config")?,
                get_text(hardware_config, "hardware_config")?,
                get_text(options, "options")?,
            )
        };
        let device = QuantumDevice::from_json_or_yaml(device)?;
        let hardware = HardwareConfig::from_json_or_yaml(hardware)?;
        let options = ConversionOptions::from_json(options)?;
        let compiled = rfqontrol::compile_with(program, repetitions, &device, &hardware, &options)?;
        // SAFETY: the caller guarantees `json` can be written to.
        unsafe { set_json(json, "json", &compiled) }
    })
}
