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

//! The version of the library that is loaded.

use std::ffi::c_char;

use crate::error::{QraceControlStatus, run};
use crate::text::set_text;

/// Writes the version of the library that is loaded to `*version`, as `2027.1.0-rc.4`. It may be
/// another than the one a program was compiled with. Free it with `qrace_control_free_string`.
///
/// # Safety
///
/// `version` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_control_get_version(
    version: *mut *mut c_char,
) -> QraceControlStatus {
    run(|| {
        // SAFETY: the caller guarantees `version` can be written to.
        unsafe { set_text(version, "version", env!("CARGO_PKG_VERSION")) }
    })
}
