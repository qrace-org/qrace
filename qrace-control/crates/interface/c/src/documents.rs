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

//! Documents across the boundary: configurations, schedules and instructions.
//!
//! A document is read from text into a handle, and checked as it is read, so that no handle holds
//! one that is wrong. The compile functions take handles and return them. A handle is freed with
//! the `_free` function of its type, and written back as JSON with its `_to_json` function.

use std::ffi::{CString, c_char};
use std::fmt::Display;
use std::panic::AssertUnwindSafe;
use std::ptr;

use rfqontrol::qblox::{ClusterInstructions, CompiledInstructions, HardwareConfig, Sequence};
use rfqontrol::schedule::{QuantumDevice, Schedule, TimedSchedule};
use rfqontrol::{Error, ErrorKind, Result};
use serde::Serialize;
use serde_json::{Map, Value};

use crate::answers::get_index_error;
use crate::error::{RfqStatus, run};
use crate::sequence::RfqSequence;
use crate::text::{get_c_string, get_null_error, get_text, set_json};

/// How the text of a document is written. Defined alike in `rfqontrol_twin.h`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum RfqFormat {
    RFQ_FORMAT_JSON = 0,
    RFQ_FORMAT_YAML = 1,
    RFQ_FORMAT_TOML = 2,
}

/// A qblox-scheduler hardware configuration, checked.
pub struct RfqHardwareConfig(pub(crate) HardwareConfig);

/// A qblox-scheduler device configuration, checked.
pub struct RfqDeviceConfig(pub(crate) QuantumDevice);

/// A schedule of gates and pulse-level operations, checked.
pub struct RfqSchedule(pub(crate) Schedule);

/// A schedule whose operations each have a time, checked.
pub struct RfqTimedSchedule(pub(crate) TimedSchedule);

/// The instructions of each cluster, by name, and the settings of the instruments outside them.
pub struct RfqCompiledInstructions {
    pub(crate) compiled: CompiledInstructions,
    /// The names of the clusters, and the generic settings, as the getters hand them out.
    names: Vec<CString>,
    generic: Vec<(CString, f64)>,
}

impl RfqCompiledInstructions {
    /// Keeps the instructions, with the names the getters hand out ready as C strings.
    pub(crate) fn new(compiled: CompiledInstructions) -> Result<Self> {
        let names = compiled
            .clusters
            .keys()
            .map(|name| get_c_string(name))
            .collect::<Result<_>>()?;
        let generic = compiled
            .generic
            .iter()
            .map(|(name, value)| Ok((get_c_string(name)?, *value)))
            .collect::<Result<_>>()?;
        Ok(Self {
            compiled,
            names,
            generic,
        })
    }
}

/// What one cluster runs.
pub struct RfqClusterInstructions(pub(crate) ClusterInstructions);

/// Several threads may read one of these at the same time, as the reference of the C ABI says. It does
/// not compile if one of them comes to hold what only one thread may read.
const _: () = {
    const fn check_is_shared<T: Sync>() {}
    check_is_shared::<RfqDeviceConfig>();
    check_is_shared::<RfqHardwareConfig>();
    check_is_shared::<RfqClusterInstructions>();
};

/// Reads a hardware configuration from JSON or YAML text.
///
/// On success `*config` is a handle to free with `rfq_hardware_config_free`; on failure it is
/// null. A configuration with an attribute it should not have, one of the wrong type or one out of
/// its range is `RFQ_INVALID_INPUT`.
///
/// # Safety
///
/// `text` must be a zero-terminated string, `format` one of `RfqFormat`, and `config` must point
/// to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_hardware_config_read(
    text: *const c_char,
    format: RfqFormat,
    config: *mut *mut RfqHardwareConfig,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        read(text, config, "config", |text| {
            let config = match format {
                RfqFormat::RFQ_FORMAT_JSON => HardwareConfig::from_json(text)?,
                RfqFormat::RFQ_FORMAT_YAML => HardwareConfig::from_yaml(text)?,
                RfqFormat::RFQ_FORMAT_TOML => {
                    return Err(get_format_error(
                        "a hardware configuration",
                        "JSON or YAML",
                        format,
                    ));
                }
            };
            Ok(RfqHardwareConfig(config))
        })
    }
}

/// Writes a hardware configuration to `*json`. Free it with `rfq_free_string`.
///
/// # Safety
///
/// `config` must be a handle from `rfq_hardware_config_read`, and `json` must point to memory a
/// pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_hardware_config_to_json(
    config: *const RfqHardwareConfig,
    json: *mut *mut c_char,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe { to_json(config, "config", json, |config| &config.0) }
}

/// Frees a hardware configuration. Passing null does nothing.
///
/// # Safety
///
/// `config` must be null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_hardware_config_free(config: *mut RfqHardwareConfig) {
    // SAFETY: as the caller guarantees.
    unsafe { free(config) }
}

/// Reads a device configuration from JSON or YAML text, as `rfq_hardware_config_read` reads a
/// hardware configuration. Free it with `rfq_device_config_free`.
///
/// # Safety
///
/// As for `rfq_hardware_config_read`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_device_config_read(
    text: *const c_char,
    format: RfqFormat,
    config: *mut *mut RfqDeviceConfig,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        read(text, config, "config", |text| {
            let config = match format {
                RfqFormat::RFQ_FORMAT_JSON => QuantumDevice::from_json(text)?,
                RfqFormat::RFQ_FORMAT_YAML => QuantumDevice::from_yaml(text)?,
                RfqFormat::RFQ_FORMAT_TOML => {
                    return Err(get_format_error(
                        "a device configuration",
                        "JSON or YAML",
                        format,
                    ));
                }
            };
            Ok(RfqDeviceConfig(config))
        })
    }
}

/// Writes a device configuration to `*json`. Free it with `rfq_free_string`.
///
/// # Safety
///
/// `config` must be a handle from `rfq_device_config_read`, and `json` must point to memory a
/// pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_device_config_to_json(
    config: *const RfqDeviceConfig,
    json: *mut *mut c_char,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe { to_json(config, "config", json, |config| &config.0) }
}

/// Frees a device configuration. Passing null does nothing.
///
/// # Safety
///
/// `config` must be null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_device_config_free(config: *mut RfqDeviceConfig) {
    // SAFETY: as the caller guarantees.
    unsafe { free(config) }
}

/// Reads a schedule of gates and pulse-level operations from JSON: `name`, `repetitions`,
/// `clocks` and `operations`. Free it with `rfq_schedule_free`.
///
/// # Safety
///
/// As for `rfq_hardware_config_read`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_schedule_read(
    text: *const c_char,
    format: RfqFormat,
    schedule: *mut *mut RfqSchedule,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        read(text, schedule, "schedule", |text| {
            let schedule = match format {
                RfqFormat::RFQ_FORMAT_JSON => Schedule::from_json(text)?,
                _ => return Err(get_format_error("a schedule", "JSON", format)),
            };
            Ok(RfqSchedule(schedule))
        })
    }
}

/// Writes a schedule to `*json`. Free it with `rfq_free_string`.
///
/// # Safety
///
/// `schedule` must be a handle of a schedule, and `json` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_schedule_to_json(
    schedule: *const RfqSchedule,
    json: *mut *mut c_char,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe { to_json(schedule, "schedule", json, |schedule| &schedule.0) }
}

/// Makes a copy of a schedule that is run `repetitions` times, at least once. On success
/// `*repeated` is a handle to free with `rfq_schedule_free`; on failure it is null.
///
/// # Safety
///
/// `schedule` must be a handle of a schedule, and `repeated` must point to memory a pointer can
/// be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_schedule_with_repetitions(
    schedule: *const RfqSchedule,
    repetitions: u32,
    repeated: *mut *mut RfqSchedule,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(repeated, "repeated", || {
            let mut repeated = get(schedule, "schedule")?.0.clone();
            repeated.repetitions = repetitions;
            repeated.check()?;
            Ok(RfqSchedule(repeated))
        })
    }
}

/// Frees a schedule. Passing null does nothing.
///
/// # Safety
///
/// `schedule` must be null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_schedule_free(schedule: *mut RfqSchedule) {
    // SAFETY: as the caller guarantees.
    unsafe { free(schedule) }
}

/// Reads a timed schedule from JSON. Free it with `rfq_timed_schedule_free`.
///
/// # Safety
///
/// As for `rfq_hardware_config_read`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_timed_schedule_read(
    text: *const c_char,
    format: RfqFormat,
    schedule: *mut *mut RfqTimedSchedule,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        read(text, schedule, "schedule", |text| {
            let schedule = match format {
                RfqFormat::RFQ_FORMAT_JSON => TimedSchedule::from_json(text)?,
                _ => return Err(get_format_error("a timed schedule", "JSON", format)),
            };
            Ok(RfqTimedSchedule(schedule))
        })
    }
}

/// Writes a timed schedule to `*json`. Free it with `rfq_free_string`.
///
/// # Safety
///
/// `schedule` must be a handle of a timed schedule, and `json` must point to memory a pointer can
/// be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_timed_schedule_to_json(
    schedule: *const RfqTimedSchedule,
    json: *mut *mut c_char,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe { to_json(schedule, "schedule", json, |schedule| &schedule.0) }
}

/// Frees a timed schedule. Passing null does nothing.
///
/// # Safety
///
/// `schedule` must be null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_timed_schedule_free(schedule: *mut RfqTimedSchedule) {
    // SAFETY: as the caller guarantees.
    unsafe { free(schedule) }
}

/// Writes compiled instructions to `*json`: an object from cluster name to that cluster's
/// instructions, and beside them, under `generic`, what to set the local oscillators outside the
/// clusters to, if any. Free it with `rfq_free_string`.
///
/// # Safety
///
/// `compiled` must be a handle of compiled instructions, and `json` must point to memory a pointer
/// can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_compiled_instructions_to_json(
    compiled: *const RfqCompiledInstructions,
    json: *mut *mut c_char,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe { to_json(compiled, "compiled", json, |compiled| &compiled.compiled) }
}

/// Writes to `*instructions` a handle of the instructions of the cluster `name`, which
/// `rfq_qblox_prepare` takes. Free it with `rfq_cluster_instructions_free`. Fails with
/// `RFQ_INVALID_INPUT`, and writes null, if no such cluster was compiled for.
///
/// # Safety
///
/// `compiled` must be a handle of compiled instructions, `name` a zero-terminated string, and
/// `instructions` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_compiled_instructions_get_cluster(
    compiled: *const RfqCompiledInstructions,
    name: *const c_char,
    instructions: *mut *mut RfqClusterInstructions,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(instructions, "instructions", || {
            let compiled = get(compiled, "compiled")?;
            let name = get_text(name, "name")?;
            let Some(cluster) = compiled.compiled.clusters.get(name) else {
                return Err(get_cluster_error(name, &compiled.compiled));
            };
            Ok(RfqClusterInstructions(cluster.clone()))
        })
    }
}

/// Writes to `*count` how many clusters were compiled for.
///
/// # Safety
///
/// `compiled` must be a handle of compiled instructions, and `count` must point to memory a
/// `size_t` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_compiled_instructions_get_name_count(
    compiled: *const RfqCompiledInstructions,
    count: *mut usize,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        let compiled = unsafe { get(compiled, "compiled") }?;
        if count.is_null() {
            return Err(get_null_error("count"));
        }
        // SAFETY: `count` is not null, and the caller guarantees it can be written to.
        unsafe { count.write(compiled.names.len()) };
        Ok(())
    }))
}

/// Writes to `*name` the name of the cluster at `index`, from 0, which
/// `rfq_compiled_instructions_get_cluster` takes. The string is valid until the instructions are
/// freed.
///
/// # Safety
///
/// `compiled` must be a handle of compiled instructions, and `name` must point to memory a pointer
/// can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_compiled_instructions_get_name(
    compiled: *const RfqCompiledInstructions,
    index: usize,
    name: *mut *const c_char,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        let compiled = unsafe { get(compiled, "compiled") }?;
        if name.is_null() {
            return Err(get_null_error("name"));
        }
        let found = compiled
            .names
            .get(index)
            .ok_or_else(|| get_index_error(index, "clusters number", compiled.names.len()))?;
        // SAFETY: `name` is not null, and the caller guarantees it can be written to.
        unsafe { name.write(found.as_ptr()) };
        Ok(())
    }))
}

/// Writes to `*count` how many settings there are of the local oscillators outside the clusters.
///
/// # Safety
///
/// As for `rfq_compiled_instructions_get_name_count`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_compiled_instructions_get_generic_count(
    compiled: *const RfqCompiledInstructions,
    count: *mut usize,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        let compiled = unsafe { get(compiled, "compiled") }?;
        if count.is_null() {
            return Err(get_null_error("count"));
        }
        // SAFETY: `count` is not null, and the caller guarantees it can be written to.
        unsafe { count.write(compiled.generic.len()) };
        Ok(())
    }))
}

/// Writes the setting at `index`, from 0, of the local oscillators outside the clusters: to
/// `*name` what is set, `lo0.frequency`, in hertz, or `lo0.power`, and to `*value` what to set it
/// to. The string is valid until the instructions are freed.
///
/// # Safety
///
/// `compiled` must be a handle of compiled instructions, and `name` and `value` must point to
/// memory a pointer and a double can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_compiled_instructions_get_generic(
    compiled: *const RfqCompiledInstructions,
    index: usize,
    name: *mut *const c_char,
    value: *mut f64,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        let compiled = unsafe { get(compiled, "compiled") }?;
        if name.is_null() || value.is_null() {
            return Err(get_null_error("name' or 'value"));
        }
        let (setting, number) = compiled
            .generic
            .get(index)
            .ok_or_else(|| get_index_error(index, "settings number", compiled.generic.len()))?;
        // SAFETY: neither is null, and the caller guarantees they can be written to.
        unsafe {
            name.write(setting.as_ptr());
            value.write(*number);
        }
        Ok(())
    }))
}

/// Frees compiled instructions. Passing null does nothing.
///
/// # Safety
///
/// `compiled` must be null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_compiled_instructions_free(compiled: *mut RfqCompiledInstructions) {
    // SAFETY: as the caller guarantees.
    unsafe { free(compiled) }
}

/// Reads one cluster's instructions from JSON, as `rfq_cluster_instructions_to_json` writes them.
/// An attribute they do not have, or one of the wrong type, is `RFQ_INVALID_INPUT`. Free them with
/// `rfq_cluster_instructions_free`.
///
/// # Safety
///
/// As for `rfq_hardware_config_read`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_cluster_instructions_read(
    text: *const c_char,
    format: RfqFormat,
    instructions: *mut *mut RfqClusterInstructions,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        read(text, instructions, "instructions", |text| {
            let instructions = match format {
                RfqFormat::RFQ_FORMAT_JSON => read_instructions(text)?,
                _ => return Err(get_format_error("a cluster's instructions", "JSON", format)),
            };
            Ok(RfqClusterInstructions(instructions))
        })
    }
}

/// Reads what a sequencer runs from JSON, in the layout of qblox-instruments' sequence files:
/// `program`, and `waveforms`, `weights` and `acquisitions` by name, each of which may be left
/// out; one that is `null` counts as left out. It is checked as `rfq_sequence_new` checks it. An attribute a sequence lacks, a name that
/// is given twice and a list where an object belongs are refused. Free it with
/// `rfq_sequence_free`.
///
/// # Safety
///
/// As for `rfq_hardware_config_read`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_sequence_read(
    text: *const c_char,
    format: RfqFormat,
    sequence: *mut *mut RfqSequence,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        read(text, sequence, "sequence", |text| {
            let sequence = match format {
                RfqFormat::RFQ_FORMAT_JSON => Sequence::from_json(text)?,
                _ => return Err(get_format_error("a sequence", "JSON", format)),
            };
            Ok(RfqSequence(sequence))
        })
    }
}

/// Writes one cluster's instructions to `*json`. Free it with `rfq_free_string`.
///
/// # Safety
///
/// `instructions` must be a handle of a cluster's instructions, and `json` must point to memory a
/// pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_cluster_instructions_to_json(
    instructions: *const RfqClusterInstructions,
    json: *mut *mut c_char,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        to_json(instructions, "instructions", json, |instructions| {
            &instructions.0
        })
    }
}

/// Frees a cluster's instructions. Passing null does nothing.
///
/// # Safety
///
/// `instructions` must be null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_cluster_instructions_free(instructions: *mut RfqClusterInstructions) {
    // SAFETY: as the caller guarantees.
    unsafe { free(instructions) }
}

/// Reads text into a boxed `H`, written to `*output`, which is null if it fails.
///
/// # Safety
///
/// `text` must be null or a zero-terminated string, and `output` null or point to memory a pointer
/// can be written to.
unsafe fn read<H>(
    text: *const c_char,
    output: *mut *mut H,
    name: &str,
    parse: impl FnOnce(&str) -> Result<H>,
) -> RfqStatus {
    // SAFETY: as the caller guarantees.
    unsafe { put(output, name, || parse(get_text(text, "text")?)) }
}

/// Makes a value, and writes it boxed to `*output`, or null if it cannot be made.
///
/// # Safety
///
/// `output` must be null or point to memory a pointer can be written to.
// `T` is whatever type the handle is of. `Box` puts the value where it stays put until `free`, and
// `into_raw` gives C the pointer to it without dropping it.
pub(crate) unsafe fn put<T>(
    output: *mut *mut T,
    name: &str,
    make: impl FnOnce() -> Result<T>,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        if output.is_null() {
            return Err(get_null_error(name));
        }
        // SAFETY: `output` is not null, and the caller guarantees it can be written to.
        unsafe { *output = ptr::null_mut() };
        let value = Box::into_raw(Box::new(make()?));
        // SAFETY: as above.
        unsafe { *output = value };
        Ok(())
    }))
}

/// Borrows what a handle holds.
///
/// # Safety
///
/// `handle` must be null or a live handle that outlives `'a`.
// `H` is whatever type the handle is of. The compiler cannot tell how long `'a` is behind a raw
// pointer, so the caller of this function answers for it.
pub(crate) unsafe fn get<'a, H>(handle: *const H, name: &str) -> Result<&'a H> {
    // SAFETY: as the caller guarantees.
    unsafe { handle.as_ref() }.ok_or_else(|| get_null_error(name))
}

/// Writes to `*json` the part of a handle that `value` picks.
///
/// # Safety
///
/// `handle` must be null or a live handle, and `json` null or point to memory a pointer can be
/// written to.
unsafe fn to_json<H, T: Serialize>(
    handle: *const H,
    name: &str,
    json: *mut *mut c_char,
    value: impl FnOnce(&H) -> &T,
) -> RfqStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(handle, name) }?;
        // SAFETY: as the caller guarantees.
        unsafe { set_json(json, "json", value(handle)) }
    }))
}

/// Frees a handle. Passing null does nothing.
///
/// # Safety
///
/// `handle` must be null or a handle that was boxed by this library and not freed before.
pub(crate) unsafe fn free<H>(handle: *mut H) {
    if handle.is_null() {
        return;
    }
    // SAFETY: as the caller guarantees.
    // `from_raw` takes back the `Box` that `into_raw` gave away, so that dropping it frees it.
    let handle = unsafe { Box::from_raw(handle) };
    // Dropping a handle only frees memory or closes a connection, but nothing may unwind into the
    // caller.
    let _ = run(AssertUnwindSafe(move || {
        drop(handle);
        Ok(())
    }));
}

/// The error of text in a format that `what` is not read from.
fn get_format_error(what: &str, formats: &str, format: RfqFormat) -> Error {
    let format = match format {
        RfqFormat::RFQ_FORMAT_JSON => "JSON",
        RfqFormat::RFQ_FORMAT_YAML => "YAML",
        RfqFormat::RFQ_FORMAT_TOML => "TOML",
    };
    let message = format!("{what} is read from {formats}, not from {format}");
    Error::new(ErrorKind::InvalidInput, message)
}

/// The error of a cluster that nothing was compiled for.
fn get_cluster_error(name: &str, compiled: &CompiledInstructions) -> Error {
    let names: Vec<&String> = compiled.clusters.keys().collect();
    let message = format!("no cluster '{name}' was compiled for; there are {names:?}");
    Error::new(ErrorKind::InvalidInput, message)
}

/// Reads a cluster's instructions, refusing an attribute they do not have, which their type alone
/// would ignore.
fn read_instructions(text: &str) -> Result<ClusterInstructions> {
    let given: Value = serde_json::from_str(text).map_err(get_instructions_error)?;
    let instructions: ClusterInstructions =
        serde_json::from_value(given.clone()).map_err(get_instructions_error)?;
    // What the type kept of the text: an attribute it lacks was ignored.
    let written = serde_json::to_value(&instructions).map_err(get_instructions_error)?;
    if let Some(path) = find_unknown(&given, &written) {
        let fault = format!("they have no attribute {path}");
        return Err(get_instructions_error(fault));
    }
    Ok(instructions)
}

/// The error of a cluster's instructions that cannot be read; `fault` is anything that can be
/// shown, as `str()` shows it in Python.
fn get_instructions_error(fault: impl Display) -> Error {
    let message = format!("the cluster's instructions cannot be read: {fault}");
    Error::new(ErrorKind::InvalidInput, message)
}

/// The path of the first attribute of `given` that `written` lacks. One that is null is taken to
/// be left out.
fn find_unknown(given: &Value, written: &Value) -> Option<String> {
    match (given, written) {
        (Value::Object(given), Value::Object(written)) => find_unknown_in_object(given, written),
        (Value::Array(given), Value::Array(written)) => find_unknown_in_array(given, written),
        _ => None,
    }
}

/// As `find_unknown`, for the attributes of an object.
fn find_unknown_in_object(
    given: &Map<String, Value>,
    written: &Map<String, Value>,
) -> Option<String> {
    for (key, value) in given {
        let Some(found) = written.get(key) else {
            if value.is_null() {
                continue;
            }
            return Some(key.clone());
        };
        if let Some(path) = find_unknown(value, found) {
            return Some(format!("{key}/{path}"));
        }
    }
    None
}

/// As `find_unknown`, for the elements of an array.
fn find_unknown_in_array(given: &[Value], written: &[Value]) -> Option<String> {
    for (index, (value, found)) in given.iter().zip(written).enumerate() {
        if let Some(path) = find_unknown(value, found) {
            return Some(format!("{index}/{path}"));
        }
    }
    None
}
