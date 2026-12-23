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

//! tests/api/test_gate_level_jobs.py: what an upload refuses; what needs the workers to run
//! the circuits is phase 4's

mod common;

use common::*;
use serde_json::{Value, json};

const SYSTEM: usize = 0;
const SIM_2Q: usize = 2;

/// Uploads a job of the circuits as a user, its project letting it be pulse-level or not
async fn upload(api: &TestApi, params: Value, is_pulse_allowed: bool) -> Response {
    api.publish().await;
    let user = api.new_user().await;
    let job_id = uuid4();
    let body = json!({
        "user_id": user, "job_id": job_id, "is_pulse_allowed": is_pulse_allowed
    });
    let response = api.json("/token", &mss_user(&user), &body).await;
    let token = decrypt_token(response.json()["access_token"].as_str().unwrap());
    let job = json!({"job_id": job_id, "params": params}).to_string();
    api.upload(&token, &job, "").await
}

fn params(circuits: &[Value]) -> Value {
    json!({"circuits": circuits, "shots": 20, "meas_level": 2, "meas_return": "single"})
}

async fn assert_nothing_stored(api: &TestApi) {
    assert!(
        api.jobs()
            .find(None, None, 0, None)
            .await
            .unwrap()
            .is_empty()
    );
}

fn refusal(message: &str, index: usize, line: Option<u32>, column: Option<u32>) -> Value {
    json!({"detail": {
        "message": message, "circuit_index": index, "line": line, "column": column
    }})
}

#[tokio::test]
async fn a_circuit_that_does_not_fit_the_device_is_refused_at_upload() {
    let fine = circuit("fine", "cz $0, $1;\nc[0] = measure $0;", 1);
    for (body, message) in [
        (
            "x $3;\nc[0] = measure $0;",
            "circuit bad has 4 qubits, but the device has 3",
        ),
        (
            "cz $1, $2;\nc[0] = measure $1;",
            "qubits q13 and q14 have no coupler",
        ),
    ] {
        let api = TestApi::of(SYSTEM).await;

        let circuits = [fine.clone(), circuit("bad", body, 1)];
        let response = upload(&api, params(&circuits), false).await;

        assert_eq!(response.both(), (422, refusal(message, 1, None, None)));
        assert_nothing_stored(&api).await;
    }
}

#[tokio::test]
async fn a_huge_register_is_refused_at_upload_without_being_made() {
    let qubits = "circuit huge has 100000000 qubits, but the device has 3";
    let clbits = "circuit huge has 100000001 classical bits, but the device takes at most 1024";
    for (body, message) in [
        ("qubit[100000000] q;\nc[0] = measure q[0];", qubits),
        ("qreg q[100000000];\nc[0] = measure q[0];", qubits),
        ("x $99999999;\nbarrier;\nc[0] = measure $0;", qubits),
        ("bit[100000000] d;\nc[0] = measure $0;", clbits),
        ("creg d[100000000];\nc[0] = measure $0;", clbits),
    ] {
        let api = TestApi::of(SYSTEM).await;

        let response = upload(&api, params(&[circuit("huge", body, 1)]), false).await;

        assert_eq!(response.both(), (422, refusal(message, 0, None, None)));
        assert_nothing_stored(&api).await;
    }
}

#[tokio::test]
async fn a_circuit_of_more_clbits_than_the_device_takes_is_refused_at_upload() {
    for (device, body, message) in [
        (
            SYSTEM,
            "bit[1024] d;\nc[0] = measure $0;",
            "circuit wide has 1025 classical bits, but the device takes at most 1024",
        ),
        (
            SIM_2Q,
            "bit[8] d;\nc[0] = measure $0;",
            "circuit wide has 9 classical bits, but the device takes at most 8",
        ),
    ] {
        let api = TestApi::of(device).await;

        let response = upload(&api, params(&[circuit("wide", body, 1)]), false).await;

        assert_eq!(response.status, 422);
        assert_eq!(response.detail()["message"], message);
        assert_nothing_stored(&api).await;
    }
}

#[tokio::test]
async fn a_circuit_of_as_many_clbits_as_the_device_takes_is_taken() {
    for (device, num_clbits) in [(SYSTEM, 1024), (SIM_2Q, 8)] {
        let api = TestApi::of(device).await;

        let circuits = [circuit("full", "c[0] = measure $0;", num_clbits)];
        let response = upload(&api, params(&circuits), false).await;

        assert_eq!(response.status, 200, "{}", response.json());
    }
}

#[tokio::test]
async fn a_syntax_error_is_refused_at_upload_saying_where_it_is() {
    let api = TestApi::of(SYSTEM).await;

    let broken = circuit("broken", "h $0\nx $0;\nc[0] = measure $0;", 1);
    let response = upload(&api, params(&[broken]), false).await;

    let message = "circuit broken is not valid OpenQASM 3: \
                   line 5, column 0: expected ';' after a gate, found 'x'";
    assert_eq!(
        response.both(),
        (422, refusal(message, 0, Some(5), Some(0)))
    );
    assert_nothing_stored(&api).await;
}

#[tokio::test]
async fn a_circuit_that_does_not_translate_is_refused_at_upload_with_the_reason() {
    let fine = circuit("fine", "x $0;\nc[0] = measure $0;", 1);
    let api = TestApi::of(SYSTEM).await;
    for (body, message) in [
        (
            "rx $0;\nc[0] = measure $0;",
            "gate rx takes 1 parameter and 1 qubit, but got 0 parameters",
        ),
        (
            "cx $0;\nc[0] = measure $0;",
            "gate cx takes 0 parameters and 2 qubits, but got 1 qubit",
        ),
        (
            "U(0.1, 0.2) $0;\nc[0] = measure $0;",
            "gate U takes 3 parameters and 1 qubit, but got 2 parameters",
        ),
        (
            "c[0] = measure $0;\nif (c[0]) { x $0; }",
            "rfqontrol refuses the circuit: an 'if' on 'c[0]' needs the measurement to \
             be thresholded into a 0 or a 1, and this device integrates every \
             measurement: its 'program_rules.acquisitions' is 'numbered'",
        ),
        (
            "rx(1/0) $0;\nc[0] = measure $0;",
            "gate rx has a parameter that cannot be computed: division by zero",
        ),
        (
            "rz(10**400) $0;\nc[0] = measure $0;",
            "gate rz has a parameter that cannot be computed: overflow",
        ),
        (
            "ry(log(0)) $0;\nc[0] = measure $0;",
            "gate ry has a parameter that cannot be computed: math domain error",
        ),
        (
            "qubit[1/0] q;\nc[0] = measure $0;",
            "an expression cannot be computed: division by zero",
        ),
        (
            "qubit[-2] q;\nc[0] = measure $0;",
            "a register's size must be a whole number, not -2",
        ),
        (
            "bit[2.5] d;\nc[0] = measure $0;",
            "a register's size must be a whole number, not 2.5",
        ),
    ] {
        let circuits = [fine.clone(), circuit("bad", body, 1)];
        let response = upload(&api, params(&circuits), false).await;

        assert_eq!(response.both(), (422, refusal(message, 1, None, None)));
    }
    assert_nothing_stored(&api).await;
}

#[tokio::test]
async fn a_circuit_whose_num_clbits_differs_from_its_qasm_is_refused_at_upload() {
    let api = TestApi::of(SYSTEM).await;
    let mut x = circuit("x", "x $0;\nc[0] = measure $0;", 1);
    x["num_clbits"] = json!(2);

    let response = upload(&api, params(&[x]), false).await;

    assert_eq!(response.status, 422);
    let message = "circuit x declares 2 classical bits, but its OpenQASM has 1";
    assert_eq!(response.detail()["message"], message);
    assert_nothing_stored(&api).await;
}

#[tokio::test]
async fn invalid_circuit_job_is_refused_at_upload() {
    let api = TestApi::of(SYSTEM).await;
    let x = circuit("x", "x $0;", 0);
    for params in [
        json!({"circuits": [], "shots": 10}),
        json!({"circuits": [x], "shots": 10, "meas_level": 0}),
        json!({"circuits": [x], "shots": 0}),
        json!({"circuits": [x], "shots": 10, "qobj": {}}),
    ] {
        let response = upload(&api, params, false).await;

        assert_eq!(response.status, 400);
        assert!(
            response
                .detail()
                .as_str()
                .unwrap()
                .starts_with("Invalid file: ")
        );
    }
}

#[tokio::test]
async fn qobj_job_of_an_old_sdk_is_refused_at_upload() {
    let api = TestApi::of(SYSTEM).await;
    let qobj = json!({"qobj_id": "q", "header": {}, "config": {"shots": 10}, "experiments": []});

    let response = upload(&api, json!({"qobj": qobj}), false).await;

    assert_eq!(response.status, 400);
    let message = "the backend takes OpenQASM 3 circuits only, not a qobj; \
                   upgrade the tergite SDK to send them";
    assert!(response.detail().as_str().unwrap().contains(message));
    assert_nothing_stored(&api).await;
}

/// A circuit that plays a pulse of the amplitude on q12's drive, then measures
fn pulse_circuit(amplitude: f64) -> Value {
    let body = format!(
        "defcalgrammar \"openpulse\";\n\
         cal {{ play(q12_drive, constant({amplitude}, 40ns)); }}\nc[0] = measure $0;"
    );
    circuit("pulses", &body, 1)
}

/// The simulators set no pulse limits, as they run no pulses
#[tokio::test]
async fn a_device_without_pulse_limits_refuses_a_pulse_level_job_at_upload() {
    let api = TestApi::of(SIM_2Q).await;

    let response = upload(&api, params(&[pulse_circuit(0.1)]), true).await;

    let detail = "the device takes no pulse-level jobs: its operators have set no pulse limits";
    assert_eq!(response.both(), (400, json!({"detail": detail})));
}

#[tokio::test]
async fn a_pulse_level_job_its_project_may_not_send_is_refused_at_upload() {
    let api = TestApi::of(SYSTEM).await;

    let response = upload(&api, params(&[pulse_circuit(0.1)]), false).await;

    let detail = "the job's project may not send pulse-level jobs";
    assert_eq!(response.both(), (403, json!({"detail": detail})));
    assert_nothing_stored(&api).await;
}

#[tokio::test]
async fn a_pulse_level_job_beyond_the_limits_is_refused_at_upload() {
    let api = TestApi::of(SYSTEM).await;

    let response = upload(&api, params(&[pulse_circuit(0.9)]), true).await;

    let detail = "the amplitude of a waveform on q12_drive, 0.9, is beyond the device's \
                  limit of 0.8";
    assert_eq!(response.both(), (400, json!({"detail": detail})));
}

/// Its Python test stubs the calibrated frequencies out; bcc-device's own tests cover the
/// frame the calibration leaves out
#[tokio::test]
#[ignore = "needs the calibrated frequencies stubbed, as bcc-device's tests do"]
async fn a_pulse_level_job_on_a_frame_not_calibrated_is_refused_at_upload() {}

#[test]
#[ignore = "phase 4"]
fn discriminated_memory_is_in_clbit_order() {}

#[test]
#[ignore = "phase 4"]
fn iq_memory_of_each_shot_is_in_clbit_order() {}

#[test]
#[ignore = "phase 4"]
fn result_says_how_the_job_ran() {}

#[test]
#[ignore = "phase 4"]
fn averaged_iq_memory_has_one_point_per_clbit() {}

#[test]
#[ignore = "phase 4"]
fn a_circuit_without_num_clbits_has_those_its_qasm_declares() {}

#[test]
#[ignore = "phase 4"]
fn circuit_that_measures_nothing_fails_its_job() {}

#[test]
#[ignore = "phase 4"]
fn simulated_memory_is_in_clbit_order() {}

#[test]
#[ignore = "phase 4"]
fn one_qubit_simulator_runs_an_x() {}

#[test]
#[ignore = "phase 4"]
fn simulated_iq_memory_is_in_clbit_order() {}

#[test]
#[ignore = "phase 4"]
fn simulator_iq_memory_has_a_point_per_measured_clbit() {}

#[test]
#[ignore = "phase 4"]
fn runs_a_gate_by_its_defcal() {}

#[test]
#[ignore = "phase 4"]
fn captures_the_iq_point_of_each_shot_of_a_cal_block() {}

#[test]
#[ignore = "phase 4"]
fn a_pulse_level_job_of_a_frequency_below_0_is_beyond_the_limits() {}

#[test]
#[ignore = "phase 4"]
fn a_pulse_level_job_is_checked_again_before_it_runs() {}
