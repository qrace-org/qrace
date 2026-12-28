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

//! What a crate's `Cargo.toml` says of the library it builds.

use std::fs;
use std::path::Path;

use toml::{Table, Value};

use crate::error::{Error, Result};

const MANIFEST_NAME: &str = "Cargo.toml";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    /// The package's name, as Cargo knows it.
    pub package: String,
    /// The library's name, without `lib` and its extension.
    pub library: String,
    pub version: String,
}

/// Reads the manifest of a crate. A version the crate takes from its workspace is read
/// from the nearest manifest above it that has one.
pub fn read_manifest(crate_dir: &Path) -> Result<Manifest> {
    let path = crate_dir.join(MANIFEST_NAME);
    let manifest = read_table(&path)?;
    let package = get_text(&manifest, &["package", "name"])
        .ok_or_else(|| Error::new(format!("{}: it names no package", path.display())))?;
    let library = match get_text(&manifest, &["lib", "name"]) {
        Some(name) => name,
        None => package.replace('-', "_"),
    };
    let version = match get_text(&manifest, &["package", "version"]) {
        Some(version) => version,
        None => read_workspace_version(crate_dir)?,
    };
    Ok(Manifest {
        package,
        library,
        version,
    })
}

fn read_workspace_version(crate_dir: &Path) -> Result<String> {
    for folder in crate_dir.ancestors().skip(1) {
        let path = folder.join(MANIFEST_NAME);
        if !path.is_file() {
            continue;
        }
        let manifest = read_table(&path)?;
        if let Some(version) = get_text(&manifest, &["workspace", "package", "version"]) {
            return Ok(version);
        }
    }
    Err(Error::new(format!(
        "{}: neither it nor a workspace above it has a version",
        crate_dir.join(MANIFEST_NAME).display()
    )))
}

fn read_table(path: &Path) -> Result<Table> {
    let text = fs::read_to_string(path)
        .map_err(|error| Error::new(format!("{}: {error}", path.display())))?;
    toml::from_str(&text).map_err(|error| Error::new(format!("{}: {error}", path.display())))
}

/// The text at a path of keys, or `None` if a key is missing or what is there is no text.
fn get_text(table: &Table, keys: &[&str]) -> Option<String> {
    let (last, parents) = keys.split_last()?;
    let mut table = table;
    for key in parents {
        table = table.get(*key)?.as_table()?;
    }
    match table.get(*last)? {
        Value::String(text) => Some(text.clone()),
        _ => None,
    }
}
