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
use std::sync::Arc;

use bcc::cli::{self, Command, ServeArgs};
use bcc_api::{AcceptAll, ServeOptions};
use bcc_config::{Devices, SettingsContext};
use tracing_subscriber::filter::{LevelFilter, Targets};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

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
    match command {
        Command::Serve(args) => serve(&devices, args),
        _ => Err(format!(
            "{} is not yet implemented in the Rust backend",
            command.name()
        )),
    }
}

/// Logs to stdout at the first device's LOG_LEVEL, and each request served whatever it is
fn set_up_logging(level: &str) {
    let level = match level {
        "DEBUG" => LevelFilter::DEBUG,
        "INFO" => LevelFilter::INFO,
        "WARNING" | "WARN" => LevelFilter::WARN,
        _ => LevelFilter::ERROR,
    };
    let filter = Targets::new()
        .with_default(level)
        .with_target("bcc_api::server", LevelFilter::INFO);
    // a subscriber set already stays
    let _ = tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(filter)
        .try_init();
}

/// Serves the REST API until the process is told to stop
///
/// The API is one process whose requests run on as many threads as there are processors,
/// so `--workers` and `--reload` have nothing to do.
fn serve(devices: &Devices, args: &ServeArgs) -> Result<(), String> {
    set_up_logging(&devices.default_device().log_level);
    let options = ServeOptions {
        host: args.api.host.clone(),
        port: args.api.port,
        forwarded_allow_ips: args.api.forwarded_allow_ips.clone(),
    };
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|error| error.to_string())?;
    runtime
        .block_on(bcc_api::serve(devices, &options, Arc::new(AcceptAll)))
        .map_err(|error| error.to_string())
}
