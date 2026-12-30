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

//! The components of qrace, each a program of its own: `qrace backend` starts `qrace-backend`.

use std::ffi::{OsStr, OsString};
use std::io::ErrorKind;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;

use crate::arguments::refuse;

/// The components there are, for which a missing program can be explained.
const COMPONENTS: [&str; 2] = ["backend", "cloud"];

/// Starts the component that the first word names with the words after it. The component takes
/// the place of this program, so that signals and the status it ends with are its own.
pub(super) fn start(words: &[OsString]) -> Result<String, String> {
    let (name, arguments) = words.split_first().expect("clap gives the name");
    let mut program = OsString::from("qrace-");
    program.push(name);
    for place in list_places(&program) {
        // `exec` returns only if the program could not be started.
        let error = Command::new(&place).args(arguments).exec();
        if error.kind() != ErrorKind::NotFound {
            return Err(format!("cannot start {}: {error}", place.display()));
        }
    }
    refuse(explain_missing(name))
}

/// Lists where a program may be: beside this one, to which `qrace` may be a link, and then on the
/// `PATH`, where a name alone is looked for.
fn list_places(program: &OsStr) -> Vec<PathBuf> {
    let beside = std::env::current_exe()
        .and_then(|path| path.canonicalize())
        .ok()
        .and_then(|path| Some(path.parent()?.join(program)));
    beside.into_iter().chain([program.into()]).collect()
}

fn explain_missing(name: &OsStr) -> String {
    let name = name.to_string_lossy();
    if COMPONENTS.contains(&name.as_ref()) {
        format!("qrace-{name} is not installed\n\n  To install it: pip install \"qrace[{name}]\"")
    } else {
        format!("there is no command '{name}', and no program 'qrace-{name}'")
    }
}
