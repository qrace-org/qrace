// This code is part of Tergite
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE.txt file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! The REST API of the Backend Control Computer: the Python backend's API, served by Rust
//!
//! Every route, status code, header, body and message is the Python backend's, so that MSS
//! and the clients cannot tell the two apart.

mod auth;
mod checker;
mod cors;
mod file;
mod http;
pub mod jobfile;
pub mod json;
mod multipart;
mod routes;
mod server;
mod state;
mod validate;

pub use checker::{AcceptAll, CircuitChecker, CircuitRefusal};
pub use server::{Api, ServeError, ServeOptions, serve};
pub use state::StartError;
