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

//! The hardware options and descriptions where qrace-control does not do what qblox-scheduler
//! does, or refuses them. What the two do alike is compared in `compile_fixtures.rs`.

use qrace_control_error::{ErrorKind, Result};
use qrace_control_qblox::compile::{CompiledInstructions, compile};
use qrace_control_qblox::config::HardwareConfig;
use qrace_control_schedule::TimedSchedule;
use serde_json::{Value, json};

fn compile_on(module: &str, options: Value, operations: &[Value]) -> Result<CompiledInstructions> {
    let schedule = json!({
        "clocks": {"q0.01": 5e9},
        "operations": operations,
    });
    let config = json!({
        "hardware_description": {"cluster0": {
            "instrument_type": "Cluster",
            "ref": "internal",
            "modules": {
                "2": {"instrument_type": "QCM"},
                "4": {"instrument_type": module, "rf_output_on": "auto"},
            },
        }},
        "hardware_options": options,
        "connectivity": {"graph": [
            ["cluster0.module2.real_output_0", "q0:fl"],
            ["cluster0.module2.real_output_1", "q1:fl"],
            ["cluster0.module4.complex_output_0", "q0:mw"],
        ]},
    });
    compile(
        &TimedSchedule::from_json(&schedule.to_string())?,
        &HardwareConfig::from_json(&config.to_string())?,
    )
}

fn get_square(time: f64, duration: f64, port: &str) -> Value {
    let clock = if port.ends_with("mw") {
        "q0.01"
    } else {
        "cl0.baseband"
    };
    json!({"time": time, "name": "SquarePulse", "amplitude": 0.5, "duration": duration,
        "port": port, "clock": clock})
}

fn get_idle(time: f64) -> Value {
    json!({"time": time, "name": "IdlePulse", "duration": 1e-7})
}

fn get_program(compiled: &CompiledInstructions, slot: u32, sequencer: u32) -> &str {
    &compiled.clusters["cluster0"].modules[&slot].sequencers[&sequencer]
        .sequence
        .program
}

fn get_mw_options() -> Value {
    json!({"modulation_frequencies": {"q0:mw-q0.01": {"interm_freq": 5e7}}})
}

#[test]
fn an_output_is_switched_on_for_a_pulse_held_as_an_offset() {
    // qblox-scheduler refuses one that no shorter pulse comes before.
    let operations = [get_square(1e-7, 4e-7, "q0:mw"), get_idle(5e-7)];

    let compiled = compile_on("QCM_RF", get_mw_options(), &operations).unwrap();

    let program = get_program(&compiled, 4, 0);
    assert!(program.contains("set markers to 1 (marker pulse)\n upd_param 15"));
    assert!(program.contains("set markers to 0 (default, marker pulse)"));
}

#[test]
fn what_cannot_be_compiled_is_refused() {
    let long_ramp = json!({"time": 0, "name": "RampPulse", "amplitude": 0.5, "duration": 4e-6,
        "port": "q0:fl", "clock": "cl0.baseband"});
    let looped = json!({"time": 0, "name": "LoopOperation", "repetitions": 2,
        "pass_duration": 1e-7, "operations": [get_square(0.0, 2e-8, "q0:fl")]});
    let filter = json!({"distortion_corrections": {"q0:fl-cl0.baseband": {
        "filter_func": "scipy.signal.lfilter", "input_var_name": "x",
        "kwargs": {"b": [1], "a": [1]}}}});
    let crosstalk = json!({"crosstalk": {"q0:fl-cl0.baseband": {"q1:fl-cl0.baseband": 0.1}}});
    let cases = [
        (
            "QCM_RF",
            get_mw_options(),
            vec![
                get_square(3e-7, 2e-8, "q0:mw"),
                get_square(1e-7, 2e-8, "q0:mw"),
                get_idle(4e-7),
            ],
            ErrorKind::InvalidInput,
            "in the order of their times",
        ),
        (
            "QCM",
            get_mw_options(),
            vec![get_square(1e-7, 2e-8, "q0:mw"), get_idle(2e-7)],
            ErrorKind::InvalidInput,
            "'rf_output_on' is of an RF module",
        ),
        (
            "QCM_RF",
            filter,
            vec![long_ramp],
            ErrorKind::Unsupported,
            "played in parts",
        ),
        (
            "QCM_RF",
            crosstalk.clone(),
            vec![looped],
            ErrorKind::Unsupported,
            "LoopOperation",
        ),
        (
            "QCM_RF",
            crosstalk,
            vec![get_square(1e-7, 2e-8, "q0:mw"), get_idle(2e-7)],
            ErrorKind::InvalidInput,
            "does not name",
        ),
        (
            "QCM_RF",
            json!({"crosstalk": {"q0:fl-cl0.baseband": {"q1:fl-cl0.baseband": 1},
                "q1:fl-cl0.baseband": {"q0:fl-cl0.baseband": 1}}}),
            vec![get_square(0.0, 2e-8, "q0:fl")],
            ErrorKind::InvalidInput,
            "cannot be inverted",
        ),
    ];

    for (module, options, operations, kind, part) in cases {
        let error = compile_on(module, options, &operations).unwrap_err();

        assert_eq!(error.kind, kind, "{error}");
        assert!(error.message.contains(part), "no {part:?} in: {error}");
    }
}

#[test]
fn every_pulse_is_compensated_once_however_often_it_is_played() {
    // qblox-scheduler scales pulses that are equal again for each time they are played.
    let options = json!({"crosstalk": {
        "q0:fl-cl0.baseband": {"q1:fl-cl0.baseband": 0.5},
        "q1:fl-cl0.baseband": {"q0:fl-cl0.baseband": 0.2}}});
    let operations = [
        get_square(0.0, 2e-8, "q0:fl"),
        get_square(1e-7, 2e-8, "q0:fl"),
    ];

    let compiled = compile_on("QCM_RF", options, &operations).unwrap();

    // 0.5 / 0.9 and -0.5 * 0.5 / 0.9 of full scale.
    for (sequencer, gain) in [(0, "set_awg_gain 18204,0"), (1, "set_awg_gain -9102,0")] {
        let program = get_program(&compiled, 2, sequencer);
        assert_eq!(program.matches(gain).count(), 2, "{program}");
    }
}

#[test]
fn a_corrected_pulse_keeps_its_phase() {
    // qblox-scheduler leaves it out of the pulse it corrects.
    let options = json!({"distortion_corrections": {"q0:mw-q0.01": {
        "filter_func": "scipy.signal.lfilter", "input_var_name": "x",
        "kwargs": {"b": [0.5], "a": [1]}}},
        "modulation_frequencies": {"q0:mw-q0.01": {"interm_freq": 5e7}}});
    let mut pulse = get_square(1e-7, 2e-8, "q0:mw");
    pulse["phase"] = json!(90);

    let compiled = compile_on("QCM_RF", options, &[pulse, get_idle(2e-7)]).unwrap();

    let program = get_program(&compiled, 4, 0);
    assert!(program.contains("set_ph_delta 250000000"), "{program}");
    assert!(
        program.contains("set_awg_gain 8192,0 # setting gain for NumericalPulse"),
        "{program}"
    );
}

#[test]
fn a_hardware_configuration_with_these_options_survives_a_round_trip() {
    let config = HardwareConfig::from_json_or_yaml(
        &json!({
            "hardware_description": {"cluster0": {"instrument_type": "Cluster",
                "ref": "internal",
                "modules": {"4": {"instrument_type": "QCM_RF", "rf_output_on": "auto"}}}},
            "hardware_options": {
                "crosstalk": {"a:b-c": {"d:e-f": "0.1-0.02j", "g:h-i": 0.5}},
                "distortion_corrections": {
                    "a:b-c": {"filter_func": "scipy.signal.sosfilt", "input_var_name": "x",
                        "kwargs": {"sos": [[1, 0, 0, 1, 0, 0]]}, "clipping_values": [-1, 1]},
                    "d:e-f": [{"fir_coeffs": [1.0]}, {}],
                },
            },
            "compiler_options": {"retime_allowed": false},
            "connectivity": {"graph": []},
        })
        .to_string(),
    )
    .unwrap();

    let written = serde_json::to_string(&config).unwrap();

    assert_eq!(HardwareConfig::from_json(&written).unwrap(), config);
}
