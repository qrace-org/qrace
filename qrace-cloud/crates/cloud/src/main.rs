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

//! The program `qrace-cloud`, which `qrace cloud` runs.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use qrace_cloud::{Cloud, Config, write_openapi};
use tracing_subscriber::EnvFilter;

/// Shares quantum devices over the internet.
#[derive(Parser)]
#[command(name = "qrace-cloud", version)]
struct Arguments {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Start a cloud, and serve it until it is told to stop.
    #[command(after_help = "Example:\n  qrace cloud start --config /etc/qrace-cloud/cloud.toml")]
    Start {
        /// The file that configures it.
        #[arg(long, default_value = "cloud.toml", env = "QRACE_CLOUD_CONFIG")]
        config: PathBuf,
    },
    /// Print the OpenAPI description of the API.
    #[command(after_help = "Example:\n  qrace cloud openapi > openapi.json")]
    Openapi,
}

#[tokio::main]
async fn main() -> ExitCode {
    let result = match Arguments::parse().command {
        Command::Start { config } => start(&config).await,
        Command::Openapi => {
            println!("{}", write_openapi());
            Ok(())
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn start(config: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();
    let cloud = Cloud::start(Config::read(config)?).await?;
    cloud.serve(wait_for_stop_signal()).await?;
    Ok(())
}

/// Ends when the program is told to stop, by a service manager or from the keyboard.
async fn wait_for_stop_signal() {
    use tokio::signal::unix::{SignalKind, signal};

    let mut terminate =
        signal(SignalKind::terminate()).expect("a program may listen to its signals");
    tokio::select! {
        _ = terminate.recv() => {}
        _ = tokio::signal::ctrl_c() => {}
    }
}
