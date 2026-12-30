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

//! Tests of `durationof`, `stretch` and `get_phase`.

use qrace_control::qasm::parse;
use qrace_control::schedule::{
    ConversionOptions, QuantumDevice, Schedule, compile_to_device, convert_to_schedule_with,
};
use qrace_control::{Error, ErrorKind};

/// A gate on a qubit takes 40 ns in both.
const ONE_QUBIT: &str = include_str!("../../../../../tests/reference/devices/one_qubit.json");
const TWO_QUBITS: &str = include_str!("../../../../../tests/reference/devices/two_qubits.json");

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

const FRAME: &str = "cal { port p; @qrace.clock q0.01\n frame f = newframe(p, 5e9, 0); }";

#[test]
fn get_phase_of_a_clock_that_gates_shift_is_read_when_the_schedule_is_timed() {
    // An rz of 90 degrees is a virtual Z that leaves the phase at 270; half of that is
    // shifted on.
    let program = format!(
        "{FRAME}\n rz(pi / 2) $0;
         cal {{ barrier f, $0; shift_phase(f, get_phase(f) / 2); play(f, constant(0.1, 16ns)); }}"
    );
    assert_eq!(
        get_times(&program, ONE_QUBIT),
        [
            "0 ShiftClockPhase  -90",
            "0 ShiftClockPhase  135",
            "0 SquarePulse p"
        ]
    );
    // Read where it is, and put on later: through a variable, in a sum, and by 'set_phase'.
    let program = format!(
        "{FRAME}\n rz(pi / 2) $0;
         cal {{ barrier f, $0; float a = get_phase(f); delay[20ns] f, $0; }}
         rz(pi / 4) $0;
         cal {{ barrier f, $0; shift_phase(f, -a + pi); delay[20ns] f, $0;
                set_phase(f, 2 * a); }}"
    );
    assert_eq!(
        get_times(&program, ONE_QUBIT),
        [
            // To 270, which is read.
            "0 ShiftClockPhase  -90",
            // To 225, shifted by -270 + 180 to 135.
            "20 ShiftClockPhase  -45",
            "20 ShiftClockPhase  -90",
            // Set to 540, which is 180.
            "40 ShiftClockPhase  45"
        ]
    );
    // Two frames on one clock, in the order of time.
    assert_eq!(
        get_times(
            "cal { port p; port r; @qrace.clock c\n frame f = newframe(p, 5e9, 0);
             @qrace.clock c\n frame g = newframe(r, 5e9, 0);
             shift_phase(f, pi / 2); barrier f, g; shift_phase(g, pi / 4); barrier f, g;
             shift_phase(f, get_phase(f)); }",
            ONE_QUBIT
        ),
        [
            "0 ShiftClockPhase  90",
            "0 ShiftClockPhase  45",
            "0 ShiftClockPhase  135"
        ]
    );
}

#[test]
fn what_cannot_take_a_phase_that_is_read_later_is_refused() {
    for (use_of, part) in [
        (
            "play(f, constant(0.1 * get_phase(f), 16ns));",
            "read when the schedule is compiled",
        ),
        (
            "if (get_phase(f) > 1.0) { play(f, constant(0.1, 16ns)); }",
            "read when the schedule",
        ),
        (
            "shift_phase(f, get_phase(f) * get_phase(f));",
            "by known numbers",
        ),
        (
            "float a = get_phase(f); int i = int(a);",
            "read when the schedule is compiled",
        ),
        ("float a = get_phase(f); a = 1.0;", "declare another"),
    ] {
        let program = format!("{FRAME}\n rz(0.5) $0;\n cal {{ {use_of} }}");
        assert_refused(&program, Some(ONE_QUBIT), ErrorKind::Unsupported, part);
    }
    // What an 'if' on what is measured shifts is not known when the schedule is compiled.
    let program = format!(
        "{FRAME}\n bit c = measure $0;
         if (c) {{ rz(1.0) $0; }}
         cal {{ barrier f, $0; shift_phase(f, get_phase(f)); }}"
    );
    let schedule = try_convert(&program, Some(ONE_QUBIT)).unwrap();
    let error = compile_to_device(&schedule, &get_device(ONE_QUBIT)).expect_err(&program);
    assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
    assert!(
        error.to_string().contains("follows a ConditionalOperation"),
        "{error}"
    );
}

#[test]
fn a_stretch_outside_a_box_aligns_between_barriers() {
    // Dynamical decoupling of one qubit while another does three gates.
    let program = "qubit[2] q; stretch a;
        barrier q; x q[0]; x q[0]; x q[0];
        delay[a] q[1]; x q[1]; delay[2 * a] q[1]; x q[1]; delay[a] q[1];
        barrier q; y q[1];";
    let times = get_times(program, TWO_QUBITS);
    assert_eq!(
        times,
        [
            "0 DRAGPulse q0:mw",
            "20 DRAGPulse q1:mw",
            "40 DRAGPulse q0:mw",
            "80 DRAGPulse q0:mw",
            "80 DRAGPulse q1:mw",
            "120 DRAGPulse q1:mw"
        ]
    );
    // Each region between barriers is filled on its own, with a stretch of its own, and the
    // end of the program is where the last lines end.
    assert_eq!(
        get_times(
            "qubit[2] q; stretch a; stretch b;
             x q[0]; x q[0]; delay[a] q[1]; x q[1];
             barrier q;
             x q[0]; x q[0]; x q[0]; delay[b] q[1]; x q[1];",
            TWO_QUBITS
        ),
        [
            "0 DRAGPulse q0:mw",
            "40 DRAGPulse q0:mw",
            "60 DRAGPulse q1:mw",
            "80 DRAGPulse q0:mw",
            "120 DRAGPulse q0:mw",
            "160 DRAGPulse q0:mw",
            "180 DRAGPulse q1:mw"
        ]
    );
    // A stretch that a box solved is that long outside it, where its line fills too.
    assert_eq!(
        get_times(
            "qubit[2] q; stretch a; box[100ns] { delay[a] q[0]; x q[0]; }
             delay[a] q[1]; x q[1]; x q[1];",
            TWO_QUBITS
        ),
        [
            "60 DRAGPulse q0:mw",
            "60 DRAGPulse q1:mw",
            "80 DRAGPulse q1:mw"
        ]
    );
    // A gate on both qubits is where their lines meet.
    let times = get_times(
        "qubit[2] q; stretch a; x q[0]; x q[0]; delay[a] q[1]; x q[1]; cz q[0], q[1];",
        TWO_QUBITS,
    );
    assert_eq!(times[2], "60 DRAGPulse q1:mw", "{times:?}");
}

#[test]
fn a_stretch_outside_a_box_that_cannot_be_solved_is_refused() {
    for (program, kind, part) in [
        (
            "qubit[2] q; stretch a; x q[0]; delay[10ns - a] q[1]; x q[1]; barrier q;",
            ErrorKind::InvalidInput,
            "would be -10 ns",
        ),
        // One stretch cannot be two lengths.
        (
            "qubit[2] q; stretch a;
             x q[0]; x q[0]; delay[a] q[1]; barrier q; x q[0]; delay[a] q[1]; barrier q;",
            ErrorKind::InvalidInput,
            "cannot all be made to end together",
        ),
    ] {
        let schedule = try_convert(program, Some(TWO_QUBITS)).unwrap();
        let error = compile_to_device(&schedule, &get_device(TWO_QUBITS)).expect_err(program);
        assert_eq!(error.kind, kind, "{program}: {error}");
        assert!(error.to_string().contains(part), "{program}: {error}");
    }
    assert_refused(
        "qubit q; stretch a; duration d = durationof({ delay[a] q; });",
        Some(ONE_QUBIT),
        ErrorKind::Unsupported,
        "outside a 'box'",
    );
    assert_refused(
        "qubit q; stretch a; bit c = measure q; if (c) { delay[a] q; }",
        Some(ONE_QUBIT),
        ErrorKind::Unsupported,
        "in an 'if' on what is measured",
    );
}

#[test]
fn what_is_left_for_compiling_is_read_back_from_json() {
    let program = format!(
        "{FRAME}\n qubit[2] q; stretch a; x q[0]; delay[a] q[1]; barrier q; rz(1.0) $0;
         cal {{ shift_phase(f, get_phase(f)); set_phase(f, get_phase(f)); }}"
    );
    let program = program.replace("$0", "q[0]");
    let schedule = try_convert(&program, Some(TWO_QUBITS)).unwrap();
    let text = serde_json::to_string(&schedule).unwrap();
    for name in [
        "StretchDelay",
        "Synchronize",
        "ReadClockPhase",
        "ShiftClockPhaseByReadings",
        "SetClockPhaseByReadings",
    ] {
        assert!(
            text.contains(&format!("\"name\":\"{name}\"")),
            "{name}: {text}"
        );
    }
    assert_eq!(Schedule::from_json(&text).unwrap(), schedule);
}
