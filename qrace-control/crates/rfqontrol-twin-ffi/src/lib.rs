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

//! The C ABI of the twin of rfqontrol: a chip behind an emulated cluster and SPI racks, started
//! from another language for its tests.
//!
//! It follows the rules of `rfqontrol-ffi`: a chip and a wiring cross the boundary as opaque
//! handles, each read from text and checked as it is read, and the options of a twin as a struct.
//! Every function returns an [`RfqTwinStatus`]; when it is not `RFQ_TWIN_OK`,
//! [`rfq_twin_last_error_message`] says why. No panic leaves the library. It is a library of its
//! own, with names of its own, so that a program can link it beside `rfqontrol-ffi`.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::ffi::{CStr, CString, c_char};
use std::panic::{AssertUnwindSafe, UnwindSafe, catch_unwind};
use std::{ptr, slice};

use rfqontrol_twin::{Chip, Emulators, Format, Options, Twin, Wiring};
use serde::Serialize;
use serde_json::json;

thread_local! {
    static LAST_ERROR_MESSAGE: RefCell<CString> = RefCell::new(CString::default());
}

/// What a call came to. Anything but `RFQ_TWIN_OK` is a failure.
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum RfqTwinStatus {
    RFQ_TWIN_OK = 0,
    /// The caller passed a value that cannot be used: a chip, a wiring or an option the twin
    /// refuses, or a null pointer.
    RFQ_TWIN_INVALID_INPUT = 1,
    /// An instrument of the twin could not listen on a port.
    RFQ_TWIN_LISTEN_ERROR = 2,
    /// A fault in the twin itself.
    RFQ_TWIN_INTERNAL_ERROR = 3,
}

/// How the text of a chip or a wiring is written. Defined alike in `rfqontrol.h`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum RfqFormat {
    RFQ_FORMAT_JSON = 0,
    RFQ_FORMAT_YAML = 1,
    RFQ_FORMAT_TOML = 2,
}

/// A chip, checked: each value in its range, and its names matching.
pub struct RfqTwinChip(Chip);

/// How the instruments are wired to a chip, checked as far as it can be without the chip and the
/// cluster, which starting a twin checks.
pub struct RfqTwinWiring(Wiring);

/// The type of a module of a twin's cluster.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum RfqTwinModuleType {
    RFQ_TWIN_QCM = 0,
    RFQ_TWIN_QCM_RF = 1,
    RFQ_TWIN_QRM = 2,
    RFQ_TWIN_QRM_RF = 3,
    RFQ_TWIN_QTM = 4,
}

/// A module of a twin's cluster, in a slot.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RfqTwinModule {
    pub slot: u32,
    pub module_type: RfqTwinModuleType,
}

/// How a twin is started. Zeros and nulls are the defaults.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RfqTwinOptions {
    /// The name the wiring gives the cluster; `cluster` if null.
    pub cluster: *const c_char,
    /// The cluster's local port; 0 picks a free one.
    pub port: u16,
    /// What the noise starts from, in place of the chip's `noise_seed`; the chip's if null.
    pub seed: *const u64,
    /// `module_count` modules, each in a slot the wiring would give another module. Each other
    /// slot the wiring names gets the module it needs.
    pub modules: *const RfqTwinModule,
    pub module_count: usize,
    /// The answer to `*IDN?`; that of a cluster if null.
    pub idn: *const c_char,
}

/// A running twin: its cluster and SPI racks, until `rfq_twin_stop`.
pub struct RfqTwin {
    emulators: Emulators,
}

type Failure = (RfqTwinStatus, String);

/// Reads a chip from text of a format, and checks it: that it has the attributes of a chip and no
/// others, each of its type and in its range, and that its names match.
///
/// On success `*chip` is a handle to free with `rfq_twin_chip_free`; on failure it is null.
///
/// # Safety
///
/// `text` must be a zero-terminated string, `format` one of `RfqFormat`, and `chip` must point to
/// memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_twin_chip_read(
    text: *const c_char,
    format: RfqFormat,
    chip: *mut *mut RfqTwinChip,
) -> RfqTwinStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(chip, "chip", || {
            let text = get_text(text, "text")?;
            let chip = Chip::parse(text, get_format(format)).map_err(invalid)?;
            Ok(RfqTwinChip(chip))
        })
    }
}

/// Writes a chip to `*json`, every attribute of it set. Free it with `rfq_twin_free_string`.
///
/// # Safety
///
/// `chip` must be a handle of a chip, and `json` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_twin_chip_to_json(
    chip: *const RfqTwinChip,
    json: *mut *mut c_char,
) -> RfqTwinStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        unsafe { put_json(json, &get(chip, "chip")?.0) }
    }))
}

/// Frees a chip. Passing null does nothing.
///
/// # Safety
///
/// `chip` must be null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_twin_chip_free(chip: *mut RfqTwinChip) {
    // SAFETY: as the caller guarantees.
    unsafe { free(chip) }
}

/// Reads a wiring from text of a format, as `rfq_twin_chip_read` reads a chip. Its values are
/// checked as far as they can be without the chip and the cluster, which starting a twin checks.
/// Free it with `rfq_twin_wiring_free`.
///
/// # Safety
///
/// As for `rfq_twin_chip_read`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_twin_wiring_read(
    text: *const c_char,
    format: RfqFormat,
    wiring: *mut *mut RfqTwinWiring,
) -> RfqTwinStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(wiring, "wiring", || {
            let text = get_text(text, "text")?;
            let wiring = Wiring::parse(text, get_format(format)).map_err(invalid)?;
            wiring.check_values().map_err(invalid)?;
            Ok(RfqTwinWiring(wiring))
        })
    }
}

/// Writes a wiring to `*json`. Free it with `rfq_twin_free_string`.
///
/// # Safety
///
/// `wiring` must be a handle of a wiring, and `json` must point to memory a pointer can be written
/// to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_twin_wiring_to_json(
    wiring: *const RfqTwinWiring,
    json: *mut *mut c_char,
) -> RfqTwinStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as the caller guarantees.
        unsafe { put_json(json, &get(wiring, "wiring")?.0) }
    }))
}

/// Frees a wiring. Passing null does nothing.
///
/// # Safety
///
/// `wiring` must be null or a handle that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_twin_wiring_free(wiring: *mut RfqTwinWiring) {
    // SAFETY: as the caller guarantees.
    unsafe { free(wiring) }
}

/// Starts a twin of a chip and the wiring of the instruments to it, on free local ports, and
/// writes its handle to `*twin`, or null if it fails. The chip and the wiring are copied: they may
/// be freed once it returns.
///
/// `options` is null for the defaults. A chip and a wiring that do not fit each other, or a module
/// that does not fit the wiring, are `RFQ_TWIN_INVALID_INPUT`.
///
/// # Safety
///
/// `chip` and `wiring` must be handles of their types. `options` must be null or point to options
/// whose strings are null or zero-terminated, whose `seed` is null or points to a number, whose
/// `modules` points to `module_count` modules, and whose module types are each one of
/// `RfqTwinModuleType`. `twin` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_twin_start(
    chip: *const RfqTwinChip,
    wiring: *const RfqTwinWiring,
    options: *const RfqTwinOptions,
    twin: *mut *mut RfqTwin,
) -> RfqTwinStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(twin, "twin", || {
            let (chip, wiring) = (get(chip, "chip")?, get(wiring, "wiring")?);
            let options = match options.as_ref() {
                Some(options) => get_options(options)?,
                None => Options::default(),
            };
            let emulators = Twin::start_with_options(chip.0.clone(), wiring.0.clone(), &options)
                .map_err(|error| {
                    if error.is_listening() {
                        listening(error)
                    } else {
                        invalid(error)
                    }
                })?;
            Ok(RfqTwin { emulators })
        })
    }
}

/// Writes the twin's addresses to `*json`: `cluster`, the cluster's as `HOST:PORT`, and `racks`,
/// each SPI rack's by name as `socket://HOST:PORT`, which a program connects to as to real
/// instruments. Free it with `rfq_twin_free_string`.
///
/// # Safety
///
/// `twin` must be a handle of a running twin. `json` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_twin_get_addresses(
    twin: *const RfqTwin,
    json: *mut *mut c_char,
) -> RfqTwinStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `twin` is null or a handle of a running twin.
        let twin = unsafe { get(twin, "twin") }?;
        let (cluster, racks) = twin.emulators.get_addresses();
        // SAFETY: the caller guarantees `json` can be written to.
        unsafe { put_json(json, &json!({"cluster": cluster, "racks": racks})) }
    }))
}

/// Stops a twin: its instruments stop listening, and the handle is freed. Passing null does
/// nothing.
///
/// # Safety
///
/// `twin` must be null or a handle of a running twin, not used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_twin_stop(twin: *mut RfqTwin) {
    if twin.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `twin` came from `rfq_twin_start` and is not used again.
        drop(unsafe { Box::from_raw(twin) });
    }));
}

/// The message of the last failure on the calling thread, or an empty string.
///
/// The library owns the string: do not free it. It is valid until the calling thread next calls a
/// function of this library. Never null.
#[unsafe(no_mangle)]
pub extern "C" fn rfq_twin_last_error_message() -> *const c_char {
    LAST_ERROR_MESSAGE.with(|message| message.borrow().as_ptr())
}

/// Frees a string this library returned. Passing null does nothing.
///
/// # Safety
///
/// `text` must be null or a string a function of this library returned through an output
/// parameter, not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_twin_free_string(text: *mut c_char) {
    if text.is_null() {
        return;
    }
    // SAFETY: the caller guarantees `text` came from `CString::into_raw` here.
    drop(unsafe { CString::from_raw(text) });
}

/// Runs `action`, turning its failure or panic into a status and a last error message.
fn run(action: impl FnOnce() -> Result<(), Failure> + UnwindSafe) -> RfqTwinStatus {
    let (status, message) = match catch_unwind(action) {
        Ok(Ok(())) => (RfqTwinStatus::RFQ_TWIN_OK, String::new()),
        Ok(Err(failure)) => failure,
        Err(_) => internal("the twin panicked; please report this"),
    };
    // C strings end at the first zero byte, so a message cannot hold one.
    let message = CString::new(message.replace('\0', " ")).unwrap_or_default();
    LAST_ERROR_MESSAGE.with(|last| *last.borrow_mut() = message);
    status
}

/// Makes a value, and writes it boxed to `*output`, or null if it cannot be made.
///
/// # Safety
///
/// `output` must be null or point to memory a pointer can be written to.
unsafe fn put<T>(
    output: *mut *mut T,
    name: &str,
    make: impl FnOnce() -> Result<T, Failure>,
) -> RfqTwinStatus {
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

/// Borrows what a handle holds.
///
/// # Safety
///
/// `handle` must be null or a live handle that outlives `'a`.
unsafe fn get<'a, H>(handle: *const H, name: &str) -> Result<&'a H, Failure> {
    // SAFETY: as the caller guarantees.
    unsafe { handle.as_ref() }.ok_or_else(|| get_null_failure(name))
}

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

/// The options of the twin crate, from those of the C ABI.
///
/// # Safety
///
/// As `rfq_twin_start` requires of `options`.
unsafe fn get_options(options: &RfqTwinOptions) -> Result<Options, Failure> {
    let modules = if options.module_count == 0 {
        &[]
    } else if options.modules.is_null() {
        return Err(get_null_failure("modules"));
    } else {
        // SAFETY: the caller guarantees `modules` points to `module_count` modules.
        unsafe { slice::from_raw_parts(options.modules, options.module_count) }
    };
    let mut given = BTreeMap::new();
    for module in modules {
        let name = match module.module_type {
            RfqTwinModuleType::RFQ_TWIN_QCM => "qcm",
            RfqTwinModuleType::RFQ_TWIN_QCM_RF => "qcm-rf",
            RfqTwinModuleType::RFQ_TWIN_QRM => "qrm",
            RfqTwinModuleType::RFQ_TWIN_QRM_RF => "qrm-rf",
            RfqTwinModuleType::RFQ_TWIN_QTM => "qtm",
        };
        if given.insert(module.slot, name.to_owned()).is_some() {
            return Err(invalid(format!(
                "slot {} is given two modules",
                module.slot
            )));
        }
    }
    let defaults = Options::default();
    // SAFETY: the caller guarantees each string is null or zero-terminated, and `seed` null or a
    // number.
    let (cluster, idn, seed) = unsafe {
        (
            get_optional_text(options.cluster, "cluster")?,
            get_optional_text(options.idn, "idn")?,
            options.seed.as_ref().copied(),
        )
    };
    Ok(Options {
        cluster: cluster.map_or(defaults.cluster, str::to_owned),
        port: options.port,
        seed,
        modules: given,
        idn: idn.map_or(defaults.idn, str::to_owned),
        ..Options::default()
    })
}

fn get_format(format: RfqFormat) -> Format {
    match format {
        RfqFormat::RFQ_FORMAT_JSON => Format::Json,
        RfqFormat::RFQ_FORMAT_YAML => Format::Yaml,
        RfqFormat::RFQ_FORMAT_TOML => Format::Toml,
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
    let text = CString::new(text).map_err(|_| internal("a value holds a zero byte"))?;
    // SAFETY: `json` is not null, and the caller guarantees it can be written to.
    unsafe { *json = text.into_raw() };
    Ok(())
}

fn get_null_failure(name: &str) -> Failure {
    invalid(format!("'{name}' is null"))
}

/// The messages of failures start with their kind, as those of `rfqontrol-ffi` do.
fn invalid(message: impl ToString) -> Failure {
    let message = format!("invalid input: {}", message.to_string());
    (RfqTwinStatus::RFQ_TWIN_INVALID_INPUT, message)
}

fn listening(message: impl ToString) -> Failure {
    let message = format!("connection error: {}", message.to_string());
    (RfqTwinStatus::RFQ_TWIN_LISTEN_ERROR, message)
}

fn internal(message: &str) -> Failure {
    let message = format!("internal error: {message}");
    (RfqTwinStatus::RFQ_TWIN_INTERNAL_ERROR, message)
}
