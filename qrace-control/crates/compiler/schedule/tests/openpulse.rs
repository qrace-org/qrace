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

//! The rest of OpenPulse: waveforms worked out sample by sample, what a program has
//! everywhere in a calibration, the scale of a frame, and a `defcal` for a gate with a
//! modifier or in the body of a `gate`.

use qrace_control_error::ErrorKind;
use qrace_control_qasm::parse;
use qrace_control_schedule::{QuantumDevice, Schedule, compile_to_device, convert_to_schedule};
use serde_json::Value;

const DEVICE: &str = include_str!("../../../../tests/reference/devices/two_qubits.json");

/// A drive frame for each of two qubits.
const FRAMES: &str = r#"defcalgrammar "openpulse";
cal {
    port q0_mw; port q1_mw;
    frame f = newframe(q0_mw, 5.1e9, 0.0);
    frame g = newframe(q1_mw, 5.2e9, 0.0);
}
"#;

fn convert(body: &str) -> Schedule {
    let program = format!("{FRAMES}{body}");
    let tree = parse(&program).unwrap_or_else(|error| panic!("{body}: {error}"));
    convert_to_schedule(&tree).unwrap_or_else(|error| panic!("{body}: {error}"))
}

/// What a number of an operation is, to nine places.
fn get_rounded(value: &Value) -> f64 {
    (value.as_f64().unwrap() * 1e9).round() / 1e9
}

/// Each operation in short: its name, the clock or the qubits it is on, and its numbers.
fn get_summary(operations: &[Value]) -> Vec<String> {
    operations
        .iter()
        .map(|operation| {
            let mut parts = vec![operation["name"].as_str().unwrap().to_owned()];
            for key in ["clock", "qubit", "qC", "qT"] {
                if let Some(place) = operation[key].as_str() {
                    parts.push(place.to_owned());
                }
            }
            if let Some(qubits) = operation["qubits"].as_array() {
                parts.extend(qubits.iter().filter_map(Value::as_str).map(str::to_owned));
            }
            for key in ["amplitude", "phase_shift", "phase", "frequency", "theta"] {
                if let Some(number) = operation.get(key).filter(|number| number.is_number()) {
                    // The phase of a pulse is 0 unless a test says otherwise.
                    if key != "phase" || operation["name"] == "SetClockPhase" {
                        parts.push(get_rounded(number).to_string());
                    }
                }
            }
            if let Some(duration) = operation
                .get("duration")
                .filter(|number| number.is_number())
            {
                parts.push(format!("{}ns", get_rounded(duration) * 1e9));
            }
            parts.join(" ")
        })
        .collect()
}

/// The operations of a program that follows the frames, in short.
fn get_operations(body: &str) -> Vec<String> {
    let schedule = serde_json::to_value(convert(body)).unwrap();
    get_summary(schedule["operations"].as_array().unwrap())
}

/// The samples of the one waveform a program plays, real parts alone.
fn get_samples(waveform: &str) -> Vec<f64> {
    let schedule = serde_json::to_value(convert(&format!("cal {{ play(f, {waveform}); }}")));
    let schedule = schedule.unwrap();
    let operation = &schedule["operations"][0];
    assert_eq!(operation["name"], "NumericalPulse", "{waveform}");
    // The last sample is there twice, so that it is held for its whole nanosecond.
    let (last, samples) = operation["samples"]
        .as_array()
        .unwrap()
        .split_last()
        .unwrap();
    assert_eq!(Some(last), samples.last(), "{waveform}");
    samples
        .iter()
        .map(|sample| match sample {
            Value::Array(parts) => {
                assert!(parts[1].as_f64().unwrap().abs() < 1e-12, "{waveform}");
                parts[0].as_f64().unwrap()
            }
            real => real.as_f64().unwrap(),
        })
        .collect()
}

fn check_samples(waveform: &str, expected: &[f64]) {
    let samples = get_samples(waveform);
    assert_eq!(samples.len(), expected.len(), "{waveform}");
    for (sample, expected) in samples.iter().zip(expected) {
        assert!((sample - expected).abs() < 1e-9, "{waveform}: {samples:?}");
    }
}

fn get_refusal(body: &str) -> (ErrorKind, String) {
    let program = format!("{FRAMES}{body}");
    let tree = parse(&program).unwrap_or_else(|error| panic!("{body}: {error}"));
    let error = convert_to_schedule(&tree).expect_err(body);
    let shown = error.to_string();
    let (_, text) = shown.split_once(": ").unwrap();
    (error.kind, text.to_owned())
}

/// The operations a device does for a program, in short, in the order they start.
fn get_timed(body: &str) -> Vec<String> {
    let device = QuantumDevice::from_json(DEVICE).unwrap();
    let timed = compile_to_device(&convert(body), &device)
        .unwrap_or_else(|error| panic!("{body}: {error}"));
    let operations: Vec<Value> = timed
        .operations
        .iter()
        .map(|timed| serde_json::to_value(&timed.operation).unwrap())
        .collect();
    get_summary(&operations)
}

#[test]
fn a_sine_a_sech_and_a_gaussian_square_are_worked_out_each_nanosecond() {
    let root = 0.5 * std::f64::consts::FRAC_1_SQRT_2;
    check_samples(
        "sine(0.5, 8ns, 125e6, 0)",
        &[0.0, root, 0.5, root, 0.0, -root, -0.5, -root],
    );
    // With a phase of a quarter turn it is a cosine.
    check_samples("sine(1, 4ns, 250e6, pi / 2)", &[1.0, 0.0, -1.0, 0.0]);

    let sech: Vec<f64> = (0..8)
        .map(|index| 0.5 / (f64::from(index - 4) / 2.0).cosh())
        .collect();
    check_samples("sech(0.5, 8ns, 2ns)", &sech);

    // It rises for 4 ns as a Gaussian, is flat for 4 ns, and falls as it rose.
    let gaussian_square: Vec<f64> = (0..12)
        .map(|index: i32| {
            let from_flat = f64::from((4 - index).max(index - 8).max(0));
            0.5 * (-0.5 * (from_flat / 2.0).powi(2)).exp()
        })
        .collect();
    check_samples("gaussian_square(0.5, 12ns, 4ns, 2ns)", &gaussian_square);
    // All of it flat is a constant.
    check_samples("gaussian_square(0.5, 4ns, 4ns, 2ns)", &[0.5; 4]);
}

#[test]
fn two_waveforms_are_added_and_multiplied_sample_by_sample() {
    check_samples(
        "sum(constant(0.1, 4ns), sine(0.2, 4ns, 250e6, 0))",
        &[0.1, 0.3, 0.1, -0.1],
    );
    check_samples(
        "mix(constant(0.5, 4ns), sine(1, 4ns, 250e6, pi / 2))",
        &[0.5, 0.0, -0.5, 0.0],
    );
    // A waveform that is declared is one of the two as well as one that is written out.
    let program = "cal { waveform flat = constant(0.25, 2ns); waveform both = sum(flat, flat);
        play(f, mix(both, sum(both, both))); }";
    let schedule = serde_json::to_value(convert(program)).unwrap();
    let samples = schedule["operations"][0]["samples"].as_array().unwrap();
    assert_eq!(samples.len(), 3);
    assert_eq!(samples[0].as_f64(), Some(0.5));

    // A gaussian in a sum is what a cluster plays for it: its ends are moved to zero.
    let samples = get_samples("sum(gaussian(0.5, 8ns, 2ns), constant(0.0, 8ns))");
    let end = (-0.5_f64 * 4.0).exp();
    let highest = (-0.5_f64 * 0.0).exp();
    let low = (end + (-0.5_f64 * 2.25).exp()) / 2.0;
    assert!((samples[0] - 0.5 * (end - low)).abs() < 1e-9, "{samples:?}");
    assert!(
        (samples[4] - 0.5 * (highest - low)).abs() < 1e-9,
        "{samples:?}"
    );
}

#[test]
fn a_waveform_that_cannot_be_worked_out_is_invalid_input_with_its_place() {
    let cases: &[(&str, &str)] = &[
        (
            "cal { play(f, sum(constant(0.1, 4ns), constant(0.1, 8ns))); }",
            "line 7, column 15: 'sum' takes two waveforms of one length: these are 4 ns and 8 ns",
        ),
        (
            "cal { play(f, mix(constant(0.1, 4ns))); }",
            "line 7, column 15: 'mix' takes two waveforms",
        ),
        (
            "cal { play(f, sine(0.5, 8.5ns, 1e6, 0)); }",
            "line 7, column 15: a waveform that is worked out sample by sample lasts a whole number of nanoseconds",
        ),
        (
            "cal { play(f, sine(0.5, 2ms, 1e3, 0)); }",
            "line 7, column 15: a waveform that is worked out sample by sample lasts at most 1 ms",
        ),
        (
            "cal { play(f, sine(0.5, 8ns, 1e6)); }",
            "line 7, column 15: 'sine' takes an amplitude, a duration, a frequency and a phase",
        ),
        (
            "cal { play(f, sech(0.5, 8ns, 0ns)); }",
            "line 7, column 30: the sigma of a waveform is above 0",
        ),
        (
            "cal { play(f, gaussian_square(1, 8ns, 12ns, 2ns)); }",
            "line 7, column 39: the flat part of a 'gaussian_square' is no longer than it",
        ),
    ];
    for (body, message) in cases {
        let (kind, error) = get_refusal(body);
        assert_eq!(kind, ErrorKind::InvalidInput, "{body}: {error}");
        assert_eq!(error, *message, "{body}");
    }
}

#[test]
fn a_calibration_has_loops_branches_and_variables() {
    let operations = get_operations(
        "cal {
    for int i in [1:3] { play(f, constant(0.1 * i, 4ns)); }
    int n = 0;
    while (n < 2) { n += 1; shift_phase(f, pi / 2); }
    float a;
    a = 0.3;
    if (a > 0.2) { play(f, constant(a, 4ns)); } else { play(g, constant(a, 4ns)); }
    switch (n) { case 2 { play(g, constant(0.5, 4ns)); } default { } }
    for int i in [1:5] { if (i == 2) { break; } play(g, constant(0.6, 4ns)); }
}",
    );
    assert_eq!(
        operations,
        [
            "SquarePulse f 0.1 4ns",
            "SquarePulse f 0.2 4ns",
            "SquarePulse f 0.3 4ns",
            "ShiftClockPhase f 90",
            "ShiftClockPhase f 90",
            "SquarePulse f 0.3 4ns",
            "SquarePulse g 0.5 4ns",
            "SquarePulse g 0.6 4ns",
        ]
    );
}

#[test]
fn what_a_cal_declares_is_seen_in_every_calibration_and_nowhere_else() {
    // A later 'cal' sees it as it is by then; the body of a 'defcal' as a constant.
    let operations = get_operations(
        "cal { int n = 2; n += 1; }
cal { play(f, constant(0.1 * n, 4ns)); }
defcal x $0 { for int i in [1:n] { play(g, constant(0.1 * i, 4ns)); } }
x $0;",
    );
    assert_eq!(
        operations,
        [
            "SquarePulse f 0.3 4ns",
            "SquarePulse g 0.1 4ns",
            "SquarePulse g 0.2 4ns",
            "SquarePulse g 0.3 4ns",
        ]
    );

    // A variable of the body of a 'defcal' is new each time the gate is used.
    let operations = get_operations(
        "defcal x $0 { int k = 1; k += 1; play(f, constant(0.1 * k, 4ns)); }
x $0; x $0;",
    );
    assert_eq!(operations, ["SquarePulse f 0.2 4ns"; 2]);

    let cases: &[(&str, &str)] = &[
        (
            "cal { int n = 1; }\nn = 2;",
            "line 8, column 1: 'n' is declared in a 'cal', and is seen in a calibration alone",
        ),
        (
            "cal { int n = 1; }\nint m = n;",
            "line 8, column 9: 'n' is declared in a 'cal', and is seen in a calibration alone",
        ),
        (
            "cal { int n = 2; }\ndefcal x $0 { n = 3; }\nx $0;",
            "line 8, column 15: 'n' is a constant, and is given no other value",
        ),
        (
            "int v = 1;\ncal { v = 2; }",
            "line 8, column 7: 'v' is not seen here: a gate definition, a calibration and a subroutine see only the constants of the program",
        ),
        (
            "cal { int n = 1; }\nint n = 2;",
            "line 8, column 5: 'n' is declared twice",
        ),
        (
            "cal { float f = 1.0; }",
            "line 7, column 13: 'f' is declared twice",
        ),
        // A frame of a block is of the block.
        (
            "cal { if (true) { frame h = newframe(q0_mw, 2e9, 0); } play(h, constant(0.1, 4ns)); }",
            "line 7, column 61: 'h' is not a frame; one is made with 'frame h = newframe(port, frequency, phase);'",
        ),
    ];
    for (body, message) in cases {
        let (kind, error) = get_refusal(body);
        assert_eq!(kind, ErrorKind::InvalidInput, "{body}: {error}");
        assert_eq!(error, *message, "{body}");
    }
}

#[test]
fn a_calibration_calls_subroutines() {
    let operations = get_operations(
        "def burst(float a) { play(f, constant(a, 4ns)); }
def amp(int n) -> float { return 0.1 * n; }
cal { burst(0.1); burst(amp(2)); play(f, constant(amp(3), 4ns)); }
defcal x $0 { float a = amp(4); burst(a); }
x $0;",
    );
    assert_eq!(
        operations,
        [
            "SquarePulse f 0.1 4ns",
            "SquarePulse f 0.2 4ns",
            "SquarePulse f 0.3 4ns",
            "SquarePulse f 0.4 4ns",
        ]
    );

    // What plays on a frame is of a calibration: a subroutine that does is called from one.
    let (kind, error) = get_refusal("def burst() { play(f, constant(0.1, 4ns)); }\nburst();");
    assert_eq!(kind, ErrorKind::InvalidInput);
    assert_eq!(
        error,
        "line 7, column 15: 'play' is of a calibration: it is written in a 'cal' or in the body of a 'defcal'"
    );
}

#[test]
fn a_calibration_has_gates_and_a_defcal_uses_another() {
    let operations = get_operations(
        "defcal x q { play(f, constant(0.1, 4ns)); }
defcal echo q { x q; delay[8ns] q; x q; }
defcal y $0 { rz(pi) $0; x $0; h $0; }
qubit[2] r;
echo r[1];
y r[0];
cal { reset $1; }",
    );
    assert_eq!(
        operations,
        [
            "SquarePulse f 0.1 4ns",
            "IdlePulse 8ns",
            "SquarePulse f 0.1 4ns",
            "Rz q0 180",
            "SquarePulse f 0.1 4ns",
            "H q0",
            "Reset q1",
        ]
    );

    let (kind, error) = get_refusal("defcal x $0 { x $0; }\nx $0;");
    assert_eq!(kind, ErrorKind::Unsupported);
    assert_eq!(
        error,
        "line 7, column 15: calibrations that use one another more than 64 deep"
    );
}

#[test]
fn a_return_ends_the_body_of_a_defcal_from_a_block_too() {
    let operations = get_operations(
        "def twice(int n) -> int { return 2 * n; }
defcal x $0 {
    int k = twice(1);
    if (k == 2) { play(f, constant(0.1, 4ns)); return; }
    play(f, constant(0.9, 4ns));
}
x $0;
cal { play(g, constant(0.2, 4ns)); }",
    );
    assert_eq!(
        operations,
        ["SquarePulse f 0.1 4ns", "SquarePulse g 0.2 4ns"]
    );

    let operations = get_operations(
        "bit c;
defcal measure $0 -> bit {
    play(f, constant(0.1, 100ns));
    for int i in [0:3] { if (i == 1) { return capture_v2(f, 100ns); } }
}
c = measure $0;",
    );
    assert_eq!(
        operations,
        [
            "SquarePulse f 0.1 100ns",
            "ThresholdedIQIntegration f 100ns"
        ]
    );
}

#[test]
fn an_argument_of_a_defcal_is_of_the_type_it_is_declared_with() {
    let operations = get_operations(
        "defcal wait(duration d) $0 { delay[d] f; play(f, constant(0.1, 4ns)); }
defcal rep(int n, bool hard) $0 {
    for int i in [1:n] { if (hard) { play(f, constant(0.5, 4ns)); } }
}
wait(20ns) $0;
rep(2, true) $0;
rep(3, false) $0;",
    );
    assert_eq!(
        operations,
        [
            "IdlePulse 20ns",
            "SquarePulse f 0.1 4ns",
            "SquarePulse f 0.5 4ns",
            "SquarePulse f 0.5 4ns",
        ]
    );

    let (kind, error) =
        get_refusal("defcal rep(int n) $0 { play(f, constant(0.1, 4ns)); }\nrep(2.5) $0;");
    assert_eq!(kind, ErrorKind::InvalidInput);
    assert_eq!(
        error,
        "line 8, column 1: the value of the argument 'n' is not a whole number"
    );
}

#[test]
fn a_frame_has_a_scale_that_what_it_plays_is_multiplied_by() {
    let operations = get_operations(
        "cal {
    set_scale(f, 0.5);
    play(f, constant(0.4, 4ns));
    shift_scale(f, 0.25);
    play(f, gaussian(0.4, 8ns, 2ns));
    play(g, constant(0.4, 4ns));
    float s = get_scale(f);
    play(f, constant(s, 4ns));
    play(g, constant(get_scale(g), 4ns));
}",
    );
    assert_eq!(
        operations,
        [
            "SquarePulse f 0.2 4ns",
            "GaussPulse f 0.3 8ns",
            "SquarePulse g 0.4 4ns",
            // The scale is 0.75, and what is played is 0.75 of it.
            "SquarePulse f 0.5625 4ns",
            "SquarePulse g 1 4ns",
        ]
    );

    let (kind, error) = get_refusal("cal { set_scale(f); }");
    assert_eq!(kind, ErrorKind::InvalidInput);
    assert_eq!(
        error,
        "line 7, column 7: 'set_scale' takes a frame and a number"
    );
}

#[test]
fn the_frequency_of_a_frame_is_read() {
    let operations = get_operations(
        "cal {
    set_frequency(f, get_frequency(f) + 1e6);
    shift_frequency(f, get_frequency(f) - 5.1e9);
    float now = get_frequency(g);
    set_frequency(g, now / 2);
}",
    );
    assert_eq!(
        operations,
        [
            "SetClockFrequency f 5101000000",
            "SetClockFrequency f 5102000000",
            "SetClockFrequency g 2600000000",
        ]
    );

    let cases: &[(&str, ErrorKind, &str)] = &[
        (
            "float s = get_scale(f);",
            ErrorKind::Unsupported,
            "line 7, column 11: 'get_scale' is not converted yet here: what a frame is at is read in a statement of a 'cal' or of the body of a 'defcal'",
        ),
        (
            "cal { float s = get_frequency(q0_mw); }",
            ErrorKind::InvalidInput,
            "line 7, column 31: 'q0_mw' is not a frame; one is made with 'frame q0_mw = newframe(port, frequency, phase);'",
        ),
        (
            "cal { float s = get_scale(f, 1); }",
            ErrorKind::InvalidInput,
            "line 7, column 17: 'get_scale' takes a frame",
        ),
    ];
    for (body, expected, message) in cases {
        let (kind, error) = get_refusal(body);
        assert_eq!(kind, *expected, "{body}: {error}");
        assert_eq!(error, *message, "{body}");
    }
}

#[test]
fn a_phase_that_is_set_is_a_shift_from_what_the_device_has_shifted_it_by() {
    // The frames are on the clocks of the qubits, which the gates of the device shift.
    let frames = "cal {
    @qrace.clock q0.01
    frame drive = newframe(q0_mw, 5.1e9, 0.0);
}
";
    let converted = get_operations(&format!(
        "{frames}cal {{ shift_phase(drive, pi / 2); set_phase(drive, pi); }}"
    ));
    assert_eq!(
        converted,
        ["ShiftClockPhase q0.01 90", "SetClockPhase q0.01 180"]
    );

    let timed = get_timed(&format!(
        "{frames}cal {{ shift_phase(drive, pi / 2); set_phase(drive, pi); set_phase(drive, pi);
    shift_phase(drive, pi / 4); set_phase(drive, 0); }}"
    ));
    assert_eq!(
        timed,
        [
            "ShiftClockPhase q0.01 90",
            "ShiftClockPhase q0.01 90",
            // The phase it already has is not set again.
            "ShiftClockPhase q0.01 45",
            // The shorter way round: -225 degrees is 135.
            "ShiftClockPhase q0.01 135",
        ]
    );

    // A whole turn more or less is the phase the clock already has.
    let timed = get_timed(&format!(
        "{frames}cal {{ set_phase(drive, 2 * pi); shift_phase(drive, pi / 2);
    set_phase(drive, -3 * pi / 2); set_phase(drive, 5 * pi / 2); }}"
    ));
    assert_eq!(timed, ["ShiftClockPhase q0.01 90"]);

    // A gate that the device does by a shift of the clock is counted.
    let timed = get_timed(&format!(
        "{frames}rz(pi / 3) $0;\ncal {{ set_phase(drive, pi / 4); play(drive, constant(0.1, 4ns)); }}"
    ));
    let shifts: Vec<f64> = timed
        .iter()
        .filter_map(|operation| operation.strip_prefix("ShiftClockPhase q0.01 "))
        .map(|degrees| degrees.parse().unwrap())
        .collect();
    assert_eq!(shifts.len(), 2, "{timed:?}");
    assert!(
        (shifts.iter().sum::<f64>() - 45.0).abs() < 1e-9,
        "{timed:?}"
    );
    assert!(
        timed
            .iter()
            .all(|operation| !operation.starts_with("SetClockPhase"))
    );
}

#[test]
fn a_gate_of_the_body_of_a_gate_is_done_by_its_defcal() {
    let calibrations = "defcal x $0 { play(f, constant(0.1, 4ns)); }
defcal cx $0, $1 { play(f, constant(0.2, 4ns)); play(g, constant(0.2, 4ns)); }
defcal rz(angle t) $0 { shift_phase(f, t); }
";
    let get = |body: &str| get_operations(&format!("{calibrations}{body}"));
    assert_eq!(
        get("gate mine a { x a; h a; x a; }\nmine $0;"),
        ["SquarePulse f 0.1 4ns", "H q0", "SquarePulse f 0.1 4ns"]
    );
    assert_eq!(
        get(
            "gate inner a { x a; }\ngate outer(t) a, b { inner a; cx a, b; rz(t) a; }\nouter(pi / 2) $0, $1;"
        ),
        [
            "SquarePulse f 0.1 4ns",
            "SquarePulse f 0.2 4ns",
            "SquarePulse g 0.2 4ns",
            "ShiftClockPhase f 90",
        ]
    );
    // On a qubit that the 'defcal' is not for, the gate is done as the device says.
    assert_eq!(get("gate mine a { x a; }\nmine $1;"), ["X q1"]);

    let cases: &[(&str, &str)] = &[
        (
            "gate mine a { x a; x b; }\nmine $0;",
            "line 10, column 22: 'b' is not a qubit of the gate 'mine'",
        ),
        (
            "gate mine a { x a; }\nmine $0, $1;",
            "line 11, column 1: 'mine' is on 1 qubit, not on 2",
        ),
        (
            "gate mine(t) a { x a; }\nmine $0;",
            "line 11, column 1: 'mine' takes 1 angle, not 0",
        ),
    ];
    for (body, message) in cases {
        let (kind, error) = get_refusal(&format!("{calibrations}{body}"));
        assert_eq!(kind, ErrorKind::InvalidInput, "{body}: {error}");
        assert_eq!(error, *message, "{body}");
    }
}

#[test]
fn a_gate_with_a_modifier_is_done_by_the_defcal_of_the_gate_it_is() {
    let calibrations = "defcal x $0 { play(f, constant(0.1, 4ns)); }
defcal cx $0, $1 { play(f, constant(0.2, 4ns)); play(g, constant(0.2, 4ns)); }
defcal rz(angle t) $0 { shift_phase(f, t); }
defcal sdg $0 { play(f, constant(0.3, 4ns)); }
";
    let get = |body: &str| get_operations(&format!("{calibrations}{body}"));
    let x = "SquarePulse f 0.1 4ns";
    let cx = ["SquarePulse f 0.2 4ns", "SquarePulse g 0.2 4ns"];
    assert_eq!(get("inv @ x $0;"), [x]);
    assert_eq!(get("pow(3) @ x $0;"), [x; 3]);
    assert_eq!(get("pow(-1) @ x $0;"), [x]);
    assert!(get("pow(0) @ x $0;").is_empty());
    assert_eq!(get("ctrl @ x $0, $1;"), cx);
    assert_eq!(get("inv @ s $0;"), ["SquarePulse f 0.3 4ns"]);
    assert_eq!(get("inv @ rz(pi / 2) $0;"), ["ShiftClockPhase f -90"]);
    assert_eq!(
        get("pow(2) @ inv @ rz(pi / 2) $0;"),
        ["ShiftClockPhase f -90"; 2]
    );

    // What is no gate by name, or has no 'defcal' for these qubits, is done as the device
    // says.
    assert_eq!(get("ctrl @ x $1, $0;"), ["CNOT q1 q0"]);
    assert_eq!(get("negctrl @ x $0, $1;"), ["X q0", "CNOT q0 q1", "X q0"]);
    assert_eq!(get("pow(0.5) @ x $0;"), ["Rxy q0 90"]);

    // A gate that a 'gate' defines: each gate of its body has the modifiers.
    assert_eq!(get("gate mine a { x a; }\ninv @ mine $0;"), [x]);
    assert_eq!(
        get("gate mine a { rz(pi / 2) a; x a; }\ninv @ mine $0;"),
        [x, "ShiftClockPhase f -90"]
    );
    assert_eq!(get("gate mine a { x a; }\nctrl @ mine $0, $1;"), cx);
    assert_eq!(
        get("gate mine a { x a; }\nint n = 1;\nctrl(n) @ pow(2) @ mine $0, $1;"),
        [cx, cx].concat()
    );
    assert_eq!(
        get("gate mine(t) a { rz(t) a; x a; }\npow(2) @ mine(pi / 4) $0;"),
        ["ShiftClockPhase f 45", x, "ShiftClockPhase f 45", x]
    );

    let cases: &[(&str, ErrorKind, &str)] = &[
        (
            "pow(20000) @ x $0;",
            ErrorKind::Unsupported,
            "line 11, column 1: 'x' is done by a 'defcal', and at most 10000 times for one 'pow'",
        ),
        (
            "gate mine a { x a; }\nctrl @ mine $0;",
            ErrorKind::InvalidInput,
            "line 12, column 1: 'mine' is on 2 qubits with the ones that control it, not on 1",
        ),
    ];
    for (body, expected, message) in cases {
        let (kind, error) = get_refusal(&format!("{calibrations}{body}"));
        assert_eq!(kind, *expected, "{body}: {error}");
        assert_eq!(error, *message, "{body}");
    }
}

#[test]
fn what_is_declared_once_for_a_program_is_not_declared_in_a_calibration() {
    let cases: &[(&str, &str)] = &[(
        "cal { def d() { } }",
        "line 7, column 7: a subroutine in a calibration is not converted yet",
    )];
    for (body, message) in cases {
        let (kind, error) = get_refusal(body);
        assert_eq!(kind, ErrorKind::Unsupported, "{body}: {error}");
        assert_eq!(error, *message, "{body}");
    }
}

#[test]
fn many_uses_of_a_defcal_take_as_long_as_as_many_gates() {
    let program = "defcal x $0 { play(f, constant(0.1, 20ns)); }
defcal measure $0 -> bit { play(f, constant(0.1, 20ns)); return capture_v2(f, 20ns); }
bit b;
for int i in [1:20000] { x $0; }
pow(10000) @ x $0;
for int i in [1:1000] { x $0; b = measure $0; }";
    let start = std::time::Instant::now();

    let schedule = serde_json::to_value(convert(program)).unwrap();

    // It took minutes, and a constraint for every use before it, when a use waited for all
    // the uses before it.
    assert!(start.elapsed().as_secs() < 20, "{:?}", start.elapsed());
    let operations = schedule["operations"].as_array().unwrap();
    assert_eq!(operations.len(), 33_000);
    let constraints = |operation: &Value| match operation.get("timing_constraints") {
        Some(Value::Array(constraints)) => constraints.len(),
        _ => 0,
    };
    assert!(operations.iter().map(constraints).sum::<usize>() < 4000);
}

#[test]
fn the_samples_of_all_the_waveforms_of_a_program_are_limited() {
    // A millisecond is a million samples, and every pass has its own.
    let (kind, message) = get_refusal(
        "cal {\n  for int i in [1:100] {\n    play(f, sine(0.5, 1ms, 5e6, 0));\n  }\n}",
    );
    assert_eq!(kind, ErrorKind::InvalidInput);
    assert_eq!(
        message,
        "line 9, column 13: the waveforms of the program that are worked out sample by sample \
         have more than 16000000 samples in all"
    );
    assert_eq!(
        get_operations("cal { for int i in [1:3] { play(f, sine(0.5, 100us, 5e6, 0)); } }").len(),
        3
    );
}

#[test]
fn what_a_cal_declares_is_not_seen_by_a_gate_or_a_subroutine_of_the_program() {
    let unseen = "'k' is not seen here: a gate definition, a calibration and a subroutine see \
                  only the constants of the program";
    let cases = [
        (
            "cal { int k = 2; }\ngate h2 a { rx(k) a; }\nh2 $0;",
            "line 8, column 16",
        ),
        (
            "cal { int k = 2; }\ndef half() -> float { return 0.5 * k; }\nrx(half()) $0;",
            "line 8, column 36",
        ),
        (
            "cal { const int k = 2; }\ngate h2 a { rx(k) a; }\nh2 $0;",
            "line 8, column 16",
        ),
    ];
    for (program, place) in cases {
        let (kind, message) = get_refusal(program);
        assert_eq!(kind, ErrorKind::InvalidInput, "{program}");
        assert_eq!(message, format!("{place}: {unseen}"), "{program}");
    }
    // In a calibration they see it, as a constant of the value it has by then.
    let seen = "cal { float k = 0.1; }
def twice() -> float { return 2 * k; }
gate both a { rx(k) a; }
defcal rx(angle t) $0 { play(f, constant(t, 20ns)); }
cal { k = 0.2; play(f, constant(twice(), 20ns)); both $0; }";
    assert_eq!(
        get_operations(seen),
        ["SquarePulse f 0.4 20ns", "SquarePulse f 0.2 20ns"]
    );
}

#[test]
fn what_a_calibration_is_given_wrongly_says_what_it_takes() {
    let measure = |capture: &str| {
        format!("defcal measure $0 -> bit {{ return {capture}; }}\nbit b;\nb = measure $0;")
    };
    let cases: Vec<(String, ErrorKind, &str)> = vec![
        // A rotation with no threshold.
        (
            measure("capture_v2(f, 100ns, 1.0)"),
            ErrorKind::InvalidInput,
            "'capture_v2' takes a frame and a duration, or those and both a rotation and a \
             threshold",
        ),
        (
            "defcal g(true) $0 { }".to_owned(),
            ErrorKind::InvalidInput,
            "a value among the arguments of a 'defcal' is a number, and 'true' is none; \
             'bool <name>' takes either",
        ),
        (
            "defcal g(int n) $0 { }\ng(2.5) $0;".to_owned(),
            ErrorKind::InvalidInput,
            "the value of the argument 'n' is not a whole number",
        ),
    ];
    for (program, kind, expected) in cases {
        let (actual, message) = get_refusal(&program);
        assert_eq!(actual, kind, "{program}");
        let (_, text) = message.split_once(": ").unwrap();
        assert_eq!(text, expected, "{program}");
    }
    // A whole number is one however the gate writes it.
    let whole = "defcal g(int n) $0 { play(f, constant(0.1 * n, 20ns)); }\ng(2.0) $0;";
    assert_eq!(get_operations(whole), ["SquarePulse f 0.2 20ns"]);
    assert_eq!(
        get_operations(&measure("capture_v2(f, 100ns, pi, 0.5)")).len(),
        1
    );
}

#[test]
fn an_extern_of_what_is_built_in_changes_nothing_and_any_other_is_refused() {
    let convert = |text: &str| convert_to_schedule(&parse(text).expect("it parses"));
    let externs = "cal {\n\
                   extern gaussian(complex[float[64]], duration, duration) -> waveform;\n\
                   extern capture_v1(frame, duration) -> bit;\n\
                   }\n\
                   cal { extern sine(float, duration, float, angle) -> waveform; }\n";

    assert_eq!(
        convert(externs).expect("they are built in").operations,
        convert("cal { }").expect("an empty program").operations
    );
    for (text, message) in [
        (
            "extern parity(bit[2]) -> bit;",
            "'extern parity' is not of a built-in",
        ),
        (
            "cal { extern gaussian(float, duration) -> waveform; }",
            "takes 3",
        ),
    ] {
        let error = convert(text).expect_err("it is refused");
        assert!(error.message.contains(message), "{}", error.message);
    }
}
