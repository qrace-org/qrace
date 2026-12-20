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
//! The C ABI of rfqontrol-tuner. Its rules are rfqontrol's: text and numbers cross, not structs; a

//! rfqontrol's twin, for a caller to tune a chip that is not there: a chip behind an emulated cluster and
//! SPI racks, as `rfqontrol-twin-ffi` starts it. Built with the `twin` feature.

use std::collections::BTreeMap;
use std::ffi::c_char;
use std::panic::{AssertUnwindSafe, catch_unwind};

use rfqontrol_tuner::{Error, ErrorKind};
use rfqontrol_twin::{Emulators, Options, Twin};
use serde_json::json;

use super::{RfqTunerStatus, clear_output, get_text, run, set_text};

/// A running twin.
pub struct RfqTunerTwin {
    emulators: Emulators,
}

/// Starts a twin on free local ports, from the text of its chip and its wiring, as rfqontrol's
/// `rfq_twin_start`. `options` is null or rfqontrol's JSON of a twin's options, such as `{"cluster":
/// "cluster0", "seed": 7}`. The twin is the caller's, to stop with `rfq_tuner_twin_stop`.
///
/// # Safety
///
/// `chip` and `wiring` are zero-terminated strings, and `options` null or one; `twin` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_twin_start(
    chip: *const c_char,
    wiring: *const c_char,
    options: *const c_char,
    twin: *mut *mut RfqTunerTwin,
) -> RfqTunerStatus {
    run(|| {
        // SAFETY: the caller guarantees `twin` is null or can be written to.
        unsafe { clear_output(twin, "twin") }?;
        // SAFETY: the caller guarantees each is null or a zero-terminated string.
        let (chip, wiring) = unsafe { (get_text(chip, "chip")?, get_text(wiring, "wiring")?) };
        let options: Options = if options.is_null() {
            Options::default()
        } else {
            // SAFETY: `options` is not null, and the caller guarantees it is a zero-terminated string.
            let text = unsafe { get_text(options, "options") }?;
            serde_json::from_str(text).map_err(|error| {
                Error::invalid_input(format!("the options are not those of a twin: {error}"))
            })?
        };
        let emulators = Twin::start_from_text(chip, wiring, &options).map_err(|error| {
            let kind = if error.is_listening() {
                ErrorKind::Connection
            } else {
                ErrorKind::InvalidInput
            };
            Error::new(kind, error.to_string())
        })?;
        let handle = Box::into_raw(Box::new(RfqTunerTwin { emulators }));
        // SAFETY: `twin` is not null, and the caller guarantees it can be written to.
        unsafe { *twin = handle };
        Ok(())
    })
}

/// The twin's addresses, as JSON: `{"cluster": "HOST:PORT", "racks": {"spi_rack": "socket://HOST:PORT"}}`,
/// a cluster's address and an SPI rack's port of the session's JSON. The text is the caller's, to free with
/// `rfq_tuner_free_string`.
///
/// # Safety
///
/// `twin` is a running twin; `json` can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_twin_get_addresses(
    twin: *const RfqTunerTwin,
    json: *mut *mut c_char,
) -> RfqTunerStatus {
    run(|| {
        // SAFETY: the caller guarantees `json` is null or can be written to.
        unsafe { clear_output(json, "json") }?;
        // SAFETY: the caller guarantees `twin` is null or a running twin.
        let twin =
            unsafe { twin.as_ref() }.ok_or_else(|| Error::invalid_input("'twin' is null"))?;
        let (cluster, racks): (String, BTreeMap<String, String>) = twin.emulators.get_addresses();
        let text = json!({"cluster": cluster, "racks": racks}).to_string();
        // SAFETY: the caller guarantees `json` is null or can be written to.
        unsafe { set_text(json, "json", &text) }
    })
}

/// Stops a twin: its instruments stop listening, and it is freed. Null is ignored.
///
/// # Safety
///
/// `twin` is null, or a running twin that is not used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rfq_tuner_twin_stop(twin: *mut RfqTunerTwin) {
    if twin.is_null() {
        return;
    }
    // SAFETY: the caller guarantees `twin` came from `Box::into_raw` in `rfq_tuner_twin_start`.
    let _ = catch_unwind(AssertUnwindSafe(|| drop(unsafe { Box::from_raw(twin) })));
}
