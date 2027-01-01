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

//! The C ABI of `qrace-twin`, the digital twin of the clusters, the SPI racks, the wiring and the chip, which another
//! language starts for its tests.
//!
//! It follows the rules of `qrace-control-ffi`: a chip and a wiring cross the boundary as opaque
//! handles, each made of values or read from text and checked as it is, and their values and the
//! options of a twin as structs.
//! Every function returns a [`QraceTwinStatus`]; when it is not `QRACE_TWIN_OK`,
//! [`qrace_twin_last_error_message`] says why. No panic leaves the library. It is a library of its
//! own, with names of its own, so that a program can link it beside `qrace-control-ffi`.

mod values;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::ffi::{CStr, CString, c_char};
use std::panic::{AssertUnwindSafe, UnwindSafe, catch_unwind};
use std::{ptr, slice};

use qrace_twin::{Chip, ClusterOptions, Emulators, Format, Options, Twin, Wiring};
use serde::Serialize;

pub use crate::values::*;
use crate::values::{ChipView, Names, WiringView, get_start};

// Each thread has its own message; `RefCell` lets it be replaced through a shared handle.
thread_local! {
    static LAST_ERROR_MESSAGE: RefCell<CString> = RefCell::new(CString::default());
}

/// What a call came to. Anything but `QRACE_TWIN_OK` is a failure.
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum QraceTwinStatus {
    QRACE_TWIN_OK = 0,
    /// The caller passed a value that cannot be used: a chip, a wiring or an option the twin
    /// refuses, or a null pointer.
    QRACE_TWIN_INVALID_INPUT = 1,
    /// An instrument of the twin could not listen on a port.
    QRACE_TWIN_LISTEN_ERROR = 2,
    /// A fault in the twin itself.
    QRACE_TWIN_INTERNAL_ERROR = 3,
}

/// How the text of a chip or a wiring is written. Defined alike in `qrace_control.h`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum QraceControlFormat {
    QRACE_CONTROL_FORMAT_JSON = 0,
    QRACE_CONTROL_FORMAT_YAML = 1,
    QRACE_CONTROL_FORMAT_TOML = 2,
}

/// Several threads may read one chip or one wiring at the same time, as the reference of the C ABI
/// says. The pointers of a view beside them are written once, when the handle is made.
const _: () = {
    const fn check_is_shared<T: Sync>() {}
    check_is_shared::<Chip>();
    check_is_shared::<Wiring>();
};

/// A chip, checked: each value in its range, and its names matching.
pub struct QraceTwinChip {
    chip: Chip,
    view: ChipView,
}

impl QraceTwinChip {
    fn new(chip: Chip) -> Result<Self, Failure> {
        let view = ChipView::new(&chip)?;
        Ok(Self { chip, view })
    }
}

/// How the instruments are wired to a chip, checked as far as it can be without the chip and the
/// cluster, which starting a twin checks.
pub struct QraceTwinWiring {
    wiring: Wiring,
    view: WiringView,
}

impl QraceTwinWiring {
    fn new(wiring: Wiring) -> Result<Self, Failure> {
        let view = WiringView::new(&wiring)?;
        Ok(Self { wiring, view })
    }
}

/// The type of a module of a twin's cluster.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum QraceTwinModuleType {
    QRACE_TWIN_QCM = 0,
    QRACE_TWIN_QCM_RF = 1,
    QRACE_TWIN_QRM = 2,
    QRACE_TWIN_QRM_RF = 3,
    QRACE_TWIN_QTM = 4,
}

/// A module of a twin's cluster, in a slot.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceTwinModule {
    pub slot: u32,
    pub module_type: QraceTwinModuleType,
}

/// A further cluster of a twin of several. Zeros and nulls but for `name` are the defaults.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceTwinCluster {
    /// The name the wiring gives it.
    pub name: *const c_char,
    /// Its local port; 0 picks a free one.
    pub port: u16,
    /// `module_count` modules, as those of `QraceTwinOptions`.
    pub modules: *const QraceTwinModule,
    pub module_count: usize,
}

/// How a twin is started. Zeros and nulls are the defaults.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceTwinOptions {
    /// The name the wiring gives the cluster; `cluster` if null.
    pub cluster: *const c_char,
    /// The cluster's local port; 0 picks a free one.
    pub port: u16,
    /// What the noise starts from, in place of the chip's `noise_seed`; the chip's if null.
    pub seed: *const u64,
    /// `module_count` modules, each in a slot the wiring would give another module. Each other
    /// slot the wiring names gets the module it needs.
    pub modules: *const QraceTwinModule,
    pub module_count: usize,
    /// The answer to `*IDN?`; that of a cluster if null.
    pub idn: *const c_char,
    /// `other_cluster_count` further clusters, besides `cluster`; none if 0.
    pub other_clusters: *const QraceTwinCluster,
    pub other_cluster_count: usize,
}

/// Where an SPI rack of a twin listens.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceTwinRack {
    pub name: *const c_char,
    /// `socket://HOST:PORT`.
    pub address: *const c_char,
}

/// Where a further cluster of a twin of several listens.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceTwinClusterAddress {
    pub name: *const c_char,
    /// `HOST:PORT`.
    pub address: *const c_char,
}

/// Where a twin's instruments listen, which a program connects to as to real instruments.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct QraceTwinAddresses {
    /// The cluster's, as `HOST:PORT`.
    pub cluster: *const c_char,
    /// `rack_count` racks, in the order of their names.
    pub racks: *const QraceTwinRack,
    pub rack_count: usize,
    /// `other_cluster_count` further clusters, in the order of their names.
    pub other_clusters: *const QraceTwinClusterAddress,
    pub other_cluster_count: usize,
}

/// A running twin: its cluster and SPI racks, until `qrace_twin_stop`.
pub struct QraceControlTwin {
    _emulators: Emulators,
    /// What `cluster`, `racks` and `other_clusters` point to.
    _names: Names,
    cluster: *const c_char,
    racks: Vec<QraceTwinRack>,
    other_clusters: Vec<QraceTwinClusterAddress>,
}

impl QraceControlTwin {
    fn new(emulators: Emulators) -> Result<Self, Failure> {
        let (cluster, racks) = emulators.get_addresses();
        let others = emulators.get_other_addresses();
        let mut names = Names::default();
        let cluster = names.add(&cluster)?;
        let racks = add_racks(&mut names, &racks)?;
        let other_clusters = add_cluster_addresses(&mut names, &others)?;
        Ok(Self {
            _emulators: emulators,
            _names: names,
            cluster,
            racks,
            other_clusters,
        })
    }
}

/// The C structs of the racks' addresses, their strings kept in `names`.
fn add_racks(
    names: &mut Names,
    racks: &BTreeMap<String, String>,
) -> Result<Vec<QraceTwinRack>, Failure> {
    let mut added = Vec::new();
    for (name, address) in racks {
        added.push(QraceTwinRack {
            name: names.add(name)?,
            address: names.add(address)?,
        });
    }
    Ok(added)
}

/// The C structs of the further clusters' addresses, their strings kept in `names`.
fn add_cluster_addresses(
    names: &mut Names,
    others: &BTreeMap<String, String>,
) -> Result<Vec<QraceTwinClusterAddress>, Failure> {
    let mut added = Vec::new();
    for (name, address) in others {
        added.push(QraceTwinClusterAddress {
            name: names.add(name)?,
            address: names.add(address)?,
        });
    }
    Ok(added)
}

/// Why a call failed: its status and message. `Err(Failure)` is returned as that status.
type Failure = (QraceTwinStatus, String);

/// Reads a chip from text of a format, and checks it: that it has the attributes of a chip and no
/// others, each of its type and in its range, and that its names match.
///
/// On success `*chip` is a handle to free with `qrace_twin_chip_free`; on failure it is null.
///
/// # Safety
///
/// `text` must be a zero-terminated string, `format` one of `QraceControlFormat`, and `chip` must point to
/// memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_twin_chip_read(
    text: *const c_char,
    format: QraceControlFormat,
    chip: *mut *mut QraceTwinChip,
) -> QraceTwinStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(chip, "chip", || {
            let text = get_text(text, "text")?;
            let chip = Chip::parse(text, get_format(format)).map_err(invalid)?;
            QraceTwinChip::new(chip)
        })
    }
}

/// Writes a chip to `*json`, every attribute of it set. Free it with `qrace_twin_free_string`.
///
/// # Safety
///
/// `chip` must be a handle of a chip, and `json` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_twin_chip_to_json(
    chip: *const QraceTwinChip,
    json: *mut *mut c_char,
) -> QraceTwinStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        unsafe { put_json(json, &get(chip, "chip")?.chip) }
    }))
}

/// Frees a chip. Passing null does nothing.
///
/// # Safety
///
/// `chip` must be null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_twin_chip_free(chip: *mut QraceTwinChip) {
    // SAFETY: as the caller guarantees.
    unsafe { free(chip) }
}

/// Reads a wiring from text of a format, as `qrace_twin_chip_read` reads a chip. Its values are
/// checked as far as they can be without the chip and the cluster, which starting a twin checks.
/// Free it with `qrace_twin_wiring_free`.
///
/// # Safety
///
/// As for `qrace_twin_chip_read`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_twin_wiring_read(
    text: *const c_char,
    format: QraceControlFormat,
    wiring: *mut *mut QraceTwinWiring,
) -> QraceTwinStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(wiring, "wiring", || {
            let text = get_text(text, "text")?;
            let wiring = Wiring::parse(text, get_format(format)).map_err(invalid)?;
            wiring.check_values().map_err(invalid)?;
            QraceTwinWiring::new(wiring)
        })
    }
}

/// Writes a wiring to `*json`. Free it with `qrace_twin_free_string`.
///
/// # Safety
///
/// `wiring` must be a handle of a wiring, and `json` must point to memory a pointer can be written
/// to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_twin_wiring_to_json(
    wiring: *const QraceTwinWiring,
    json: *mut *mut c_char,
) -> QraceTwinStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        unsafe { put_json(json, &get(wiring, "wiring")?.wiring) }
    }))
}

/// Frees a wiring. Passing null does nothing.
///
/// # Safety
///
/// `wiring` must be null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_twin_wiring_free(wiring: *mut QraceTwinWiring) {
    // SAFETY: as the caller guarantees.
    unsafe { free(wiring) }
}

/// Starts the digital twin of a chip, its wiring and its instruments, on free local ports, and
/// writes its handle to `*twin`, or null if it fails. The chip and the wiring are copied: they may
/// be freed once it returns.
///
/// `options` is null for the defaults. A chip and a wiring that do not fit each other, or a module
/// that does not fit the wiring, are `QRACE_TWIN_INVALID_INPUT`.
///
/// # Safety
///
/// `chip` and `wiring` must be handles of their types. `options` must be null or point to options
/// whose strings are null or zero-terminated, whose `seed` is null or points to a number, whose
/// `modules` points to `module_count` modules, and whose module types are each one of
/// `QraceTwinModuleType`. `twin` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_twin_start(
    chip: *const QraceTwinChip,
    wiring: *const QraceTwinWiring,
    options: *const QraceTwinOptions,
    twin: *mut *mut QraceControlTwin,
) -> QraceTwinStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(twin, "twin", || {
            let (chip, wiring) = (get(chip, "chip")?, get(wiring, "wiring")?);
            start_twin(chip, wiring, options.as_ref())
        })
    }
}

/// Writes the twin's addresses to `*addresses`. Its pointers are valid until the twin is stopped.
///
/// # Safety
///
/// `twin` must be a handle of a running twin. `addresses` must point to memory a
/// `QraceTwinAddresses` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_twin_get_addresses(
    twin: *const QraceControlTwin,
    addresses: *mut QraceTwinAddresses,
) -> QraceTwinStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `twin` is null or a handle of a running twin.
        let twin = unsafe { get(twin, "twin") }?;
        if addresses.is_null() {
            return Err(get_null_failure("addresses"));
        }
        let written = QraceTwinAddresses {
            cluster: twin.cluster,
            racks: get_start(&twin.racks),
            rack_count: twin.racks.len(),
            other_clusters: get_start(&twin.other_clusters),
            other_cluster_count: twin.other_clusters.len(),
        };
        // SAFETY: `addresses` is not null, and the caller guarantees it can be written to.
        unsafe { addresses.write(written) };
        Ok(())
    }))
}

/// Stops a twin: its instruments stop listening, and the handle is freed. Passing null does
/// nothing.
///
/// # Safety
///
/// `twin` must be null or a handle of a running twin, not used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_twin_stop(twin: *mut QraceControlTwin) {
    if twin.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `twin` came from `qrace_twin_start` and is not used again.
        drop(unsafe { Box::from_raw(twin) });
    }));
}

/// The message of the last failure on the calling thread, or an empty string.
///
/// The library owns the string: do not free it. It is valid until the calling thread next calls a
/// function of this library. Never null.
#[unsafe(no_mangle)]
pub extern "C" fn qrace_twin_last_error_message() -> *const c_char {
    LAST_ERROR_MESSAGE.with(|message| message.borrow().as_ptr())
}

/// Frees a string this library returned. Passing null does nothing.
///
/// # Safety
///
/// `text` must be null or a string a function of this library returned through an output
/// parameter, not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_twin_free_string(text: *mut c_char) {
    if text.is_null() {
        return;
    }
    // SAFETY: the caller guarantees `text` came from `CString::into_raw` here.
    drop(unsafe { CString::from_raw(text) });
}

/// Writes the version of the library that is loaded to `*version`, as `2027.1.0-rc.6`. It may be
/// another than the one a program was compiled with. Free it with `qrace_twin_free_string`.
///
/// # Safety
///
/// `version` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_twin_get_version(version: *mut *mut c_char) -> QraceTwinStatus {
    run(|| {
        // SAFETY: the caller guarantees `version` can be written to.
        unsafe { put_text(version, "version", env!("CARGO_PKG_VERSION")) }
    })
}

/// Starts a twin of what the handles hold, with the defaults if there are no options.
///
/// # Safety
///
/// As `qrace_twin_start` requires of `options`.
unsafe fn start_twin(
    chip: &QraceTwinChip,
    wiring: &QraceTwinWiring,
    options: Option<&QraceTwinOptions>,
) -> Result<QraceControlTwin, Failure> {
    let options = match options {
        // SAFETY: as the caller guarantees.
        Some(options) => unsafe { get_options(options) }?,
        None => Options::default(),
    };
    let started = Twin::start_with_options(chip.chip.clone(), wiring.wiring.clone(), &options);
    let emulators = started.map_err(|error| {
        if error.is_listening() {
            listening(error)
        } else {
            invalid(error)
        }
    })?;
    QraceControlTwin::new(emulators)
}

/// Runs `action`, turning its failure or panic into a status and a last error message.
fn run(action: impl FnOnce() -> Result<(), Failure> + UnwindSafe) -> QraceTwinStatus {
    let (status, message) = match catch_unwind(action) {
        Ok(Ok(())) => (QraceTwinStatus::QRACE_TWIN_OK, String::new()),
        Ok(Err(failure)) => failure,
        Err(_) => internal("the twin panicked; please report this"),
    };
    // C strings end at the first zero byte, so a message cannot hold one.
    let message = CString::new(message.replace('\0', " ")).unwrap_or_default();
    LAST_ERROR_MESSAGE.with(|last| *last.borrow_mut() = message);
    status
}

/// Makes a value, and writes it boxed to `*output`, or null if it cannot be made. Generic over
/// the handle's type `T`; `Box` puts the value where the caller's pointer can own it.
///
/// # Safety
///
/// `output` must be null or point to memory a pointer can be written to.
unsafe fn put<T>(
    output: *mut *mut T,
    name: &str,
    make: impl FnOnce() -> Result<T, Failure>,
) -> QraceTwinStatus {
    run(AssertUnwindSafe(|| {
        if output.is_null() {
            return Err(get_null_failure(name));
        }
        // SAFETY: `output` is not null, and the caller guarantees it can be written to.
        unsafe { *output = ptr::null_mut() };
        let value = Box::into_raw(Box::new(make()?));
        // SAFETY: as above.
        unsafe { *output = value };
        Ok(())
    }))
}

/// Borrows what a handle holds, for the lifetime `'a` that the caller picks.
///
/// # Safety
///
/// `handle` must be null or a live handle that outlives `'a`.
unsafe fn get<'a, H>(handle: *const H, name: &str) -> Result<&'a H, Failure> {
    // SAFETY: as the caller guarantees.
    unsafe { handle.as_ref() }.ok_or_else(|| get_null_failure(name))
}

/// Frees what a handle holds.
///
/// # Safety
///
/// `handle` must be null or a handle that was boxed by this library and not freed before.
unsafe fn free<H>(handle: *mut H) {
    if handle.is_null() {
        return;
    }
    // SAFETY: as the caller guarantees.
    let handle = unsafe { Box::from_raw(handle) };
    // Dropping a handle only frees memory, but nothing may unwind into the caller.
    let _ = catch_unwind(AssertUnwindSafe(move || drop(handle)));
}

/// Borrows a string the caller passed in.
///
/// # Safety
///
/// `text` must be null or point to a zero-terminated string that outlives `'a`.
unsafe fn get_text<'a>(text: *const c_char, name: &str) -> Result<&'a str, Failure> {
    // SAFETY: as the caller guarantees.
    unsafe { get_optional_text(text, name) }?.ok_or_else(|| get_null_failure(name))
}

/// Borrows a string the caller may pass in, or not, as null.
///
/// # Safety
///
/// `text` must be null or point to a zero-terminated string that outlives `'a`.
unsafe fn get_optional_text<'a>(
    text: *const c_char,
    name: &str,
) -> Result<Option<&'a str>, Failure> {
    if text.is_null() {
        return Ok(None);
    }
    // SAFETY: `text` is not null, and the caller guarantees it is a zero-terminated string.
    let text = unsafe { CStr::from_ptr(text) };
    let text = text
        .to_str()
        .map_err(|_| invalid(format!("'{name}' is not UTF-8 text")))?;
    Ok(Some(text))
}

/// Borrows an array the caller passed in, which may be null if it holds nothing.
///
/// # Safety
///
/// `values` must be null or point to `count` values that outlive `'a`.
unsafe fn get_array<'a, T>(values: *const T, count: usize, name: &str) -> Result<&'a [T], Failure> {
    if count == 0 {
        return Ok(&[]);
    }
    if values.is_null() {
        return Err(get_null_failure(name));
    }
    // SAFETY: `values` is not null, and the caller guarantees it points to `count` values.
    Ok(unsafe { slice::from_raw_parts(values, count) })
}

/// The options of the twin crate, from those of the C ABI.
///
/// # Safety
///
/// As `qrace_twin_start` requires of `options`.
unsafe fn get_options(options: &QraceTwinOptions) -> Result<Options, Failure> {
    // SAFETY: the caller guarantees `modules` points to `module_count` modules.
    let given = unsafe { get_modules(options.modules, options.module_count) }?;
    // SAFETY: the caller guarantees what `get_options` requires of `options`.
    let other_clusters = unsafe { get_other_clusters(options) }?;
    // SAFETY: the caller guarantees each string is null or zero-terminated, and `seed` null or a
    // number.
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
        modules: given,
        other_clusters,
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

/// The further clusters of the options of the C ABI, by name.
///
/// # Safety
///
/// As `qrace_twin_start` requires of `options`.
unsafe fn get_other_clusters(
    options: &QraceTwinOptions,
) -> Result<BTreeMap<String, ClusterOptions>, Failure> {
    // SAFETY: the caller guarantees the array holds its count.
    let others = unsafe {
        get_array(
            options.other_clusters,
            options.other_cluster_count,
            "other_clusters",
        )
    }?;
    let mut other_clusters = BTreeMap::new();
    for other in others {
        // SAFETY: the caller guarantees the string is zero-terminated, and `modules` points to
        // `module_count` modules.
        let (name, modules) = unsafe {
            (
                get_text(other.name, "name")?,
                get_modules(other.modules, other.module_count)?,
            )
        };
        let value = ClusterOptions {
            port: other.port,
            modules,
        };
        if other_clusters.insert(name.to_owned(), value).is_some() {
            return Err(invalid(format!("two clusters are named {name}")));
        }
    }
    Ok(other_clusters)
}

/// The type of each module by its slot.
///
/// # Safety
///
/// `modules` must be null or point to `count` modules.
unsafe fn get_modules(
    modules: *const QraceTwinModule,
    count: usize,
) -> Result<BTreeMap<u32, String>, Failure> {
    // SAFETY: as the caller guarantees.
    let modules = unsafe { get_array(modules, count, "modules") }?;
    let mut given = BTreeMap::new();
    for module in modules {
        let name = get_module_type_name(module.module_type);
        if given.insert(module.slot, name.to_owned()).is_some() {
            return Err(invalid(format!(
                "slot {} is given two modules",
                module.slot
            )));
        }
    }
    Ok(given)
}

/// The name the options of the twin crate give a module type.
fn get_module_type_name(module_type: QraceTwinModuleType) -> &'static str {
    match module_type {
        QraceTwinModuleType::QRACE_TWIN_QCM => "qcm",
        QraceTwinModuleType::QRACE_TWIN_QCM_RF => "qcm-rf",
        QraceTwinModuleType::QRACE_TWIN_QRM => "qrm",
        QraceTwinModuleType::QRACE_TWIN_QRM_RF => "qrm-rf",
        QraceTwinModuleType::QRACE_TWIN_QTM => "qtm",
    }
}

fn get_format(format: QraceControlFormat) -> Format {
    match format {
        QraceControlFormat::QRACE_CONTROL_FORMAT_JSON => Format::Json,
        QraceControlFormat::QRACE_CONTROL_FORMAT_YAML => Format::Yaml,
        QraceControlFormat::QRACE_CONTROL_FORMAT_TOML => Format::Toml,
    }
}

/// Writes a value as JSON text to `*json`.
///
/// # Safety
///
/// `json` must be null or point to memory a pointer can be written to.
unsafe fn put_json(json: *mut *mut c_char, value: &impl Serialize) -> Result<(), Failure> {
    if json.is_null() {
        return Err(get_null_failure("json"));
    }
    let text = serde_json::to_string(value).map_err(|error| internal(&error.to_string()))?;
    // SAFETY: as the caller guarantees.
    unsafe { put_text(json, "json", &text) }
}

/// Writes text, as it is, to `*output`.
///
/// # Safety
///
/// `output` must be null or point to memory a pointer can be written to.
unsafe fn put_text(output: *mut *mut c_char, name: &str, text: &str) -> Result<(), Failure> {
    if output.is_null() {
        return Err(get_null_failure(name));
    }
    let text = CString::new(text).map_err(|_| internal("a value holds a zero byte"))?;
    // SAFETY: `output` is not null, and the caller guarantees it can be written to.
    unsafe { *output = text.into_raw() };
    Ok(())
}

fn get_null_failure(name: &str) -> Failure {
    invalid(format!("'{name}' is null"))
}

/// The messages of failures start with their kind, as those of `qrace-control-ffi` do.
fn invalid(message: impl ToString) -> Failure {
    let message = format!("invalid input: {}", message.to_string());
    (QraceTwinStatus::QRACE_TWIN_INVALID_INPUT, message)
}

fn listening(message: impl ToString) -> Failure {
    let message = format!("connection error: {}", message.to_string());
    (QraceTwinStatus::QRACE_TWIN_LISTEN_ERROR, message)
}

fn internal(message: &str) -> Failure {
    let message = format!("internal error: {message}");
    (QraceTwinStatus::QRACE_TWIN_INTERNAL_ERROR, message)
}
