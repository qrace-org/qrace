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

//! The C ABI's way to a server that knows some quantum computers.

use std::ffi::c_char;

use qrace_sdk::{Backend, Provider};

use crate::backend::QraceBackend;
use crate::error::{QraceStatus, get_invalid, run};
use crate::handles::{free, get, put, set};
use crate::job::QraceJob;
use crate::text::get_text;

/// A server that knows some quantum computers, and the token or the key it is asked with.
pub struct QraceProvider(Provider);

/// The quantum computers a server knew when it was asked.
pub struct QraceBackends(Vec<Backend>);

/// Makes a provider of the server at `url`, such as `https://api.example.com` or
/// `http://localhost:8002`. `token` is the app token of an account on it, or null for a server
/// that asks for none. Nothing is sent yet.
///
/// On success `*provider` is a handle to free with `qrace_provider_free`; on failure it is null.
///
/// # Safety
///
/// `url` must be zero-terminated text, `token` null or zero-terminated text, and `provider` must
/// point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_provider_new(
    url: *const c_char,
    token: *const c_char,
    provider: *mut *mut QraceProvider,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(provider, "provider", || {
            let url = get_text(url, "url")?;
            let token = match token.is_null() {
                true => None,
                false => Some(get_text(token, "token")?),
            };
            Ok(QraceProvider(Provider::new(url, token)?))
        })
    }
}

/// Makes a provider of the backend at `url`, such as `http://192.168.1.20:8010`, with no frontend
/// in between. The admin of the backend must have registered the public key of `client`; `key_file`
/// is the path of the PEM file of its private key: RSA, of 3072 to 4096 bits, without a password,
/// that not every user of this computer can read. The key signs each request and is never sent.
/// Nothing is sent yet.
///
/// On success `*provider` is a handle to free with `qrace_provider_free`; on failure it is null.
///
/// # Safety
///
/// `url`, `client` and `key_file` must be zero-terminated text, and `provider` must point to memory
/// a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_provider_new_with_key(
    url: *const c_char,
    client: *const c_char,
    key_file: *const c_char,
    provider: *mut *mut QraceProvider,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(provider, "provider", || {
            let url = get_text(url, "url")?;
            let client = get_text(client, "client")?;
            let key_file = get_text(key_file, "key_file")?;
            Ok(QraceProvider(Provider::with_key(url, client, key_file)?))
        })
    }
}

/// Gives the same backend as a provider for one of the client's own users: the jobs that it sends and
/// finds are that user's alone. It is for a program that sends jobs for others, as a frontend does.
/// `provider` must have been made with a key.
///
/// On success `*user_provider` is a handle to free with `qrace_provider_free`; on failure it is null.
///
/// # Safety
///
/// `provider` must be a handle of a provider, `user` zero-terminated text, and `user_provider` must
/// point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_provider_get_for_user(
    provider: *const QraceProvider,
    user: *const c_char,
    user_provider: *mut *mut QraceProvider,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(user_provider, "user_provider", || {
            let provider = get(provider, "provider")?;
            let user = get_text(user, "user")?;
            Ok(QraceProvider(provider.0.for_user(user)?))
        })
    }
}

/// Asks the server for the quantum computers it knows, those that are offline too.
///
/// On success `*backends` is a handle to free with `qrace_backends_free`; on failure it is null.
///
/// # Safety
///
/// `provider` must be a handle of a provider, and `backends` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_provider_get_backends(
    provider: *const QraceProvider,
    backends: *mut *mut QraceBackends,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(backends, "backends", || {
            let provider = get(provider, "provider")?;
            Ok(QraceBackends(provider.0.backends()?))
        })
    }
}

/// Asks the server for the quantum computer of a name.
///
/// On success `*backend` is a handle to free with `qrace_backend_free`; on failure it is null.
///
/// # Safety
///
/// `provider` must be a handle of a provider, `name` zero-terminated text, and `backend` must point
/// to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_provider_get_backend(
    provider: *const QraceProvider,
    name: *const c_char,
    backend: *mut *mut QraceBackend,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(backend, "backend", || {
            let provider = get(provider, "provider")?;
            let name = get_text(name, "name")?;
            QraceBackend::new(provider.0.get_backend(name)?)
        })
    }
}

/// Asks the server for a job that was sent before, by its id, from this program or another. The
/// bits of its counts are in one register, unless the server has kept the circuits.
///
/// On success `*job` is a handle to free with `qrace_job_free`; on failure it is null.
///
/// # Safety
///
/// `provider` must be a handle of a provider, `job_id` zero-terminated text, and `job` must point
/// to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_provider_get_job(
    provider: *const QraceProvider,
    job_id: *const c_char,
    job: *mut *mut QraceJob,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(job, "job", || {
            let provider = get(provider, "provider")?;
            let job_id = get_text(job_id, "job_id")?;
            QraceJob::new(provider.0.job(job_id)?)
        })
    }
}

/// Writes to `*count` how many backends there are.
///
/// # Safety
///
/// `backends` must be a handle of backends, and `count` must point to memory a `size_t` can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_backends_get_count(
    backends: *const QraceBackends,
    count: *mut usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let backends = unsafe { get(backends, "backends") }?;
        // SAFETY: as the caller guarantees.
        unsafe { set(count, "count", backends.0.len()) }
    })
}

/// Gives the backend at `index`, from 0, as a handle of its own.
///
/// On success `*backend` is a handle to free with `qrace_backend_free`; on failure it is null.
///
/// # Safety
///
/// `backends` must be a handle of backends, and `backend` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_backends_get_backend(
    backends: *const QraceBackends,
    index: usize,
    backend: *mut *mut QraceBackend,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(backend, "backend", || {
            let backends = get(backends, "backends")?;
            let Some(found) = backends.0.get(index) else {
                let count = backends.0.len();
                let message = format!("there is no backend {index}: there are {count}");
                return Err(get_invalid(message));
            };
            QraceBackend::new(found.clone())
        })
    }
}

/// Frees a provider. What it gave stays as it is. Passing null does nothing.
///
/// # Safety
///
/// `provider` must be null or a handle of a provider that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_provider_free(provider: *mut QraceProvider) {
    // SAFETY: as the caller guarantees.
    unsafe { free(provider) }
}

/// Frees backends. Passing null does nothing.
///
/// # Safety
///
/// `backends` must be null or a handle of backends that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_backends_free(backends: *mut QraceBackends) {
    // SAFETY: as the caller guarantees.
    unsafe { free(backends) }
}
