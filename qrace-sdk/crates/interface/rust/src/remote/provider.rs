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

//! A server that knows some quantum computers, and the account it is used with.

use std::path::Path;

use qrace_control::{Error, ErrorKind, Result};

use crate::remote::backend::Backend;
use crate::remote::connection::{Account, Connection};
use crate::remote::job::{Job, check_job_id, get_jobs_path};
use crate::remote::key::ClientKey;
use crate::remote::messages::{Device, DeviceList};

const LISTING: &str = "the backends could not be listed";

/// A server that knows some quantum computers: tergite-frontend's API, or a backend itself.
#[derive(Debug, Clone)]
pub struct Provider {
    connection: Connection,
}

impl Provider {
    /// The server at a URL, such as `https://api.example.com` or `http://localhost:8002`.
    ///
    /// The token is the app token that the server's dashboard gave, or `None` for a server that
    /// asks for none. It is sent with every request, so a server that is not on this computer
    /// should have a URL that starts with `https`. Nothing is sent yet.
    pub fn new(url: &str, token: Option<&str>) -> Result<Self> {
        let account = match token {
            Some(token) => Account::Token(token.to_owned()),
            None => Account::Anyone,
        };
        let connection = Connection::new(url, account)?;
        Ok(Self { connection })
    }

    /// The backend at a URL, such as `http://192.168.1.20:8010`, with no frontend in between.
    ///
    /// The backend's admin must have registered the public key of `client`, and `key_file` is the
    /// PEM file of its private key: RSA, of 3072 to 4096 bits, without a password, that not every
    /// user of this computer can read. The key stays in this program, which signs each request with
    /// it. Nothing is sent yet.
    pub fn with_key(url: &str, client: &str, key_file: impl AsRef<Path>) -> Result<Self> {
        let key = ClientKey::load(client, key_file.as_ref())?;
        let connection = Connection::new(url, Account::Key(key))?;
        Ok(Self { connection })
    }

    /// The same backend, asked for one of the client's own users: the jobs that it sends and finds
    /// are that user's alone. It is for a program that sends jobs for others, as a frontend does.
    pub fn for_user(&self, user: &str) -> Result<Self> {
        let Account::Key(key) = self.connection.account() else {
            let message = "only a provider with a key can send jobs for its users";
            return Err(Error::new(ErrorKind::Unsupported, message));
        };
        let account = Account::Key(key.with_user(user)?);
        let connection = self.connection.with_account(account);
        Ok(Self { connection })
    }

    /// The URL of the server.
    pub fn url(&self) -> &str {
        self.connection.url()
    }

    /// The quantum computers the server knows, those that are offline too.
    pub fn backends(&self) -> Result<Vec<Backend>> {
        let devices = match self.connection.is_to_backend() {
            true => self.get_devices_of_backend()?,
            false => self.get_devices_of_frontend()?,
        };
        let mut backends = Vec::new();
        for device in devices {
            backends.push(Backend::new(device, self.connection.clone())?);
        }
        Ok(backends)
    }

    /// The quantum computer of a name.
    pub fn get_backend(&self, name: &str) -> Result<Backend> {
        let mut names = Vec::new();
        for backend in self.backends()? {
            if backend.name == name {
                return Ok(backend);
            }
            names.push(backend.name);
        }
        let known = names.join(", ");
        let message = format!("there is no backend '{name}': the server has [{known}]");
        Err(Error::new(ErrorKind::InvalidInput, message))
    }

    /// A job that was sent before, by its id, from this program or another.
    ///
    /// The bits of its counts are in one register, unless the server has kept the circuits.
    pub fn job(&self, job_id: &str) -> Result<Job> {
        check_job_id(job_id)?;
        if self.connection.is_to_backend() {
            return self.find_job_at_backend(job_id);
        }
        Job::found_at_frontend(job_id.to_owned(), self.connection.clone()).check_known()
    }

    fn get_devices_of_frontend(&self) -> Result<Vec<Device>> {
        let devices: DeviceList = self.connection.get("/devices/", LISTING)?;
        Ok(devices.data)
    }

    /// The devices of a backend, which gives their names first. One that has not told what it is
    /// yet is left out.
    fn get_devices_of_backend(&self) -> Result<Vec<Device>> {
        let mut devices = Vec::new();
        for name in self.get_device_names()? {
            let path = format!("/{name}/static-properties");
            match self.connection.get::<Device>(&path, LISTING) {
                Ok(device) => devices.push(Device { name, ..device }),
                Err(error) if error.kind == ErrorKind::InvalidInput => {}
                Err(error) => return Err(error),
            }
        }
        Ok(devices)
    }

    fn get_device_names(&self) -> Result<Vec<String>> {
        let names: Vec<String> = self.connection.get("/devices", LISTING)?;
        for name in &names {
            check_device_name(name)?;
        }
        Ok(names)
    }

    /// The job, at whichever of the backend's devices knows it. One that cannot be asked matters
    /// only if no other has the job.
    fn find_job_at_backend(&self, job_id: &str) -> Result<Job> {
        let mut failure = None;
        for name in self.get_device_names()? {
            let path = get_jobs_path(&name);
            let job = Job::at_backend(job_id.to_owned(), path, self.connection.clone());
            match job.check_known() {
                Ok(job) => return Ok(job),
                Err(error) if error.kind == ErrorKind::InvalidInput => {}
                Err(error) => failure = Some(error),
            }
        }
        let message = format!("no job of yours has the id {job_id}");
        Err(failure.unwrap_or(Error::new(ErrorKind::InvalidInput, message)))
    }
}

/// Refuses a name that would change the meaning of a path it is made part of.
fn check_device_name(name: &str) -> Result<()> {
    let is_plain = |character: char| character.is_alphanumeric() || "-_.".contains(character);
    if name.is_empty() || !name.chars().all(is_plain) {
        let message = format!("{LISTING}: the server has one of the name '{name}'");
        return Err(Error::new(ErrorKind::Instrument, message));
    }
    Ok(())
}
