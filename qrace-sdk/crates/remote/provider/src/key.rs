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

//! The private key that a program signs its requests to a backend with.
//!
//! The backend knows the program's public key, by a name that its admin gave. What is signed is
//! in the backend's `docs/auth.md`: all that a request says, so that it cannot be changed on its
//! way, and a number that is used once, so that it cannot be sent again.

use std::fmt;
use std::path::Path;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use aws_lc_rs::digest::{SHA256, digest};
use aws_lc_rs::rand::{SecureRandom, SystemRandom};
use aws_lc_rs::rsa::KeyPair;
use aws_lc_rs::signature::RSA_PSS_SHA256;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use rfqontrol_error::{Error, ErrorKind, Result};
use rustls_pki_types::PrivateKeyDer;
use rustls_pki_types::pem::PemObject;

const SCHEME: &str = "tergite-client-v1";
const BYTES_OF_AN_ID: usize = 16;

/// A client's name at a backend, its private key, and which of its users it acts for.
#[derive(Clone)]
pub(crate) struct ClientKey {
    client: String,
    /// Empty when the client acts for itself.
    user: String,
    // An `Arc` shares the one key between the copies.
    key: Arc<KeyPair>,
}

/// What a request asks for.
pub(crate) struct Question<'a> {
    pub method: &'static str,
    /// From the URL of the backend on.
    pub path: &'a str,
    pub body: &'a [u8],
}

// Written by hand so that the key is never printed.
impl fmt::Debug for ClientKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "ClientKey({})", self.client)
    }
}

impl ClientKey {
    /// Reads the RSA private key of a PEM file that has no password.
    pub(crate) fn load(client: &str, key_file: &Path) -> Result<Self> {
        check_is_plain(client, "the name of a client")?;
        let refuse = |reason: String| {
            let message = format!(
                "the private key {} cannot be used: {reason}",
                key_file.display()
            );
            Error::new(ErrorKind::InvalidInput, message)
        };
        let der =
            PrivateKeyDer::from_pem_file(key_file).map_err(|error| refuse(error.to_string()))?;
        let key = match &der {
            PrivateKeyDer::Pkcs1(der) => KeyPair::from_der(der.secret_pkcs1_der()),
            other => KeyPair::from_pkcs8(other.secret_der()),
        };
        let key =
            key.map_err(|_| refuse("it is not an RSA key of 2048 bits or more".to_owned()))?;
        Ok(Self {
            client: client.to_owned(),
            user: String::new(),
            key: Arc::new(key),
        })
    }

    /// The same key, used for one of the client's users.
    pub(crate) fn with_user(&self, user: &str) -> Result<Self> {
        check_is_plain(user, "the name of a user")?;
        Ok(Self {
            user: user.to_owned(),
            ..self.clone()
        })
    }

    /// The headers that say who sends a request, and prove it.
    pub(crate) fn get_headers(&self, question: &Question) -> Result<Vec<(&'static str, String)>> {
        let request_id = get_random_id()?;
        let timestamp = get_timestamp();
        let message = [
            SCHEME,
            &self.client,
            &self.user,
            &request_id,
            &timestamp,
            question.method,
            question.path,
            "", // No request has a query.
            &get_hex(digest(&SHA256, question.body).as_ref()),
        ]
        .join("\n");
        let signature = self.sign(&message)?;
        let mut headers = vec![
            ("x-client-name", self.client.clone()),
            ("x-client-request-id", request_id),
            ("x-client-timestamp", timestamp),
            ("x-client-signature", signature),
        ];
        if !self.user.is_empty() {
            headers.push(("x-client-user", self.user.clone()));
        }
        Ok(headers)
    }

    fn sign(&self, message: &str) -> Result<String> {
        let mut signature = vec![0; self.key.public_modulus_len()];
        self.key
            .sign(
                &RSA_PSS_SHA256,
                &SystemRandom::new(),
                message.as_bytes(),
                &mut signature,
            )
            .map_err(|_| Error::new(ErrorKind::Unsupported, "the request could not be signed"))?;
        Ok(STANDARD.encode(signature))
    }
}

/// A new id for a job: a random UUID, of version 4.
pub(crate) fn get_random_uuid() -> Result<String> {
    let mut bytes = get_random_bytes()?;
    // The version and the variant have fixed places in a UUID.
    bytes[6] = bytes[6] & 0x0f | 0x40;
    bytes[8] = bytes[8] & 0x3f | 0x80;
    let hex = get_hex(&bytes);
    let (first, second, third) = (&hex[..8], &hex[8..12], &hex[12..16]);
    Ok(format!(
        "{first}-{second}-{third}-{}-{}",
        &hex[16..20],
        &hex[20..]
    ))
}

fn get_random_id() -> Result<String> {
    Ok(get_hex(&get_random_bytes()?))
}

fn get_random_bytes() -> Result<[u8; BYTES_OF_AN_ID]> {
    let mut bytes = [0; BYTES_OF_AN_ID];
    SystemRandom::new()
        .fill(&mut bytes)
        .map_err(|_| Error::new(ErrorKind::Unsupported, "the computer gave no random number"))?;
    Ok(bytes)
}

fn get_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The seconds since 1970.
fn get_timestamp() -> String {
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    format!("{:.6}", elapsed.as_secs_f64())
}

/// Refuses a name that a backend would refuse, or that would not fit in a header.
fn check_is_plain(name: &str, what: &str) -> Result<()> {
    let is_plain =
        |character: char| character.is_ascii_alphanumeric() || "-_.@".contains(character);
    if name.is_empty() || !name.chars().all(is_plain) {
        let message = format!("'{name}' is not {what}: letters, digits and any of -_.@");
        return Err(Error::new(ErrorKind::InvalidInput, message));
    }
    Ok(())
}
