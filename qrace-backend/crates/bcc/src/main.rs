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

use std::path::PathBuf;
use std::process::ExitCode;

use bcc::cli::{self, Command, ServeArgs};
use bcc_api::ServeOptions;
use bcc_config::{Devices, SettingsContext, read_device_settings};
use bcc_device::gate_level;
use tracing_subscriber::filter::{LevelFilter, Targets};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

fn main() -> ExitCode {
    let cli = match cli::parse(std::env::args_os().skip(1).collect()) {
        Ok(cli) => cli,
        Err(error) => error.exit(),
    };
    let outcome = match &cli.command {
        Command::CheckGateLevel(args) => check_gate_level(&args.env_files),
        command => run(command).map(|()| ExitCode::SUCCESS),
    };
    outcome.unwrap_or_else(|message| {
        eprintln!("bcc: {message}");
        ExitCode::FAILURE
    })
}

/// Checks the devices of the env files, printing what it found of each; fails if it found an
/// error
fn check_gate_level(env_files: &[PathBuf]) -> Result<ExitCode, String> {
    let context = SettingsContext::from_process().map_err(|error| error.to_string())?;
    let mut status = ExitCode::SUCCESS;
    for env_file in env_files {
        let resolved = gate_level::resolve(env_file, &context.current_dir);
        let settings =
            read_device_settings(&resolved, &context).map_err(|error| error.to_string())?;
        let findings = gate_level::check_device(&settings).map_err(|error| error.to_string())?;
        let (report, has_errors) = gate_level::report(env_file, &findings);
        print!("{report}");
        if has_errors {
            status = ExitCode::FAILURE;
        }
    }
    Ok(status)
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
        Command::Worker(args) => bcc::worker::run(&devices, args),
        Command::Start(args) => bcc::start::run(&devices, args),
        Command::CheckGateLevel(_) => unreachable!("checked before"),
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
        .with_target("uvicorn.access", LevelFilter::INFO);
    // a subscriber set already stays
    let _ = tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer().event_format(bcc_scheduler::PythonFormat))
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
        .block_on(bcc_api::serve(devices, &options))
        .map_err(|error| error.to_string())
}
