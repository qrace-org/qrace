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
use crate::remote::job::{JOBS_PATH, Job, check_id, get_jobs_path};
use crate::remote::key::ClientKey;
use crate::remote::messages::{Created, Device};
use crate::remote::project::{NewTimeRequest, Project, Request, RequestMessage};

const LISTING: &str = "the backends could not be listed";

/// A server that knows some quantum computers: a `qrace-cloud`, or a `qrace-runner` itself.
#[derive(Debug, Clone)]
pub struct Provider {
    connection: Connection,
}

impl Provider {
    /// The cloud at a URL, such as `https://cloud.example.com/api/v1`.
    ///
    /// The token is one that its page Tokens gave. It is sent with every request, so a cloud that
    /// is not on this computer should have a URL that starts with `https`. Nothing is sent yet.
    pub fn new(url: &str, token: &str) -> Result<Self> {
        let connection = Connection::new(url, Account::Token(token.to_owned()))?;
        Ok(Self { connection })
    }

    /// The runner at a URL, such as `http://192.168.1.20:8010`, with no cloud in between.
    ///
    /// The runner's admin must have registered the public key of `client`, and `key_file` is the
    /// PEM file of its private key: RSA, of 3072 to 4096 bits, without a password, that not every
    /// user of this computer can read. The key stays in this program, which signs each request with
    /// it. Nothing is sent yet.
    pub fn with_key(url: &str, client: &str, key_file: impl AsRef<Path>) -> Result<Self> {
        let key = ClientKey::load(client, key_file.as_ref())?;
        let connection = Connection::new(url, Account::Key(key))?;
        Ok(Self { connection })
    }

    /// The same runner, asked for one of the client's own users: the jobs that it sends and finds
    /// are that user's alone. It is for a program that sends jobs for others, as a server does.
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
        let devices = match self.connection.is_to_runner() {
            true => self.get_devices_of_runner()?,
            false => self.connection.get_list("/devices", LISTING)?,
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
    /// The bits of its counts are in one register, as the server does not know the names of others.
    pub fn job(&self, job_id: &str) -> Result<Job> {
        check_id(job_id, "a job")?;
        if self.connection.is_to_runner() {
            return self.find_job_at_runner(job_id);
        }
        let path = JOBS_PATH.to_owned();
        Job::new(job_id.to_owned(), path, self.connection.clone()).check_known()
    }

    /// The projects of the token's user, by name. The token must be for no project, as for
    /// [`requests`](Self::requests).
    pub fn projects(&self) -> Result<Vec<Project>> {
        let action = "the projects could not be listed";
        self.connection.get_list("/projects", action)
    }

    /// What the token's user asked for, the newest first, with the answers.
    pub fn requests(&self) -> Result<Vec<Request>> {
        let action = "the requests could not be listed";
        let found: Vec<RequestMessage> = self.connection.get_list("/requests", action)?;
        Ok(found.into_iter().map(Request::from).collect())
    }

    /// Asks for more time for a project, and gives the id of the request. Its answer is in
    /// [`requests`](Self::requests), once an administrator has decided. The token must be for no project.
    pub fn create_time_request(
        &self,
        project_id: &str,
        qpu_seconds: f64,
        reason: &str,
    ) -> Result<String> {
        self.connection.check_is_to_cloud()?;
        let new = NewTimeRequest::new(project_id, qpu_seconds, reason)?;
        let action = "the time could not be asked for";
        let created: Created = self.connection.post("/requests", &new, action)?;
        Ok(created.id)
    }

    /// The devices of a runner, which gives their names first. One that has not told what it is
    /// yet is left out.
    fn get_devices_of_runner(&self) -> Result<Vec<Device>> {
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

    /// The job, at whichever of the runner's devices knows it. One that cannot be asked matters
    /// only if no other has the job.
    fn find_job_at_runner(&self, job_id: &str) -> Result<Job> {
        let mut failure = None;
        for name in self.get_device_names()? {
            let path = get_jobs_path(&name);
            let job = Job::new(job_id.to_owned(), path, self.connection.clone());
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
