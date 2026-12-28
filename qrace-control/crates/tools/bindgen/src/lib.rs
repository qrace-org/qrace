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

//! Writes the low layer of a wrapper in another language from the Rust source of a C ABI.
//!
//! It works in two stages. The first reads a crate's `extern "C"` functions and the types
//! they use, classifies them by the conventions of the ABI and what the crate's
//! `bindings.toml` states, and writes `abi.json`. The second writes a language's files from
//! `abi.json`. A function that cannot be classified is an error, never a guess.

pub mod abi;
pub mod classify;
pub mod error;
pub mod files;
pub mod header;
pub mod languages;
pub mod source;

use std::fs;
use std::path::Path;

use abi::Abi;
use error::{Error, Result};
use files::GeneratedFile;

/// The file beside a crate's `Cargo.toml` that states what its source does not show.
pub const SETTINGS_NAME: &str = "bindings.toml";
/// The file beside a crate's `Cargo.toml` that its ABI is written to.
pub const ABI_NAME: &str = "abi.json";

/// Reads the ABI of the crate in `crate_dir` from its source, its manifest and its
/// `bindings.toml`, and checks it against the crate's C header if it has one. `prefix` is what
/// the name of each of its functions starts with.
pub fn read_abi(crate_dir: &Path, prefix: &str) -> Result<Abi> {
    let source = source::read_source(crate_dir)?;
    let manifest = source::read_manifest(crate_dir)?;
    let settings = classify::read_settings(&crate_dir.join(SETTINGS_NAME))?;
    let abi = classify::classify(&source, &manifest, prefix, &settings)?;
    header::check_header(crate_dir, &abi.name, prefix, &source)?;
    Ok(abi)
}

/// The ABI as the `abi.json` to write beside the crate's `Cargo.toml`.
pub fn get_abi_file(abi: &Abi) -> Result<GeneratedFile> {
    let json = serde_json::to_string_pretty(abi)
        .map_err(|error| Error::new(format!("the ABI cannot be written as JSON: {error}")))?;
    Ok(GeneratedFile {
        path: ABI_NAME.to_owned(),
        text: format!("{json}\n"),
    })
}

/// Reads an `abi.json`.
pub fn read_abi_file(path: &Path) -> Result<Abi> {
    let json = fs::read_to_string(path)
        .map_err(|error| Error::new(format!("{}: {error}", path.display())))?;
    serde_json::from_str(&json).map_err(|error| Error::new(format!("{}: {error}", path.display())))
}
