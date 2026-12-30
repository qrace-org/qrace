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
//! A cloud that a program starts and stops.

use std::ffi::{CString, c_char};
use std::time::Duration;

use qrace_cloud::{Cloud, Config, StartError, TokenScope, create_token};
use tokio::runtime::Runtime;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

use crate::error::{Failure, QraceCloudStatus};
use crate::memory::{free, get, get_text, put, put_text};

/// How long a cloud may take to answer what it has begun, once it is told to stop.
const STOP_TIME: Duration = Duration::from_secs(10);

/// A cloud that is served on threads of its own until it is stopped.
pub struct QraceCloudServer {
    url: CString,
    // An option, as stopping takes them out.
    parts: Option<Parts>,
}

/// What a cloud runs on.
struct Parts {
    runtime: Runtime,
    stop: oneshot::Sender<()>,
    serving: JoinHandle<Result<(), StartError>>,
}

/// Starts a cloud, which is served until `qrace_cloud_server_stop`.
///
/// `config` is the text of a configuration file, in TOML. See docs/configuration.md. It writes no log: run the program
/// `qrace cloud start` for a cloud that is to stay.
///
/// # Safety
///
/// `config` is null or a zero-terminated string, and `server` is null or can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_cloud_server_start(
    config: *const c_char,
    server: *mut *mut QraceCloudServer,
) -> QraceCloudStatus {
    // SAFETY: as the caller guarantees.
    let make = || start(unsafe { get_text(config, "config") }?);
    // SAFETY: as the caller guarantees.
    unsafe { put(server, "server", make) }
}

/// The address of a cloud, as its configuration has it. The library owns it: do not free it. It is valid until the cloud is
/// stopped.
///
/// # Safety
///
/// `server` is null or a live cloud, and `url` is null or can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_cloud_server_get_url(
    server: *const QraceCloudServer,
    url: *mut *const c_char,
) -> QraceCloudStatus {
    crate::error::run(|| {
        // SAFETY: as the caller guarantees.
        let server = unsafe { get(server, "server") }?;
        if url.is_null() {
            return Err(Failure::invalid("'url' is null"));
        }
        // SAFETY: `url` is not null, and the caller guarantees it can be written to.
        unsafe { url.write(server.url.as_ptr()) };
        Ok(())
    })
}

/// Stops a cloud once it has answered what it has begun, for at most 10 seconds, and frees it. Null is ignored.
///
/// # Safety
///
/// `server` is null, or a cloud that is not stopped yet and that no other thread uses.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_cloud_server_stop(server: *mut QraceCloudServer) {
    // SAFETY: as the caller guarantees.
    unsafe { free(server) }
}

/// Makes a token of a user, for whoever runs a cloud and needs no login. The cloud may be running, or not.
///
/// `config` is the text of the cloud's configuration, `email` that of the user, who is created if there is none, and `days`
/// how long the token lives. The token runs jobs in the project that is the user's alone; if `is_for_everything`, it does
/// all that the user may instead. Free it with `qrace_cloud_free_string`.
///
/// # Safety
///
/// `config` and `email` are null or zero-terminated strings, and `token` is null or can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_cloud_create_token(
    config: *const c_char,
    email: *const c_char,
    is_for_everything: bool,
    days: u32,
    token: *mut *mut c_char,
) -> QraceCloudStatus {
    let make = || {
        // SAFETY: as the caller guarantees.
        let config = Config::parse(unsafe { get_text(config, "config") }?)?;
        // SAFETY: as the caller guarantees.
        let email = unsafe { get_text(email, "email") }?;
        let scope = match is_for_everything {
            true => TokenScope::Everything,
            false => TokenScope::OwnProject,
        };
        Ok(make_runtime()?.block_on(create_token(&config, email, scope, days))?)
    };
    // SAFETY: as the caller guarantees.
    unsafe { put_text(token, "token", make) }
}

impl Drop for QraceCloudServer {
    fn drop(&mut self) {
        let Some(parts) = self.parts.take() else {
            return;
        };
        // It fails if the cloud has stopped by itself.
        let _ = parts.stop.send(());
        let serving = async { tokio::time::timeout(STOP_TIME, parts.serving).await };
        let _ = parts.runtime.block_on(serving);
        parts.runtime.shutdown_background();
    }
}

/// Starts a cloud from the text of its configuration.
fn start(config: &str) -> Result<QraceCloudServer, Failure> {
    let config = Config::parse(config)?;
    let url = CString::new(config.server.url.as_str().trim_end_matches('/'))
        .map_err(|_| Failure::invalid("server.url holds a zero byte"))?;
    let runtime = make_runtime()?;
    let (cloud, listener) = runtime.block_on(async {
        let cloud = Cloud::start(config).await?;
        let listener = cloud.listen().await?;
        Ok::<_, StartError>((cloud, listener))
    })?;
    let (stop, stopped) = oneshot::channel();
    let stopped = async {
        let _ = stopped.await;
    };
    let serving = runtime.spawn(cloud.serve_on(listener, stopped));
    let parts = Some(Parts {
        runtime,
        stop,
        serving,
    });
    Ok(QraceCloudServer { url, parts })
}

/// The threads that a cloud runs on.
fn make_runtime() -> Result<Runtime, Failure> {
    Runtime::new().map_err(|error| Failure::internal(format!("no threads: {error}")))
}
