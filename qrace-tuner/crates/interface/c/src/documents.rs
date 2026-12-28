// This code is part of rfqontrol-tuner.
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

//! Documents across the boundary: the configurations a session is opened with, and device states.
//!
//! A document is read from text into a handle, and checked as it is read, so that no handle holds one that
//! is wrong. A session is opened with handles, and gives its device state as one. A handle is freed with
//! the `_free` function of its type, and written back as JSON with its `_to_json` function.

use std::ffi::c_char;

use rfqontrol::qblox::HardwareConfig;
use rfqontrol_tuner::{DeviceConfig, DeviceState, Error, Format, NodeConfig, SpiConfig};
use serde::Serialize;

use crate::{RfqTunerStatus, clear_output, free, get, get_text, put, run, set_text};

/// How the text of a document is written. Defined alike in `rfqontrol.h` and `rfqontrol_twin.h`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum RfqFormat {
    RFQ_FORMAT_JSON = 0,
    RFQ_FORMAT_YAML = 1,
    RFQ_FORMAT_TOML = 2,
}

/// tergite-tuner's `device_config.toml`, checked.
// Each handle is a type of its own around the Rust value, which C sees only as a pointer.
pub struct RfqTunerDeviceConfig(pub(crate) DeviceConfig);

/// tergite-tuner's `node_config.toml`, checked.
pub struct RfqTunerNodeConfig(pub(crate) NodeConfig);

/// tergite-tuner's `spi_config.toml`, checked.
pub struct RfqTunerSpiConfig(pub(crate) SpiConfig);

/// A qblox-scheduler hardware configuration, checked as rfqontrol checks it.
pub struct RfqTunerHardwareConfig(pub(crate) HardwareConfig);

/// The device state, as tergite-tuner's `results.json`: each element's values, and its status per node.
pub struct RfqTunerDeviceState(pub(crate) DeviceState);

/// Reads a device configuration from TOML or JSON text, and checks it.
///
/// On success `*config` is a handle to free with `rfq_tuner_device_config_free`; on failure it is null.
/// Text that is not a device configuration, or a format it is not read from, is `RFQ_TUNER_INVALID_INPUT`.
///
/// # Safety
///
/// `text` is a zero-terminated string, `format` one of `RfqFormat`, and `config` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_device_config_read(
    text: *const c_char,
    format: RfqFormat,
    config: *mut *mut RfqTunerDeviceConfig,
) -> RfqTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(config, "config", || {
            let format = get_format(format, "a device configuration")?;
            Ok(RfqTunerDeviceConfig(DeviceConfig::parse(
                get_text(text, "text")?,
                format,
            )?))
        })
    }
}

/// Writes a device configuration to `*json`, each element with its `all` section under it. Free it with
/// `rfq_tuner_free_string`.
///
/// # Safety
///
/// `config` is a handle from `rfq_tuner_device_config_read`, and `json` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_device_config_to_json(
    config: *const RfqTunerDeviceConfig,
    json: *mut *mut c_char,
) -> RfqTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe { to_json(config, "config", json, |config| &config.0) }
}

/// Frees a device configuration. Null is ignored.
///
/// # Safety
///
/// `config` is null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_device_config_free(config: *mut RfqTunerDeviceConfig) {
    // SAFETY: as the caller guarantees.
    unsafe { free(config) }
}

/// Reads a node configuration from TOML or JSON text, as `rfq_tuner_device_config_read` reads a device
/// configuration. Free it with `rfq_tuner_node_config_free`.
///
/// # Safety
///
/// As for `rfq_tuner_device_config_read`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_node_config_read(
    text: *const c_char,
    format: RfqFormat,
    config: *mut *mut RfqTunerNodeConfig,
) -> RfqTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(config, "config", || {
            let format = get_format(format, "a node configuration")?;
            Ok(RfqTunerNodeConfig(NodeConfig::parse(
                get_text(text, "text")?,
                format,
            )?))
        })
    }
}

/// Writes a node configuration to `*json`. Free it with `rfq_tuner_free_string`.
///
/// # Safety
///
/// `config` is a handle from `rfq_tuner_node_config_read`, and `json` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_node_config_to_json(
    config: *const RfqTunerNodeConfig,
    json: *mut *mut c_char,
) -> RfqTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe { to_json(config, "config", json, |config| &config.0) }
}

/// Frees a node configuration. Null is ignored.
///
/// # Safety
///
/// `config` is null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_node_config_free(config: *mut RfqTunerNodeConfig) {
    // SAFETY: as the caller guarantees.
    unsafe { free(config) }
}

/// Reads an SPI configuration from TOML or JSON text, as `rfq_tuner_device_config_read` reads a device
/// configuration: each DAC's module, number, ramp and limit, in their ranges. Free it with
/// `rfq_tuner_spi_config_free`.
///
/// # Safety
///
/// As for `rfq_tuner_device_config_read`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_spi_config_read(
    text: *const c_char,
    format: RfqFormat,
    config: *mut *mut RfqTunerSpiConfig,
) -> RfqTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(config, "config", || {
            let format = get_format(format, "an SPI configuration")?;
            Ok(RfqTunerSpiConfig(SpiConfig::parse(
                get_text(text, "text")?,
                format,
            )?))
        })
    }
}

/// Writes an SPI configuration to `*json`, each DAC with its ramp and limit. Free it with
/// `rfq_tuner_free_string`.
///
/// # Safety
///
/// `config` is a handle from `rfq_tuner_spi_config_read`, and `json` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_spi_config_to_json(
    config: *const RfqTunerSpiConfig,
    json: *mut *mut c_char,
) -> RfqTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe { to_json(config, "config", json, |config| &config.0) }
}

/// Frees an SPI configuration. Null is ignored.
///
/// # Safety
///
/// `config` is null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_spi_config_free(config: *mut RfqTunerSpiConfig) {
    // SAFETY: as the caller guarantees.
    unsafe { free(config) }
}

/// Reads a hardware configuration from JSON or YAML text, and checks it as rfqontrol's
/// `rfq_hardware_config_read` does. Free it with `rfq_tuner_hardware_config_free`.
///
/// # Safety
///
/// As for `rfq_tuner_device_config_read`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_hardware_config_read(
    text: *const c_char,
    format: RfqFormat,
    config: *mut *mut RfqTunerHardwareConfig,
) -> RfqTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(config, "config", || {
            let text = get_text(text, "text")?;
            let config = match format {
                RfqFormat::RFQ_FORMAT_JSON => HardwareConfig::from_json(text)?,
                RfqFormat::RFQ_FORMAT_YAML => HardwareConfig::from_yaml(text)?,
                RfqFormat::RFQ_FORMAT_TOML => {
                    return Err(Error::invalid_input(
                        "a hardware configuration is read from JSON or YAML, not TOML",
                    ));
                }
            };
            Ok(RfqTunerHardwareConfig(config))
        })
    }
}

/// Writes a hardware configuration to `*json`. Free it with `rfq_tuner_free_string`.
///
/// # Safety
///
/// `config` is a handle from `rfq_tuner_hardware_config_read`, and `json` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_hardware_config_to_json(
    config: *const RfqTunerHardwareConfig,
    json: *mut *mut c_char,
) -> RfqTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe { to_json(config, "config", json, |config| &config.0) }
}

/// Frees a hardware configuration. Null is ignored.
///
/// # Safety
///
/// `config` is null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_hardware_config_free(config: *mut RfqTunerHardwareConfig) {
    // SAFETY: as the caller guarantees.
    unsafe { free(config) }
}

/// Reads a device state from JSON, as a run's `results.json`, or TOML text, and checks it: its elements'
/// values, and each status `calibrated` or `not_calibrated`. Free it with `rfq_tuner_device_state_free`.
///
/// # Safety
///
/// As for `rfq_tuner_device_config_read`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_device_state_read(
    text: *const c_char,
    format: RfqFormat,
    state: *mut *mut RfqTunerDeviceState,
) -> RfqTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(state, "state", || {
            let format = get_format(format, "a device state")?;
            Ok(RfqTunerDeviceState(DeviceState::parse(
                get_text(text, "text")?,
                format,
            )?))
        })
    }
}

/// Writes a device state to `*json`, as a run's `results.json`. Free it with `rfq_tuner_free_string`.
///
/// # Safety
///
/// `state` is a handle of a device state, and `json` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_device_state_to_json(
    state: *const RfqTunerDeviceState,
    json: *mut *mut c_char,
) -> RfqTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe { to_json(state, "state", json, |state| &state.0) }
}

/// Frees a device state. Null is ignored.
///
/// # Safety
///
/// `state` is null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_device_state_free(state: *mut RfqTunerDeviceState) {
    // SAFETY: as the caller guarantees.
    unsafe { free(state) }
}

/// The format of the tuner's own documents, which are not read from YAML.
pub(crate) fn get_format(format: RfqFormat, what: &str) -> Result<Format, Error> {
    match format {
        RfqFormat::RFQ_FORMAT_JSON => Ok(Format::Json),
        RfqFormat::RFQ_FORMAT_TOML => Ok(Format::Toml),
        RfqFormat::RFQ_FORMAT_YAML => Err(Error::invalid_input(format!(
            "{what} is read from TOML or JSON, not YAML"
        ))),
    }
}

/// Writes what a handle holds to `*json`.
///
/// # Safety
///
/// `handle` is null or a live handle; `json` is null or can be written to.
// `H` is any handle's type, and `T` what it holds, which `value` borrows from it: `T: Serialize` says that it
// can be written as JSON.
pub(crate) unsafe fn to_json<H, T: Serialize>(
    handle: *const H,
    name: &str,
    json: *mut *mut c_char,
    value: impl FnOnce(&H) -> &T,
) -> RfqTunerStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        unsafe { clear_output(json, "json") }?;
        // SAFETY: as the caller guarantees.
        let handle = unsafe { get(handle, name) }?;
        let text = serde_json::to_string(value(handle))
            .map_err(|error| Error::invalid_input(format!("cannot be written as JSON: {error}")))?;
        // SAFETY: as the caller guarantees.
        unsafe { set_text(json, "json", &text) }
    })
}
