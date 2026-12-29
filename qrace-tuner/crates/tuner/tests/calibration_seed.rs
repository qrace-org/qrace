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

//! The calibration seed file that a device state is written as, for qrace-backend.

use qrace_tuner::{DeviceState, ErrorKind};
use serde_json::{Value, json};

/// A state of two tuned qubits and the CZ of their coupler.
const TUNED: &str = include_str!("data/snapshots/cz_two_transmons.json");

#[test]
fn a_tuned_chip_is_written_with_its_gates_and_readout() {
    let snapshot: Value = serde_json::from_str(TUNED).unwrap();
    let state = &snapshot["state"];

    let seed = write_seed(state);

    let config = &seed["calibration_config"];
    let (qubit, tuned) = (&config["qubit"][0], &state["transmons"]["q06"]);
    assert_eq!((&qubit["id"], &qubit["name"]), (&json!(6), &json!("q06")));
    assert_eq!(qubit["frequency"], tuned["clock_freqs"]["f01"]);
    assert_eq!(qubit["pi_pulse_amplitude"], tuned["rxy"]["amp180"]);
    let resonator = &config["readout_resonator"][0];
    let readout = &tuned["measure_2state_opt"]["pulse_amp"];
    assert_eq!(
        resonator.get("pulse_amplitude"),
        Some(readout).filter(|value| !value.is_null())
    );
    let (coupler, tuned) = (&config["coupler"][0], &state["couplers"]["q06_q07"]);
    assert_eq!(
        (&coupler["short_name"], &coupler["full_name"]),
        (&json!("u0"), &json!("q06_q07"))
    );
    assert_eq!(coupler["control_qubit"], "q07");
    assert_eq!(
        coupler["cz_pulse_duration_constant"],
        tuned["cz_pulse_duration"]
    );
    assert_eq!(coupler["frequency"], tuned["cz_pulse_frequency"]);
    let get_number = |value: &Value| value.as_f64().unwrap();
    assert_eq!(
        get_number(&coupler["control_rz_lambda"]),
        get_number(&tuned["cz_dynamic_control"]).to_radians()
    );
    assert_eq!(config["units"]["coupler"]["control_rz_lambda"], "rad");
}

#[test]
fn a_cz_through_a_mixer_plays_below_it() {
    let state = json!({"couplers": {"q1_q2": {
        "control_qubit": "q1", "target_qubit": "q2",
        "cz_mixer_frequency": 5e9, "cz_pulse_frequency": 1e8,
    }}});

    let seed = write_seed(&state);

    assert_eq!(seed["calibration_config"]["coupler"][0]["frequency"], 4.9e9);
}

#[test]
fn what_was_not_measured_is_left_out() {
    let state =
        json!({"transmons": {"q1": {"clock_freqs": {"f01": 5e9}, "rxy": {"amp180": null}}}});

    let seed = write_seed(&state);

    let qubit = &seed["calibration_config"]["qubit"][0];
    assert_eq!(
        *qubit,
        json!({"id": 1, "name": "q1", "frequency": 5e9, "pulse_type": "Gaussian"})
    );
    assert_eq!(
        seed["calibration_config"]["discriminators"],
        json!({"lda": {}})
    );
}

#[test]
fn a_qubit_that_the_backend_could_not_name_is_refused() {
    let error = read_state(&json!({"transmons": {"left": {}}}))
        .to_calibration_seed()
        .unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(
        error
            .message
            .starts_with("left is not named by q and a number"),
        "{error}"
    );
}

#[test]
fn a_coupler_without_its_control_qubit_is_refused() {
    let error = read_state(&json!({"couplers": {"q1_q2": {}}}))
        .to_calibration_seed()
        .unwrap_err();

    assert_eq!(error.message, "q1_q2 has no control_qubit");
}

/// Writes the seed file of a state, and reads it as TOML.
fn write_seed(state: &Value) -> Value {
    toml::from_str(&read_state(state).to_calibration_seed().unwrap()).unwrap()
}

fn read_state(state: &Value) -> DeviceState {
    DeviceState::from_json(&state.to_string()).unwrap()
}
