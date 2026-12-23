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

//! What Rust signs, encrypts and issues, the Python backend's code reads, and the reverse,
//! with the keys of tests/fixtures

mod common;

use std::path::Path;
use std::process::Command;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use bcc_mss::jwt::{self, Claims};
use bcc_mss::{KeyError, PrivateKey, PublicKey};
use common::mss::{fixture, private_key};

const SECRET: &str = "a secret of thirty-two bytes or more, as HS256 wants";
const MESSAGE: &str = "user|nonce|1.5|true|GET|/é";

/// Runs a function of tests/python/interop.py with the arguments, and gives what it prints
fn python(arguments: &[&str]) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let output = Command::new("uv")
        .args(["run", "--frozen", "-q", "python"])
        .arg(root.join("crates/bcc-mss/tests/python/interop.py"))
        .args(arguments)
        .current_dir(&root)
        .env("PYTHONPATH", &root)
        .env("BCC_ENV_FILE", "/nonexistent")
        .output()
        .expect("uv runs the Python backend's code");
    assert!(
        output.status.success(),
        "{arguments:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .unwrap()
        .trim_end()
        .to_owned()
}

fn path(name: &str) -> String {
    fixture(name).display().to_string()
}

#[test]
fn signatures_verify_both_ways() {
    let ours = private_key("private-bcc-key.pem")
        .sign(MESSAGE.as_bytes())
        .unwrap();
    let verified = python(&["verify", &path("public-bcc-key.pem"), MESSAGE, &ours]);
    let theirs = python(&["sign", &path("mss_private_key.pem"), MESSAGE]);
    let public_key = PublicKey::load(&fixture("mss_public_key.pem")).unwrap();

    assert_eq!(verified, "True");
    assert!(public_key.verify(MESSAGE.as_bytes(), &theirs));
    assert!(!public_key.verify(b"another message", &theirs));
}

#[test]
fn a_signature_of_a_shorter_salt_is_refused_by_both() {
    let public_key = PublicKey::load(&fixture("mss_public_key.pem")).unwrap();

    let short = python(&[
        "sign_with_salt",
        &path("mss_private_key.pem"),
        MESSAGE,
        "32",
    ]);

    assert!(!public_key.verify(MESSAGE.as_bytes(), &short));
}

#[test]
fn encrypted_tokens_decrypt_both_ways() {
    let ours = PublicKey::load(&fixture("mss_public_key.pem"))
        .unwrap()
        .encrypt(MESSAGE.as_bytes())
        .unwrap();
    let theirs = python(&["encrypt", &path("mss_public_key.pem"), MESSAGE]);

    let read_by_python = python(&["decrypt", &path("mss_private_key.pem"), &ours]);
    let read_by_rust = private_key("mss_private_key.pem")
        .decrypt(&STANDARD.decode(theirs).unwrap())
        .unwrap();

    assert_eq!(read_by_python, MESSAGE);
    assert_eq!(read_by_rust, MESSAGE.as_bytes());
}

#[test]
fn encrypted_and_traditional_keys_are_read() {
    let folder = tempfile::tempdir().unwrap();
    python(&[
        "write_keys",
        &path("private-bcc-key.pem"),
        &folder.path().display().to_string(),
    ]);
    let public_key = PublicKey::load(&fixture("public-bcc-key.pem")).unwrap();

    for (name, password) in [
        ("pkcs8.pem", None),
        ("pkcs8-encrypted.pem", Some("pass word")),
        ("traditional.pem", None),
        ("traditional-encrypted.pem", Some("pass word")),
    ] {
        let file = folder.path().join(name);
        let key = PrivateKey::load(&file, password.map(str::as_bytes))
            .unwrap_or_else(|error| panic!("{name}: {error}"));

        assert!(public_key.verify(b"m", &key.sign(b"m").unwrap()), "{name}");
        let wrong = PrivateKey::load(&file, Some(b"wrong"));
        assert!(wrong.is_err(), "{name}");
        if password.is_some() {
            let missing = PrivateKey::load(&file, None);
            assert!(matches!(missing, Err(KeyError::PasswordMissing)), "{name}");
        }
    }
}

#[test]
fn tokens_read_both_ways() {
    let claims = Claims {
        job_id: "a job é".to_owned(),
        user_id: "a user".to_owned(),
        is_pulse_allowed: true,
    };

    let ours = jwt::encode(&claims, SECRET, 100.0);
    let theirs = python(&["token", SECRET, &claims.job_id, &claims.user_id]);

    assert_eq!(python(&["claims", SECRET, &ours]), "a job é|a user|True");
    assert_eq!(
        jwt::decode(&theirs, SECRET).unwrap(),
        Claims {
            is_pulse_allowed: false,
            ..claims
        }
    );
}
