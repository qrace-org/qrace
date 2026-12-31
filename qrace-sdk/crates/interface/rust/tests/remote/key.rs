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

//! Jobs sent to a stand-in for a runner, with no cloud in between.

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use aws_lc_rs::digest::{SHA256, digest};
use aws_lc_rs::encoding::AsDer;
use aws_lc_rs::rsa::{KeyPair, KeySize};
use aws_lc_rs::signature::{KeyPair as _, RSA_PSS_2048_8192_SHA256, UnparsedPublicKey};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use qrace::{JobStatus, Provider, QuantumCircuit, RunOptions};
use qrace_control::ErrorKind;
use rustls_pki_types::PrivatePkcs8KeyDer;
use rustls_pki_types::pem::PemObject;

use crate::utils::{Request, StandIn};

const NAMES: (&str, u16, &str) = ("GET /devices", 200, r#"["sim_1q"]"#);
const DEVICE: (&str, u16, &str) = (
    "GET /sim_1q/static-properties",
    200,
    r#"{"name": "sim_1q", "version": "1.0", "number_of_qubits": 1, "is_online": true,
        "is_simulator": true, "characterized": true, "coupling_map": [],
        "qubit_ids_coupler_map": []}"#,
);
const UPLOADED: (&str, u16, &str) = ("POST /sim_1q/jobs", 200, "{}");

fn get_key_file() -> PathBuf {
    let file = PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../remote/stand-in/client_key.pem"
    ));
    // Git does not keep who may read a file.
    set_mode(&file, 0o600);
    file
}

fn set_mode(file: &Path, mode: u32) {
    fs::set_permissions(file, Permissions::from_mode(mode)).unwrap();
}

fn get_provider(server: &StandIn) -> Provider {
    Provider::with_key(&server.url, "lab", get_key_file()).unwrap()
}

fn get_circuit() -> QuantumCircuit {
    let mut circuit = QuantumCircuit::new(1, 1).unwrap();
    circuit.x(0).unwrap();
    circuit.measure(0, 0).unwrap();
    circuit
}

/// Refuses a request whose signature is not of all it says.
fn check_signature(request: &Request) {
    let header = |name: &str| match request.client_headers.get(name) {
        Some(value) => value.as_str(),
        None => "",
    };
    let (method, path) = request.line.split_once(' ').unwrap();
    let body_digest = digest(&SHA256, request.body.as_bytes());
    let body_digest: String = body_digest
        .as_ref()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let message = format!(
        "qrace-client-v1\n{}\n{}\n{}\n{}\n{method}\n{path}\n\n{body_digest}",
        header("x-client-name"),
        header("x-client-user"),
        header("x-client-request-id"),
        header("x-client-timestamp"),
    );
    let der = PrivatePkcs8KeyDer::from_pem_file(get_key_file()).unwrap();
    let key = KeyPair::from_pkcs8(der.secret_pkcs8_der()).unwrap();
    let signature = STANDARD.decode(header("x-client-signature")).unwrap();
    UnparsedPublicKey::new(&RSA_PSS_2048_8192_SHA256, key.public_key())
        .verify(message.as_bytes(), &signature)
        .unwrap();
}

#[test]
fn a_job_is_sent_with_requests_that_are_each_signed_once() {
    let server = StandIn::start(&[NAMES, DEVICE, UPLOADED]);
    let backend = get_provider(&server).get_backend("sim_1q").unwrap();

    let job = backend
        .run(&[get_circuit()], &RunOptions::default())
        .unwrap();

    let requests = server.get_requests();
    let mut request_ids = Vec::new();
    for request in &requests {
        check_signature(request);
        assert!(request.authorization.is_empty());
        request_ids.push(&request.client_headers["x-client-request-id"]);
    }
    request_ids.sort();
    request_ids.dedup();
    assert_eq!(request_ids.len(), 3);
    assert!(requests[2].body.contains(job.job_id()));
    let parts: Vec<usize> = job.job_id().split('-').map(str::len).collect();
    assert_eq!(parts, [8, 4, 4, 4, 12]);
    assert_eq!(&job.job_id()[14..15], "4");
}

#[test]
fn a_job_is_found_and_cancelled_by_its_id() {
    let known = ("GET /sim_1q/jobs/a-job", 200, r#"{"status": "pending"}"#);
    let cancelled = ("POST /sim_1q/jobs/a-job/cancel", 200, "{}");
    let server = StandIn::start(&[NAMES, known, cancelled]);
    let provider = get_provider(&server);

    let job = provider.job("a-job").unwrap();
    job.cancel().unwrap();

    assert_eq!(
        server.get_lines().last().unwrap(),
        "POST /sim_1q/jobs/a-job/cancel"
    );
    assert_eq!(job.status().unwrap(), JobStatus::Queued);
    let missing = provider.job("another").unwrap_err();
    assert_eq!(missing.kind, ErrorKind::InvalidInput);
    assert!(missing.message.contains("another"));
}

#[test]
fn a_device_that_is_off_or_new_does_not_hide_the_others() {
    let names = ("GET /devices", 200, r#"["new", "off", "sim_1q"]"#);
    let off = (
        "GET /off/jobs/a-job",
        503,
        r#"{"detail": "device is offline"}"#,
    );
    let off_device = ("GET /off/static-properties", 200, DEVICE.2);
    let known = ("GET /sim_1q/jobs/a-job", 200, r#"{"status": "pending"}"#);
    let server = StandIn::start(&[names, off, off_device, DEVICE, known]);
    let provider = get_provider(&server);

    let backends = provider.backends().unwrap();
    let found = provider.job("a-job").unwrap();
    let unsure = StandIn::start(&[names, off]);
    let unsure = get_provider(&unsure).job("a-job").unwrap_err();

    let names: Vec<&str> = backends.iter().map(|found| found.name.as_str()).collect();
    assert_eq!(names, ["off", "sim_1q"]);
    assert_eq!(found.status().unwrap(), JobStatus::Queued);
    assert!(unsure.message.contains("offline"), "{unsure}");
}

#[test]
fn a_device_whose_name_is_no_part_of_a_path_is_refused() {
    let server = StandIn::start(&[("GET /devices", 200, r#"["a/../b"]"#)]);

    let error = get_provider(&server).backends().unwrap_err();

    assert_eq!(error.kind, ErrorKind::Instrument);
    assert_eq!(server.get_lines(), ["GET /devices"]);
}

#[test]
fn a_signature_is_not_taken_to_another_address() {
    let other = StandIn::start(&[NAMES]);
    let address = format!("{}/devices", other.url);
    let server = StandIn::start(&[("GET /devices", 307, &address)]);

    let error = get_provider(&server).backends().unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(error.message.contains(&address), "{error}");
    assert!(other.get_requests().is_empty());
}

#[test]
fn requests_can_be_made_for_a_user_of_the_client() {
    let server = StandIn::start(&[NAMES, DEVICE]);
    let provider = get_provider(&server);

    provider.for_user("ada").unwrap().backends().unwrap();

    for request in server.get_requests() {
        check_signature(&request);
        assert_eq!(request.client_headers["x-client-user"], "ada");
    }
    assert!(provider.for_user("a b").is_err());
    let cloud = Provider::new(&server.url, "app-token").unwrap();
    let refused = cloud.for_user("ada").unwrap_err();
    assert_eq!(refused.kind, ErrorKind::Unsupported);
}

#[test]
fn a_runner_is_not_asked_for_what_only_a_cloud_has() {
    let server = StandIn::start(&[NAMES, DEVICE]);
    let provider = get_provider(&server);
    let backend = provider.get_backend("sim_1q").unwrap();
    let options = RunOptions {
        project_id: Some("project-1".to_owned()),
        ..RunOptions::default()
    };

    let refusals = [
        provider.projects().unwrap_err(),
        provider.requests().unwrap_err(),
        backend.bookings().unwrap_err(),
        backend.booking_rules().unwrap_err(),
        backend.cancel_booking("a-booking").unwrap_err(),
        backend.run(&[get_circuit()], &options).unwrap_err(),
    ];

    for refusal in refusals {
        assert_eq!(refusal.kind, ErrorKind::Unsupported);
    }
    assert_eq!(server.get_requests().len(), 2);
}

#[test]
fn a_key_that_cannot_be_used_is_refused_before_anything_is_sent() {
    let folder = std::env::temp_dir().join(format!("qrace-key-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    let not_a_key = folder.join("not_a_key.pem");
    write_private(&not_a_key, "hello");
    let url = "http://localhost:8010";

    let missing = Provider::with_key(url, "lab", folder.join("missing.pem")).unwrap_err();
    let unreadable = Provider::with_key(url, "lab", &not_a_key).unwrap_err();
    let unnamed = Provider::with_key(url, "", get_key_file()).unwrap_err();
    let misnamed = Provider::with_key(url, "lab@home", get_key_file()).unwrap_err();
    let open_key = folder.join("open_key.pem");
    fs::copy(get_key_file(), &open_key).unwrap();
    set_mode(&open_key, 0o644);
    let open_to_all = Provider::with_key(url, "lab", &open_key).unwrap_err();
    let short_key = folder.join("short_key.pem");
    write_private(&short_key, &get_short_key());
    let short = Provider::with_key(url, "lab", &short_key).unwrap_err();

    fs::remove_dir_all(&folder).unwrap();
    assert!(missing.message.contains("missing.pem"));
    assert!(unreadable.message.contains("not_a_key.pem"));
    assert!(unnamed.message.contains("name of a client"));
    assert!(misnamed.message.contains("name of a client"));
    assert!(open_to_all.message.contains("chmod 600"));
    assert!(short.message.contains("3072"));
}

fn write_private(file: &Path, text: &str) {
    fs::write(file, text).unwrap();
    set_mode(file, 0o600);
}

/// The PEM text of a key of 2048 bits.
fn get_short_key() -> String {
    let key = KeyPair::generate(KeySize::Rsa2048).unwrap();
    let der = key.as_der().unwrap();
    let text = STANDARD.encode(der.as_ref());
    format!("-----BEGIN PRIVATE KEY-----\n{text}\n-----END PRIVATE KEY-----\n")
}

#[test]
fn a_provider_never_prints_its_key() {
    let provider = Provider::with_key("http://localhost:8010", "lab", get_key_file()).unwrap();

    let printed = format!("{provider:?}");

    assert_eq!(
        printed,
        "Provider { connection: Connection(http://localhost:8010) }"
    );
}
