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

//! OpenQASM 3 text that is no circuit yet.

use std::ffi::c_char;

use crate::error::QraceStatus;
use crate::text::{get_text, put_text};

/// Writes a program the one way the library writes OpenQASM 3: a statement a line, blocks
/// indented by four spaces. Comments are kept. An OpenQASM 2 program is written as
/// OpenQASM 3.
///
/// On success `*formatted` is text to free with `qrace_free_string`; on failure it is null.
///
/// # Safety
///
/// `qasm` must be zero-terminated text, and `formatted` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_format_qasm(
    qasm: *const c_char,
    formatted: *mut *mut c_char,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put_text(formatted, "formatted", || {
            let qasm = get_text(qasm, "qasm")?;
            qrace_sdk::format_qasm(qasm)
        })
    }
}

/// Writes an OpenQASM 2 program as OpenQASM 3, each statement on the line it was on: the version
/// becomes 3.0, and `qelib1.inc` becomes `stdgates.inc` with definitions of the gates that file
/// lacks and the program uses.
///
/// On success `*converted` is text to free with `qrace_free_string`; on failure it is null. A
/// program that does not say it is OpenQASM 2 is `QRACE_INVALID_INPUT`, and one with an `opaque`
/// gate `QRACE_UNSUPPORTED`.
///
/// # Safety
///
/// `qasm` must be zero-terminated text, and `converted` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_convert_qasm2(
    qasm: *const c_char,
    converted: *mut *mut c_char,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put_text(converted, "converted", || {
            let qasm = get_text(qasm, "qasm")?;
            qrace_sdk::convert_qasm2(qasm)
        })
    }
}
