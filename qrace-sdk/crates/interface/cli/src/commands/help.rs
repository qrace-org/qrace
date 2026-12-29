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

//! The help, the manual and the completions, which all are written from the same description of
//! the command line.

use std::ffi::OsString;
use std::path::Path;

use clap_complete::Shell;

use super::component;
use crate::arguments::describe;

/// The name of the program.
const PROGRAM: &str = "qrace";

/// Gets the help of a command, or has the component that has the name print its own.
pub(super) fn get_help(name: Option<&str>) -> Result<String, String> {
    let program = describe();
    let Some(name) = name else {
        return Ok(parse_for_help(program, &[PROGRAM, "--help"]));
    };
    if program.find_subcommand(name).is_some() {
        return Ok(parse_for_help(program, &[PROGRAM, name, "--help"]));
    }
    component::start(&[OsString::from(name), OsString::from("--help")])
}

/// Gets the script that completes the commands in a shell.
pub(super) fn get_completions(shell: Shell) -> String {
    let mut script = Vec::new();
    clap_complete::generate(shell, &mut describe(), PROGRAM, &mut script);
    String::from_utf8(script).expect("completions are text")
}

/// Writes a page of the manual for the program and one for each command, as `qrace-run.1`.
pub(super) fn write_manual(folder: &Path) -> Result<String, String> {
    clap_mangen::generate_to(describe(), folder)
        .map_err(|error| format!("cannot write to {}: {error}", folder.display()))?;
    Ok(String::new())
}

/// Parses a command line that asks for help, which clap returns as an error with the help in it.
fn parse_for_help(program: clap::Command, words: &[&str]) -> String {
    match program.try_get_matches_from(words) {
        Ok(_) => String::new(),
        Err(help) => help.to_string(),
    }
}
