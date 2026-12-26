// This code is part of alqontrol.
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

//! OpenQASM 3 text that is no circuit yet.

use std::ffi::c_char;

use crate::error::AlqStatus;
use crate::text::{get_text, put_text};

/// Writes a program the one way the library writes OpenQASM 3: a statement a line, blocks
/// indented by four spaces. Comments are not kept.
///
/// On success `*formatted` is text to free with `alq_free_string`; on failure it is null.
///
/// # Safety
///
/// `qasm` must be zero-terminated text, and `formatted` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn alq_format_qasm(
    qasm: *const c_char,
    formatted: *mut *mut c_char,
) -> AlqStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put_text(formatted, "formatted", || {
            let qasm = get_text(qasm, "qasm")?;
            alqontrol::format_qasm(qasm)
        })
    }
}
