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

//! Reads the Rust source of a C ABI crate: its `extern "C"` functions, and the structs, enums
//! and constants beside them, wherever in the crate they are.

mod items;
mod manifest;
mod types;

use std::fs;
use std::path::{Path, PathBuf};

pub use manifest::{Manifest, read_manifest};
pub use types::CType;

use crate::abi::{Constant, Variant};
use crate::error::{Error, Result};

/// What a crate's source declares for C, as it is written: nothing is worked out yet.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Source {
    pub functions: Vec<SourceFunction>,
    pub structs: Vec<SourceStruct>,
    pub enums: Vec<SourceEnum>,
    pub constants: Vec<Constant>,
}

/// A function that is `extern "C"` and keeps its name in the library.
#[derive(Debug, Clone, PartialEq)]
pub struct SourceFunction {
    pub name: String,
    pub docs: String,
    /// The file it is in, for messages.
    pub file: String,
    pub parameters: Vec<Member>,
    /// `None` for a function that returns nothing.
    pub returns: Option<CType>,
}

/// A public struct. One that is not `#[repr(C)]` has no fields C can read: it is only ever
/// pointed to.
#[derive(Debug, Clone, PartialEq)]
pub struct SourceStruct {
    pub name: String,
    pub docs: String,
    pub is_repr_c: bool,
    pub fields: Vec<Member>,
}

/// A public enum of the size of a C `int`.
#[derive(Debug, Clone, PartialEq)]
pub struct SourceEnum {
    pub name: String,
    pub docs: String,
    pub variants: Vec<Variant>,
}

/// A parameter of a function or a field of a struct.
#[derive(Debug, Clone, PartialEq)]
pub struct Member {
    pub name: String,
    pub docs: String,
    pub ctype: CType,
}

/// Reads every Rust file under the `src` folder of a crate.
pub fn read_source(crate_dir: &Path) -> Result<Source> {
    let source_dir = crate_dir.join("src");
    let mut files = Vec::new();
    list_rust_files(&source_dir, &mut files)?;
    files.sort();

    let mut source = Source::default();
    for file in files {
        let text = fs::read_to_string(&file)
            .map_err(|error| Error::new(format!("{}: {error}", file.display())))?;
        let name = file.strip_prefix(crate_dir).unwrap_or(&file);
        add_source_text(&mut source, &name.display().to_string(), &text)?;
    }
    Ok(source)
}

/// Adds what the text of one Rust file declares for C.
pub fn add_source_text(source: &mut Source, file_name: &str, text: &str) -> Result<()> {
    let file = syn::parse_file(text)
        .map_err(|error| Error::new(format!("{file_name}: it is not Rust: {error}")))?;
    items::add_items(source, file_name, &file.items)
}

fn list_rust_files(folder: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
    let entries = fs::read_dir(folder)
        .map_err(|error| Error::new(format!("{}: {error}", folder.display())))?;
    for entry in entries {
        let path = entry
            .map_err(|error| Error::new(format!("{}: {error}", folder.display())))?
            .path();
        if path.is_dir() {
            list_rust_files(&path, files)?;
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
    Ok(())
}
