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

//! `bcc serve`: the REST API of the devices, in this process

use bcc_config::Devices;
use tracing_subscriber::filter::{LevelFilter, Targets};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

use crate::cli::ServeArgs;
use crate::http::{ServeOptions, serve};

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
        .with(tracing_subscriber::fmt::layer().event_format(crate::cli::logs::PythonFormat))
        .with(filter)
        .try_init();
}

/// Serves the REST API until the process is told to stop
pub fn run(devices: &Devices, args: &ServeArgs) -> Result<(), String> {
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
        .block_on(serve(devices, &options))
        .map_err(|error| error.to_string())
}
