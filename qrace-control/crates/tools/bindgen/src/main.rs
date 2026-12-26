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

//! Writes a C ABI crate's `abi.json`, or checks that the one on disk is up to date.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use rfqontrol_bindgen::error::{Error, Result};
use rfqontrol_bindgen::files::{GeneratedFile, find_changed_files, write_files};
use rfqontrol_bindgen::{get_abi_file, read_abi};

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
        /// What the name of every function of the ABI starts with, such as `rfq_`.
        #[arg(long)]
        prefix: String,
        /// Write nothing, and fail if `abi.json` is not what would be written.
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
