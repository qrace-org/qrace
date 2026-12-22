// This code is part of rfqontrol.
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

//! When each statement of a program starts: as soon as what it is on is free.

//! Tests of the conversion of `cal` and `defcal` to operations at the level of pulses.

use rfqontrol_error::{Error, ErrorKind};
use rfqontrol_qasm::parse;
use rfqontrol_schedule::{QuantumDevice, Schedule, compile_to_device, convert_to_schedule};
use serde_json::{Value, json};

const DEVICE: &str = include_str!("../../../tests/reference/devices/two_qubits.json");

/// Ports and frames of two qubits: a drive and a readout frame for each, and a second frame
/// on the readout of the first for what comes back.
const FRAMES: &str = r#"defcalgrammar "openpulse";
cal {
    port q0_mw; port q0_res; port q1_mw;
    frame q0_01 = newframe(q0_mw, 5.1e9, 0.0);
    frame q1_01 = newframe(q1_mw, 5.2e9, 0.0);
    frame q0_ro = newframe(q0_res, 7.2e9, 0.0);
    @rfqontrol.clock q0.ro
    frame q0_acquire = newframe(q0_res, 7.2e9, 0.0);
}
"#;

fn convert(body: &str) -> Schedule {
    let program = format!("{FRAMES}{body}");
    let tree = parse(&program).unwrap_or_else(|error| panic!("{body}: {error}"));
    convert_to_schedule(&tree).unwrap_or_else(|error| panic!("{body}: {error}"))
}

/// The operations of a program that follows the frames, without where each is placed.
fn get_operations(body: &str) -> Vec<Value> {
    let schedule = serde_json::to_value(convert(body)).unwrap();
    let operations = schedule["operations"].as_array().unwrap();
    operations
        .iter()
        .map(|operation| {
            let mut operation = operation.clone();
            for key in [
                "label",
                "ref_op",
                "ref_pt",
                "ref_pt_new",
                "timing_constraints",
            ] {
                operation.as_object_mut().unwrap().remove(key);
            }
            operation
        })
        .collect()
}

/// The start of each operation in nanoseconds, with its name and where it is.
fn get_starts(body: &str) -> Vec<(i64, String)> {
    let device = QuantumDevice::from_json(DEVICE).unwrap();
    let timed = compile_to_device(&convert(body), &device)
        .unwrap_or_else(|error| panic!("{body}: {error}"));
    timed
        .operations
        .iter()
        .map(|timed| {
            let operation = serde_json::to_value(&timed.operation).unwrap();
            let name = operation["name"].as_str().unwrap();
            let place = operation["port"]
                .as_str()
                .or(operation["clock"].as_str())
                .unwrap_or_default();
            let start = (timed.time * 1e9).round() as i64;
            (start, format!("{name} {place}").trim_end().to_owned())
        })
        .collect()
}

/// What an error says, with its place and without its kind.
fn get_text(error: &Error) -> String {
    let shown = error.to_string();
    let (_, text) = shown.split_once(": ").unwrap();
    text.to_owned()
}

fn get_refusal(program: &str) -> (ErrorKind, String) {
    let tree = parse(program).unwrap_or_else(|error| panic!("{program}: {error}"));
    let error = convert_to_schedule(&tree).expect_err(program);
    (error.kind, get_text(&error))
}

fn at(start: i64, what: &str) -> (i64, String) {
    (start, what.to_owned())
}

#[test]
fn a_frame_is_a_port_and_a_clock_named_after_it() {
    let schedule = convert("cal { play(q0_01, constant(0.5, 20ns)); }");

    // The last `_` of a port is the `:`, and that of a frame the `.` of its clock.
    assert_eq!(
        serde_json::to_value(&schedule).unwrap(),
        json!({
            "name": "",
            "repetitions": 1,
            "clocks": {"q0.01": 5.1e9, "q1.01": 5.2e9, "q0.ro": 7.2e9},
            "operations": [{
                "name": "SquarePulse",
                "amplitude": 0.5,
                "duration": 2e-8,
                "port": "q0:mw",
                "clock": "q0.01",
                "phase": 0.0,
            }],
        })
    );
}

#[test]
fn an_annotation_names_a_port_or_a_clock_outright() {
    let program = r#"cal {
    @rfqontrol.port feedline_in
    port feed;
    port drive;
    port _odd_;
    @other.annotation of no concern
    @rfqontrol.clock cl0.baseband
    frame base = newframe(feed, 0, 0);
    frame tone = newframe(drive, 4e9, 0);
    frame odd_ = newframe(_odd_, 3e9, 0);
    play(base, constant(0.1, 4ns));
    play(tone, constant(0.1, 4ns));
    play(odd_, constant(0.1, 4ns));
}"#;
    let tree = parse(program).unwrap();

    let schedule = serde_json::to_value(convert_to_schedule(&tree).unwrap()).unwrap();

    let places: Vec<(&str, &str)> = schedule["operations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|pulse| {
            (
                pulse["port"].as_str().unwrap(),
                pulse["clock"].as_str().unwrap(),
            )
        })
        .collect();
    // A name with no `_` inside it is the port or the clock as it is written.
    assert_eq!(
        places,
        [
            ("feedline_in", "cl0.baseband"),
            ("drive", "tone"),
            ("_odd_", "odd_")
        ]
    );
    assert_eq!(
        schedule["clocks"],
        json!({"cl0.baseband": 0.0, "tone": 4e9, "odd_": 3e9})
    );
}

#[test]
fn a_waveform_is_a_pulse_of_qblox_scheduler() {
    let operations = get_operations(
        "cal {
    waveform flat = constant(0.2 - 0.1im, 100ns);
    const float amp = 0.5;
    duration length = 20ns;
    play(q0_01, flat);
    play(q0_01, gaussian(amp, length, length / 4));
    play(q0_01, gaussian(0.3im, 20ns, 5ns));
    play(q0_01, drag(-0.4, 20ns, 5ns, 0.25));
    waveform samples = {0.1, 0.2 + 0.3im, -0.4};
    play(q0_01, samples);
    play(q0_01, scale(flat, 2));
    play(q0_01, phase_shift(gaussian(0.5, 20ns, 5ns), pi / 2));
    waveform two = {0.5, 1.0};
    play(q0_01, scale(phase_shift(two, pi), 0.5));
}",
    );

    let on_drive = |mut pulse: Value| {
        pulse["port"] = "q0:mw".into();
        pulse["clock"] = "q0.01".into();
        pulse
    };
    let gauss = |amplitude: f64, phase: f64| {
        json!({"name": "GaussPulse", "amplitude": amplitude, "duration": 2e-8, "sigma": 5e-9,
            "phase": phase})
    };
    let expected = [
        json!({"name": "SquarePulse", "amplitude": [0.2, -0.1], "duration": 1e-7, "phase": 0.0}),
        gauss(0.5, 0.0),
        // An amplitude that is not real is a size and a phase.
        gauss(0.3, 90.0),
        json!({"name": "DRAGPulse", "amplitude": -0.4, "beta": 0.25, "duration": 2e-8,
            "sigma": 5e-9, "phase": 0.0}),
        // A sample lasts a nanosecond; the last is there twice, to last its nanosecond too.
        json!({"name": "NumericalPulse", "samples": [0.1, [0.2, 0.3], -0.4, -0.4],
            "t_samples": [0.0, 1e-9, 2e-9, 3e-9], "amplitude": 1.0, "interpolation": "linear",
            "phase": 0.0}),
        json!({"name": "SquarePulse", "amplitude": [0.4, -0.2], "duration": 1e-7, "phase": 0.0}),
        gauss(0.5, 90.0),
    ];
    for (index, expected) in expected.into_iter().enumerate() {
        let expected = on_drive(expected);
        if expected["name"] == "GaussPulse" {
            let pulse = &operations[index];
            let is_close = |key: &str| {
                (pulse[key].as_f64().unwrap() - expected[key].as_f64().unwrap()).abs() < 1e-12
            };
            assert!(
                is_close("amplitude") && is_close("phase"),
                "{index}: {pulse}"
            );
            assert_eq!(pulse["sigma"], expected["sigma"], "{index}");
            assert_eq!(pulse["name"], "GaussPulse", "{index}");
            continue;
        }
        assert_eq!(operations[index], expected, "{index}");
    }
    let samples = operations[7]["samples"].as_array().unwrap();
    let get_real = |sample: &Value| match sample {
        Value::Array(parts) => (parts[0].as_f64().unwrap(), parts[1].as_f64().unwrap()),
        real => (real.as_f64().unwrap(), 0.0),
    };
    for (sample, expected) in samples.iter().zip([-0.25, -0.5, -0.5]) {
        let (real, imaginary) = get_real(sample);
        assert!(
            (real - expected).abs() < 1e-12 && imaginary.abs() < 1e-12,
            "{sample}"
        );
    }
    assert_eq!(operations.len(), 8);
}

#[test]
fn a_frame_keeps_its_phase_and_its_frequency() {
    let operations = get_operations(
        "cal {
    shift_phase(q0_01, pi / 2);
    shift_phase(q0_01, 0);
    set_phase(q0_01, -pi);
    set_phase(q0_01, -pi);
    set_phase(q0_01, 0.0);
    set_frequency(q0_01, 5.3e9);
    shift_frequency(q0_01, -1e8);
    shift_frequency(q0_01, 5e7);
    shift_frequency(q1_01, 1e6);
}",
    );

    let shift =
        |degrees: f64| json!({"name": "ShiftClockPhase", "phase_shift": degrees, "clock": "q0.01"});
    let set = |clock: &str, hertz: f64| json!({"name": "SetClockFrequency", "clock": clock, "frequency": hertz});
    let set_phase =
        |degrees: f64| json!({"name": "SetClockPhase", "phase": degrees, "clock": "q0.01"});
    assert_eq!(
        operations,
        [
            shift(90.0),
            // A shift by nothing is left out. A phase that is set is a shift from the phase
            // the frame has by then, which is known when the schedule is compiled.
            set_phase(-180.0),
            set_phase(-180.0),
            set_phase(0.0),
            set("q0.01", 5.3e9),
            // A shift of the frequency is from what the frame has by then.
            set("q0.01", 5.2e9),
            set("q0.01", 5.25e9),
            set("q1.01", 5.201e9),
        ]
    );
}

#[test]
fn a_frame_that_starts_with_a_phase_is_shifted_at_once() {
    let program = "cal { port p; frame f = newframe(p, 1e9, pi / 4); play(f, constant(1, 4ns)); }";
    let tree = parse(program).unwrap();

    let schedule = serde_json::to_value(convert_to_schedule(&tree).unwrap()).unwrap();

    let shift = &schedule["operations"][0];
    assert_eq!(shift["name"], "ShiftClockPhase");
    assert_eq!(shift["clock"], "f");
    assert!((shift["phase_shift"].as_f64().unwrap() - 45.0).abs() < 1e-12);
}

#[test]
fn frames_on_one_clock_have_one_phase() {
    let operations = get_operations(
        "cal {
    port side;
    frame out = newframe(side, 1e9, pi / 2);
    @rfqontrol.clock out
    frame back = newframe(side, 1e9, pi / 2);
    shift_phase(back, pi / 2);
    set_phase(out, pi / 4);
}
defcal tone $0 {
    @rfqontrol.clock out
    frame again = newframe(side, 1e9, pi / 2);
    set_phase(again, 0);
}
tone $0;
tone $0;",
    );

    let shift =
        |degrees: f64| json!({"name": "ShiftClockPhase", "phase_shift": degrees, "clock": "out"});
    let set = |degrees: f64| json!({"name": "SetClockPhase", "phase": degrees, "clock": "out"});
    // The clock is shifted to the phase its first frame is made with, and by no later frame.
    assert_eq!(
        operations,
        [shift(90.0), shift(90.0), set(45.0), set(0.0), set(0.0)]
    );
}

#[test]
fn a_frame_is_busy_as_a_qubit_is() {
    // What is on one frame is one after the other; frames do not wait for each other.
    assert_eq!(
        get_starts(
            "cal {
    play(q0_01, constant(0.1, 20ns));
    play(q1_01, constant(0.1, 28ns));
    play(q0_01, constant(0.1, 40ns));
    shift_phase(q0_01, pi);
    play(q1_01, constant(0.1, 8ns));
}"
        ),
        [
            at(0, "SquarePulse q0:mw"),
            at(0, "SquarePulse q1:mw"),
            at(20, "SquarePulse q0:mw"),
            at(28, "SquarePulse q1:mw"),
            at(60, "ShiftClockPhase q0.01"),
        ]
    );
    // Two frames on one port and clock are two frames: a readout and what comes back.
    assert_eq!(
        get_starts(
            "cal {
    play(q0_ro, constant(0.1, 100ns));
    delay[40ns] q0_acquire;
}
bit c;
cal { c = capture_v2(q0_acquire, 60ns); }"
        ),
        [
            at(0, "SquarePulse q0:res"),
            at(0, "IdlePulse"),
            at(40, "ThresholdedIQIntegration q0:res"),
        ]
    );
}

#[test]
fn a_delay_and_a_barrier_are_on_frames() {
    assert_eq!(
        get_starts(
            "cal {
    play(q0_01, constant(0.1, 20ns));
    delay[12ns] q0_01, q1_01;
    play(q1_01, constant(0.1, 8ns));
    play(q0_01, constant(0.1, 8ns));
    play(q0_01, constant(0.1, 8ns));
    barrier q0_01, q1_01;
    play(q1_01, constant(0.1, 4ns));
    delay[4ns];
    play(q0_ro, constant(0.1, 4ns));
}"
        ),
        [
            at(0, "SquarePulse q0:mw"),
            at(20, "IdlePulse"),
            at(32, "SquarePulse q1:mw"),
            at(32, "SquarePulse q0:mw"),
            at(40, "SquarePulse q0:mw"),
            at(48, "SquarePulse q1:mw"),
            at(52, "IdlePulse"),
            at(56, "SquarePulse q0:res"),
        ]
    );
}

#[test]
fn a_gate_is_done_by_its_defcal() {
    let body = "defcal x $0 { play(q0_01, gaussian(0.5, 20ns, 5ns)); }
defcal rz(angle theta) $0 { shift_phase(q0_01, -theta); }
defcal sx q { play(q0_01, constant(0.25, 12ns)); }
x $0; rz(pi / 2) $0; sx $0;";

    let operations = get_operations(body);

    assert_eq!(operations.len(), 3);
    assert_eq!(operations[0]["name"], "GaussPulse");
    assert_eq!(
        operations[1],
        json!({"name": "ShiftClockPhase", "phase_shift": -90.0, "clock": "q0.01"})
    );
    assert_eq!(operations[2]["duration"], 1.2e-8);
    assert_eq!(
        get_starts(body),
        [
            at(0, "GaussPulse q0:mw"),
            at(20, "ShiftClockPhase q0.01"),
            at(20, "SquarePulse q0:mw"),
        ]
    );
}

#[test]
fn the_defcal_that_names_the_most_is_used() {
    let body = "defcal rx(angle theta) q { play(q0_01, constant(0.1, 4ns)); }
defcal rx(angle theta) $0 { play(q0_01, constant(0.2, 4ns)); }
defcal rx(pi) q { play(q0_01, constant(0.3, 4ns)); }
defcal rx(pi) $0 { play(q0_01, constant(0.4, 4ns)); }
defcal rx(pi / 2) $0 { play(q0_01, constant(0.5, 4ns)); }
defcal rx(pi / 2) $0 { play(q0_01, constant(0.6, 4ns)); }
rx(1) $1; rx(1) $0; rx(pi) $1; rx(pi) $0; rx(pi / 2) $0; rx(2 * pi / 4) $0;";

    let amplitudes: Vec<f64> = get_operations(body)
        .iter()
        .map(|pulse| pulse["amplitude"].as_f64().unwrap())
        .collect();

    // A hardware qubit before a value, a value before a name, and the last one written.
    assert_eq!(amplitudes, [0.1, 0.2, 0.3, 0.4, 0.6, 0.6]);
}

#[test]
fn a_gate_with_no_defcal_for_its_qubit_is_a_gate() {
    let body = "defcal x $0 { play(q0_01, constant(0.5, 20ns)); }
defcal cz $0, $1 { play(q1_01, constant(0.5, 20ns)); }
qubit[2] q;
x q; cz q[0], q[1]; cz q[1], q[0]; rz(pi) q[0];";

    let names: Vec<Value> = get_operations(body)
        .iter()
        .map(|operation| match operation["name"].as_str().unwrap() {
            "SquarePulse" => json!(operation["port"]),
            name => json!([name, operation.get("qubit").or(operation.get("qC"))]),
        })
        .collect();

    assert_eq!(
        names,
        [
            json!("q0:mw"),
            json!(["X", "q1"]),
            json!("q1:mw"),
            json!(["CZ", "q1"]),
            json!(["Rz", "q0"]),
        ]
    );
}

#[test]
fn a_defcal_gives_the_program_a_gate_of_its_own() {
    let body = "defcal bump(angle a, angle b) q, r { shift_phase(q0_01, a + b); }
defcal bump(angle a, angle b) $1, $0 { shift_phase(q0_01, a - b); }
qubit[2] q;
bump(pi, pi / 2) q[0], q[1];
bump(pi, pi / 2) q[1], q[0];";

    let shifts: Vec<f64> = get_operations(body)
        .iter()
        .map(|shift| shift["phase_shift"].as_f64().unwrap())
        .collect();

    assert_eq!(shifts, [270.0, 90.0]);
}

#[test]
fn a_calibrated_gate_holds_its_qubits_and_its_frames() {
    // The X of the device is 40 ns on q0 and 20 ns on q1.
    assert_eq!(
        get_starts(
            "defcal pump $0 { play(q0_ro, constant(0.1, 100ns)); }
defcal both $0, $1 { play(q1_01, constant(0.1, 8ns)); }
x $0;
cal { play(q0_ro, constant(0.2, 60ns)); }
pump $0;
x $0;
x $1;
both $0, $1;
x $1;"
        ),
        [
            at(0, "DRAGPulse q0:mw"),
            at(0, "SquarePulse q0:res"),
            at(0, "DRAGPulse q1:mw"),
            // The gate waits for its qubit and for the frame of its body.
            at(60, "SquarePulse q0:res"),
            // What follows on the qubit waits for the body.
            at(160, "DRAGPulse q0:mw"),
            // A gate on two qubits waits for both, and both wait for it.
            at(200, "SquarePulse q1:mw"),
            at(208, "DRAGPulse q1:mw"),
        ]
    );
}

#[test]
fn a_frame_of_a_body_starts_with_the_gate() {
    assert_eq!(
        get_starts(
            "defcal tone $0 {
    port side;
    frame extra = newframe(side, 1e9, 0);
    waveform short = constant(0.1, 8ns);
    play(extra, short);
    play(q0_01, short);
}
x $0;
tone $0;
x $0;
tone $0;"
        ),
        [
            at(0, "DRAGPulse q0:mw"),
            at(40, "SquarePulse side"),
            at(40, "SquarePulse q0:mw"),
            at(48, "DRAGPulse q0:mw"),
            at(88, "SquarePulse side"),
            at(88, "SquarePulse q0:mw"),
        ]
    );
}

#[test]
fn a_measurement_is_done_by_its_defcal_and_kept_under_its_bit() {
    let body = "defcal measure $0 -> bit {
    play(q0_ro, constant(0.2, 100ns));
    delay[40ns] q0_acquire;
    return capture_v2(q0_acquire, 60ns, pi / 4, 0.5);
    play(q0_ro, constant(0.9, 100ns));
}
qubit[2] q;
bit[2] c;
c = measure q;
measure q[0];
c[1] = measure q[0];";

    let operations = get_operations(body);

    let acquisition = |label: &str| {
        json!({"name": "ThresholdedIQIntegration", "port": "q0:res", "clock": "q0.ro",
            "duration": 6e-8, "acq_label": label, "acq_rotation": 45.0, "acq_threshold": 0.5,
            "average_segment_repetitions": false})
    };
    let labels: Vec<&Value> = operations
        .iter()
        .filter(|operation| operation["name"] == "ThresholdedIQIntegration")
        .collect();
    let mut first = labels[0].clone();
    let rotation = first["acq_rotation"].as_f64().unwrap();
    assert!((rotation - 45.0).abs() < 1e-12);
    first["acq_rotation"] = 45.0.into();
    assert_eq!(first, acquisition("c[0]"));
    // With no bit, what is measured is kept under the name of the qubit, averaged over the
    // repetitions, as a `measure` with no bit of the device's is.
    assert_eq!(labels[1]["acq_label"], "q0");
    assert_eq!(labels[1]["average_segment_repetitions"], true);
    assert_eq!(labels[2]["acq_label"], "c[1]");
    assert_eq!(labels[2]["average_segment_repetitions"], false);
    // The qubit with no `defcal` is measured as the device configuration says.
    assert_eq!(
        operations[3],
        json!({"name": "Measure", "qubits": ["q1"], "acq_label": "c[1]",
            "acq_protocol": "ThresholdedIQIntegration", "average_segment_repetitions": false})
    );
    // Nothing of a body is done after it returns.
    assert_eq!(operations.len(), 10);
    let starts: Vec<i64> = get_starts(body)
        .iter()
        .filter(|(_, name)| name.starts_with("Thresholded") && !name.contains("q1"))
        .map(|(start, _)| *start)
        .collect();
    // The register is one unit: its first qubit is held until the second, which is measured
    // as the device configuration says, is done.
    assert_eq!(starts[0], 40);
    assert!(starts[1] > 1000, "{starts:?}");
    // A measurement into a bit waits for the last one into it, on whichever qubit.
    assert!(starts[2] >= starts[1] + 100, "{starts:?}");
}

#[test]
fn a_reset_is_done_by_its_defcal() {
    let body = "defcal reset $0 { delay[300ns] q0_01; delay[4ns] $0; }
qubit[2] q;
reset q[0];
x q[0];
reset q[1];";

    let operations = get_operations(body);

    assert_eq!(
        operations[0],
        json!({"name": "IdlePulse", "duration": 3e-7})
    );
    assert_eq!(
        operations[1],
        json!({"name": "IdlePulse", "duration": 4e-9})
    );
    // The qubit with no `defcal` is reset as the device configuration says.
    assert_eq!(operations[3], json!({"name": "Reset", "qubits": ["q1"]}));
    let starts = get_starts(body);
    // In a body a qubit is busy apart from the frames; what follows waits for all of them.
    assert_eq!(starts[..2], [at(0, "IdlePulse"), at(0, "IdlePulse")]);
    assert!(starts.contains(&at(300, "DRAGPulse q0:mw")), "{starts:?}");
}

#[test]
fn a_register_is_reset_and_measured_as_one_unit() {
    let resets = "defcal reset $0 { play(q0_01, constant(0.1, 200ns)); }
defcal reset $1 { play(q1_01, constant(0.1, 100ns)); }
qubit[2] q;
x q[0];
reset q;
x q;";

    let starts = get_starts(resets);

    // Both start when the first qubit is free, and what follows waits for the longer one.
    assert_eq!(
        starts,
        [
            at(0, "DRAGPulse q0:mw"),
            at(40, "SquarePulse q0:mw"),
            at(40, "SquarePulse q1:mw"),
            at(240, "DRAGPulse q0:mw"),
            at(240, "DRAGPulse q1:mw"),
        ]
    );

    let measurements = "defcal measure $0 -> bit {
    play(q0_ro, constant(0.2, 300ns));
    return capture_v2(q0_acquire, 300ns);
}
defcal measure $1 -> bit {
    play(q1_01, constant(0.2, 100ns));
    return capture_v2(q0_acquire, 100ns);
}
qubit[2] q;
bit[2] c;
c = measure q;
x q;";

    let starts = get_starts(measurements);

    let after: Vec<&(i64, String)> = starts
        .iter()
        .filter(|(_, name)| name.starts_with("DRAGPulse"))
        .collect();
    // The second measurement waits for the frame the first acquires on.
    assert_eq!(
        after,
        [&at(400, "DRAGPulse q0:mw"), &at(400, "DRAGPulse q1:mw")]
    );
}

#[test]
fn the_rotation_of_a_capture_is_between_0_and_360_degrees() {
    let operations = get_operations(
        "bit c;
cal { c = capture_v2(q0_ro, 100ns, -pi / 2, 0.0); }",
    );

    let rotation = operations[0]["acq_rotation"].as_f64().unwrap();
    assert!((rotation - 270.0).abs() < 1e-9, "{rotation}");
}

#[test]
fn a_capture_is_an_acquisition() {
    let operations = get_operations(
        "bit[4] c;
cal {
    c[0] = capture_v1(q0_ro, 100ns);
    c[1] = capture_v1(q0_ro, constant(1.0, 80ns));
    waveform weights = {0.5, -1, 0.25};
    c[2] = capture_v1(q0_ro, weights);
    c[3] = capture_v3(q0_ro, 1us);
}
bit d;
cal {
    d = capture_v1(q0_ro, constant(0.5, 2ns));
}",
    );

    let on_readout = |mut acquisition: Value| {
        acquisition["port"] = "q0:res".into();
        acquisition["clock"] = "q0.ro".into();
        acquisition
    };
    let integration = |label: &str, duration: Value, weights: Value| {
        on_readout(
            json!({"name": "IQIntegration", "duration": duration, "acq_label": label,
            "weights_a": weights, "weights_b": weights, "average_segment_repetitions": false}),
        )
    };
    assert_eq!(
        operations,
        [
            integration("c[0]", json!(1e-7), Value::Null),
            integration("c[1]", json!(8e-8), Value::Null),
            integration("c[2]", Value::Null, json!([0.5, -1.0, 0.25])),
            on_readout(json!({"name": "Trace", "duration": 1e-6, "acq_label": "c[3]"})),
            integration("d", Value::Null, json!([0.5, 0.5])),
        ]
    );
}

#[test]
fn a_defcal_that_is_not_used_is_not_converted() {
    let operations = get_operations(
        "defcal x $7 { while (true) { } }
defcal measure $7 -> bit { return 1; }
defcal delay(duration d) $0 { nothing(d); }
x $0;",
    );

    assert_eq!(operations, [json!({"name": "X", "qubit": "q0"})]);
}

#[test]
fn a_calibration_that_makes_no_sense_is_invalid_input_with_its_place() {
    let cases: &[(&str, &str)] = &[
        (
            "cal { port p = 1; }",
            "line 1, column 7: a port is declared with its name alone",
        ),
        (
            "cal { frame f; }",
            "line 1, column 7: a frame is made with newframe(port, frequency, phase)",
        ),
        (
            "cal { frame f = 1; }",
            "line 1, column 7: a frame is made with newframe",
        ),
        (
            "cal { port p; frame f = newframe(p, 1e9); }",
            "line 1, column 15: 'newframe' takes a port, a frequency and a phase",
        ),
        (
            "cal { frame f = newframe(p, 1e9, 0); }",
            "line 1, column 26: 'p' is not a port; one is declared 'port p;'",
        ),
        (
            "cal { port p; frame f = newframe(p, -1, 0); }",
            "line 1, column 37: the frequency of a frame is 0 Hz or more",
        ),
        (
            "cal { port p; frame f = newframe(p, 1e9, 10ns); }",
            "line 1, column 42: expected an angle, found a duration",
        ),
        (
            "cal { port p; frame a_b = newframe(p, 1e9, 0);\n@rfqontrol.clock a.b\nframe c = newframe(p, 2e9, 0); }",
            "line 2, column 1: the frame 'c' is on the clock 'a.b', which another frame made with 1000000000 Hz",
        ),
        (
            "cal { @rfqontrol.port\nport p; }",
            "line 1, column 7: '@rfqontrol.port' is followed by one name, such as '@rfqontrol.port q0:res'",
        ),
        (
            "cal { port p; frame a = newframe(p, 1e9, 0);\n@rfqontrol.clock a\nframe c = newframe(p, 1e9, pi); }",
            "line 2, column 1: the frame 'c' is on the clock 'a', which another frame made with a phase of 0 degrees",
        ),
        (
            "cal { @rfqontrol.clock a b\nframe f = newframe(p, 1, 0); }",
            "line 1, column 7: '@rfqontrol.clock' is followed by one name",
        ),
        (
            "cal { port p; port p; }",
            "line 1, column 20: 'p' is declared twice",
        ),
        (
            "cal { port p; waveform p = constant(1, 4ns); }",
            "line 1, column 24: 'p' is declared twice",
        ),
        (
            "qubit q; cal { port q; }",
            "line 1, column 21: 'q' is declared twice",
        ),
        (
            "cal { waveform w; }",
            "line 1, column 7: a waveform is declared with what it is",
        ),
        (
            "cal { waveform w = 1; }",
            "line 1, column 20: expected a waveform: a name of one, a list of samples, or a call",
        ),
        (
            "cal { waveform w = other; }",
            "line 1, column 20: 'other' is not a waveform",
        ),
        // The parser refuses a list with nothing in it, as the reference does.
        ("cal { waveform w = {}; }", ""),
        (
            "cal { waveform w = constant(1); }",
            "line 1, column 20: 'constant' takes an amplitude and a duration",
        ),
        (
            "cal { waveform w = gaussian(1, 4ns); }",
            "line 1, column 20: 'gaussian' takes an amplitude, a duration and a sigma",
        ),
        (
            "cal { waveform w = drag(1, 4ns, 1ns); }",
            "line 1, column 20: 'drag' takes an amplitude, a duration, a sigma and a beta",
        ),
        (
            "cal { waveform w = scale(1); }",
            "line 1, column 20: 'scale' takes a waveform and a factor",
        ),
        (
            "cal { waveform w = phase_shift(1); }",
            "line 1, column 20: 'phase_shift' takes a waveform and an angle",
        ),
        (
            "cal { waveform w = square(1, 4ns); }",
            "line 1, column 20: there is no waveform named 'square'; there are constant, gaussian, drag, sine, sech, gaussian_square, mix, sum, scale and phase_shift",
        ),
        (
            "cal { waveform w = constant(1, 0ns); }",
            "line 1, column 32: the duration of a waveform is above 0",
        ),
        (
            "cal { waveform w = gaussian(1, 4ns, 0ns); }",
            "line 1, column 37: the sigma of a waveform is above 0",
        ),
        (
            "cal { waveform w = constant(1, 4); }",
            "line 1, column 32: expected a duration, such as 100ns",
        ),
        (
            "cal { waveform w = constant(4ns, 4ns); }",
            "line 1, column 29: expected a number, found a duration",
        ),
        (
            "cal { waveform w = constant(1im / (0 * 1im), 4ns); }",
            "line 1, column 29: a division by zero",
        ),
        (
            "cal { play(f, constant(1, 4ns)); }",
            "line 1, column 12: 'f' is not a frame; one is made with 'frame f = newframe(port, frequency, phase);'",
        ),
        (
            "cal { play(1, constant(1, 4ns)); }",
            "line 1, column 12: expected the name of a frame",
        ),
        (
            "cal { play(f); }",
            "line 1, column 7: 'play' takes a frame and a waveform",
        ),
        (
            "cal { shift_phase(f); }",
            "line 1, column 7: 'shift_phase' takes a frame and an angle",
        ),
        (
            "cal { set_phase(f, 1, 2); }",
            "line 1, column 7: 'set_phase' takes a frame and an angle",
        ),
        (
            "cal { set_frequency(f); }",
            "line 1, column 7: 'set_frequency' takes a frame and a frequency",
        ),
        (
            "cal { port p; frame f = newframe(p, 1e9, 0); shift_frequency(f, -2e9); }",
            "line 1, column 65: the frequency of a frame is 0 Hz or more",
        ),
        (
            "cal { newframe(p, 1, 0); }",
            "line 1, column 7: what 'newframe' makes is kept: 'frame name = newframe(...);'",
        ),
        (
            "cal { wait(f); }",
            "line 1, column 7: there is no 'wait' in a calibration; there are play, shift_phase, set_phase, set_frequency, shift_frequency, set_scale, shift_scale, capture_v1, capture_v2 and capture_v3",
        ),
        (
            "cal { port p; frame f = newframe(p, 1e9, 0); capture_v2(f, 100ns); }",
            "line 1, column 46: what 'capture_v2' measures is kept nowhere: return it from a 'defcal measure' or assign it to a bit",
        ),
        (
            "bit c; cal { port p; frame f = newframe(p, 1e9, 0); c = capture_v2(f); }",
            "line 1, column 53: 'capture_v2' takes a frame and a duration or a filter",
        ),
        (
            "bit c; cal { port p; frame f = newframe(p, 1e9, 0); c = capture_v2(f, 4ns, 1, 2, 3); }",
            "line 1, column 53: 'capture_v2' takes a frame and a duration, or those and both a rotation and a threshold",
        ),
        (
            "bit c; cal { port p; frame f = newframe(p, 1e9, 0); c = capture_v1(f, 4ns, 1); }",
            "line 1, column 53: 'capture_v1' takes a frame and a duration or a filter",
        ),
        (
            "bit c; cal { port p; frame f = newframe(p, 1e9, 0); c = capture_v3(f, 0ns); }",
            "line 1, column 71: a capture lasts longer than 0",
        ),
        (
            "bit[2] c; cal { port p; frame f = newframe(p, 1e9, 0); c = capture_v2(f, 4ns); }",
            "line 1, column 56: a capture is measured into one bit",
        ),
        (
            "cal { port p; frame f = newframe(p, 1e9, 0); d = capture_v2(f, 4ns); }",
            "'d'",
        ),
        ("cal { delay[4ns] nothing; }", "'nothing'"),
        ("defcal x $a { }", ""),
        (
            "defcal x(angle a, angle a) $0 { }",
            "line 1, column 25: the 'defcal' has 'a' twice",
        ),
        (
            "defcal rx(float euler) $0 { }",
            "line 1, column 17: 'euler' is a constant of the language, and nothing else is given its name",
        ),
        (
            "defcal x pi { }",
            "line 1, column 10: 'pi' is a constant of the language, and nothing else is given its name",
        ),
        (
            "defcal x q, q { }",
            "line 1, column 13: the 'defcal' has 'q' twice",
        ),
        (
            "defcal x(qubit a) $0 { }",
            "line 1, column 10: a qubit of a 'defcal' is written after its arguments",
        ),
        ("defcal x(10ns) $0 { }", ""),
        (
            "{ defcal x $0 { } }",
            "line 1, column 3: a 'defcal' is outside every block",
        ),
        (
            "defcal bump $0 { }\nbump $1;",
            "line 2, column 1: no 'defcal' of 'bump' is for 'q1' with 0 angles",
        ),
        (
            "defcal bump(angle a) $0, $1 { }\nbump(1) $1, $0;",
            "line 2, column 1: no 'defcal' of 'bump' is for 'q1' and 'q0' with 1 angle",
        ),
        (
            "defcal bump q, r { }\nbump $1, $1;",
            "line 2, column 1: 'bump' is on one qubit twice: 'q1'",
        ),
        (
            "defcal x $0 { play(f, w); }\nx $0;",
            "line 1, column 20: 'f' is not a frame",
        ),
        // What is measured is what a `defcal measure` returns.
        (
            "defcal measure $0 -> bit { delay[100ns] $0; }\nqubit q; bit c;\nc = measure q;",
            "line 3, column 1: the 'defcal measure' that 'q0' is measured by returns no capture",
        ),
        (
            "defcal measure $0 -> bit { delay[100ns] $0; }\nqubit q;\nmeasure q;",
            "line 3, column 1: the 'defcal measure' that 'q0' is measured by returns no capture",
        ),
        (
            "cal { port p; frame f = newframe(p, 1e9, 0); }\ndefcal measure $0 -> bit { capture_v2(f, 100ns); }\nmeasure $0;",
            "line 2, column 28: what 'capture_v2' measures is kept nowhere",
        ),
        (
            "cal { port p; frame f = newframe(p, 1e9, 0); }\ndefcal reset $0 { return capture_v2(f, 100ns); }\nreset $0;",
            "line 2, column 19: what 'capture_v2' measures is kept nowhere",
        ),
        // An annotation of this library says something where it stands.
        (
            "cal { @rfqontrol.clock a\nport p; }",
            "line 1, column 7: '@rfqontrol.clock' is before the declaration of a frame",
        ),
        (
            "cal { port p;\n@rfqontrol.port a\nframe f = newframe(p, 1e9, 0); }",
            "line 2, column 1: '@rfqontrol.port' is before the declaration of a port",
        ),
        (
            "cal { port p; frame f = newframe(p, 1e9, 0);\n@rfqontrol.clock a\nplay(f, constant(0.1, 20ns)); }",
            "line 2, column 1: '@rfqontrol.clock' is before the declaration of a frame",
        ),
        (
            "cal { @rfqontrol.frame a\nport p; }",
            "line 1, column 7: there is no '@rfqontrol.frame'; there are '@rfqontrol.port'",
        ),
        (
            "cal { @rfqontrol\nport p; }",
            "line 1, column 7: there is no '@rfqontrol'; there are '@rfqontrol.port'",
        ),
    ];
    for (program, message) in cases {
        let Ok(tree) = parse(program) else {
            // The parser already refuses it.
            assert!(message.is_empty(), "{program} does not parse");
            continue;
        };
        let error = convert_to_schedule(&tree).expect_err(program);
        assert_eq!(error.kind, ErrorKind::InvalidInput, "{program}: {error}");
        assert!(
            error.position.is_some() && get_text(&error).contains(message),
            "{program}: {error}"
        );
    }
}

#[test]
fn what_is_not_converted_yet_in_a_calibration_is_unsupported_with_its_place() {
    let cases: &[(&str, &str)] = &[
        (
            "defcalgrammar \"other\";",
            "line 1, column 1: the grammar 'other' is not known; only \"openpulse\" is",
        ),
        (
            "{ cal { } }",
            "line 1, column 3: a 'cal' in a block is not converted yet",
        ),
        (
            "cal { waveform w = constant(1im ** 2, 4ns); }",
            "line 1, column 29: only +, -, * and / of complex numbers are converted",
        ),
        (
            "cal { def f() { } }",
            "line 1, column 7: a subroutine in a calibration is not converted yet",
        ),
        (
            "cal { waveform(1); }",
            "line 1, column 7: an expression on its own is not converted yet",
        ),
        (
            "defcal x $0 { return 1; }\nx $0;",
            "line 1, column 15: a 'defcal' that returns what is not a capture is not converted yet",
        ),
        (
            "bit c; cal { port p; frame f = newframe(p, 1e9, 0); c = capture_v0(f); }",
            "line 1, column 53: 'capture_v0' is not converted; there are capture_v1, capture_v2 and capture_v3",
        ),
        (
            "bit c; cal { port p; frame f = newframe(p, 1e9, 0); c = capture_v4(f, 4ns); }",
            "'capture_v4' is not converted",
        ),
        (
            "bit c; cal { port p; frame f = newframe(p, 1e9, 0); waveform w = {1, 1}; c = capture_v2(f, w); }",
            "'capture_v2' with a filter that is not constant(1.0, duration) is not converted yet",
        ),
        (
            "bit c; cal { port p; frame f = newframe(p, 1e9, 0); c = capture_v1(f, gaussian(1, 8ns, 2ns)); }",
            "line 1, column 71: a filter that is a gaussian or a drag is not converted yet",
        ),
        (
            "bit c; cal { port p; frame f = newframe(p, 1e9, 0); waveform w = {1, 1im}; c = capture_v1(f, w); }",
            "line 1, column 94: a filter with an imaginary part is not converted yet",
        ),
        (
            "defcal ccx $0, $1, $2 { }\nqubit[4] q;\nccx q[0], q[1], q[{2, 3}];",
            "line 3, column 1: 'ccx' has a 'defcal' for some of the qubits it is on here and not for 'q0', 'q1' and 'q3'; apply it to those in a statement of their own",
        ),
        // The phase of a frame is not known before the device does the gates.
        (
            "cal { port p; frame f = newframe(p, 1e9, 0); shift_phase(f, get_phase(f)); }",
            "line 1, column 61: 'get_phase' is not converted yet",
        ),
        (
            "cal { port p; frame f = newframe(p, 1e9, 0); }\nfloat s = get_scale(f);",
            "line 2, column 11: 'get_scale' is not converted yet here",
        ),
        (
            "defcal x $0 { x $0; }\nx $0;",
            "line 1, column 15: calibrations that use one another more than 64 deep",
        ),
    ];
    for (program, message) in cases {
        let (kind, error) = get_refusal(program);
        assert_eq!(kind, ErrorKind::Unsupported, "{program}: {error}");
        assert!(
            error.starts_with("line ") && error.contains(message),
            "{program}: {error}"
        );
    }
}

#[test]
fn a_cal_sees_the_constants_of_the_program_and_not_its_variables() {
    let seen = "not seen here: a gate definition, a calibration and a subroutine see only the \
                constants of the program";
    let cases = [
        (
            "int n = 2; n = 5; cal { port p; frame f = newframe(p, 1e9, 0.0); \
             play(f, constant(0.1, 20ns * n)); }",
            "line 1, column 95: 'n'",
        ),
        (
            "float n = 1; cal { port p; frame f = newframe(p, 1e9, 0.0); shift_phase(f, n); }",
            "line 1, column 76: 'n'",
        ),
        (
            "float n = 1e9; cal { port p; frame f = newframe(p, n, 0.0); }",
            "line 1, column 52: 'n'",
        ),
    ];
    for (program, start) in cases {
        let (kind, text) = get_refusal(program);
        assert_eq!(kind, ErrorKind::InvalidInput, "{program}: {text}");
        assert_eq!(text, format!("{start} is {seen}"), "{program}");
    }
    // A constant is seen, and so is what the 'cal' itself declares, by a later 'cal' too.
    let program = "const int n = 2; float m = 1; cal { const duration d = 20ns * n; port p; } \
                   m = 2; cal { frame f = newframe(p, 1e9, 0.0); play(f, constant(0.1, d)); }";
    let tree = parse(program).unwrap();
    let schedule = serde_json::to_value(convert_to_schedule(&tree).unwrap()).unwrap();
    assert_eq!(schedule["operations"][0]["duration"], 40e-9);
}

#[test]
fn a_bit_and_an_array_of_a_cal_are_seen_in_calibrations() {
    let operations = get_operations(
        "cal {
    array[float, 2] amplitudes = {0.1, 0.2};
    bit[2] flags = \"01\";
    amplitudes[1] = 0.3;
}
defcal x $0 {
    bit twice = 1;
    array[int, 1] lengths = {20};
    if (flags[0] && twice) play(q0_01, constant(amplitudes[0], lengths[0] * 1ns));
    if (flags[1]) play(q0_01, constant(0.9, 20ns));
}
cal { for float amplitude in amplitudes play(q0_01, constant(amplitude, 20ns)); }
x $0;",
    );

    let amplitudes: Vec<f64> = operations
        .iter()
        .map(|operation| {
            let amplitude = &operation["amplitude"];
            amplitude
                .as_f64()
                .or_else(|| amplitude[0].as_f64())
                .unwrap()
        })
        .collect();
    assert_eq!(amplitudes, [0.1, 0.3, 0.1]);
}

#[test]
fn a_bit_and_an_array_of_a_cal_are_not_seen_or_changed_elsewhere() {
    let cases = [
        (
            "cal { array[int, 2] a = {0, 1}; }\nint n = a[0];",
            "line 2, column 9: 'a' is declared in a 'cal', and is seen in a calibration alone",
        ),
        (
            "cal { bit b = 1; }\nqubit q;\nif (b) x q;",
            "line 3, column 5: 'b' is declared in a 'cal', and is seen in a calibration alone",
        ),
        (
            "cal { bit b = 1; }\nbit b;",
            "line 2, column 5: 'b' is declared twice",
        ),
        (
            "cal { array[int, 2] a = {0, 1}; }\ndefcal x $0 { a[0] = 1; }\nx $0;",
            "line 2, column 15: 'a' is readonly, and is not changed",
        ),
        (
            "array[int, 2] a = {0, 1};\ncal { int n = a[0]; }",
            "line 2, column 15: 'a' is not seen here: a gate definition, a calibration and a \
             subroutine see only the constants of the program",
        ),
    ];
    for (program, message) in cases {
        let (kind, text) = get_refusal(&format!("defcalgrammar \"openpulse\";\n{program}"));
        assert_eq!(kind, ErrorKind::InvalidInput, "{program}: {text}");
        let (line, rest) = message.split_once(", ").unwrap();
        let line: u32 = line.trim_start_matches("line ").parse().unwrap();
        assert_eq!(text, format!("line {}, {rest}", line + 1), "{program}");
    }
}

#[test]
fn a_port_a_frame_and_a_waveform_are_given_another_name() {
    let starts = get_starts(
        "cal {
    waveform tone = constant(0.1, 20ns);
    let drive = q0_01;
    let same = tone;
    let line = q0_mw;
    @rfqontrol.clock q0.12
    frame second = newframe(line, 4.9e9, 0);
    play(drive, same);
    play(q0_01, tone);
    play(second, tone);
}",
    );

    // A frame under two names is one frame, and what is on it is done one after the other.
    assert_eq!(
        starts,
        [
            at(0, "SquarePulse q0:mw"),
            at(0, "SquarePulse q0:mw"),
            at(20, "SquarePulse q0:mw")
        ]
    );
    let cases = [
        (
            "let other = q0_01;",
            "line 10, column 13: 'q0_01' is of a calibration: an alias of it is written in a \
             'cal' or in the body of a 'defcal'",
        ),
        (
            "cal { let q0_01 = q0_ro; }",
            "line 10, column 11: 'q0_01' is declared twice",
        ),
        (
            "defcal x $0 { let drive = q0_01; }\nx $0;\ncal { play(drive, constant(0.1, 20ns)); }",
            "line 12, column 12: 'drive' is not a frame; one is made with 'frame drive = \
             newframe(port, frequency, phase);'",
        ),
    ];
    for (body, message) in cases {
        let (kind, text) = get_refusal(&format!("{FRAMES}{body}"));
        assert_eq!(kind, ErrorKind::InvalidInput, "{body}: {text}");
        assert_eq!(text, message, "{body}");
    }
}

#[test]
fn an_if_on_a_bit_that_was_captured_is_played_on_the_capture() {
    let returned = get_operations(
        "defcal measure $0 -> bit { return capture_v2(q0_acquire, 60ns); }
qubit[2] q;
bit[2] c;
c = measure q;
if (c == 3) x q[1];",
    );

    // The qubit with a 'defcal measure' sends what is captured, and the other its 'Measure'.
    assert_eq!(returned[0]["name"], "ThresholdedIQIntegration");
    assert_eq!(returned[0]["feedback_trigger_label"], "q0");
    assert_eq!(returned[1]["name"], "Measure");
    assert_eq!(returned[1]["feedback_trigger_label"], "q1");
    assert_eq!(returned[2]["feedback_trigger_label"], "q0");
    assert_eq!(returned[2]["other_feedback_trigger_labels"], json!(["q1"]));

    let assigned = get_operations(
        "qubit q;
bit c;
cal { c = capture_v2(q0_acquire, 60ns); }
if (!c) x q;",
    );
    // A capture that is assigned to a bit sends it under its port and clock.
    assert_eq!(assigned[0]["feedback_trigger_label"], "q0:res-q0.ro");
    assert_eq!(assigned[1]["feedback_trigger_label"], "q0:res-q0.ro");
    assert_eq!(assigned[1]["feedback_trigger_operator"], "nor");

    // A bit of a calibration is declared with what is captured into it.
    let declared = get_operations("cal { bit b = capture_v2(q0_acquire, 60ns); }");
    assert_eq!(declared[0]["name"], "ThresholdedIQIntegration");
    assert_eq!(declared[0]["acq_label"], "b");
    let in_a_body = get_operations(
        "defcal probe $0 { bit b = capture_v2(q0_acquire, 60ns); }\nprobe $0;\nprobe $0;",
    );
    assert_eq!(in_a_body[1]["acq_label"], "b");
    let error = convert_to_schedule(
        &parse(&format!(
            "{FRAMES}cal {{ bit[2] b = capture_v2(q0_acquire, 60ns); }}"
        ))
        .unwrap(),
    )
    .unwrap_err();
    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(
        error.message.contains("a capture is measured into one bit"),
        "{error}"
    );

    let cases = [
        (
            "qubit q;\nbit c;\ncal { c = capture_v1(q0_acquire, 60ns); }\nif (c) x q;",
            "an 'if' on 'c', which a calibration measured into, is converted when it was \
             captured as a 0 or a 1, by 'capture_v2': a cluster plays on no other capture",
        ),
        (
            "qubit q;\nbit[2] c;\ncal { c[0] = capture_v2(q0_acquire, 60ns); c[1] = capture_v2(q0_acquire, 60ns); }\nif (c[0]) x q;",
            "an 'if' on 'c[0]', which 'q0:res-q0.ro' was measured into, after 'q0:res-q0.ro' \
             was measured again is not converted yet",
        ),
    ];
    for (body, message) in cases {
        let (kind, text) = get_refusal(&format!("{FRAMES}{body}"));
        assert_eq!(kind, ErrorKind::Unsupported, "{body}: {text}");
        assert!(text.contains(message), "{body}: {text}");
    }
}
