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

//! Documents across the boundary: the configurations a session is opened with, and device states.
//!
//! A document is read from text into a handle, and checked as it is read, so that no handle holds one that
//! is wrong. A session is opened with handles, and gives its device state as one. A handle is freed with
//! the `_free` function of its type, and written back as JSON with its `_to_json` function.

use std::ffi::c_char;

use qrace_control::qblox::HardwareConfig;
use qrace_control::spirack::SpiConfig;
use qrace_tuner::{DeviceConfig, DeviceState, Error, Format, Limits, NodeConfig, parse_spi_config};
use serde::Serialize;

use crate::{QraceTunerStatus, clear_output, free, get, get_text, put, run, set_text};

/// How the text of a document is written. Defined alike in `qrace_control.h` and `qrace_twin.h`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum QraceControlFormat {
    QRACE_CONTROL_FORMAT_JSON = 0,
    QRACE_CONTROL_FORMAT_YAML = 1,
    QRACE_CONTROL_FORMAT_TOML = 2,
}

/// tergite-tuner's `device_config.toml`, checked.
// Each handle is a type of its own around the Rust value, which C sees only as a pointer.
pub struct QraceTunerDeviceConfig(pub(crate) DeviceConfig);

/// tergite-tuner's `node_config.toml`, checked.
pub struct QraceTunerNodeConfig(pub(crate) NodeConfig);

/// tergite-tuner's `spi_config.toml`, checked.
pub struct QraceTunerSpiConfig(pub(crate) SpiConfig);

/// A qblox-scheduler hardware configuration, checked as qrace-control checks it.
pub struct QraceTunerHardwareConfig(pub(crate) HardwareConfig);

/// How far a session may go, checked.
pub struct QraceTunerLimits(pub(crate) Limits);

/// The device state, as tergite-tuner's `results.json`: each element's values, and its status per node.
pub struct QraceTunerDeviceState(pub(crate) DeviceState);

/// Reads a device configuration from TOML or JSON text, and checks it.
///
/// On success `*config` is a handle to free with `qrace_tuner_device_config_free`; on failure it is null.
/// Text that is not a device configuration, or a format it is not read from, is `QRACE_TUNER_INVALID_INPUT`.
///
/// # Safety
///
/// `text` is a zero-terminated string, `format` one of `QraceControlFormat`, and `config` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_device_config_read(
    text: *const c_char,
    format: QraceControlFormat,
    config: *mut *mut QraceTunerDeviceConfig,
) -> QraceTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(config, "config", || {
            let format = get_format(format, "a device configuration")?;
            Ok(QraceTunerDeviceConfig(DeviceConfig::parse(
                get_text(text, "text")?,
                format,
            )?))
        })
    }
}

/// Writes a device configuration to `*json`, each element with its `all` section under it. Free it with
/// `qrace_tuner_free_string`.
///
/// # Safety
///
/// `config` is a handle from `qrace_tuner_device_config_read`, and `json` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_device_config_to_json(
    config: *const QraceTunerDeviceConfig,
    json: *mut *mut c_char,
) -> QraceTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe { to_json(config, "config", json, |config| &config.0) }
}

/// Frees a device configuration. Null is ignored.
///
/// # Safety
///
/// `config` is null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_device_config_free(config: *mut QraceTunerDeviceConfig) {
    // SAFETY: as the caller guarantees.
    unsafe { free(config) }
}

/// Reads a node configuration from TOML or JSON text, as `qrace_tuner_device_config_read` reads a device
/// configuration. Free it with `qrace_tuner_node_config_free`.
///
/// # Safety
///
/// As for `qrace_tuner_device_config_read`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_node_config_read(
    text: *const c_char,
    format: QraceControlFormat,
    config: *mut *mut QraceTunerNodeConfig,
) -> QraceTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(config, "config", || {
            let format = get_format(format, "a node configuration")?;
            Ok(QraceTunerNodeConfig(NodeConfig::parse(
                get_text(text, "text")?,
                format,
            )?))
        })
    }
}

/// Writes a node configuration to `*json`. Free it with `qrace_tuner_free_string`.
///
/// # Safety
///
/// `config` is a handle from `qrace_tuner_node_config_read`, and `json` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_node_config_to_json(
    config: *const QraceTunerNodeConfig,
    json: *mut *mut c_char,
) -> QraceTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe { to_json(config, "config", json, |config| &config.0) }
}

/// Frees a node configuration. Null is ignored.
///
/// # Safety
///
/// `config` is null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_node_config_free(config: *mut QraceTunerNodeConfig) {
    // SAFETY: as the caller guarantees.
    unsafe { free(config) }
}

/// Reads an SPI configuration from TOML or JSON text, as `qrace_tuner_device_config_read` reads a device
/// configuration: each DAC's module, number, ramp and limit, in their ranges. Free it with
/// `qrace_tuner_spi_config_free`.
///
/// # Safety
///
/// As for `qrace_tuner_device_config_read`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_spi_config_read(
    text: *const c_char,
    format: QraceControlFormat,
    config: *mut *mut QraceTunerSpiConfig,
) -> QraceTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(config, "config", || {
            let format = get_format(format, "an SPI configuration")?;
            Ok(QraceTunerSpiConfig(parse_spi_config(
                get_text(text, "text")?,
                format,
            )?))
        })
    }
}

/// Writes an SPI configuration to `*json`, each DAC with its ramp and limit. Free it with
/// `qrace_tuner_free_string`.
///
/// # Safety
///
/// `config` is a handle from `qrace_tuner_spi_config_read`, and `json` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_spi_config_to_json(
    config: *const QraceTunerSpiConfig,
    json: *mut *mut c_char,
) -> QraceTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe { to_json(config, "config", json, |config| &config.0) }
}

/// Frees an SPI configuration. Null is ignored.
///
/// # Safety
///
/// `config` is null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_spi_config_free(config: *mut QraceTunerSpiConfig) {
    // SAFETY: as the caller guarantees.
    unsafe { free(config) }
}

/// Reads a hardware configuration from JSON or YAML text, and checks it as qrace-control's
/// `qrace_control_hardware_config_read` does. Free it with `qrace_tuner_hardware_config_free`.
///
/// # Safety
///
/// As for `qrace_tuner_device_config_read`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_hardware_config_read(
    text: *const c_char,
    format: QraceControlFormat,
    config: *mut *mut QraceTunerHardwareConfig,
) -> QraceTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(config, "config", || {
            let text = get_text(text, "text")?;
            let config = match format {
                QraceControlFormat::QRACE_CONTROL_FORMAT_JSON => HardwareConfig::from_json(text)?,
                QraceControlFormat::QRACE_CONTROL_FORMAT_YAML => HardwareConfig::from_yaml(text)?,
                QraceControlFormat::QRACE_CONTROL_FORMAT_TOML => {
                    return Err(Error::invalid_input(
                        "a hardware configuration is read from JSON or YAML, not TOML",
                    ));
                }
            };
            Ok(QraceTunerHardwareConfig(config))
        })
    }
}

/// Writes a hardware configuration to `*json`. Free it with `qrace_tuner_free_string`.
///
/// # Safety
///
/// `config` is a handle from `qrace_tuner_hardware_config_read`, and `json` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_hardware_config_to_json(
    config: *const QraceTunerHardwareConfig,
    json: *mut *mut c_char,
) -> QraceTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe { to_json(config, "config", json, |config| &config.0) }
}

/// Frees a hardware configuration. Null is ignored.
///
/// # Safety
///
/// `config` is null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_hardware_config_free(config: *mut QraceTunerHardwareConfig) {
    // SAFETY: as the caller guarantees.
    unsafe { free(config) }
}

/// Reads limits from TOML or JSON text, as `qrace_tuner_device_config_read` reads a device
/// configuration. Free them with `qrace_tuner_limits_free`.
///
/// # Safety
///
/// As for `qrace_tuner_device_config_read`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_limits_read(
    text: *const c_char,
    format: QraceControlFormat,
    limits: *mut *mut QraceTunerLimits,
) -> QraceTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(limits, "limits", || {
            let format = get_format(format, "limits")?;
            Ok(QraceTunerLimits(Limits::parse(
                get_text(text, "text")?,
                format,
            )?))
        })
    }
}

/// Writes limits to `*json`. Free it with `qrace_tuner_free_string`.
///
/// # Safety
///
/// `limits` is a handle from `qrace_tuner_limits_read`, and `json` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_limits_to_json(
    limits: *const QraceTunerLimits,
    json: *mut *mut c_char,
) -> QraceTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe { to_json(limits, "limits", json, |limits| &limits.0) }
}

/// Frees limits. Null is ignored.
///
/// # Safety
///
/// `limits` is null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_limits_free(limits: *mut QraceTunerLimits) {
    // SAFETY: as the caller guarantees.
    unsafe { free(limits) }
}

/// Reads a device state from JSON, as a run's `results.json`, or TOML text, and checks it: its elements'
/// values, and each status `calibrated` or `not_calibrated`. Free it with `qrace_tuner_device_state_free`.
///
/// # Safety
///
/// As for `qrace_tuner_device_config_read`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_device_state_read(
    text: *const c_char,
    format: QraceControlFormat,
    state: *mut *mut QraceTunerDeviceState,
) -> QraceTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(state, "state", || {
            let format = get_format(format, "a device state")?;
            Ok(QraceTunerDeviceState(DeviceState::parse(
                get_text(text, "text")?,
                format,
            )?))
        })
    }
}

/// Writes a device state to `*json`, as a run's `results.json`. Free it with `qrace_tuner_free_string`.
///
/// # Safety
///
/// `state` is a handle of a device state, and `json` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_device_state_to_json(
    state: *const QraceTunerDeviceState,
    json: *mut *mut c_char,
) -> QraceTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe { to_json(state, "state", json, |state| &state.0) }
}

/// Writes a device state to `*toml` as a calibration seed file, `calibration.seed.toml`, which qrace-runner starts from.
/// The couplers are numbered from 0, in the order of their names. Free it with `qrace_tuner_free_string`.
///
/// # Safety
///
/// `state` is a handle of a device state, and `toml` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_device_state_to_calibration_seed(
    state: *const QraceTunerDeviceState,
    toml: *mut *mut c_char,
) -> QraceTunerStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        unsafe { clear_output(toml, "toml") }?;
        // SAFETY: as the caller guarantees.
        let state = unsafe { get(state, "state") }?;
        let text = state.0.to_calibration_seed()?;
        // SAFETY: as the caller guarantees.
        unsafe { set_text(toml, "toml", &text) }
    })
}

/// Frees a device state. Null is ignored.
///
/// # Safety
///
/// `state` is null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_device_state_free(state: *mut QraceTunerDeviceState) {
    // SAFETY: as the caller guarantees.
    unsafe { free(state) }
}

/// The format of the tuner's own documents, which are not read from YAML.
pub(crate) fn get_format(format: QraceControlFormat, what: &str) -> Result<Format, Error> {
    match format {
        QraceControlFormat::QRACE_CONTROL_FORMAT_JSON => Ok(Format::Json),
        QraceControlFormat::QRACE_CONTROL_FORMAT_TOML => Ok(Format::Toml),
        QraceControlFormat::QRACE_CONTROL_FORMAT_YAML => Err(Error::invalid_input(format!(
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
) -> QraceTunerStatus {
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
