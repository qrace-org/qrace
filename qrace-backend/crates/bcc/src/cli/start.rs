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

//! `bcc start`: the API and the workers as child processes, a stopped worker restarted
//! alone, and all stopped when the API stops, so that the service manager restarts the
//! backend whole

use std::env;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use bcc_config::Devices;
use bcc_supervisor::{ApiHealth, ApiProcess, SupervisedWorker, Timing, supervise, systemd};
use tokio::signal::unix::{SignalKind, signal};

use crate::cli::StartArgs;
use crate::cli::worker::SUPERVISED_ENV;

/// Runs the backend until it is told to stop, or its API stops, which is an error
pub fn run(devices: &Devices, args: &StartArgs) -> Result<(), String> {
    let binary = env::current_exe().map_err(|error| error.to_string())?;
    let env_files = absolute_paths(&args.env.env_files)?;
    let timing = Timing::default();
    let should_stop = stop_flag()?;
    let mut workers = supervised_workers(devices, args, &binary, &env_files, timing);
    for worker in &mut workers {
        worker
            .start()
            .map_err(|error| format!("cannot start the {} process: {error}", worker.name))?;
    }
    let api = match start_api(devices, args, &binary, &env_files, timing) {
        Ok(api) => api,
        Err(error) => {
            stop_workers(&mut workers, timing);
            return Err(format!("cannot start the api process: {error}"));
        }
    };
    systemd::notify("READY=1");
    let stopped = supervise(
        &mut workers,
        Some(api),
        timing,
        &should_stop,
        systemd::notify,
    );
    match stopped {
        None => Ok(()),
        Some(stopped) => Err(format!(
            "the {} process stopped with exit code {}",
            stopped.name, stopped.code
        )),
    }
}

/// The workers to supervise, not yet started
fn supervised_workers(
    devices: &Devices,
    args: &StartArgs,
    binary: &Path,
    env_files: &[PathBuf],
    timing: Timing,
) -> Vec<SupervisedWorker> {
    // a light worker loads every device, so the longest any of them allows
    let start_seconds = devices
        .iter()
        .map(|settings| settings.max_worker_start_time)
        .max()
        .unwrap_or_default() as f64;
    let mut workers = Vec::new();
    for (name, worker_args) in worker_specs(devices, args.light_workers) {
        let command = command_of(binary, env_files, worker_args, true);
        workers.push(SupervisedWorker::new(name, command, start_seconds, timing));
    }
    workers
}

/// Starts `bcc serve` as a child process, whose health is then asked over HTTP
fn start_api(
    devices: &Devices,
    args: &StartArgs,
    binary: &Path,
    env_files: &[PathBuf],
    timing: Timing,
) -> std::io::Result<ApiProcess> {
    let port = args.api.port.unwrap_or(devices.default_device().port);
    let mut api_args = vec![
        "serve".to_owned(),
        "--host".to_owned(),
        args.api.host.clone(),
        format!("--port={port}"),
    ];
    if let Some(trusted) = &args.api.forwarded_allow_ips {
        api_args.push(format!("--forwarded-allow-ips={trusted}"));
    }
    let child = command_of(binary, env_files, api_args, false)().spawn()?;
    let health = ApiHealth::new(&args.api.host, port, timing.health_timeout);
    Ok(ApiProcess { child, health })
}

/// Stops the workers, as when the API could not be started
fn stop_workers(workers: &mut [SupervisedWorker], timing: Timing) {
    supervise(workers, None, timing, &AtomicBool::new(true), |_| {});
}

/// The name and arguments of each worker: a heavy worker for each device, in the devices'
/// order, then the light workers
pub fn worker_specs(devices: &Devices, light_workers: i64) -> Vec<(String, Vec<String>)> {
    let arguments = |kind: &str, device: Option<&str>| {
        let mut arguments = vec!["worker".to_owned(), "--kind".to_owned(), kind.to_owned()];
        if let Some(device) = device {
            arguments.push(format!("--device={device}"));
        }
        arguments
    };
    let heavy = devices.names().into_iter().map(|device| {
        (
            format!("heavy worker of {device}"),
            arguments("heavy", Some(device)),
        )
    });
    let light = (1..=light_workers)
        .map(|number| (format!("light worker {number}"), arguments("light", None)));
    heavy.chain(light).collect()
}

/// A function that makes the command of a child process of the arguments and env files
// a function rather than one `Command`, as the supervisor makes a new one at each restart; it
// owns copies of its inputs (`'static`) and may move to another thread (`Send`)
fn command_of(
    binary: &Path,
    env_files: &[PathBuf],
    arguments: Vec<String>,
    is_supervised: bool,
) -> impl Fn() -> Command + Send + 'static {
    let binary = binary.to_owned();
    let env_files = env_files.to_vec();
    move || {
        let mut command = Command::new(&binary);
        command.args(&arguments);
        for file in &env_files {
            command.arg("--env-file").arg(file);
        }
        if !env_files.is_empty() {
            let joined = env::join_paths(&env_files).unwrap_or_default();
            command.env("BCC_ENV_FILE", joined);
        }
        if is_supervised {
            command.env(SUPERVISED_ENV, "1");
        } else {
            command.env_remove(SUPERVISED_ENV).stdin(Stdio::null());
        }
        command
    }
}

fn absolute_paths(files: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
    files
        .iter()
        .map(|file| {
            file.canonicalize()
                .map_err(|error| format!("{}: {error}", file.display()))
        })
        .collect()
}

/// Set on SIGTERM or SIGINT, after which the children are stopped
// an `Arc`, as the thread that waits for the signal and the supervisor both hold the flag
fn stop_flag() -> Result<Arc<AtomicBool>, String> {
    let flag = Arc::new(AtomicBool::new(false));
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| error.to_string())?;
    let (terminate_signal, interrupt_signal) = {
        let _guard = runtime.enter();
        (
            signal(SignalKind::terminate()).map_err(|error| error.to_string())?,
            signal(SignalKind::interrupt()).map_err(|error| error.to_string())?,
        )
    };
    let set = flag.clone();
    std::thread::spawn(move || {
        let (mut terminate_signal, mut interrupt_signal) = (terminate_signal, interrupt_signal);
        runtime.block_on(async {
            tokio::select! {
                _ = terminate_signal.recv() => {}
                _ = interrupt_signal.recv() => {}
            }
        });
        set.store(true, Ordering::SeqCst);
    });
    Ok(flag)
}
