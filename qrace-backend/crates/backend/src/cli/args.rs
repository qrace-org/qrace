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

//! The arguments of the `qrace-backend` command

use std::ffi::OsString;
use std::num::ParseIntError;
use std::path::PathBuf;

use clap::error::ErrorKind;
use clap::{ArgAction, Args, CommandFactory, Parser, Subcommand, ValueEnum};

/// The names of the commands
const COMMANDS: [&str; 4] = ["start", "serve", "worker", "check-gate-level"];

/// Manage the Backend Control Computer (the backend); start is the default command.
#[derive(Debug, Parser)]
#[command(
    name = "qrace-backend",
    disable_help_subcommand = true,
    infer_long_args = true,
    args_override_self = true
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

/// What `qrace-backend` is to do
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Serve the API, and run a heavy worker for each device and the light workers
    #[command(infer_long_args = true, args_override_self = true)]
    Start(StartArgs),
    /// Serve the API
    #[command(infer_long_args = true, args_override_self = true)]
    Serve(ServeArgs),
    /// Run one worker
    #[command(infer_long_args = true, args_override_self = true)]
    Worker(WorkerArgs),
    /// Check that devices' configs can run gate-level jobs, without their instruments
    CheckGateLevel(CheckArgs),
}

/// The arguments of `check-gate-level`
#[derive(Debug, Args)]
pub struct CheckArgs {
    /// The env file of each device to check.
    #[arg(value_name = "ENV_FILES")]
    pub env_files: Vec<PathBuf>,
}

/// The env files of the devices
#[derive(Debug, Args)]
pub struct EnvFiles {
    /// The env file of a device to serve, given once for each device; default: the files
    /// QRACE_BACKEND_ENV_FILE names, separated as in PATH, or .env.
    #[arg(long = "env-file", value_name = "ENV_FILES", action = ArgAction::Append)]
    pub env_files: Vec<PathBuf>,
}

/// Where the API listens
#[derive(Debug, Args)]
pub struct ApiArgs {
    /// Bind socket to this host.
    #[arg(long, default_value = "0.0.0.0")]
    pub host: String,
    /// Bind socket to this port; default: the first device's PORT.
    #[arg(long, value_parser = parse_python_int, allow_negative_numbers = true)]
    pub port: Option<i64>,
    /// Allow forwarding of IPS only if done by the given IP.
    #[arg(long)]
    pub forwarded_allow_ips: Option<String>,
    /// Accepted for compatibility; has no effect, the API is one process serving requests
    /// on every processor.
    #[arg(long, value_parser = parse_python_int, allow_negative_numbers = true)]
    pub workers: Option<i64>,
}

/// The arguments of `start`
#[derive(Debug, Args)]
pub struct StartArgs {
    #[command(flatten)]
    pub env: EnvFiles,
    #[command(flatten)]
    pub api: ApiArgs,
    /// The number of workers for every device's postprocessing.
    #[arg(long, default_value = "1", value_parser = parse_python_int, allow_negative_numbers = true)]
    pub light_workers: i64,
}

/// The arguments of `serve`
#[derive(Debug, Args)]
pub struct ServeArgs {
    #[command(flatten)]
    pub env: EnvFiles,
    #[command(flatten)]
    pub api: ApiArgs,
    /// Accepted for compatibility; has no effect.
    #[arg(long = "reload")]
    pub should_reload: bool,
}

/// Which work a worker does
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum WorkerKind {
    Heavy,
    Light,
}

/// The arguments of `worker`
#[derive(Debug, Args)]
pub struct WorkerArgs {
    #[command(flatten)]
    pub env: EnvFiles,
    /// heavy runs a device's preprocessing, executions and recalibrations; light runs every
    /// device's postprocessing.
    #[arg(long, value_enum)]
    pub kind: WorkerKind,
    /// The device a heavy worker runs; default: the first.
    #[arg(long)]
    pub device: Option<String>,
}

impl Command {
    /// What to tell the operator of the flags given that have no effect, as the API is one
    /// process whose requests run on as many threads as there are processors
    pub fn notices(&self) -> Vec<&'static str> {
        let (api, should_reload) = match self {
            Self::Start(args) => (&args.api, false),
            Self::Serve(args) => (&args.api, args.should_reload),
            Self::Worker(_) | Self::CheckGateLevel(_) => return Vec::new(),
        };
        let mut notices = Vec::new();
        if api.workers.is_some() {
            notices.push(
                "--workers has no effect: the API is one process that serves requests on \
                 every processor",
            );
        }
        if should_reload {
            notices.push("--reload has no effect: restart qrace-backend to read a changed config");
        }
        notices
    }

    /// The env files the command was given
    pub fn env_files(&self) -> &[PathBuf] {
        match self {
            Self::Start(args) => &args.env.env_files,
            Self::Serve(args) => &args.env.env_files,
            Self::Worker(args) => &args.env.env_files,
            Self::CheckGateLevel(args) => &args.env_files,
        }
    }

    /// The command as it is typed
    pub fn name(&self) -> &'static str {
        match self {
            Self::Start(_) => "start",
            Self::Serve(_) => "serve",
            Self::Worker(_) => "worker",
            Self::CheckGateLevel(_) => "check-gate-level",
        }
    }
}

/// Parses the arguments after the program's name; an error, printed, exits with 2
pub fn parse(arguments: Vec<OsString>) -> Result<Cli, clap::Error> {
    let arguments =
        std::iter::once(OsString::from("qrace-backend")).chain(with_default_command(arguments));
    let cli = Cli::try_parse_from(arguments)?;
    if let Command::Start(args) = &cli.command
        && args.light_workers < 1
    {
        return Err(Cli::command().error(
            ErrorKind::ValueValidation,
            "--light-workers must be at least 1",
        ));
    }
    Ok(cli)
}

/// The arguments with start before them when they name no command
pub fn with_default_command(arguments: Vec<OsString>) -> Vec<OsString> {
    let names_one = arguments.iter().any(|argument| {
        argument.to_str().is_some_and(|argument| {
            matches!(argument, "-h" | "--help") || COMMANDS.contains(&argument)
        })
    });
    if names_one {
        return arguments;
    }
    let mut with_start = vec![OsString::from("start")];
    with_start.extend(arguments);
    with_start
}

/// An integer as Python's `int` reads one: in surrounding space, with a sign, and with
/// underscores between digits
fn parse_python_int(text: &str) -> Result<i64, String> {
    let trimmed = text.trim();
    let digits = trimmed.strip_prefix(['+', '-']).unwrap_or(trimmed);
    let is_grouped = digits
        .split('_')
        .all(|group| !group.is_empty() && group.bytes().all(|byte| byte.is_ascii_digit()));
    let invalid = || format!("invalid int value: '{text}'");
    if !is_grouped {
        return Err(invalid());
    }
    trimmed
        .replace('_', "")
        .parse()
        .map_err(|_: ParseIntError| invalid())
}
