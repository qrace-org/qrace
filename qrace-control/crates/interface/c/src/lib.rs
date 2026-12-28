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

//! The C ABI of rfqontrol.
//!
//! Configurations, schedules and instructions cross the boundary as opaque handles, each read
//! from text and checked as it is read, so that no handle holds one that is wrong. What a caller
//! builds (sequences, conversion options) and what an instrument answers cross it as handles and
//! `#[repr(C)]` values, checked here. Only what has no fixed shape is JSON text: the syntax tree
//! of a program, the configurations a cluster keeps, and the scope of a channel of a QTM. Every
//! function returns an [`RfqStatus`]; when it is not `RFQ_OK`, [`rfq_last_error_message`] says
//! why. No panic leaves the library.

mod answers;
mod builder;
mod documents;
mod error;
mod operations;
mod outputs;
mod qasm;
mod qblox;
mod results;
mod schedule;
mod sequence;
mod spirack;
mod text;
mod version;

pub use answers::*;
pub use builder::*;
pub use documents::*;
pub use error::{
    RfqStatus, rfq_last_error_column, rfq_last_error_detail, rfq_last_error_line,
    rfq_last_error_message,
};
pub use operations::*;
pub use outputs::*;
pub use qasm::*;
pub use qblox::*;
pub use results::*;
pub use schedule::rfq_compile_to_device;
pub use sequence::*;
pub use spirack::*;
pub use text::rfq_free_string;
pub use version::rfq_get_version;
