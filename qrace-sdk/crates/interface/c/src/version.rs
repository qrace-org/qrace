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

//! Which qrace a program has loaded.

use std::ffi::c_char;

use crate::error::QraceStatus;
use crate::text::put_text;

/// The version of the library that is loaded, as `2027.1.0-rc.6`. It may be another than the one a
/// program was compiled with.
///
/// On success `*version` is text to free with `qrace_free_string`; on failure it is null.
///
/// # Safety
///
/// `version` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_get_version(version: *mut *mut c_char) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put_text(version, "version", || {
            Ok(env!("CARGO_PKG_VERSION").to_owned())
        })
    }
}
