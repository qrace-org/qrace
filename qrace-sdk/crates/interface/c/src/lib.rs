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

//! The C ABI of qrace: what other languages call, and what their wrappers are generated
//! from.
//!
//! A circuit, options and results cross the boundary as handles: pointers to values the
//! library keeps, each of which the caller frees with the `_free` of its type. Every function
//! that can fail returns a [`QraceStatus`] and gives its result through its last argument. When
//! the status is not `QRACE_OK`, [`qrace_last_error_message`] says why, on the thread that made
//! the call. Text the library gives is freed with [`qrace_free_string`]. No panic leaves the
//! library.

mod algorithms;
mod arrays;
mod backend;
mod booking;
mod circuit;
mod combining;
mod counts;
mod data;
mod draw;
mod error;
mod gradient;
mod handles;
mod instructions;
mod job;
mod latex;
mod measured;
mod measurement;
mod noise;
mod observables;
mod parameters;
mod project;
mod provider;
mod qasm;
mod registers;
mod simulate;
mod size;
mod statevector;
mod svg;
mod target;
mod text;
mod time;
mod transpile;
mod version;

pub use algorithms::*;
pub use backend::*;
pub use booking::*;
pub use circuit::*;
pub use combining::*;
pub use counts::*;
pub use draw::*;
pub use error::{
    QraceStatus, qrace_last_error_column, qrace_last_error_line, qrace_last_error_message,
};
pub use gradient::*;
pub use instructions::{
    QraceInstructions, qrace_instructions_free, qrace_instructions_get_clbits,
    qrace_instructions_get_condition_clbits, qrace_instructions_get_condition_values,
    qrace_instructions_get_count, qrace_instructions_get_else_block,
    qrace_instructions_get_if_block, qrace_instructions_get_name, qrace_instructions_get_params,
    qrace_instructions_get_qubits, qrace_quantum_circuit_get_instructions,
};
pub use job::*;
pub use latex::*;
pub use measured::*;
pub use noise::*;
pub use observables::*;
pub use parameters::*;
pub use project::*;
pub use provider::*;
pub use qasm::{qrace_convert_qasm2, qrace_format_qasm};
pub use registers::*;
pub use simulate::*;
pub use size::*;
pub use statevector::*;
pub use svg::*;
pub use target::*;
pub use text::qrace_free_string;
pub use transpile::*;
pub use version::qrace_get_version;
