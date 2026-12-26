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

//! Which version of the library this is.

use std::ffi::c_char;

/// C reads text up to a zero byte, so the version ends with one.
const VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), "\0");

/// The version of the library, as `2026.12.0`: a year, a month and a patch.
///
/// The library owns the string: do not free it. Never null.
#[unsafe(no_mangle)]
pub extern "C" fn alq_version() -> *const c_char {
    VERSION.as_ptr().cast()
}
