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

//! The `qrace` command: draws, runs and formats an OpenQASM 3 program, and starts the other
//! components of qrace.

mod arguments;
mod commands;
mod histogram;
mod json;
mod values;

use std::io::Write;
use std::process::ExitCode;

fn main() -> ExitCode {
    let arguments = arguments::parse();
    match commands::run(&arguments.command) {
        Ok(output) => {
            // Writing fails if what reads the output has stopped reading, as `head` does: that
            // is no failure of the command.
            let _ = std::io::stdout().write_all(output.as_bytes());
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}
