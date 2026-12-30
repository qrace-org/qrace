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

//! What a cloud is told when it starts.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};

use serde::Deserialize;
use url::Url;

/// How a cloud is set up, as its file `cloud.toml` says.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub server: Server,
    pub database: Database,
    #[serde(default)]
    pub limits: Limits,
}

/// Where a cloud is reached.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Server {
    /// The address and port it listens on.
    #[serde(default = "get_default_address")]
    pub address: SocketAddr,
    /// The address people type, as `https://cloud.example.com`.
    pub url: Url,
    /// The proxies in front of it, which are believed when they say whom a request is from.
    #[serde(default)]
    pub trusted_proxies: Vec<IpAddr>,
    /// The folder of the web pages it serves beside the API, if any.
    pub pages: Option<PathBuf>,
}

/// Where a cloud keeps what it knows.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Database {
    /// `sqlite://<file>`, or `postgresql://<user>:<password>@<host>/<name>`.
    pub url: String,
}

/// How much one may ask of a cloud.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Limits {
    /// The requests a minute from one address.
    pub requests_per_minute: u32,
    /// The largest body of a request, in bytes, but for the file of a job.
    pub max_body_bytes: usize,
    /// How long a request may take, in seconds.
    pub request_seconds: u64,
}

/// Why a configuration cannot be used.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("{0} cannot be read: {1}")]
    Unreadable(PathBuf, std::io::Error),
    #[error("{0}")]
    Invalid(#[from] toml::de::Error),
    #[error(
        "server.url is {0}, without https, so passwords and results could be read on the way: \
         let server.address be one of this machine only, or put a proxy with a certificate in front and name its URL"
    )]
    Unencrypted(Url),
}

impl Config {
    /// Reads a file.
    ///
    /// # Errors
    ///
    /// Fails if the file cannot be read, or as [`Config::parse`] does.
    pub fn read(file: &Path) -> Result<Self, ConfigError> {
        let text = std::fs::read_to_string(file)
            .map_err(|error| ConfigError::Unreadable(file.to_owned(), error))?;
        Self::parse(&text)
    }

    /// Reads the text of a file.
    ///
    /// # Errors
    ///
    /// Fails if a setting is unknown, missing or of another kind, or if the cloud would serve others without encryption.
    pub fn parse(text: &str) -> Result<Self, ConfigError> {
        let config: Self = toml::from_str(text)?;
        let server = &config.server;
        if server.url.scheme() != "https" && !server.address.ip().is_loopback() {
            return Err(ConfigError::Unencrypted(server.url.clone()));
        }
        Ok(config)
    }
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            requests_per_minute: 600,
            max_body_bytes: 1024 * 1024,
            request_seconds: 30,
        }
    }
}

fn get_default_address() -> SocketAddr {
    SocketAddr::from((Ipv4Addr::LOCALHOST, 8012))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(server: &str) -> Result<Config, ConfigError> {
        Config::parse(&format!(
            "[server]\n{server}\n[database]\nurl = \"sqlite://cloud.db\""
        ))
    }

    #[test]
    fn a_cloud_without_https_serves_its_own_machine_only() {
        let own = parse("url = \"http://127.0.0.1:8012\"");
        let others = parse("url = \"http://cloud.example.com\"\naddress = \"0.0.0.0:80\"");
        let behind_a_proxy = parse("url = \"https://cloud.example.com\"\naddress = \"0.0.0.0:80\"");

        assert!(own.is_ok());
        assert!(matches!(others, Err(ConfigError::Unencrypted(_))));
        assert!(behind_a_proxy.is_ok());
    }

    #[test]
    fn a_misspelt_setting_is_an_error() {
        let error = parse("url = \"http://127.0.0.1\"\ntrusted_proxy = []").unwrap_err();

        assert!(error.to_string().contains("trusted_proxy"), "{error}");
    }
}
