// This code is part of qrace
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE.txt file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.
//! The `provision` command, which has the script that the packages install do the work

use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, ExitCode};

use clap::ValueEnum;

use super::args::ProvisionArgs;

/// The script, in the folder of the installed program
const SCRIPT: &str = "provision.sh";

/// Creates an instance. The script takes this process's place, so it returns only an error
pub fn run(args: &ProvisionArgs) -> Result<ExitCode, String> {
    let script = find_script().ok_or(
        "only an installed qrace-backend can be provisioned, and this one was not installed by a package",
    )?;
    let error = Command::new(&script).args(list_arguments(args)).exec();
    Err(format!("cannot run {}: {error}", script.display()))
}

/// The script beside the program, which the packages reach through a link
fn find_script() -> Option<PathBuf> {
    let program = std::env::current_exe().ok()?.canonicalize().ok()?;
    let script = program.parent()?.join(SCRIPT);
    script.is_file().then_some(script)
}

/// The arguments as the script takes them; it knows the defaults of those not given
fn list_arguments(args: &ProvisionArgs) -> Vec<String> {
    let device = args
        .device
        .to_possible_value()
        .expect("no device is skipped");
    let mut arguments = vec![
        args.name.clone(),
        "--device".to_owned(),
        device.get_name().to_owned(),
    ];
    if let Some(port) = args.port {
        arguments.extend(["--port".to_owned(), port.to_string()]);
    }
    if let Some(mss_url) = &args.mss_url {
        arguments.extend(["--mss-url".to_owned(), mss_url.clone()]);
    }
    arguments
}
