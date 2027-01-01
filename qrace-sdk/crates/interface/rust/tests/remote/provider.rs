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

//! Jobs sent to a stand-in for a cloud.

use std::net::TcpListener;
use std::time::Duration;

use qrace::{Backend, Job, JobStatus, Provider, QuantumCircuit, RunOptions};
use qrace_control::ErrorKind;

use crate::utils::StandIn;

const DEVICES: (&str, u16, &str) = (
    "GET /devices?skip=0&limit=200",
    200,
    r#"{"skip": 0, "limit": 200, "data": [{
        "name": "sim_2q", "version": "1.0", "description": "A chip", "number_of_qubits": 3,
        "is_online": true, "is_simulator": true, "characterized": true,
        "coupling_map": [[0, 1], [1, 0], [1, 2]],
        "qubit_ids_coupler_map": [[[6, 7], 0], [[7, 8], 1]]
    }]}"#,
);
const CALIBRATION: (&str, u16, &str) = (
    "GET /calibrations/sim_2q",
    200,
    r#"{"last_calibrated": "2026-12-28T10:00:00Z",
        "qubits": [{"id": 6}, {"id": 7}, {"id": 8}], "couplers": [{"id": 0}]}"#,
);
const CREATED: (&str, u16, &str) = (
    "POST /jobs",
    201,
    r#"{"job_id": "job-1", "upload_url": "{url}/uploads", "access_token": "job-token"}"#,
);
const UPLOADED: (&str, u16, &str) = ("POST /uploads", 201, "{}");
const PENDING: (&str, u16, &str) = ("GET /jobs/job-1", 200, r#"{"status": "pending"}"#);
const DONE: (&str, u16, &str) = (
    "GET /jobs/job-1",
    200,
    r#"{"status": "successful", "result": {
        "shots": 3, "memory": [["0x1", "0x5", "0x1"]], "circuits": [{"name": "a", "num_clbits": 3}]
    }}"#,
);

fn get_provider(server: &StandIn) -> Provider {
    Provider::new(&server.url, "app-token").unwrap()
}

fn get_backend(server: &StandIn) -> Backend {
    get_provider(server).get_backend("sim_2q").unwrap()
}

/// A circuit whose three bits are in two registers.
fn get_circuit() -> QuantumCircuit {
    let mut circuit = QuantumCircuit::new(1, 2).unwrap();
    circuit.add_classical_register(1, "flag").unwrap();
    circuit.x(0).unwrap();
    circuit.measure(0, 0).unwrap();
    circuit
}

fn send_job(server: &StandIn) -> Job {
    let options = RunOptions {
        shots: 3,
        ..RunOptions::default()
    };
    get_backend(server).run(&[get_circuit()], &options).unwrap()
}

#[test]
fn a_job_is_sent_to_the_backend_and_its_shots_are_counted() {
    let server = StandIn::start(&[DEVICES, CALIBRATION, CREATED, UPLOADED, PENDING, DONE]);

    let result = send_job(&server).result().unwrap();

    let expected = [("0 01".to_owned(), 2), ("1 01".to_owned(), 1)];
    assert_eq!(result.counts, [expected.into()]);
    assert_eq!(result.shots, 3);
}

#[test]
fn what_a_job_measured_is_downloaded_once() {
    let server = StandIn::start(&[DEVICES, CALIBRATION, CREATED, UPLOADED, PENDING, DONE]);
    let job = send_job(&server);

    job.wait(None).unwrap();
    job.result().unwrap();
    assert_eq!(job.status().unwrap(), JobStatus::Done);

    let lines = server.get_lines();
    let asked = lines.iter().filter(|line| *line == PENDING.0).count();
    assert_eq!(asked, 2, "once while it waited, and once when it had ended");
}

#[test]
fn the_circuits_are_sent_with_the_token_of_the_job() {
    let server = StandIn::start(&[DEVICES, CALIBRATION, CREATED, UPLOADED]);

    send_job(&server);

    let requests = server.get_requests();
    let tokens: Vec<_> = requests.iter().map(|found| &*found.authorization).collect();
    let account = "Bearer app-token";
    assert_eq!(tokens, [account, account, account, "Bearer job-token"]);
    let uploaded = &requests[3].body;
    assert!(uploaded.contains("name=\"upload_file\"; filename=\"job-1.json\""));
    assert!(uploaded.contains(r#""shots":3,"meas_level":2,"meas_return":"single""#));
    assert!(uploaded.contains(r#""num_clbits":3"#));
    assert!(uploaded.contains("bit[1] flag;"));
}

#[test]
fn a_job_the_backend_refuses_is_deleted_and_says_why() {
    let refusal = r#"{"detail": {"message": "circuit 0 has too many qubits", "circuit_index": 0}}"#;
    let refused = ("POST /uploads", 422, refusal);
    let deleted = ("DELETE /jobs/job-1", 200, "{}");
    let server = StandIn::start(&[DEVICES, CALIBRATION, CREATED, refused, deleted]);

    let sent = get_backend(&server).run(&[get_circuit()], &RunOptions::default());

    let error = sent.unwrap_err();
    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(error.message.ends_with("circuit 0 has too many qubits"));
    assert_eq!(server.get_lines().last().unwrap(), "DELETE /jobs/job-1");
}

#[test]
fn a_circuit_that_is_refused_is_named_with_the_place_of_its_fault() {
    let gate = r#""gate foo is not supported", "circuit_index": 2, "line": 5, "column": 3"#;
    let gate_text = "circuit 2, line 5, column 3: gate foo is not supported";
    let width = r#""circuit circuit_1 has 4 qubits", "circuit_index": 1, "line": 4, "column": 2"#;
    let width_text = "line 4, column 2: circuit circuit_1 has 4 qubits";
    let syntax = r#""circuit circuit_0 is not valid OpenQASM 3: line 5, column 0: expected ';'",
        "circuit_index": 0, "line": 5, "column": 0"#;
    let syntax_text = "circuit circuit_0 is not valid OpenQASM 3: line 5, column 0: expected ';'";
    let whole = r#""too many shots", "circuit_index": null, "line": null, "column": null"#;
    for (answer, expected) in [
        // As a runner answers, and then as a cloud does.
        (format!(r#"{{"detail": {{"message": {gate}}}}}"#), gate_text),
        (format!(r#"{{"detail": {gate}}}"#), gate_text),
        (format!(r#"{{"detail": {width}}}"#), width_text),
        (format!(r#"{{"detail": {syntax}}}"#), syntax_text),
        (format!(r#"{{"detail": {whole}}}"#), "too many shots"),
    ] {
        let server = StandIn::start(&[
            DEVICES,
            CALIBRATION,
            CREATED,
            ("POST /uploads", 422, &answer),
            ("DELETE /jobs/job-1", 200, "{}"),
        ]);

        let sent = get_backend(&server).run(&[get_circuit()], &RunOptions::default());

        let message = sent.unwrap_err().message;
        assert_eq!(message.split_once(": ").unwrap().1, expected);
    }
}

#[test]
fn a_device_that_is_not_available_is_named() {
    let refusal = r#"{"detail": "sim_3q is not available now"}"#;
    let server = StandIn::start(&[DEVICES, CALIBRATION, ("POST /jobs", 503, refusal)]);

    let sent = get_backend(&server).run(&[get_circuit()], &RunOptions::default());

    let message = "the server did not take the job: sim_3q is not available now";
    assert_eq!(sent.unwrap_err().message, message);
}

#[test]
fn a_circuit_with_a_parameter_left_is_refused_before_a_job_is_made() {
    let server = StandIn::start(&[DEVICES]);
    let circuit = QuantumCircuit::from_qasm("input float a; qubit q; rx(a) q;").unwrap();

    let sent = get_backend(&server).run(&[circuit], &RunOptions::default());

    assert_eq!(sent.unwrap_err().kind, ErrorKind::InvalidInput);
    assert_eq!(server.get_lines(), ["GET /devices?skip=0&limit=200"]);
}

#[test]
fn a_target_has_the_pairs_whose_coupler_is_calibrated() {
    let server = StandIn::start(&[DEVICES, CALIBRATION]);

    let target = get_backend(&server).target().unwrap();

    assert_eq!(target.qubits, [0, 1, 2]);
    assert_eq!(target.coupling_map, [(0, 1)]);
    assert_eq!(target.basis_gates, ["rz", "sx", "x", "rx", "cz"]);
}

#[test]
fn a_job_found_by_its_id_has_one_register() {
    let server = StandIn::start(&[DONE]);

    let result = get_provider(&server)
        .job("job-1")
        .unwrap()
        .result()
        .unwrap();

    let expected = [("001".to_owned(), 2), ("101".to_owned(), 1)];
    assert_eq!(result.counts, [expected.into()]);
}

#[test]
fn a_job_that_failed_says_why() {
    let failed = r#"{"status": "failed", "failure_reason": "q0 is not calibrated"}"#;
    let failed = ("GET /jobs/job-1", 200, failed);
    let server = StandIn::start(&[DEVICES, CALIBRATION, CREATED, UPLOADED, failed]);

    let job = send_job(&server);

    assert_eq!(job.status().unwrap(), JobStatus::Failed);
    let error = job.result().unwrap_err();
    assert_eq!(error.kind, ErrorKind::Instrument);
    assert_eq!(error.message, "job job-1 failed: q0 is not calibrated");
}

#[test]
fn waiting_ends_at_the_timeout_with_the_job_as_it_is() {
    let server = StandIn::start(&[DEVICES, CALIBRATION, CREATED, UPLOADED, PENDING]);

    let status = send_job(&server).wait(Some(Duration::from_millis(50)));

    assert_eq!(status.unwrap(), JobStatus::Queued);
}

#[test]
fn a_job_is_cancelled_and_gives_its_data_with_the_token_of_the_account() {
    let cancelled = ("POST /jobs/job-1/cancel", 200, "{}");
    let no_data = ("GET /jobs/job-1/data", 409, r#"{"detail": "not yet"}"#);
    let server = StandIn::start(&[DONE, cancelled, no_data]);
    let job = get_provider(&server).job("job-1").unwrap();

    job.cancel().unwrap();
    let refused = job.data().unwrap_err();

    assert!(refused.message.ends_with(": not yet"), "{refused}");
    let asked = server.get_requests();
    for line in ["POST /jobs/job-1/cancel", "GET /jobs/job-1/data"] {
        let request = asked.iter().find(|request| request.line == line).unwrap();
        assert_eq!(request.authorization, "Bearer app-token");
    }
}

#[test]
fn a_backend_that_is_not_there_is_refused_with_those_that_are() {
    let server = StandIn::start(&[DEVICES]);

    let error = get_provider(&server).get_backend("loke").unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(error.message.contains("[sim_2q]"), "{}", error.message);
}

#[test]
fn a_backend_of_more_qubits_than_there_can_be_is_refused() {
    let device = format!(
        r#"{{"data": [{{"name": "huge", "version": "1", "number_of_qubits": {}, "is_online": true,
            "is_simulator": true, "coupling_map": [], "qubit_ids_coupler_map": []}}]}}"#,
        u64::MAX
    );
    let server = StandIn::start(&[("GET /devices?skip=0&limit=200", 200, &device)]);

    let error = get_provider(&server).backends().unwrap_err();

    assert_eq!(error.kind, ErrorKind::Instrument);
    assert!(error.message.contains("huge"));
}

#[test]
fn a_list_that_comes_in_parts_is_read_to_its_end() {
    let device = |index: usize| {
        format!(
            r#"{{"name": "chip-{index}", "version": "1", "number_of_qubits": 1, "is_online": true,
                "is_simulator": true, "coupling_map": []}}"#
        )
    };
    let first: Vec<String> = (0..200).map(device).collect();
    let first = format!(r#"{{"data": [{}]}}"#, first.join(","));
    let second = format!(r#"{{"data": [{}]}}"#, device(200));
    let server = StandIn::start(&[
        ("GET /devices?skip=0&limit=200", 200, &first),
        ("GET /devices?skip=200&limit=200", 200, &second),
    ]);

    let backends = get_provider(&server).backends().unwrap();

    assert_eq!(backends.len(), 201);
    assert_eq!(backends[200].name, "chip-200");
}

#[test]
fn a_server_that_does_not_answer_is_a_connection_error() {
    let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr();
    let provider = Provider::new(&format!("http://{}", port.unwrap()), "app-token").unwrap();

    let error = provider.backends().unwrap_err();

    assert_eq!(error.kind, ErrorKind::Connection);
}

#[test]
fn a_url_or_a_job_id_that_cannot_be_one_is_refused() {
    let url = Provider::new("localhost:8002", "app-token").unwrap_err();
    assert_eq!(url.kind, ErrorKind::InvalidInput);

    let provider = Provider::new("http://localhost:1", "app-token").unwrap();
    let job = provider.job("../devices").unwrap_err();
    assert_eq!(job.kind, ErrorKind::InvalidInput);
}

#[test]
fn what_is_printed_of_a_provider_and_a_job_has_no_token() {
    let server = StandIn::start(&[DEVICES, CALIBRATION, CREATED, UPLOADED]);

    let printed = format!("{:?} {:?}", get_provider(&server), send_job(&server));

    assert!(!printed.contains("token\""), "{printed}");
    assert!(!printed.contains("app-token") && !printed.contains("job-token"));
}
