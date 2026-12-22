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
//! It follows the rules of `rfqontrol-ffi`: text and numbers cross the boundary, and anything with
//! structure is JSON. Every function returns an [`RfqTwinStatus`]; when it is not `RFQ_TWIN_OK`,
//! [`rfq_twin_last_error_message`] says why. No panic leaves the library. It is a library of its
//! own, with names of its own, so that a program can link it beside `rfqontrol-ffi`.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::ffi::{CStr, CString, c_char, c_int};
use std::panic::{AssertUnwindSafe, UnwindSafe, catch_unwind};
use std::ptr;

use rfqontrol_twin::{Chip, Emulators, Format, Options, Twin, Wiring};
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

/// A running twin: its cluster and SPI racks, until `rfq_twin_stop`.
pub struct RfqTwin {
    emulators: Emulators,
}

type Failure = (RfqTwinStatus, String);

/// Starts a twin on free local ports, from the text of its chip and its wiring, and writes its
/// handle to `*twin`, or null if it fails.
///
/// `options` is null or a JSON object, each field of which may be left out: `format` of the text
/// (`json`, `yaml` or `toml`, the default), `cluster`, the name the wiring gives the cluster
/// (`cluster`), `port`, the cluster's (0, a free one), `seed`, what the noise starts from in place
/// of the chip's `noise_seed`, `modules`, a type (`qcm`, `qcm-rf`, `qrm`, `qrm-rf`, `qtm`) by slot
/// for slots the wiring would give another, and `idn`, the answer to `*IDN?`.
///
/// # Safety
///
/// `chip` and `wiring` must be zero-terminated strings, and `options` null or one. `twin` must
/// point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_twin_start(
    chip: *const c_char,
    wiring: *const c_char,
    options: *const c_char,
    twin: *mut *mut RfqTwin,
) -> RfqTwinStatus {
    run(AssertUnwindSafe(|| {
        if twin.is_null() {
            return Err(get_null_failure("twin"));
        }
        // SAFETY: `twin` is not null, and the caller guarantees it can be written to.
        unsafe { *twin = ptr::null_mut() };
        // SAFETY: the caller guarantees each is null or a zero-terminated string.
        let (chip, wiring, options) = unsafe {
            (
                get_text(chip, "chip")?,
                get_text(wiring, "wiring")?,
                get_optional_text(options, "options")?,
            )
        };
        let options: Options = match options {
            Some(options) => serde_json::from_str(options).map_err(|error| {
                invalid(format!("the options are not those of a twin: {error}"))
            })?,
            None => Options::default(),
        };
        let emulators = Twin::start_from_text(chip, wiring, &options).map_err(|error| {
            let status = if error.is_listening() {
                RfqTwinStatus::RFQ_TWIN_LISTEN_ERROR
            } else {
                RfqTwinStatus::RFQ_TWIN_INVALID_INPUT
            };
            (status, error.to_string())
        })?;
        let handle = Box::into_raw(Box::new(RfqTwin { emulators }));
        // SAFETY: as above.
        unsafe { *twin = handle };
        Ok(())
    }))
}

/// The text of a chip or a wiring is JSON.
pub const RFQ_TWIN_FORMAT_JSON: c_int = 0;
/// The text of a chip or a wiring is YAML.
pub const RFQ_TWIN_FORMAT_YAML: c_int = 1;
/// The text of a chip or a wiring is TOML.
pub const RFQ_TWIN_FORMAT_TOML: c_int = 2;

/// Reads the text of a chip, in a format (`RFQ_TWIN_FORMAT_*`), and writes it to `*json` as the
/// JSON a chip is checked and started from, every attribute of it set. The chip is checked as it is
/// read. Free the string with `rfq_twin_free_string`.
///
/// # Safety
///
/// `text` must be a zero-terminated string. `json` must point to memory a pointer can be written
/// to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_twin_read_chip(
    text: *const c_char,
    format: c_int,
    json: *mut *mut c_char,
) -> RfqTwinStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `text` is null or a zero-terminated string, and `json`
        // can be written to.
        let text = unsafe { get_text(text, "text") }?;
        let format = get_format(format)?;
        let chip = Chip::parse(text, format).map_err(|error| invalid(error.to_string()))?;
        // SAFETY: the caller guarantees `json` is null or can be written to.
        unsafe { put_json(json, &chip) }
    }))
}

/// Reads the text of a wiring, as `rfq_twin_read_chip` reads a chip's. Its values are checked as
/// far as they can be without the chip and the cluster, which starting a twin checks.
///
/// # Safety
///
/// `text` must be a zero-terminated string. `json` must point to memory a pointer can be written
/// to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_twin_read_wiring(
    text: *const c_char,
    format: c_int,
    json: *mut *mut c_char,
) -> RfqTwinStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: as in `rfq_twin_read_chip`.
        let text = unsafe { get_text(text, "text") }?;
        let format = get_format(format)?;
        let wiring = Wiring::parse(text, format).map_err(|error| invalid(error.to_string()))?;
        wiring
            .check_values()
            .map_err(|error| invalid(error.to_string()))?;
        // SAFETY: as above.
        unsafe { put_json(json, &wiring) }
    }))
}

/// Checks the JSON of a chip: that it has the attributes of a chip and no others, each of its type,
/// and each value in its range.
///
/// # Safety
///
/// `chip` must be a zero-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_twin_check_chip(chip: *const c_char) -> RfqTwinStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `chip` is null or a zero-terminated string.
        let chip = unsafe { get_text(chip, "chip") }?;
        Chip::parse(chip, Format::Json)
            .map(|_| ())
            .map_err(|error| invalid(error.to_string()))
    }))
}

/// Checks the JSON of a wiring, as `rfq_twin_check_chip` checks a chip's, as far as it can be
/// without the chip and the cluster.
///
/// # Safety
///
/// `wiring` must be a zero-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_twin_check_wiring(wiring: *const c_char) -> RfqTwinStatus {
    run(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `wiring` is null or a zero-terminated string.
        let wiring = unsafe { get_text(wiring, "wiring") }?;
        let wiring =
            Wiring::parse(wiring, Format::Json).map_err(|error| invalid(error.to_string()))?;
        wiring
            .check_values()
            .map_err(|error| invalid(error.to_string()))
    }))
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
        let twin = unsafe { twin.as_ref() }.ok_or_else(|| get_null_failure("twin"))?;
        if json.is_null() {
            return Err(get_null_failure("json"));
        }
        let (cluster, racks) = twin.emulators.get_addresses();
        let racks: BTreeMap<String, String> = racks;
        let text = json!({"cluster": cluster, "racks": racks}).to_string();
        let text = CString::new(text).map_err(|_| internal("an address holds a zero byte"))?;
        // SAFETY: `json` is not null, and the caller guarantees it can be written to.
        unsafe { *json = text.into_raw() };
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

fn get_format(format: c_int) -> Result<Format, Failure> {
    match format {
        RFQ_TWIN_FORMAT_JSON => Ok(Format::Json),
        RFQ_TWIN_FORMAT_YAML => Ok(Format::Yaml),
        RFQ_TWIN_FORMAT_TOML => Ok(Format::Toml),
        other => Err(invalid(format!(
            "the format is {other}, and must be RFQ_TWIN_FORMAT_JSON, _YAML or _TOML"
        ))),
    }
}

/// Writes a value as JSON text to `*json`.
///
/// # Safety
///
/// `json` must be null or point to memory a pointer can be written to.
unsafe fn put_json(json: *mut *mut c_char, value: &impl serde::Serialize) -> Result<(), Failure> {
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

fn invalid(message: String) -> Failure {
    (RfqTwinStatus::RFQ_TWIN_INVALID_INPUT, message)
}

fn internal(message: &str) -> Failure {
    (
        RfqTwinStatus::RFQ_TWIN_INTERNAL_ERROR,
        format!("internal error: {message}"),
    )
}
