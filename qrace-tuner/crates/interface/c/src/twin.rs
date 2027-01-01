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

//! The digital twin of the instruments, the wiring and the chip, for a caller to tune a chip that is not there.
//! It is qrace-control's, as `qrace-twin-ffi` starts it, with the same chip, wiring and options. Built with the `twin`
//! feature.

use std::collections::BTreeMap;
use std::ffi::{CString, c_char};

use qrace_tuner::{Error, ErrorKind};
use qrace_twin::{Chip, Emulators, Format, Options, Twin, Wiring};

use crate::documents::to_json;
use crate::text::get_c_string;
use crate::{
    QraceControlFormat, QraceTunerStatus, free, get, get_optional_text, get_slice, get_text, put,
    run, write,
};

/// A chip of the twin, checked: each value in its range, and its names matching.
pub struct QraceTunerTwinChip(Chip);

/// How the twin's instruments are wired to a chip, checked as far as it can be without the chip and the
/// cluster, which starting a twin checks.
pub struct QraceTunerTwinWiring(Wiring);

/// The type of a module of a twin's cluster.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum QraceTunerModuleType {
    QRACE_TUNER_QCM = 0,
    QRACE_TUNER_QCM_RF = 1,
    QRACE_TUNER_QRM = 2,
    QRACE_TUNER_QRM_RF = 3,
    QRACE_TUNER_QTM = 4,
}

/// A module of a twin's cluster, in a slot.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceTunerModule {
    pub slot: u32,
    pub module_type: QraceTunerModuleType,
}

/// How a twin is started. Zeros and nulls are the defaults.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceTunerTwinOptions {
    /// The name the wiring gives the cluster; `cluster` if null.
    pub cluster: *const c_char,
    /// The cluster's local port; 0 picks a free one.
    pub port: u16,
    /// What the noise starts from, in place of the chip's `noise_seed`; the chip's if null.
    pub seed: *const u64,
    /// `module_count` modules, each in a slot the wiring would give another module. Each other slot the
    /// wiring names gets the module it needs.
    pub modules: *const QraceTunerModule,
    pub module_count: usize,
    /// The answer to `*IDN?`; that of a cluster if null.
    pub idn: *const c_char,
}

/// An SPI rack of a twin, by the name the wiring gives it, and its port, `socket://HOST:PORT`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceTunerRack {
    pub name: *const c_char,
    pub port: *const c_char,
}

/// A running twin.
pub struct QraceTunerTwin {
    // Kept only so that the twin runs for as long as this handle: dropping it stops it.
    _emulators: Emulators,
    cluster: CString,
    racks: Vec<(CString, CString)>,
}

/// Reads a chip of the twin from JSON, YAML or TOML text, and checks it, as qrace-control's `qrace_twin_chip_read`
/// does. Free it with `qrace_tuner_twin_chip_free`.
///
/// # Safety
///
/// `text` is a zero-terminated string, `format` one of `QraceControlFormat`, and `chip` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_twin_chip_read(
    text: *const c_char,
    format: QraceControlFormat,
    chip: *mut *mut QraceTunerTwinChip,
) -> QraceTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(chip, "chip", || {
            let chip = Chip::parse(get_text(text, "text")?, get_format(format)).map_err(invalid)?;
            Ok(QraceTunerTwinChip(chip))
        })
    }
}

/// Writes a chip to `*json`, every attribute of it set. Free it with `qrace_tuner_free_string`.
///
/// # Safety
///
/// `chip` is a handle of a chip, and `json` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_twin_chip_to_json(
    chip: *const QraceTunerTwinChip,
    json: *mut *mut c_char,
) -> QraceTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe { to_json(chip, "chip", json, |chip| &chip.0) }
}

/// Frees a chip. Null is ignored.
///
/// # Safety
///
/// `chip` is null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_twin_chip_free(chip: *mut QraceTunerTwinChip) {
    // SAFETY: as the caller guarantees.
    unsafe { free(chip) }
}

/// Reads a wiring from JSON, YAML or TOML text, as `qrace_tuner_twin_chip_read` reads a chip. Its values are
/// checked as far as they can be without the chip and the cluster, which starting a twin checks. Free it
/// with `qrace_tuner_twin_wiring_free`.
///
/// # Safety
///
/// As for `qrace_tuner_twin_chip_read`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_twin_wiring_read(
    text: *const c_char,
    format: QraceControlFormat,
    wiring: *mut *mut QraceTunerTwinWiring,
) -> QraceTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(wiring, "wiring", || {
            let wiring =
                Wiring::parse(get_text(text, "text")?, get_format(format)).map_err(invalid)?;
            wiring.check_values().map_err(invalid)?;
            Ok(QraceTunerTwinWiring(wiring))
        })
    }
}

/// Writes a wiring to `*json`. Free it with `qrace_tuner_free_string`.
///
/// # Safety
///
/// `wiring` is a handle of a wiring, and `json` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_twin_wiring_to_json(
    wiring: *const QraceTunerTwinWiring,
    json: *mut *mut c_char,
) -> QraceTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe { to_json(wiring, "wiring", json, |wiring| &wiring.0) }
}

/// Frees a wiring. Null is ignored.
///
/// # Safety
///
/// `wiring` is null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_twin_wiring_free(wiring: *mut QraceTunerTwinWiring) {
    // SAFETY: as the caller guarantees.
    unsafe { free(wiring) }
}

/// Starts the digital twin of a chip, its wiring and its instruments, on free local ports. The chip and the
/// wiring are copied: they may be freed once it returns. `options` is null for the defaults. A chip and a
/// wiring that do not fit each other, or a module that does not fit the wiring, are
/// `QRACE_TUNER_INVALID_INPUT`. The twin is the caller's, to stop with `qrace_tuner_twin_stop`.
///
/// # Safety
///
/// `chip` and `wiring` are handles of their types. `options` is null or points to options whose strings are
/// null or zero-terminated, whose `seed` is null or points to a number, whose `modules` points to
/// `module_count` modules, and whose module types are each one of `QraceTunerModuleType`. `twin` can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_twin_start(
    chip: *const QraceTunerTwinChip,
    wiring: *const QraceTunerTwinWiring,
    options: *const QraceTunerTwinOptions,
    twin: *mut *mut QraceTunerTwin,
) -> QraceTunerStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(twin, "twin", || {
            let (chip, wiring) = (get(chip, "chip")?, get(wiring, "wiring")?);
            let options = match options.as_ref() {
                Some(options) => get_options(options)?,
                None => Options::default(),
            };
            let emulators = start_emulators(chip, wiring, &options)?;
            get_twin(emulators)
        })
    }
}

/// Writes to `*address` the cluster's address, `HOST:PORT`, a cluster's of a session's configuration. It is
/// the twin's, valid until it stops: do not free it.
///
/// # Safety
///
/// `twin` is a running twin, and `address` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_twin_get_cluster_address(
    twin: *const QraceTunerTwin,
    address: *mut *const c_char,
) -> QraceTunerStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        unsafe { write(address, "address", get(twin, "twin")?.cluster.as_ptr()) }
    })
}

/// Writes to `*count` how many SPI racks the twin has.
///
/// # Safety
///
/// `twin` is a running twin, and `count` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_twin_get_rack_count(
    twin: *const QraceTunerTwin,
    count: *mut usize,
) -> QraceTunerStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        unsafe { write(count, "count", get(twin, "twin")?.racks.len()) }
    })
}

/// Writes to `*rack` the SPI rack at `index`, from 0, in the order of their names: its port is a session's
/// `spi_port`. Its strings are the twin's, valid until it stops.
///
/// # Safety
///
/// `twin` is a running twin, and `rack` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_twin_get_rack(
    twin: *const QraceTunerTwin,
    index: usize,
    rack: *mut QraceTunerRack,
) -> QraceTunerStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let twin = unsafe { get(twin, "twin") }?;
        let (name, port) = twin.racks.get(index).ok_or_else(|| {
            Error::invalid_input(format!(
                "the index is {index}, and the twin has {} racks",
                twin.racks.len()
            ))
        })?;
        let written = QraceTunerRack {
            name: name.as_ptr(),
            port: port.as_ptr(),
        };
        // SAFETY: as the caller guarantees.
        unsafe { write(rack, "rack", written) }
    })
}

/// Stops a twin: its instruments stop listening, and it is freed. Null is ignored.
///
/// # Safety
///
/// `twin` is null, or a running twin that is not used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_tuner_twin_stop(twin: *mut QraceTunerTwin) {
    // SAFETY: as the caller guarantees.
    unsafe { free(twin) }
}

/// Starts the twin crate's emulators; a port that cannot be listened on is a connection error.
fn start_emulators(
    chip: &QraceTunerTwinChip,
    wiring: &QraceTunerTwinWiring,
    options: &Options,
) -> Result<Emulators, Error> {
    Twin::start_with_options(chip.0.clone(), wiring.0.clone(), options).map_err(|error| {
        let kind = if error.is_listening() {
            ErrorKind::Connection
        } else {
            ErrorKind::InvalidInput
        };
        Error::new(kind, error.to_string())
    })
}

/// The handle of running emulators, with their addresses as C strings.
fn get_twin(emulators: Emulators) -> Result<QraceTunerTwin, Error> {
    let (cluster, racks) = emulators.get_addresses();
    let racks = (racks.into_iter())
        .map(|(name, port)| Ok((get_c_string(&name)?, get_c_string(&port)?)))
        .collect::<Result<_, Error>>()?;
    Ok(QraceTunerTwin {
        cluster: get_c_string(&cluster)?,
        racks,
        _emulators: emulators,
    })
}

/// The options of the twin crate, from those of the C ABI.
///
/// # Safety
///
/// As `qrace_tuner_twin_start` requires of `options`.
unsafe fn get_options(options: &QraceTunerTwinOptions) -> Result<Options, Error> {
    // SAFETY: as the caller guarantees.
    let modules = unsafe { get_modules(options) }?;
    // SAFETY: the caller guarantees each string is null or zero-terminated, and `seed` null or a number.
    let (cluster, idn, seed) = unsafe {
        (
            get_optional_text(options.cluster, "cluster")?,
            get_optional_text(options.idn, "idn")?,
            options.seed.as_ref().copied(),
        )
    };
    let mut chosen = Options {
        port: options.port,
        seed,
        modules,
        ..Options::default()
    };
    if let Some(cluster) = cluster {
        chosen.cluster = cluster.to_owned();
    }
    if let Some(idn) = idn {
        chosen.idn = idn.to_owned();
    }
    Ok(chosen)
}

/// The type of each module given, by its slot, as the twin crate names them.
///
/// # Safety
///
/// As `qrace_tuner_twin_start` requires of `options`.
unsafe fn get_modules(options: &QraceTunerTwinOptions) -> Result<BTreeMap<u32, String>, Error> {
    // SAFETY: the caller guarantees `modules` points to `module_count` modules.
    let modules = unsafe { get_slice(options.modules, options.module_count, "modules") }?;
    let mut given = BTreeMap::new();
    for module in modules {
        let name = match module.module_type {
            QraceTunerModuleType::QRACE_TUNER_QCM => "qcm",
            QraceTunerModuleType::QRACE_TUNER_QCM_RF => "qcm-rf",
            QraceTunerModuleType::QRACE_TUNER_QRM => "qrm",
            QraceTunerModuleType::QRACE_TUNER_QRM_RF => "qrm-rf",
            QraceTunerModuleType::QRACE_TUNER_QTM => "qtm",
        };
        if given.insert(module.slot, name.to_owned()).is_some() {
            return Err(Error::invalid_input(format!(
                "slot {} is given two modules",
                module.slot
            )));
        }
    }
    Ok(given)
}

/// The twin crate's format, which reads all three.
fn get_format(format: QraceControlFormat) -> Format {
    match format {
        QraceControlFormat::QRACE_CONTROL_FORMAT_JSON => Format::Json,
        QraceControlFormat::QRACE_CONTROL_FORMAT_YAML => Format::Yaml,
        QraceControlFormat::QRACE_CONTROL_FORMAT_TOML => Format::Toml,
    }
}

/// An error of the twin crate's about what the caller gave.
fn invalid(error: qrace_twin::Error) -> Error {
    Error::invalid_input(error.to_string())
}
