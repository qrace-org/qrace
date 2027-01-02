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

//! What a session is opened with, as a handle with a function for each thing to say. A field added later is one
//! more function, so that a program built against an older library goes on working.

use std::collections::BTreeMap;
use std::ffi::c_char;
use std::path::PathBuf;
use std::time::Duration;

use qrace_tuner::{Error, SessionConfig};

use crate::documents::{
    QraceTunerDeviceConfig, QraceTunerDeviceState, QraceTunerHardwareConfig, QraceTunerLimits,
    QraceTunerNodeConfig, QraceTunerSpiConfig,
};
use crate::{QraceTunerStatus, free, get, get_text, get_texts, put, run};

/// What a session is opened with: the qubits, the configurations, and where the instruments are. It is set up
/// by one thread at a time.
pub struct QraceTunerSessionConfig(pub(crate) SessionConfig);

/// Makes the configuration of a session for these qubits, numbered from 0 in this order in the device file.
/// The address of each cluster of the hardware configuration is still to be added. The documents are copied:
/// they may be freed once it returns. Free it with `qrace_tuner_session_config_free`.
///
/// # Safety
///
/// `qubits` points to `qubit_count` zero-terminated strings; `device_config` and `hardware_config` are live
/// handles of their types; `config` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_session_config_new(
    qubits: *const *const c_char,
    qubit_count: usize,
    device_config: *const QraceTunerDeviceConfig,
    hardware_config: *const QraceTunerHardwareConfig,
    config: *mut *mut QraceTunerSessionConfig,
) -> QraceTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(config, "config", || {
            Ok(QraceTunerSessionConfig(SessionConfig {
                qubits: get_texts(qubits, qubit_count, "qubits")?,
                couplers: Vec::new(),
                spi: None,
                spi_port: None,
                device: get(device_config, "device_config")?.0.clone(),
                nodes: Default::default(),
                hardware: get(hardware_config, "hardware_config")?.0.clone(),
                clusters: BTreeMap::new(),
                start: None,
                output: None,
                timeout: SessionConfig::DEFAULT_TIMEOUT,
                depends_on: BTreeMap::new(),
                limits: None,
            }))
        })
    }
}

/// Says at which address a cluster of the hardware configuration is, `HOST` or `HOST:PORT`.
///
/// # Safety
///
/// `config` is a live configuration, and `name` and `address` are zero-terminated strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_session_config_add_cluster(
    config: *mut QraceTunerSessionConfig,
    name: *const c_char,
    address: *const c_char,
) -> QraceTunerStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let (config, name, address) = unsafe {
            (
                get_mut(config)?,
                get_text(name, "name")?,
                get_text(address, "address")?,
            )
        };
        let is_second = config.clusters.contains_key(name);
        refuse_second(is_second, &format!("the cluster {name}"))?;
        (config.clusters).insert(name.to_owned(), address.to_owned());
        Ok(())
    })
}

/// Sets how each node is run, in place of the defaults.
///
/// # Safety
///
/// `config` is a live configuration, and `node_config` a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_session_config_set_node_config(
    config: *mut QraceTunerSessionConfig,
    node_config: *const QraceTunerNodeConfig,
) -> QraceTunerStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        unsafe { get_mut(config)?.nodes = get(node_config, "node_config")?.0.clone() };
        Ok(())
    })
}

/// Sets the couplers to tune, each of two of the qubits. They need `qrace_tuner_session_config_set_spi`.
///
/// # Safety
///
/// `config` is a live configuration, and `couplers` points to `coupler_count` zero-terminated strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_session_config_set_couplers(
    config: *mut QraceTunerSessionConfig,
    couplers: *const *const c_char,
    coupler_count: usize,
) -> QraceTunerStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        unsafe { get_mut(config)?.couplers = get_texts(couplers, coupler_count, "couplers")? };
        Ok(())
    })
}

/// Sets where the couplers' currents come from: which DAC biases each, and the port of the SPI rack, a serial
/// port or `socket://HOST:PORT`.
///
/// # Safety
///
/// `config` is a live configuration, `spi_config` a live handle, and `spi_port` a zero-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_session_config_set_spi(
    config: *mut QraceTunerSessionConfig,
    spi_config: *const QraceTunerSpiConfig,
    spi_port: *const c_char,
) -> QraceTunerStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let (config, spi, port) = unsafe {
            (
                get_mut(config)?,
                get(spi_config, "spi_config")?,
                get_text(spi_port, "spi_port")?,
            )
        };
        config.spi = Some(spi.0.clone());
        config.spi_port = Some(port.to_owned());
        Ok(())
    })
}

/// Sets what an earlier session found, laid over the device configuration.
///
/// # Safety
///
/// `config` is a live configuration, and `start` a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_session_config_set_start(
    config: *mut QraceTunerSessionConfig,
    start: *const QraceTunerDeviceState,
) -> QraceTunerStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        unsafe { get_mut(config)?.start = Some(get(start, "start")?.0.clone()) };
        Ok(())
    })
}

/// Sets the folder that what the session measures and finds is written to. Nothing is written without one.
///
/// # Safety
///
/// `config` is a live configuration, and `output` a zero-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_session_config_set_output(
    config: *mut QraceTunerSessionConfig,
    output: *const c_char,
) -> QraceTunerStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        unsafe { get_mut(config)?.output = Some(PathBuf::from(get_text(output, "output")?)) };
        Ok(())
    })
}

/// Sets how long a cluster may take to answer, and to run a program beyond how long it plays: 60,000 ms if
/// this is not called.
///
/// # Safety
///
/// `config` is a live configuration.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_session_config_set_timeout(
    config: *mut QraceTunerSessionConfig,
    timeout_ms: u64,
) -> QraceTunerStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let config = unsafe { get_mut(config) }?;
        if timeout_ms == 0 {
            return Err(Error::invalid_input("the timeout is 0 ms, not from 1 ms"));
        }
        config.timeout = Duration::from_millis(timeout_ms);
        Ok(())
    })
}

/// Sets the nodes that `node` runs after, in place of those it runs after in the graph.
///
/// # Safety
///
/// `config` is a live configuration, `node` a zero-terminated string, and `nodes` points to `node_count`
/// zero-terminated strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_session_config_add_dependency(
    config: *mut QraceTunerSessionConfig,
    node: *const c_char,
    nodes: *const *const c_char,
    node_count: usize,
) -> QraceTunerStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let (config, node, nodes) = unsafe {
            (
                get_mut(config)?,
                get_text(node, "node")?,
                get_texts(nodes, node_count, "nodes")?,
            )
        };
        let is_second = config.depends_on.contains_key(node);
        refuse_second(is_second, &format!("what {node} runs after"))?;
        config.depends_on.insert(node.to_owned(), nodes);
        Ok(())
    })
}

/// Sets how far the session may go: what is beyond a limit fails its node before it is played or set.
///
/// # Safety
///
/// `config` is a live configuration, and `limits` a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_session_config_set_limits(
    config: *mut QraceTunerSessionConfig,
    limits: *const QraceTunerLimits,
) -> QraceTunerStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        unsafe { get_mut(config)?.limits = Some(get(limits, "limits")?.0.clone()) };
        Ok(())
    })
}

/// Frees the configuration of a session. Null is ignored.
///
/// # Safety
///
/// `config` is null, or a configuration `qrace_tuner_session_config_new` gave that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_session_config_free(config: *mut QraceTunerSessionConfig) {
    // SAFETY: as the caller guarantees.
    unsafe { free(config) }
}

/// Borrows a configuration to change it.
///
/// # Safety
///
/// `config` is null or a live configuration that nothing else uses for as long as `'a`.
// `'a`: how long the borrow lasts is the caller's to choose, as a raw pointer says nothing of it.
unsafe fn get_mut<'a>(
    config: *mut QraceTunerSessionConfig,
) -> Result<&'a mut SessionConfig, Error> {
    // SAFETY: as the caller guarantees.
    match unsafe { config.as_mut() } {
        Some(config) => Ok(&mut config.0),
        None => Err(crate::get_null_error("config")),
    }
}

/// Refuses `what` if it was given before.
fn refuse_second(is_second: bool, what: &str) -> Result<(), Error> {
    if is_second {
        return Err(Error::invalid_input(format!("{what} is given twice")));
    }
    Ok(())
}
