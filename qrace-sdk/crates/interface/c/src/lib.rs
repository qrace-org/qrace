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

//! The C ABI of alqontrol: what other languages call, and what their wrappers are generated
//! from.
//!
//! A circuit crosses the boundary as a handle: a pointer to a value the library keeps, which
//! the caller frees with the `_free` of its type. Every function returns an [`AlqStatus`] and
//! gives its result through its last argument. When the status is not `ALQ_OK`,
//! [`alq_last_error_message`] says why, on the thread that made the call. Text the library
//! gives is freed with [`alq_free_string`]. No panic leaves the library.

mod circuit;
mod error;
mod handles;
mod qasm;
mod registers;
mod text;
mod version;

pub use circuit::*;
pub use error::{
    AlqStatus, alq_last_error_column, alq_last_error_kind, alq_last_error_line,
    alq_last_error_message,
};
pub use qasm::alq_format_qasm;
pub use registers::*;
pub use text::alq_free_string;
pub use version::alq_version;
