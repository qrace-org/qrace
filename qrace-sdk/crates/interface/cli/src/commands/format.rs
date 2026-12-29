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

//! `qrace fmt`: programs printed, written back or checked.

use super::{PIPED_IN, describe, read_text};
use crate::arguments::FmtArguments;

/// Formats every file before any is written, so that a mistake in one leaves them all as they are.
/// Every file that fails is said, and not only the first.
pub(super) fn format(arguments: &FmtArguments) -> Result<String, String> {
    let mut programs = Vec::with_capacity(arguments.files.len());
    let mut mistakes = Vec::new();
    for file in &arguments.files {
        match read_program(file) {
            Ok(program) => programs.push(program),
            Err(mistake) => mistakes.push(mistake),
        }
    }
    check_none_failed(&mistakes)?;
    if arguments.check {
        return check(&programs);
    }
    if arguments.write {
        return write(&programs);
    }
    Ok(programs
        .iter()
        .map(|program| program.formatted.as_str())
        .collect())
}

/// A program as its file has it, and formatted.
struct Program<'a> {
    file: &'a str,
    text: String,
    formatted: String,
}

impl Program<'_> {
    fn is_formatted(&self) -> bool {
        self.text == self.formatted
    }
}

fn read_program(file: &str) -> Result<Program<'_>, String> {
    let text = read_text(file)?;
    let formatted = qrace_sdk::format_qasm(&text).map_err(|error| describe(file, &error))?;
    Ok(Program {
        file,
        text,
        formatted,
    })
}

/// Nothing to print if every program is formatted. The error names those that are not.
fn check(programs: &[Program]) -> Result<String, String> {
    let mut files = Vec::new();
    for program in programs {
        if !program.is_formatted() {
            files.push(program.file);
        }
    }
    if files.is_empty() {
        return Ok(String::new());
    }
    Err(format!("not formatted: {}", files.join(", ")))
}

/// Writes the programs that are not formatted back to their files, and gives nothing to print.
fn write(programs: &[Program]) -> Result<String, String> {
    if programs.iter().any(|program| program.file == PIPED_IN) {
        return Err("what is piped in has no file to write to".to_owned());
    }
    let mut failures = Vec::new();
    for program in programs {
        if program.is_formatted() {
            continue;
        }
        if let Err(error) = std::fs::write(program.file, &program.formatted) {
            failures.push(format!("{} cannot be written: {error}", program.file));
        }
    }
    check_none_failed(&failures)?;
    Ok(String::new())
}

/// An error that says each failure on a line of its own, if there is one.
fn check_none_failed(failures: &[String]) -> Result<(), String> {
    if failures.is_empty() {
        return Ok(());
    }
    // The first line is given its `error:` where every error is printed.
    Err(failures.join("\nerror: "))
}
