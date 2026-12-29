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

//! The files the generator writes, and whether those on disk are still what it writes.

use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{Error, Result};

/// What a line of the comment at the top of every file the generator writes ends with. A file
/// without it there is somebody else's, and is never removed.
pub const GENERATED_MARK: &str = "by qrace-control-bindgen. Do not edit.";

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

/// The paths of the files in `folder`, and the folders below it, that the generator wrote
/// once and does not write any more.
pub fn find_leftover_files(folder: &Path, files: &[GeneratedFile]) -> Result<Vec<String>> {
    let mut leftovers = Vec::new();
    for (relative, path) in find_files_not_written(folder, files)? {
        if is_generated(&path) {
            leftovers.push(relative);
        }
    }
    Ok(leftovers)
}

/// The paths of the files in `folder`, and the folders below it, that the generator never
/// wrote: it leaves them alone.
pub fn find_foreign_files(folder: &Path, files: &[GeneratedFile]) -> Result<Vec<String>> {
    let mut foreign = Vec::new();
    for (relative, path) in find_files_not_written(folder, files)? {
        if !is_generated(&path) {
            foreign.push(relative);
        }
    }
    Ok(foreign)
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

/// Removes the files in `folder` that the generator wrote once and does not write any more.
pub fn remove_leftover_files(folder: &Path, files: &[GeneratedFile]) -> Result<()> {
    for leftover in find_leftover_files(folder, files)? {
        let path = folder.join(leftover);
        fs::remove_file(&path)
            .map_err(|error| Error::new(format!("{}: {error}", path.display())))?;
    }
    Ok(())
}

/// The files on disk that are not among `files`, sorted: the path of each below `folder`,
/// and its whole path.
fn find_files_not_written(
    folder: &Path,
    files: &[GeneratedFile],
) -> Result<Vec<(String, PathBuf)>> {
    let mut on_disk = Vec::new();
    if folder.exists() {
        list_files(folder, &mut on_disk)?;
    }
    let mut not_written = Vec::new();
    for path in on_disk {
        let relative = path.strip_prefix(folder).unwrap_or(&path);
        let relative = relative.to_string_lossy().replace('\\', "/");
        if !files.iter().any(|file| file.path == relative) {
            not_written.push((relative, path));
        }
    }
    not_written.sort();
    Ok(not_written)
}

/// Whether a file says that the generator wrote it, in the lines before its first empty one.
/// One that says it further down only quotes it, and one that is no text says nothing.
fn is_generated(path: &Path) -> bool {
    let Ok(text) = fs::read_to_string(path) else {
        return false;
    };
    for line in text.lines() {
        if line.is_empty() {
            return false;
        }
        if line.ends_with(GENERATED_MARK) {
            return true;
        }
    }
    false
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

#[cfg(test)]
mod tests {
    use std::env;
    use std::process;

    use super::*;

    /// An empty folder of this test's own, under the system's folder for temporary files.
    fn make_folder(name: &str) -> PathBuf {
        let folder =
            env::temp_dir().join(format!("qrace-control-bindgen-{}-{name}", process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(folder.join("inner")).unwrap();
        folder
    }

    #[test]
    fn only_a_file_the_generator_wrote_is_a_leftover_and_removed() {
        let folder = make_folder("leftovers");
        let generated = format!("// Generated from the abi.json of abc {GENERATED_MARK}\n");
        fs::write(folder.join("Kept.cs"), &generated).unwrap();
        fs::write(folder.join("inner/Old.cs"), &generated).unwrap();
        let quoting = format!("# Notes\n\nA file here starts with:\n\n{generated}");
        fs::write(folder.join("inner/Notes.md"), quoting).unwrap();
        fs::write(folder.join("abc.node"), [0xff, 0xfe, 0x00]).unwrap();
        let files = [GeneratedFile {
            path: "Kept.cs".to_owned(),
            text: generated,
        }];

        assert_eq!(
            find_leftover_files(&folder, &files).unwrap(),
            ["inner/Old.cs"]
        );
        assert_eq!(
            find_foreign_files(&folder, &files).unwrap(),
            ["abc.node", "inner/Notes.md"]
        );

        remove_leftover_files(&folder, &files).unwrap();

        assert!(!folder.join("inner/Old.cs").exists());
        assert!(folder.join("inner/Notes.md").exists());
        assert!(folder.join("abc.node").exists());
        assert!(folder.join("Kept.cs").exists());
        fs::remove_dir_all(&folder).unwrap();
    }
}
