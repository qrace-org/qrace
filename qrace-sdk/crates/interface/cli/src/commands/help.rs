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

//! The manual and the completions, which are written from the same description of the command line
//! as its help.

use std::path::Path;

use clap::CommandFactory;
use clap_complete::Shell;

use crate::arguments::Arguments;

/// The name of the program.
const PROGRAM: &str = "qrace";

/// Gets the script that completes the commands in a shell.
pub(super) fn get_completions(shell: Shell) -> String {
    let mut script = Vec::new();
    clap_complete::generate(shell, &mut Arguments::command(), PROGRAM, &mut script);
    String::from_utf8(script).expect("completions are text")
}

/// Writes a page of the manual for the program and one for each command, as `qrace-run.1`.
pub(super) fn write_manual(folder: &Path) -> Result<String, String> {
    clap_mangen::generate_to(Arguments::command(), folder)
        .map_err(|error| format!("cannot write to {}: {error}", folder.display()))?;
    Ok(String::new())
}
