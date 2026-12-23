// This code is part of Tergite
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

//! The `bcc` command

use std::process::ExitCode;

use bcc::cli::{self, Command};
use bcc_config::{Devices, SettingsContext};

fn main() -> ExitCode {
    let cli = match cli::parse(std::env::args_os().skip(1).collect()) {
        Ok(cli) => cli,
        Err(error) => error.exit(),
    };
    if let Err(message) = run(&cli.command) {
        eprintln!("bcc: {message}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn run(command: &Command) -> Result<(), String> {
    let context = SettingsContext::from_process().map_err(|error| error.to_string())?;
    let env_files = command.env_files();
    let devices = if env_files.is_empty() {
        Devices::load_from_environment(&context)
    } else {
        Devices::load(env_files, &context)
    }
    .map_err(|error| error.to_string())?;
    if let Command::Worker(args) = command
        && let Some(name) = args.device.as_deref()
        && devices.get(Some(name)).is_none()
    {
        return Err(format!(
            "no device named {name}; the devices are {}",
            devices.names().join(", ")
        ));
    }
    Err(format!(
        "{} is not yet implemented in the Rust backend",
        command.name()
    ))
}
