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

//! The files the generator writes, and whether those on disk are still what it writes.

use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{Error, Result};

/// A file to write: its path below the folder it goes into, and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedFile {
    pub path: String,
    pub text: String,
}

/// The paths of the files that are missing from `folder` or differ there from what is
/// generated.
pub fn find_changed_files(folder: &Path, files: &[GeneratedFile]) -> Vec<String> {
    let mut changed = Vec::new();
    for file in files {
        let on_disk = fs::read_to_string(folder.join(&file.path)).unwrap_or_default();
        if on_disk != file.text {
            changed.push(file.path.clone());
        }
    }
    changed
}

/// The paths of the files in `folder`, and the folders below it, that are not generated any
/// more. Only a folder that holds nothing but generated files has such leftovers.
pub fn find_leftover_files(folder: &Path, files: &[GeneratedFile]) -> Result<Vec<String>> {
    let mut on_disk = Vec::new();
    if folder.exists() {
        list_files(folder, &mut on_disk)?;
    }
    let mut leftovers = Vec::new();
    for path in on_disk {
        let relative = path.strip_prefix(folder).unwrap_or(&path);
        let relative = relative.to_string_lossy().replace('\\', "/");
        if !files.iter().any(|file| file.path == relative) {
            leftovers.push(relative);
        }
    }
    leftovers.sort();
    Ok(leftovers)
}

/// Writes the files into `folder`, making the folders they need.
pub fn write_files(folder: &Path, files: &[GeneratedFile]) -> Result<()> {
    for file in files {
        let path = folder.join(&file.path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| Error::new(format!("{}: {error}", parent.display())))?;
        }
        fs::write(&path, &file.text)
            .map_err(|error| Error::new(format!("{}: {error}", path.display())))?;
    }
    Ok(())
}

/// Removes the files in `folder` that are not generated any more.
pub fn remove_leftover_files(folder: &Path, files: &[GeneratedFile]) -> Result<()> {
    for leftover in find_leftover_files(folder, files)? {
        let path = folder.join(leftover);
        fs::remove_file(&path)
            .map_err(|error| Error::new(format!("{}: {error}", path.display())))?;
    }
    Ok(())
}

fn list_files(folder: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
    let entries = fs::read_dir(folder)
        .map_err(|error| Error::new(format!("{}: {error}", folder.display())))?;
    for entry in entries {
        let path = entry
            .map_err(|error| Error::new(format!("{}: {error}", folder.display())))?
            .path();
        if path.is_dir() {
            list_files(&path, files)?;
        } else {
            files.push(path);
        }
    }
    Ok(())
}
