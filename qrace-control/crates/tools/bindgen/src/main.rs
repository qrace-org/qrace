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

//! Writes a C ABI crate's `abi.json` and the low layer of a wrapper from it, or checks that
//! those on disk are up to date.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use qrace_control_bindgen::error::{Error, Result};
use qrace_control_bindgen::files::{GeneratedFile, find_changed_files, find_foreign_files};
use qrace_control_bindgen::files::{find_leftover_files, remove_leftover_files, write_files};
use qrace_control_bindgen::languages::{LANGUAGES, find_language, generate};
use qrace_control_bindgen::{get_abi_file, read_abi, read_abi_file};

#[derive(Parser)]
#[command(version, about)]
struct Arguments {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Read the source of a C ABI crate and write `abi.json` beside its `Cargo.toml`.
    Abi {
        /// The folder of the crate, which holds its `Cargo.toml` and, if it needs one, its
        /// `bindings.toml`.
        crate_dir: PathBuf,
        /// What the name of every function of the ABI starts with, such as `qrace_control_`.
        #[arg(long)]
        prefix: String,
        /// Write nothing, and fail if `abi.json` is not what would be written.
        #[arg(long)]
        check: bool,
    },
    /// Write the low layer of a wrapper in one language from an `abi.json`.
    Generate {
        /// The `abi.json` to write it from.
        abi: PathBuf,
        /// The language, by the name of its folder under `bindings/`, such as `csharp`.
        #[arg(long)]
        language: String,
        /// The folder to write into. A file there that the generator wrote once and does not
        /// write any more is removed; any other file is left, and named.
        #[arg(long)]
        output: PathBuf,
        /// Write nothing, and fail if the folder is not what would be written.
        #[arg(long)]
        check: bool,
    },
}

fn main() -> ExitCode {
    let arguments = Arguments::parse();
    let outcome = match arguments.command {
        Command::Abi {
            crate_dir,
            prefix,
            check,
        } => write_abi(&crate_dir, &prefix, check),
        Command::Generate {
            abi,
            language,
            output,
            check,
        } => write_language(&abi, &language, &output, check),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn write_abi(crate_dir: &Path, prefix: &str, is_check: bool) -> Result<()> {
    let abi = read_abi(crate_dir, prefix)?;
    let files = [get_abi_file(&abi)?];
    write_or_check(crate_dir, &files, is_check)
}

fn write_language(
    abi_path: &Path,
    language_name: &str,
    output: &Path,
    is_check: bool,
) -> Result<()> {
    let Some(language) = find_language(language_name) else {
        let known: Vec<&str> = LANGUAGES.iter().map(|(_, name)| *name).collect();
        return Err(Error::new(format!(
            "`{language_name}` is no language the generator writes: it writes {}",
            known.join(", ")
        )));
    };
    let abi = read_abi_file(abi_path)?;
    let files = generate(&abi, language)?;
    let leftovers = find_leftover_files(output, &files)?;
    if is_check && !leftovers.is_empty() {
        return Err(Error::new(format!(
            "{}: no longer generated: {}",
            output.display(),
            leftovers.join(", ")
        )));
    }
    write_or_check(output, &files, is_check)?;
    if is_check {
        return Ok(());
    }
    remove_leftover_files(output, &files)?;
    let foreign = find_foreign_files(output, &files)?;
    if !foreign.is_empty() {
        eprintln!(
            "{}: left as they are, not being generated: {}",
            output.display(),
            foreign.join(", ")
        );
    }
    Ok(())
}

fn write_or_check(folder: &Path, files: &[GeneratedFile], is_check: bool) -> Result<()> {
    if !is_check {
        return write_files(folder, files);
    }
    let changed = find_changed_files(folder, files);
    if changed.is_empty() {
        return Ok(());
    }
    Err(Error::new(format!(
        "{}: out of date: {}",
        folder.display(),
        changed.join(", ")
    )))
}
