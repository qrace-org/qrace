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

//! Tests of `durationof`, `stretch` and `get_phase`.

use rfqontrol_error::{Error, ErrorKind};
use rfqontrol_qasm::parse;
use rfqontrol_schedule::{
    ConversionOptions, QuantumDevice, Schedule, compile_to_device, convert_to_schedule_with,
};

/// A gate on a qubit takes 40 ns in both.
const ONE_QUBIT: &str = include_str!("../../../tests/reference/devices/one_qubit.json");
const TWO_QUBITS: &str = include_str!("../../../tests/reference/devices/two_qubits.json");

fn get_device(device: &str) -> QuantumDevice {
    QuantumDevice::from_json(device).unwrap()
}

fn try_convert(program: &str, device: Option<&str>) -> Result<Schedule, Error> {
    let tree = parse(program).unwrap_or_else(|error| panic!("{program}: {error}"));
    let mut options = ConversionOptions::default();
    options.device = device.map(get_device);
    convert_to_schedule_with(&tree, &options)
}

/// When each operation that is not idle starts, in nanoseconds, with its name and port, and
/// its phase shift.
fn get_times(program: &str, device: &str) -> Vec<String> {
    let schedule =
        try_convert(program, Some(device)).unwrap_or_else(|error| panic!("{program}: {error}"));
    let timed = compile_to_device(&schedule, &get_device(device))
        .unwrap_or_else(|error| panic!("{program}: {error}"));
    let timed = serde_json::to_value(timed).unwrap();
    let operations = timed["operations"].as_array().unwrap().iter();
    operations
        .filter(|operation| operation["name"] != "IdlePulse")
        .map(|operation| {
            let time = (operation["time"].as_f64().unwrap() * 1e9 * 1e3).round() / 1e3;
            let name = operation["name"].as_str().unwrap();
            let port = operation["port"].as_str().unwrap_or("");
            let shift = operation["phase_shift"]
                .as_f64()
                .map_or_else(String::new, |shift| format!(" {}", shift.round()));
            format!("{time} {name} {port}{shift}").trim_end().to_owned()
        })
        .collect()
}

fn assert_refused(program: &str, device: Option<&str>, kind: ErrorKind, part: &str) {
    let error = try_convert(program, device).expect_err(program);
    assert_eq!(error.kind, kind, "{program}: {error}");
    assert!(error.to_string().contains(part), "{program}: {error}");
}

#[test]
fn durationof_is_as_long_as_the_device_does_the_gates() {
    assert_eq!(
        get_times(
            "qubit q; duration d = durationof({ x q; x q; }); delay[d / 2] q; y q;",
            ONE_QUBIT
        ),
        ["40 DRAGPulse q0:mw"]
    );
    // In an expression, and what is in it is not done.
    assert_eq!(
        get_times(
            "qubit q; delay[durationof({ x q; }) + 10ns] q; y q;",
            ONE_QUBIT
        ),
        ["50 DRAGPulse q0:mw"]
    );
    // It is a number as any other.
    assert_eq!(
        get_times(
            "qubit q; const duration d = durationof({ box[100ns] { x q; } });
             for int i in [1:int(d / 50ns)] { x q; }",
            ONE_QUBIT
        ),
        ["0 DRAGPulse q0:mw", "40 DRAGPulse q0:mw"]
    );
}

#[test]
fn durationof_of_pulses_and_delays_needs_no_device() {
    let program = "qubit q;
        cal { port p; frame f = newframe(p, 5e9, 0.0); }
        duration d = durationof({ cal { play(f, constant(0.1, 16ns)); delay[8ns] f; } });
        delay[d] q;";
    let schedule = try_convert(program, None).unwrap();
    let text = serde_json::to_string(&schedule).unwrap();
    assert!(text.contains("\"duration\":2.4e-8"), "{text}");

    assert_refused(
        "qubit q; duration d = durationof({ x q; });",
        None,
        ErrorKind::Unsupported,
        "how long this takes is not known without the device configuration",
    );
}

#[test]
fn a_stretch_fills_a_box() {
    // One stretch before and after a gate centres it.
    assert_eq!(
        get_times(
            "qubit q; box[200ns] { stretch a; delay[a] q; x q; delay[a] q; } y q;",
            ONE_QUBIT
        ),
        ["80 DRAGPulse q0:mw", "200 DRAGPulse q0:mw"]
    );
    // Their factors weigh them.
    assert_eq!(
        get_times(
            "qubit q; stretch a; box[190ns] { delay[a] q; x q; delay[2 * a] q; }",
            ONE_QUBIT
        ),
        ["50 DRAGPulse q0:mw"]
    );
    // Two in one line are the same length.
    assert_eq!(
        get_times(
            "qubit q; stretch a; stretch b; box[190ns] { delay[a] q; x q; delay[2 * b] q; }",
            ONE_QUBIT
        ),
        ["50 DRAGPulse q0:mw"]
    );
    // The expressions of the specification: pulses whose centres are a distance apart.
    assert_eq!(
        get_times(
            "qubit q; stretch a;
             duration start = a - 0.5 * durationof({ x q; });
             duration middle = a - durationof({ x q; });
             box[400ns] { delay[start] q; x q; delay[middle] q; y q; delay[start] q; }",
            ONE_QUBIT
        ),
        // 3 a - 40 - 40 + 80 = 400: a is 133 1/3, which no instrument plays.
        ["113.333 DRAGPulse q0:mw", "246.667 DRAGPulse q0:mw"]
    );
    // A stretch declared with a least length.
    assert_eq!(
        get_times(
            "qubit q; stretch a; stretch b = 20ns + a; box[140ns] { delay[b] q; x q; delay[a] q; }",
            ONE_QUBIT
        ),
        ["60 DRAGPulse q0:mw"]
    );
}

#[test]
fn a_stretch_aligns_the_qubits_of_a_box() {
    // A gate on q0 takes 40 ns, and on q1 20 ns. The shorter line is moved to end with the
    // longer one.
    assert_eq!(
        get_times(
            "qubit[2] q; stretch a;
             box { delay[a] q[0]; x q[0]; x q[1]; x q[1]; x q[1]; }",
            TWO_QUBITS
        ),
        [
            "0 DRAGPulse q1:mw",
            "20 DRAGPulse q0:mw",
            "20 DRAGPulse q1:mw",
            "40 DRAGPulse q1:mw"
        ]
    );
    // Each qubit has a stretch of its own, in a box of a given length, and a gate on both
    // cuts it.
    assert_eq!(
        get_times(
            "qubit[2] q; stretch a; stretch b;
             box[200ns] { delay[a] q[0]; x q[0]; delay[a] q[0];
                          delay[b] q[1]; x q[1]; x q[1]; }",
            TWO_QUBITS
        ),
        [
            "80 DRAGPulse q0:mw",
            "160 DRAGPulse q1:mw",
            "180 DRAGPulse q1:mw"
        ]
    );
    assert_eq!(
        get_times(
            "qubit[2] q; stretch a;
             box { x q[0]; x q[0]; delay[a] q[1]; x q[1]; barrier q; y q[0]; y q[1]; }",
            TWO_QUBITS
        ),
        [
            "0 DRAGPulse q0:mw",
            "40 DRAGPulse q0:mw",
            "60 DRAGPulse q1:mw",
            "80 DRAGPulse q0:mw",
            "80 DRAGPulse q1:mw"
        ]
    );
}

#[test]
fn a_stretch_that_cannot_be_solved_exactly_is_refused() {
    let cases: &[(&str, ErrorKind, &str)] = &[
        (
            "qubit q; stretch a; delay[a] q;",
            ErrorKind::Unsupported,
            "a 'delay' with a stretch in it is converted in a 'box'",
        ),
        (
            "qubit q; stretch a; box[20ns] { delay[a] q; x q; }",
            ErrorKind::InvalidInput,
            "a stretch of the box would be -20 ns",
        ),
        (
            "qubit q; stretch a; box[100ns] { delay[a - 80ns] q; x q; delay[a] q; }",
            ErrorKind::InvalidInput,
            "a duration cannot be negative",
        ),
        (
            "qubit[2] q; stretch a; box[100ns] { delay[a] q[0]; delay[a] q[1]; x q[1]; }",
            ErrorKind::InvalidInput,
            "cannot all be made to end together",
        ),
        (
            "qubit[2] q; stretch a; stretch b;
             box[200ns] { delay[a] q[0]; x q[1]; barrier q; delay[b] q[0]; x q[1]; }",
            ErrorKind::Unsupported,
            "are not determined",
        ),
        (
            "qubit[3] q; stretch a;
             box { delay[a] q[0]; delay[10ns] q[0], q[1]; delay[5ns] q[2]; delay[5ns] q[0]; }",
            ErrorKind::Unsupported,
            "on the same qubits or on none in common",
        ),
        (
            "qubit q; stretch a; box[a] { x q; }",
            ErrorKind::Unsupported,
            "'a' has a stretch in it",
        ),
        (
            "stretch a; float f = 1.0; duration d = a * a;",
            ErrorKind::Unsupported,
            "multiplied and divided by known numbers",
        ),
        (
            "qubit q; stretch a; box[100ns] { delay[a] q; } box[200ns] { delay[a] q; }",
            ErrorKind::InvalidInput,
            "cannot all be made to end together",
        ),
    ];
    for (program, kind, part) in cases {
        assert_refused(program, Some(TWO_QUBITS), *kind, part);
    }
}

#[test]
fn get_phase_is_what_the_frame_was_shifted_to() {
    let program = "cal {
            port p;
            frame f = newframe(p, 5e9, pi / 2);
            shift_phase(f, pi / 4);
            shift_phase(f, -get_phase(f));
            play(f, constant(0.1, 16ns));
            set_phase(f, pi);
            shift_phase(f, get_phase(f) / 2);
        }";
    let schedule = try_convert(program, None).unwrap();
    let shifts: Vec<f64> = serde_json::to_value(schedule).unwrap()["operations"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|operation| operation["phase_shift"].as_f64())
        .map(f64::round)
        .collect();
    assert_eq!(shifts, [90.0, 45.0, -135.0, 90.0]);
}

#[test]
fn get_phase_of_a_clock_that_something_else_shifts_is_refused() {
    const FRAME: &str = "cal { port p; @rfqontrol.clock q0.01\n frame f = newframe(p, 5e9, 0); }";
    for gate in ["rz(0.5) $0;", "h $0;"] {
        let program = format!("{FRAME}\n cal {{ shift_phase(f, get_phase(f) + 1.0); }}\n {gate}");
        assert_refused(
            &program,
            None,
            ErrorKind::Unsupported,
            "a gate that is done as the device configuration says shifts or resets it",
        );
    }
    // A gate that shifts no phase does not.
    let program = format!("{FRAME}\n x $0;\n cal {{ shift_phase(f, get_phase(f)); }}");
    try_convert(&program, None).unwrap();

    assert_refused(
        "cal { port p; port r; @rfqontrol.clock c\n frame f = newframe(p, 5e9, 0);
         @rfqontrol.clock c\n frame g = newframe(r, 5e9, 0);
         shift_phase(f, 1.0); shift_phase(g, 1.0); shift_phase(f, get_phase(f)); }",
        None,
        ErrorKind::Unsupported,
        "more than one frame changes it",
    );
}
