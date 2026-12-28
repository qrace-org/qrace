// This code is part of alqontrol.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! A server that knows some quantum computers, and the account it is used with.

use rfqontrol_error::{Error, ErrorKind, Result};

use crate::backend::Backend;
use crate::connection::Connection;
use crate::job::Job;
use crate::messages::DeviceList;

/// A server that knows some quantum computers: tergite-frontend's API.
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
        let connection = Connection::new(url, token)?;
        Ok(Self { connection })
    }

    /// The URL of the server.
    pub fn url(&self) -> &str {
        self.connection.url()
    }

    /// The quantum computers the server knows, those that are offline too.
    pub fn backends(&self) -> Result<Vec<Backend>> {
        let action = "the backends could not be listed";
        let devices: DeviceList = self.connection.get("/devices/", action)?;
        let mut backends = Vec::new();
        for device in devices.data {
            backends.push(Backend::new(device, self.connection.clone()));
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
        Job::find(job_id, self.connection.clone())
    }
}
