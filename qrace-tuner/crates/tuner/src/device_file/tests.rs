// This code is part of rfqontrol-tuner.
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

//! What the device file built from a state holds.

use serde_json::json;

use super::qubit::{
    BIT_AMPLITUDE, BIT_FREQUENCY, BIT_ROTATION, BIT_THRESHOLD, DRAG_BETA_12, DRAG_DURATION,
    DRAG_DURATION_12, DRIVE_FREQUENCY, DRIVE_FREQUENCY_12, INTEGRATION_TIME, PI_AMPLITUDE,
    PI_AMPLITUDE_12, SPECTROSCOPY_DURATION,
};
use super::*;

/// A qubit with what it takes to be read out and reset, and no drive.
fn get_record() -> Record {
    json!({
        "clock_freqs": {"readout": 6.5e9},
        "measure": {"pulse_amp": 0.1, "pulse_duration": 2e-6, "acq_delay": 2.2e-7, "integration_time": 1.5e-6},
        "reset": {"duration": 2e-5},
    })
    .as_object()
    .unwrap()
    .clone()
}

/// The record a JSON object of a coupler's fields is.
fn get_coupler_record(fields: serde_json::Value) -> Record {
    fields.as_object().unwrap().clone()
}

#[test]
fn a_coupler_has_its_flux_port_and_cz_frame_and_its_gates_once_calibrated() {
    let qubits = [
        ("q06".to_string(), get_record()),
        ("q07".to_string(), get_record()),
    ];
    let uncalibrated = get_coupler_record(json!({"control_qubit": "q07"}));
    let coupler = Coupler {
        name: "q06_q07",
        record: &uncalibrated,
        control: 1,
        target: 0,
    };

    let text = get_device_file_with(&qubits, &[coupler], Readout::Iq).unwrap();

    assert!(
        text.contains("@rfqontrol.port q06_q07:fl\n    port c0_fl;"),
        "{text}"
    );
    assert!(
        text.contains("@rfqontrol.clock q06_q07.cz\n    frame c0_cz = newframe(c0_fl, 0.0, 0.0);"),
        "{text}"
    );
    assert!(
        text.contains(
            "defcal set_cz_frequency(float frequency) $1, $0 { set_frequency(c0_cz, frequency); }"
        ),
        "{text}"
    );
    assert!(
        text.contains("defcal cz_pulse(float amplitude, duration length) $1, $0 { play(c0_cz, gaussian_square(amplitude, length, length - 20.0ns, 5.0ns)); }"),
        "{text}"
    );
    assert!(!text.contains("defcal cz $"), "{text}");

    let calibrated = get_coupler_record(json!({
        "cz_pulse_frequency": 8.3e7, "cz_pulse_amplitude": 0.15, "cz_pulse_duration": 3.16e-7,
        "cz_dynamic_control": 90.0, "cz_dynamic_target": -180.0,
    }));
    let coupler = Coupler {
        record: &calibrated,
        ..coupler
    };

    let text = get_device_file_with(&qubits, &[coupler], Readout::Iq).unwrap();

    assert!(text.contains("newframe(c0_fl, 83000000.0, 0.0)"), "{text}");
    let turns = format!(
        "shift_phase(q1_01, {:?}); shift_phase(q0_01, {:?});",
        90f64.to_radians(),
        (-180f64).to_radians()
    );
    assert!(
        text.contains(&format!("defcal cz $1, $0 {{ set_frequency(c0_cz, 83000000.0); play(c0_cz, gaussian_square(0.15, 316ns, 316ns - 20.0ns, 5.0ns)); {turns} }}")),
        "{text}"
    );
    assert!(
        text.contains(&format!("defcal cz $0, $1 {{ set_frequency(c0_cz, 83000000.0); play(c0_cz, gaussian_square(0.15, 316ns, 316ns - 20.0ns, 5.0ns)); {turns} }}")),
        "{text}"
    );
}

#[test]
fn a_coupler_with_a_mixer_has_its_cz_frame_at_the_mixers_frequency_less_the_couplers() {
    let qubits = [
        ("q06".to_string(), get_record()),
        ("q07".to_string(), get_record()),
    ];
    let uncalibrated = get_coupler_record(json!({"cz_mixer_frequency": 4.4e9}));
    let coupler = Coupler {
        name: "q06_q07",
        record: &uncalibrated,
        control: 1,
        target: 0,
    };

    let text = get_device_file_with(&qubits, &[coupler], Readout::Iq).unwrap();

    assert!(
        text.contains("newframe(c0_fl, 4400000000.0, 0.0)"),
        "{text}"
    );
    assert!(
        text.contains("defcal set_cz_frequency(float frequency) $1, $0 { set_frequency(c0_cz, 4400000000.0 - frequency); }"),
        "{text}"
    );

    // With the qubits' frequencies, the frame starts at the transition: here |11> to |20> of q07, the
    // control, then |02> of q06.
    let mut qubits_12 = qubits.clone();
    for ((_, record), (f01, f12)) in (qubits_12.iter_mut()).zip([(4.8e9, 4.55e9), (5.3e9, 5.05e9)])
    {
        crate::state::set_value(record, DRIVE_FREQUENCY, json!(f01));
        crate::state::set_value(record, DRIVE_FREQUENCY_12, json!(f12));
    }
    for (path, frame) in [("via_20", "4150000000.0"), ("via_02", "3650000000.0")] {
        let record =
            get_coupler_record(json!({"cz_mixer_frequency": 4.4e9, "cz_phase_path": path}));
        let coupler = Coupler {
            record: &record,
            ..coupler
        };
        let text = get_device_file_with(&qubits_12, &[coupler], Readout::Iq).unwrap();
        assert!(
            text.contains(&format!("newframe(c0_fl, {frame}, 0.0)")),
            "{path}: {text}"
        );
    }

    // Above what a sequencer plays, which a mixer's output is not held to.
    let calibrated = get_coupler_record(json!({
        "cz_mixer_frequency": 4.4e9, "cz_pulse_frequency": 6e8, "cz_pulse_amplitude": 0.15,
        "cz_pulse_duration": 3.16e-7,
    }));
    let coupler = Coupler {
        record: &calibrated,
        ..coupler
    };

    let text = get_device_file_with(&qubits, &[coupler], Readout::Iq).unwrap();

    assert!(
        text.contains("newframe(c0_fl, 3800000000.0, 0.0)"),
        "{text}"
    );
    assert!(
        text.contains("defcal cz $1, $0 { set_frequency(c0_cz, 3800000000.0); play("),
        "{text}"
    );
}

#[test]
fn a_cz_that_cannot_be_played_is_invalid_input() {
    let qubits = [
        ("q06".to_string(), get_record()),
        ("q07".to_string(), get_record()),
    ];
    let fields = [
        json!({"cz_pulse_frequency": 8.3e7, "cz_pulse_amplitude": 1.5, "cz_pulse_duration": 3e-7}),
        json!({"cz_pulse_frequency": 8.3e7, "cz_pulse_amplitude": 0.1, "cz_pulse_duration": 1e-8}),
        json!({"cz_pulse_frequency": -8.3e7, "cz_pulse_amplitude": 0.1, "cz_pulse_duration": 3e-7}),
        json!({"cz_pulse_frequency": 3e9, "cz_pulse_amplitude": 0.1, "cz_pulse_duration": 3e-7}),
        json!({"cz_pulse_frequency": 3e9}),
        json!({"cz_mixer_frequency": 4.4e9, "cz_pulse_frequency": 4.4e9}),
        json!({"cz_mixer_frequency": 4.4e9, "cz_pulse_frequency": -8.3e7}),
        json!({"cz_mixer_frequency": 0}),
        json!({"cz_pulse_frequency": 8.3e7, "cz_pulse_amplitude": 0.1, "cz_pulse_duration": 3e-7,
               "cz_dynamic_control": 1e30}),
    ];
    for fields in fields {
        let record = get_coupler_record(fields);
        let coupler = Coupler {
            name: "c",
            record: &record,
            control: 1,
            target: 0,
        };
        let error = get_device_file_with(&qubits, &[coupler], Readout::Iq).unwrap_err();
        assert_eq!(error.kind, crate::ErrorKind::InvalidInput, "{error}");
    }
    let record = Record::new();
    let coupler = Coupler {
        name: "c",
        record: &record,
        control: 0,
        target: 0,
    };
    assert!(get_device_file_with(&qubits, &[coupler], Readout::Iq).is_err());
}

#[test]
fn each_qubit_is_numbered_in_order_with_its_ports_and_clocks_named_by_qblox_scheduler() {
    let qubits = [
        ("q06".to_string(), get_record()),
        ("q07".to_string(), get_record()),
    ];

    let text = get_device_file(&qubits, Readout::Iq).unwrap();

    assert!(
        text.contains("@rfqontrol.port q07:res\n    port q1_res;"),
        "{text}"
    );
    assert!(text.contains(
        "@rfqontrol.clock q06.ro\n    frame q0_ro = newframe(q0_res, 6500000000.0, 0.0);"
    ));
    assert!(
        text.contains("defcal reset $1 { delay[20000ns] q1_ro; }"),
        "{text}"
    );
    assert!(
        text.contains("play(q0_ro, constant(0.1, 2000ns));"),
        "{text}"
    );
    assert!(text.contains("delay[220ns] q0_acquire;"), "{text}");
    assert!(
        text.contains("return capture_v1(q0_acquire, 1500ns);"),
        "{text}"
    );
}

#[test]
fn a_calibrated_two_state_readout_makes_measure_a_bit_when_bits_are_asked_for() {
    let mut record = get_record();
    for (path, value) in [
        (BIT_FREQUENCY, 6.4995e9),
        (BIT_AMPLITUDE, 0.08),
        (BIT_ROTATION, 90.0),
        (BIT_THRESHOLD, -0.002),
    ] {
        crate::state::set_value(&mut record, path, json!(value));
    }
    let qubits = [("q06".to_string(), record)];

    let bits = get_device_file(&qubits, Readout::Bits).unwrap();
    let iq = get_device_file(&qubits, Readout::Iq).unwrap();

    assert!(
        bits.contains("frame q0_acquire = newframe(q0_res, 6499500000.0, 0.0);"),
        "{bits}"
    );
    assert!(
        bits.contains("play(q0_ro, constant(0.08, 2000ns));"),
        "{bits}"
    );
    assert!(
        bits.contains("return capture_v2(q0_acquire, 1500ns, 1.5707963267948966, -0.002);"),
        "{bits}"
    );
    assert!(
        iq.contains("return capture_v1(q0_acquire, 1500ns);"),
        "{iq}"
    );
    assert!(iq.contains("constant(0.1, 2000ns)"), "{iq}");
}

#[test]
fn a_qubit_whose_two_state_readout_is_not_calibrated_is_measured_as_i_and_q() {
    let mut record = get_record();
    crate::state::set_value(&mut record, BIT_ROTATION, json!(90.0));

    let text = get_device_file(&[("q06".to_string(), record)], Readout::Bits).unwrap();

    assert!(
        text.contains("return capture_v1(q0_acquire, 1500ns);"),
        "{text}"
    );
}

#[test]
fn a_qubit_with_a_frequency_from_1_to_2_has_the_gates_of_that_transition_too() {
    let mut record = get_record();
    for (path, value) in [
        (DRIVE_FREQUENCY, 4.8e9),
        (DRAG_DURATION, 56e-9),
        (PI_AMPLITUDE, 0.5),
        (DRIVE_FREQUENCY_12, 4.57e9),
        (DRAG_DURATION_12, 48e-9),
        (PI_AMPLITUDE_12, 0.35),
        (DRAG_BETA_12, 0.02),
    ] {
        crate::state::set_value(&mut record, path, json!(value));
    }

    let text = get_device_file(&[("q06".to_string(), record)], Readout::Iq).unwrap();

    assert_eq!(text.matches("port q0_mw;").count(), 1, "{text}");
    assert!(
        text.contains(
            "@rfqontrol.clock q06.12\n    frame q0_12 = newframe(q0_mw, 4570000000.0, 0.0);"
        ),
        "{text}"
    );
    assert!(
        text.contains("delay[20000ns] q0_ro, q0_01, q0_12;"),
        "{text}"
    );
    for gate in [
        "defcal set_drive_frequency_12(float frequency) $0 { set_frequency(q0_12, frequency); }",
        "defcal x_12 $0 { play(q0_12, drag(0.35, 48ns, 6.0ns, 1.2e-10)); }",
        "defcal x90_12 $0 { play(q0_12, drag(0.175, 48ns, 6.0ns, 1.2e-10)); }",
        "defcal rxy_12(float theta, float phi) $0 {",
        "defcal rxy_motzoi_12(float theta, float phi, float motzoi) $0 {",
        "defcal x $0 { play(q0_01, drag(0.5, 56ns, 7.0ns, 0.0)); }",
    ] {
        assert!(text.contains(gate), "{gate}\n{text}");
    }
}

#[test]
fn a_missing_value_is_named() {
    let mut record = get_record();
    record.remove("reset");

    let error = get_device_file(&[("q06".to_string(), record)], Readout::Iq).unwrap_err();

    assert!(
        error.message.contains("q06 has no reset:duration"),
        "{}",
        error.message
    );
}

#[test]
fn a_duration_of_part_of_a_nanosecond_or_an_amplitude_beyond_full_scale_is_refused() {
    for (path, value) in [("measure:acq_delay", 2.205e-7), ("measure:pulse_amp", 1.5)] {
        let mut record = get_record();
        crate::state::set_value(&mut record, path, json!(value));

        let error = get_device_file(&[("q06".to_string(), record)], Readout::Iq).unwrap_err();

        assert!(error.message.contains(path), "{}", error.message);
    }
}

#[test]
fn a_drag_pulse_shorter_than_8_ns_is_refused() {
    for path in [DRAG_DURATION, DRAG_DURATION_12] {
        let mut record = get_record();
        crate::state::set_value(&mut record, DRIVE_FREQUENCY, json!(4.8e9));
        crate::state::set_value(&mut record, DRIVE_FREQUENCY_12, json!(4.57e9));
        crate::state::set_value(&mut record, DRAG_DURATION, json!(28e-9));
        crate::state::set_value(&mut record, DRAG_DURATION_12, json!(28e-9));
        crate::state::set_value(&mut record, path, json!(4e-9));

        let error =
            get_device_file(&[("q06".to_string(), record.clone())], Readout::Iq).unwrap_err();

        assert!(error.message.contains(path), "{}", error.message);
        crate::state::set_value(&mut record, path, json!(8e-9));
        get_device_file(&[("q06".to_string(), record)], Readout::Iq).unwrap();
    }
}

#[test]
fn a_qubit_with_a_drive_frequency_has_the_gates_its_record_has_the_values_of() {
    let mut record = get_record();
    crate::state::set_value(&mut record, DRIVE_FREQUENCY, json!(4.8e9));
    crate::state::set_value(&mut record, DRAG_DURATION, json!(28e-9));

    let text = get_device_file(&[("q06".to_string(), record.clone())], Readout::Iq).unwrap();

    assert!(
        text.contains("@rfqontrol.port q06:mw\n    port q0_mw;"),
        "{text}"
    );
    assert!(
        text.contains("frame q0_01 = newframe(q0_mw, 4800000000.0, 0.0);"),
        "{text}"
    );
    assert!(text.contains("delay[20000ns] q0_ro, q0_01;"), "{text}");
    assert!(text.contains("drag(amplitude, 28ns, 3.5ns, 0.0)"), "{text}");
    assert!(!text.contains("defcal x "), "{text}");
    assert!(!text.contains("spectroscopy"), "{text}");

    crate::state::set_value(&mut record, PI_AMPLITUDE, json!(0.5));
    crate::state::set_value(&mut record, SPECTROSCOPY_DURATION, json!(3e-6));
    let text = get_device_file(&[("q06".to_string(), record.clone())], Readout::Iq).unwrap();

    assert!(
        text.contains("defcal x $0 { play(q0_01, drag(0.5, 28ns, 3.5ns, 0.0)); }"),
        "{text}"
    );
    assert!(
        text.contains("defcal x90 $0 { play(q0_01, drag(0.25, 28ns, 3.5ns, 0.0)); }"),
        "{text}"
    );
    assert!(
        text.contains(
            "defcal y $0 { shift_phase(q0_01, pi / 2); play(q0_01, drag(0.5, 28ns, 3.5ns, 0.0)); \
             shift_phase(q0_01, -pi / 2); }"
        ),
        "{text}"
    );
    assert!(
        text.contains("defcal rxy_motzoi(float theta, float phi, float motzoi) $0 { shift_phase(q0_01, phi); play(q0_01, drag(0.5 * theta / pi, 28ns, 3.5ns, motzoi * 3.5e-9));"),
        "{text}"
    );
    assert!(
        text.contains("play(q0_01, constant(amplitude, 3000ns))"),
        "{text}"
    );
    // tergite-tuner's motzoi of -0.0538 at 44 ns is a beta of -2.96e-10 s.
    crate::state::set_value(&mut record, "rxy:motzoi", json!(-0.05384615));
    crate::state::set_value(&mut record, "rxy:duration", json!(44e-9));
    let text = get_device_file(&[("q06".to_string(), record)], Readout::Iq).unwrap();
    assert!(text.contains("drag(0.5, 44ns, 5.5ns, -2.961538"), "{text}");
}

#[test]
fn a_pi_amplitude_of_0_or_below_and_a_pulse_of_no_length_or_of_a_second_are_refused() {
    let mut record = get_record();
    crate::state::set_value(&mut record, DRIVE_FREQUENCY, json!(4.8e9));
    crate::state::set_value(&mut record, DRAG_DURATION, json!(28e-9));
    for (path, value) in [
        (PI_AMPLITUDE, 0.0),
        (PI_AMPLITUDE, -0.4),
        (DRAG_DURATION, 0.0),
        (INTEGRATION_TIME, 1.0),
    ] {
        let mut record = record.clone();
        crate::state::set_value(&mut record, PI_AMPLITUDE, json!(0.5));
        crate::state::set_value(&mut record, path, json!(value));

        let error = get_device_file(&[("q06".to_string(), record)], Readout::Iq).unwrap_err();

        assert!(error.message.contains(path), "{}", error.message);
    }
}
