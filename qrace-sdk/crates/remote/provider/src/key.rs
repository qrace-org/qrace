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

//! The private key that a program signs its requests to a backend with.
//!
//! The backend knows the program's public key, by a name that its admin gave. What is signed is
//! in the backend's `docs/auth.md`: all that a request says, so that it cannot be changed on its
//! way, and a number that is used once, so that it cannot be sent again.

use std::fmt;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use aws_lc_rs::digest::{SHA256, digest};
use aws_lc_rs::rand::{SecureRandom, SystemRandom};
use aws_lc_rs::rsa::KeyPair;
use aws_lc_rs::signature::RSA_PSS_SHA256;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use qrace_control_error::{Error, ErrorKind, Result};
use rustls_pki_types::PrivateKeyDer;
use rustls_pki_types::pem::PemObject;

const SCHEME: &str = "qrace-client-v1";
const BYTES_OF_AN_ID: usize = 16;
/// The sizes of a key that a backend takes, in bits.
const SMALLEST_KEY: usize = 3072;
const LARGEST_KEY: usize = 4096;
/// The permissions of a file that hold for every user of the computer.
const FOR_EVERYONE: u32 = 0o007;
/// What a backend takes in a name besides letters and digits, and how long it may be.
const CLIENT_NAME_MARKS: &str = "-_.";
const LONGEST_CLIENT_NAME: usize = 64;
const USER_NAME_MARKS: &str = "-_.@";
const LONGEST_USER_NAME: usize = 128;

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
        if !is_plain(client, CLIENT_NAME_MARKS, LONGEST_CLIENT_NAME) {
            let message = format!(
                "'{client}' is not the name of a client: 1 to {LONGEST_CLIENT_NAME} letters, \
                 digits and any of {CLIENT_NAME_MARKS}"
            );
            return Err(Error::new(ErrorKind::InvalidInput, message));
        }
        let key = read_key(key_file).map_err(|reason| {
            let file = key_file.display();
            let message = format!("the private key {file} cannot be used: {reason}");
            Error::new(ErrorKind::InvalidInput, message)
        })?;
        Ok(Self {
            client: client.to_owned(),
            user: String::new(),
            key: Arc::new(key),
        })
    }

    /// The same key, used for one of the client's users.
    pub(crate) fn with_user(&self, user: &str) -> Result<Self> {
        if !is_plain(user, USER_NAME_MARKS, LONGEST_USER_NAME) {
            let message = format!(
                "'{user}' is not the name of a user: 1 to {LONGEST_USER_NAME} letters, digits \
                 and any of {USER_NAME_MARKS}"
            );
            return Err(Error::new(ErrorKind::InvalidInput, message));
        }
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

/// Reads the private key of a PEM file, or says why it cannot be used.
fn read_key(file: &Path) -> std::result::Result<KeyPair, String> {
    let metadata = fs::metadata(file).map_err(|error| error.to_string())?;
    if metadata.permissions().mode() & FOR_EVERYONE != 0 {
        let reason = "every user of this computer can open it. Run chmod 600 on it";
        return Err(reason.to_owned());
    }
    let der = PrivateKeyDer::from_pem_file(file).map_err(|error| error.to_string())?;
    let key = match &der {
        PrivateKeyDer::Pkcs1(der) => KeyPair::from_der(der.secret_pkcs1_der()),
        other => KeyPair::from_pkcs8(other.secret_der()),
    };
    match key {
        Ok(key) if (SMALLEST_KEY..=LARGEST_KEY).contains(&(key.public_modulus_len() * 8)) => {
            Ok(key)
        }
        _ => Err(format!(
            "it is not an RSA key of {SMALLEST_KEY} to {LARGEST_KEY} bits"
        )),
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

/// Whether a backend takes a name, which is then also safe in a header.
fn is_plain(name: &str, marks: &str, longest: usize) -> bool {
    let is_taken = |character: char| character.is_ascii_alphanumeric() || marks.contains(character);
    !name.is_empty() && name.len() <= longest && name.chars().all(is_taken)
}
