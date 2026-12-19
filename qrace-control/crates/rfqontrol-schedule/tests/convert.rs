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

//! OpenQASM 3 programs, converted to schedules.

use std::f64::consts::PI;

use num_complex::Complex64;
use rfqontrol_error::ErrorKind;
use rfqontrol_qasm::parse;
use rfqontrol_schedule::{
    GateOperation, Operation, PulseOperation, ReferencePoint, Schedule, convert_to_schedule,
};
use serde_json::{Value, json};

const ONE_QUBIT_PROGRAM: &str = include_str!("../../../tests/reference/programs/one_qubit.qasm");
const TOLERANCE: f64 = 1e-12;

type Matrix = [[Complex64; 2]; 2];

fn convert(program: &str) -> Schedule {
    let tree = parse(program).unwrap();
    convert_to_schedule(&tree).unwrap_or_else(|error| panic!("{program}: {error}"))
}

/// The operations of the schedule a program converts to, as JSON.
fn get_operations(program: &str) -> Value {
    serde_json::to_value(convert(program)).unwrap()["operations"].take()
}

fn get_refusal(program: &str) -> (ErrorKind, String) {
    let tree = parse(program).unwrap_or_else(|error| panic!("{program}: {error}"));
    let error = convert_to_schedule(&tree).expect_err(program);
    (error.kind, error.message)
}

fn get_phase(angle: f64) -> Complex64 {
    Complex64::from_polar(1.0, angle)
}

fn multiply(lhs: &Matrix, rhs: &Matrix) -> Matrix {
    let get =
        |row: usize, column: usize| lhs[row][0] * rhs[0][column] + lhs[row][1] * rhs[1][column];
    [[get(0, 0), get(0, 1)], [get(1, 0), get(1, 1)]]
}

/// A rotation by `theta` about the axis in the equator at the angle `phi` from x, in degrees:
/// what the schedule's `Rxy` is.
fn get_rxy(theta: f64, phi: f64) -> Matrix {
    let (half, phi) = (theta.to_radians() / 2.0, phi.to_radians());
    let (cos, sin) = (Complex64::from(half.cos()), Complex64::from(half.sin()));
    let minus_i = Complex64::new(0.0, -1.0);
    [
        [cos, minus_i * sin * get_phase(-phi)],
        [minus_i * sin * get_phase(phi), cos],
    ]
}

/// A rotation by `theta` degrees about z: what the schedule's `Rz` is.
fn get_rz(theta: f64) -> Matrix {
    let half = theta.to_radians() / 2.0;
    let zero = Complex64::from(0.0);
    [[get_phase(-half), zero], [zero, get_phase(half)]]
}

/// What a gate of the schedule does, as the device configuration page says it.
fn get_gate_matrix(gate: &GateOperation) -> Matrix {
    match gate {
        GateOperation::Rxy { theta, phi, .. } => get_rxy(*theta, *phi),
        GateOperation::Rz { theta, .. } => get_rz(*theta),
        GateOperation::X(_) => get_rxy(180.0, 0.0),
        GateOperation::Y(_) => get_rxy(180.0, 90.0),
        GateOperation::X90(_) => get_rxy(90.0, 0.0),
        GateOperation::Y90(_) => get_rxy(90.0, 90.0),
        GateOperation::Z(_) => get_rz(180.0),
        GateOperation::Z90(_) | GateOperation::S(_) => get_rz(90.0),
        GateOperation::SDagger(_) => get_rz(-90.0),
        GateOperation::T(_) => get_rz(45.0),
        GateOperation::TDagger(_) => get_rz(-45.0),
        // Z, then Y90.
        GateOperation::H(_) => multiply(&get_rxy(90.0, 90.0), &get_rz(180.0)),
        other => panic!("{other:?} is not unitary"),
    }
}

/// What the gates of a program on one qubit do, taken together.
fn get_program_matrix(body: &str) -> Matrix {
    let schedule = convert(&format!("qubit q;\n{body}"));
    let one = Complex64::from(1.0);
    let zero = Complex64::from(0.0);
    let mut matrix = [[one, zero], [zero, one]];
    for schedulable in &schedule.operations {
        let Operation::Gate(gate) = &schedulable.operation else {
            panic!("{:?} is not a gate", schedulable.operation);
        };
        matrix = multiply(&get_gate_matrix(gate), &matrix);
    }
    matrix
}

/// `U(θ, φ, λ)`, as the OpenQASM 3 specification defines it.
fn get_u(theta: f64, phi: f64, lambda: f64) -> Matrix {
    let (cos, sin) = ((theta / 2.0).cos(), (theta / 2.0).sin());
    [
        [Complex64::from(cos), -get_phase(lambda) * sin],
        [get_phase(phi) * sin, get_phase(phi + lambda) * cos],
    ]
}

fn assert_same_but_for_a_global_phase(actual: &Matrix, expected: &Matrix, program: &str) {
    let cells = || (0..2).flat_map(|row| (0..2).map(move |column| (row, column)));
    let (row, column) = cells()
        .max_by(|a, b| {
            expected[a.0][a.1]
                .norm()
                .total_cmp(&expected[b.0][b.1].norm())
        })
        .unwrap();
    let phase = actual[row][column] / expected[row][column];
    assert!(
        (phase.norm() - 1.0).abs() < TOLERANCE,
        "{program}: {actual:?}"
    );
    for (row, column) in cells() {
        let difference = actual[row][column] - phase * expected[row][column];
        assert!(
            difference.norm() < TOLERANCE,
            "{program}: {actual:?} is not {expected:?}"
        );
    }
}

#[test]
fn a_program_on_one_qubit_becomes_the_gates_of_the_schedule() {
    let schedule = convert(ONE_QUBIT_PROGRAM);

    assert_eq!(schedule.name, "");
    assert_eq!(schedule.repetitions, 1);
    assert!(schedule.clocks.is_empty());
    let bit = |label: &str| {
        json!({"name": "Measure", "qubits": ["q0"], "acq_label": label,
               "acq_protocol": "ThresholdedIQIntegration", "average_segment_repetitions": false})
    };
    let expected = json!([
        {"name": "Reset", "qubits": ["q0"]},
        {"name": "Rxy", "theta": 90.0, "phi": 0.0, "qubit": "q0"},
        {"name": "Rz", "theta": -45.0, "qubit": "q0"},
        {"name": "Rxy", "theta": 270.0, "phi": 90.0, "qubit": "q0"},
        {"name": "X", "qubit": "q0"},
        {"name": "IdlePulse", "duration": 200e-9},
        bit("c"),
        bit("history[0]"),
        {"name": "Rz", "theta": 180.0, "qubit": "q0"},
        {"name": "Rxy", "theta": 180.0, "phi": 90.0, "qubit": "q0"},
        {"name": "X90", "qubit": "q0"},
        bit("c"),
    ]);
    assert_eq!(
        serde_json::to_value(&schedule).unwrap()["operations"],
        expected
    );
    // The schedule is one that is read back.
    let text = serde_json::to_string(&schedule).unwrap();
    assert_eq!(Schedule::from_json(&text).unwrap(), schedule);
}

#[test]
fn every_gate_does_what_the_language_says_it_does() {
    let (a, b, c) = (0.3, -1.1, 2.7);
    let half = PI / 2.0;
    let i = Complex64::new(0.0, 1.0);
    let sx = [
        [(1.0 + i) / 2.0, (1.0 - i) / 2.0],
        [(1.0 - i) / 2.0, (1.0 + i) / 2.0],
    ];
    let cases: Vec<(String, Matrix)> = vec![
        (format!("U({a}, {b}, {c}) q;"), get_u(a, b, c)),
        (format!("u3({a}, {b}, {c}) q;"), get_u(a, b, c)),
        (format!("u2({b}, {c}) q;"), get_u(half, b, c)),
        (format!("u1({c}) q;"), get_u(0.0, 0.0, c)),
        (format!("p({c}) q;"), get_u(0.0, 0.0, c)),
        (format!("phase({c}) q;"), get_u(0.0, 0.0, c)),
        (format!("rx({a}) q;"), get_u(a, -half, half)),
        (format!("ry({a}) q;"), get_u(a, 0.0, 0.0)),
        (format!("rz({c}) q;"), get_u(0.0, 0.0, c)),
        ("x q;".to_owned(), get_u(PI, 0.0, PI)),
        ("y q;".to_owned(), get_u(PI, half, half)),
        ("z q;".to_owned(), get_u(0.0, 0.0, PI)),
        ("h q;".to_owned(), get_u(half, 0.0, PI)),
        ("s q;".to_owned(), get_u(0.0, 0.0, half)),
        ("sdg q;".to_owned(), get_u(0.0, 0.0, -half)),
        ("t q;".to_owned(), get_u(0.0, 0.0, PI / 4.0)),
        ("tdg q;".to_owned(), get_u(0.0, 0.0, -PI / 4.0)),
        ("sx q;".to_owned(), sx),
        ("id q;".to_owned(), get_u(0.0, 0.0, 0.0)),
        ("U(0, 0, 0) q;".to_owned(), get_u(0.0, 0.0, 0.0)),
        ("U(pi, 0, pi) q;".to_owned(), get_u(PI, 0.0, PI)),
        ("U(2 * pi, 1, 1) q;".to_owned(), get_u(2.0 * PI, 1.0, 1.0)),
        ("gphase(0.5); x q;".to_owned(), get_u(PI, 0.0, PI)),
        // Gates one after the other: the later is on the left.
        (
            format!("h q; U({a}, {b}, {c}) q; sx q;"),
            multiply(&sx, &multiply(&get_u(a, b, c), &get_u(half, 0.0, PI))),
        ),
    ];
    for (program, expected) in &cases {
        let actual = get_program_matrix(program);

        assert_same_but_for_a_global_phase(&actual, expected, program);
    }
}

#[test]
fn a_rotation_by_whole_turns_is_left_out() {
    let cases = [
        ("id q;", json!([])),
        ("rx(0) q; ry(2 * pi) q; rz(-4 * pi) q; p(0.0) q;", json!([])),
        (
            "U(0, 0, 1.5) q;",
            json!([{"name": "Rz", "theta": 1.5_f64.to_degrees(), "qubit": "q0"}]),
        ),
        (
            "u2(0, 0) q;",
            json!([{"name": "Rxy", "theta": 90.0, "phi": 90.0, "qubit": "q0"}]),
        ),
    ];
    for (body, expected) in cases {
        assert_eq!(
            get_operations(&format!("qubit q; {body}")),
            expected,
            "{body}"
        );
    }
}

#[test]
fn qubits_are_numbered_in_the_order_they_are_declared() {
    let operations = get_operations(
        "qubit[2] a; qubit b; qreg d[2];\n x a[1]; x b; x d[0]; x a[-1]; x d[-2]; reset b;",
    );

    let qubits: Vec<&str> = operations
        .as_array()
        .unwrap()
        .iter()
        .map(|operation| match operation["name"].as_str().unwrap() {
            "X" => operation["qubit"].as_str().unwrap(),
            _ => operation["qubits"][0].as_str().unwrap(),
        })
        .collect();
    assert_eq!(qubits, ["q1", "q2", "q3", "q1", "q3", "q2"]);
}

#[test]
fn a_hardware_qubit_is_the_element_of_its_number() {
    let operations =
        get_operations("reset $3; x $0; h $12; bit c = measure $12; delay[1us] $0, $3;");

    assert_eq!(
        operations,
        json!([
            {"name": "Reset", "qubits": ["q3"], "label": "0"},
            {"name": "X", "qubit": "q0", "label": "1", "ref_op": "0", "ref_pt": "start"},
            {"name": "H", "qubits": ["q12"], "ref_op": "0", "ref_pt": "start"},
            {"name": "Measure", "qubits": ["q12"], "acq_label": "c",
             "acq_protocol": "ThresholdedIQIntegration", "average_segment_repetitions": false},
            {"name": "IdlePulse", "duration": 1e-6, "ref_op": "0",
             "timing_constraints": [{"ref_schedulable": "1"}]},
        ])
    );
}

#[test]
fn a_gate_on_a_register_is_the_gate_on_each_of_its_qubits() {
    let schedule = convert(
        "qubit[3] q; bit[3] c;\nh q;\nreset q[0:1];\n  x q;\nU(1, 2, 3) q[{2, 0}];\nc = measure q;",
    );

    let operations = &schedule.operations;
    let as_json = |index: usize| serde_json::to_value(&operations[index]).unwrap();
    // What each is placed against is another test's.
    let gates: Vec<Value> = (0..operations.len() - 1)
        .map(|index| {
            let mut gate = as_json(index);
            for key in ["label", "ref_op", "ref_pt", "timing_constraints"] {
                gate.as_object_mut().unwrap().remove(key);
            }
            gate
        })
        .collect();
    let h = |qubit: &str| json!({"name": "H", "qubits": [qubit]});
    let x = |qubit: &str| json!({"name": "X", "qubit": qubit});
    let rz = |theta: f64, qubit: &str| json!({"name": "Rz", "theta": theta.to_degrees(), "qubit": qubit});
    let ry = |qubit: &str| json!({"name": "Rxy", "theta": 1.0_f64.to_degrees(), "phi": 90.0, "qubit": qubit});
    assert_eq!(
        gates,
        [
            h("q0"),
            h("q1"),
            h("q2"),
            json!({"name": "Reset", "qubits": ["q0", "q1"]}),
            x("q0"),
            x("q1"),
            x("q2"),
            // The three rotations U is, on each qubit in the order the qubits are named.
            rz(3.0, "q2"),
            ry("q2"),
            rz(2.0, "q2"),
            rz(3.0, "q0"),
            ry("q0"),
            rz(2.0, "q0"),
        ]
    );

    // A measurement of a register is one unit: all of it starts at the same time.
    let Operation::Schedule(inner) = &operations[13].operation else {
        panic!("{:?}", operations[13]);
    };
    assert_eq!(
        (inner.name.as_str(), inner.repetitions),
        ("line 6, column 1", 1)
    );
    let first = &inner.operations[0];
    assert_eq!(first.label.as_deref(), Some("0"));
    assert_eq!((first.ref_op.as_deref(), first.ref_pt), (None, None));
    for other in &inner.operations[1..] {
        assert_eq!(other.label, None);
        assert_eq!(other.ref_op.as_deref(), Some("0"));
        assert_eq!(other.ref_pt, Some(ReferencePoint::Start));
        assert_eq!((other.ref_pt_new, other.rel_time), (None, 0.0));
    }
    let labels: Vec<(String, String)> = inner
        .operations
        .iter()
        .map(|schedulable| {
            let gate = serde_json::to_value(&schedulable.operation).unwrap();
            (
                gate["qubits"][0].as_str().unwrap().to_owned(),
                gate["acq_label"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    let expected = [("q0", "c[0]"), ("q1", "c[1]"), ("q2", "c[2]")];
    assert_eq!(
        labels,
        expected.map(|(qubit, label)| (qubit.to_owned(), label.to_owned()))
    );
}

#[test]
fn a_range_or_a_set_names_some_qubits_of_a_register() {
    let cases = [
        ("q[1:2]", vec!["q1", "q2"]),
        ("q[:1]", vec!["q0", "q1"]),
        ("q[2:]", vec!["q2", "q3"]),
        ("q[:]", vec!["q0", "q1", "q2", "q3"]),
        ("q[0:2:3]", vec!["q0", "q2"]),
        ("q[3:-2:0]", vec!["q3", "q1"]),
        // The step is in the middle: this is from the first to the last.
        ("q[::-1]", vec!["q0", "q1", "q2", "q3"]),
        ("q[-2:-1]", vec!["q2", "q3"]),
        ("q[{3, 0, -2}]", vec!["q3", "q0", "q2"]),
        ("q[n - 1]", vec!["q3"]),
        ("q", vec!["q0", "q1", "q2", "q3"]),
    ];
    for (operand, expected) in cases {
        let program = format!("const int n = 4; qubit[n] q; reset {operand};");
        assert_eq!(
            get_operations(&program)[0]["qubits"],
            json!(expected),
            "{operand}"
        );
    }
}

#[test]
fn a_measurement_is_kept_under_the_name_of_its_bit() {
    let thresholded = |qubit: &str, label: &str| {
        json!({"name": "Measure", "qubits": [qubit], "acq_label": label,
               "acq_protocol": "ThresholdedIQIntegration", "average_segment_repetitions": false})
    };
    let cases = [
        (
            "qubit q; bit c; c = measure q;",
            json!([thresholded("q0", "c")]),
        ),
        (
            "qubit q; bit c; measure q -> c;",
            json!([thresholded("q0", "c")]),
        ),
        (
            "qubit q; bit c = measure q;",
            json!([thresholded("q0", "c")]),
        ),
        (
            "qubit q; creg c[2]; c[1] = measure q;",
            json!([thresholded("q0", "c[1]")]),
        ),
        (
            "qubit[2] q; bit[4] c; c[-1] = measure q[1];",
            json!([thresholded("q1", "c[3]")]),
        ),
        (
            "qubit[1] q; bit[1] c; c = measure q;",
            json!([thresholded("q0", "c[0]")]),
        ),
        // A measurement no bit keeps is averaged, under the label the device gives it.
        (
            "qubit[2] q; measure q;",
            json!([{"name": "Measure", "qubits": ["q0", "q1"], "average_segment_repetitions": true}]),
        ),
        (
            "measure $1;",
            json!([{"name": "Measure", "qubits": ["q1"], "average_segment_repetitions": true}]),
        ),
    ];
    for (program, expected) in cases {
        assert_eq!(get_operations(program), expected, "{program}");
    }

    let operations = get_operations("qubit[3] q; bit[5] c; c[1:2] = measure q[{2, 0}];");
    let inner = &operations[0]["schedule"]["operations"];
    assert_eq!(inner[0]["qubits"], json!(["q2"]));
    assert_eq!(inner[0]["acq_label"], "c[1]");
    assert_eq!(inner[1]["qubits"], json!(["q0"]));
    assert_eq!(inner[1]["acq_label"], "c[2]");
}

#[test]
fn angles_and_durations_are_expressions_of_constants() {
    let get_theta = |argument: &str| {
        let program = format!(
            "const float half = pi / 2; const int n = 3; const angle a = 1; const uint m = 2;\n\
             qubit q; rz({argument}) q;"
        );
        get_operations(&program)[0]["theta"]
            .as_f64()
            .unwrap()
            .to_radians()
    };
    let cases = [
        ("pi", PI),
        ("π / 2", PI / 2.0),
        ("tau / 8", PI / 4.0),
        ("τ - euler", 2.0 * PI - std::f64::consts::E),
        ("ℇ", std::f64::consts::E),
        ("-pi / 4", -PI / 4.0),
        ("half", PI / 2.0),
        ("half * n", 3.0 * PI / 2.0),
        ("a + m", 3.0),
        ("0.25", 0.25),
        ("1", 1.0),
        ("1e-3", 1e-3),
        // As in C, the division of whole numbers is a whole number.
        ("3 / 2", 1.0),
        ("-7 / 2", -3.0),
        ("3 / 2.0", 1.5),
        ("7 % 4", 3.0),
        ("2 ** 3 / 16.0", 0.5),
        ("2 ** -1", 0.5),
        ("2.0 ** 0.5", 2.0_f64.sqrt()),
        ("(1 + 2) * (3 - 1) / 4.0", 1.5),
        ("sin(pi / 6)", 0.5),
        ("cos(0) + tan(0)", 1.0),
        ("arcsin(1) + arccos(1) + arctan(0)", PI / 2.0),
        ("sqrt(2) * exp(0) + log(1)", 2.0_f64.sqrt()),
        ("floor(1.7) + ceiling(0.2)", 2.0),
        ("mod(7, 4) / 2.0", 1.5),
        ("float(3) / 2", 1.5),
        ("angle(1.5)", 1.5),
        ("int(3) / 2", 1.0),
        ("100ns / 400ns", 0.25),
    ];
    for (argument, expected) in cases {
        let actual = get_theta(argument);

        assert!(
            (actual - expected).abs() < TOLERANCE,
            "{argument}: {actual}"
        );
    }

    let get_duration = |duration: &str| {
        let program = format!("const duration gap = 40ns; qubit q; delay[{duration}] q;");
        get_operations(&program)[0]["duration"].as_f64().unwrap()
    };
    let cases = [
        ("200ns", 200e-9),
        ("200 ns", 200e-9),
        ("1.5us", 1.5e-6),
        ("3µs", 3e-6),
        ("2ms", 2e-3),
        ("0.5s", 0.5),
        ("gap", 40e-9),
        ("2 * gap", 80e-9),
        ("gap * 2.5", 100e-9),
        ("gap / 2", 20e-9),
        ("gap + 60ns - 20ns", 80e-9),
        ("-(20ns - gap)", 20e-9),
    ];
    for (duration, expected) in cases {
        let actual = get_duration(duration);

        assert!((actual - expected).abs() < 1e-18, "{duration}: {actual}");
    }
    // The durations a program is written with are the numbers a schedule is written with.
    assert_eq!(get_duration("200ns"), 200e-9);
    assert_eq!(get_duration("1.5us"), 1.5e-6);
}

#[test]
fn a_constant_of_a_block_hides_one_outside_it_and_ends_with_it() {
    let program = "qubit q; const float a = 1.0;
        { const float a = 2.0; rx(a) q; { rx(a) q; const float a = 3.0; rx(a) q; } rx(a) q; }
        box { const int a = 4; rx(a) q; }
        rx(a) q;";

    let operations = get_operations(program);

    let thetas: Vec<f64> = operations
        .as_array()
        .unwrap()
        .iter()
        .map(|operation| operation["theta"].as_f64().unwrap().to_radians())
        .collect();
    for (theta, expected) in thetas.iter().zip([2.0, 2.0, 3.0, 2.0, 4.0, 1.0]) {
        assert!((theta - expected).abs() < 1e-12, "{thetas:?}");
    }
    assert_eq!(thetas.len(), 6);
}

#[test]
fn a_whole_number_type_takes_what_fits_and_a_cast_drops_the_fraction() {
    let program = "qubit q;
        const int[8] low = -128; const int[8] high = 127; const uint[8] byte = 255;
        const int[64] wide = -9223372036854775807; const uint[63] large = 9223372036854775807;
        const uint[64] larger = 9223372036854775807; const int[32] n = 3;
        const float[32] f = 0.5; const angle[20] t = 0.25;
        qubit[n] r;
        rx(int(2.7)) q; rx(int(-2.7)) q; rx(uint(2.7)) q; rx(int[8](127.9)) q;
        rx(float(int(7.9)) / 2) q; rx(int(7) / 2) q; rx(angle[3](1)) q;
        rx(low + high + byte) q; rx(f + t) q; x r[n - 1];";

    let operations = get_operations(program);

    let operations = operations.as_array().unwrap();
    let thetas: Vec<f64> = operations[..9]
        .iter()
        .map(|operation| operation["theta"].as_f64().unwrap().to_radians())
        .collect();
    let expected = [2.0, -2.0, 2.0, 127.0, 3.5, 3.0, 1.0, 254.0, 0.75];
    for (theta, expected) in thetas.iter().zip(expected) {
        assert!((theta - expected).abs() < 1e-9, "{thetas:?}");
    }
    // The register comes after `q`, so its last qubit is the fourth of the program.
    assert_eq!(operations[9]["qubit"], "q3");
}

#[test]
fn what_changes_nothing_adds_nothing() {
    let operations = get_operations(
        "OPENQASM 3.1;\ninclude \"stdgates.inc\";\ninclude 'qelib1.inc';\npragma anything at all\n\
         qubit[2] q; bit c;\n@note this one\nx q[0];\nbarrier q;\nbarrier q[0], q[1];\nnop q[1];\n\
         gphase(pi);\ndelay[0ns] q;\n{ y q[0]; }\nbox { z q[0]; }\nend;\nx q[1];\nint i = 1;",
    );

    let names: Vec<&str> = operations
        .as_array()
        .unwrap()
        .iter()
        .map(|operation| operation["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["X", "Y", "Z"]);
    assert_eq!(get_operations("OPENQASM 3;"), json!([]));
    assert_eq!(get_operations(""), json!([]));
}

#[test]
fn a_delay_is_an_idle_pulse() {
    let schedule = convert("qubit[2] q; delay[100ns] q[0]; delay[2us]; delay[1ms] q;");

    let durations: Vec<f64> = schedule
        .operations
        .iter()
        .map(|schedulable| match &schedulable.operation {
            Operation::Pulse(PulseOperation::IdlePulse { duration }) => *duration,
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(durations, [100e-9, 2e-6, 1e-3]);
}

#[test]
fn a_program_that_makes_no_sense_is_invalid_input_with_its_place() {
    let cases = [
        (
            "qubit q;\n  foo q;",
            "line 2, column 3: there is no gate named 'foo'",
        ),
        ("x q;", "line 1, column 3: 'q' is not a declared qubit"),
        (
            "bit c; x c;",
            "line 1, column 10: 'c' is a bit, not a qubit",
        ),
        (
            "qubit q; q = measure q;",
            "line 1, column 10: 'q' is a qubit, not a bit",
        ),
        (
            "qubit q; c = measure q;",
            "line 1, column 10: 'c' is not a declared bit",
        ),
        (
            "qubit q; qubit q;",
            "line 1, column 16: 'q' is declared twice",
        ),
        (
            "qubit q; bit q;",
            "line 1, column 14: 'q' is declared twice",
        ),
        (
            "const int q = 1; qubit q;",
            "line 1, column 24: 'q' is declared twice",
        ),
        (
            "bit c; const float c = 1.0;",
            "line 1, column 20: 'c' is declared twice",
        ),
        (
            "qubit q; x $0;",
            "line 1, column 12: a program has declared qubits or hardware qubits, not both",
        ),
        (
            "x $0; qubit q;",
            "line 1, column 13: a program has declared qubits or hardware qubits, not both",
        ),
        (
            "qubit q; x q[0];",
            "line 1, column 12: 'q' is not a register and takes no index",
        ),
        (
            "qubit q; bit c; c[0] = measure q;",
            "line 1, column 17: 'c' is not a register and takes no index",
        ),
        (
            "qubit[2] q; x q[2];",
            "line 1, column 17: 'q' has 2 members; there is no 2",
        ),
        (
            "qubit[2] q; x q[-3];",
            "line 1, column 17: 'q' has 2 members; there is no -3",
        ),
        (
            "qubit[2] q; x q[0:5];",
            "line 1, column 19: 'q' has 2 members; there is no 5",
        ),
        (
            "qubit[4] q; reset q[2:1];",
            "line 1, column 19: the range names no member of 'q'",
        ),
        (
            "qubit[2] q; x q[0:0:1];",
            "line 1, column 17: the step of a range is not zero",
        ),
        (
            "qubit[2] q; x q[{0, 0}];",
            "line 1, column 15: 'q[0]' is named twice",
        ),
        (
            "qubit[2] q; x q[{1, -1}];",
            "line 1, column 15: 'q[1]' is named twice",
        ),
        (
            "qubit[2] q; x q[0.5];",
            "line 1, column 17: expected a whole number",
        ),
        (
            "qubit[2] q; x q[0][1];",
            "line 1, column 15: a register takes one index",
        ),
        (
            "qubit[0] q;",
            "line 1, column 6: a size is between 1 and 65536, not 0",
        ),
        (
            "qubit[-1] q;",
            "line 1, column 6: a size is between 1 and 65536, not -1",
        ),
        (
            "bit[70000] c;",
            "line 1, column 4: a size is between 1 and 65536, not 70000",
        ),
        ("qubit[1.5] q;", "line 1, column 6: expected a whole number"),
        (
            "qubit q; rx q;",
            "line 1, column 10: 'rx' takes 1 angles, not 0",
        ),
        (
            "qubit q; x(1) q;",
            "line 1, column 10: 'x' takes 0 angles, not 1",
        ),
        (
            "qubit q; U(1, 2) q;",
            "line 1, column 10: 'U' takes 3 angles, not 2",
        ),
        (
            "qubit[2] q; x q[0], q[1];",
            "line 1, column 13: 'x' is on one qubit, or on each qubit of one register, not on 2 operands",
        ),
        (
            "qubit q; rx(theta) q;",
            "line 1, column 13: 'theta' is not a constant",
        ),
        (
            "qubit q; rx(100ns) q;",
            "line 1, column 13: expected an angle, found a duration",
        ),
        (
            "qubit q; rx(1 / 0) q;",
            "line 1, column 13: division by zero",
        ),
        (
            "qubit q; rx(1.0 / 0) q;",
            "line 1, column 13: division by zero",
        ),
        (
            "qubit q; rx(1.0 / 0.0) q;",
            "line 1, column 13: the value is not a finite number",
        ),
        (
            "qubit q; rx(sqrt(-1)) q;",
            "line 1, column 13: the value is not a finite number",
        ),
        (
            "qubit q; rx(1.5 % 2) q;",
            "line 1, column 13: '%' takes whole numbers",
        ),
        (
            "qubit q; rx(9223372036854775807 + 1) q;",
            "line 1, column 13: the number is too large",
        ),
        (
            "qubit q; rx(2 ** 64) q;",
            "line 1, column 13: the number is too large",
        ),
        (
            "qubit q; rx(18446744073709551615) q;",
            "line 1, column 13: 18446744073709551615 is too large a whole number",
        ),
        (
            "qubit q; rx(sin(1, 2)) q;",
            "line 1, column 13: 'sin' takes one number",
        ),
        (
            "qubit q; rx(sin(1ns)) q;",
            "line 1, column 13: 'sin' takes a number, not a duration",
        ),
        (
            "qubit q; rx(mod(2)) q;",
            "line 1, column 13: 'mod' takes two whole numbers",
        ),
        (
            "qubit q; delay[1] q;",
            "line 1, column 15: expected a duration, such as 100ns",
        ),
        (
            "qubit q; delay[-10ns] q;",
            "line 1, column 15: a duration cannot be negative",
        ),
        (
            "qubit q; delay[10ns * 10ns] q;",
            "line 1, column 15: a duration is not multiplied by a duration",
        ),
        (
            "qubit q; delay[10ns + 1] q;",
            "line 1, column 15: a duration and a number are not combined this way",
        ),
        (
            "qubit q; delay[2 / 10ns] q;",
            "line 1, column 15: a duration and a number are not combined this way",
        ),
        (
            "qubit q; delay[10ns / 0] q;",
            "line 1, column 15: division by zero",
        ),
        (
            "qubit q; delay[10ns] r;",
            "line 1, column 22: 'r' is not a declared qubit",
        ),
        (
            "qubit q; barrier r;",
            "line 1, column 18: 'r' is not a declared qubit",
        ),
        (
            "qubit[2] q; bit c; c = measure q;",
            "line 1, column 20: 2 qubits are measured into 1 bit",
        ),
        (
            "qubit q; bit[2] c; c = measure q;",
            "line 1, column 20: 1 qubit is measured into 2 bits",
        ),
        (
            "qubit q; rz(1e308) q;",
            "line 1, column 13: the angle is too large",
        ),
        (
            "qubit q; U(0, 4e306, 0) q;",
            "line 1, column 15: the angle is too large",
        ),
        (
            "qubit q; rx(mod(7.5, 2)) q;",
            "line 1, column 13: 'mod' takes two whole numbers",
        ),
        (
            "qubit q;\nx;",
            "line 2, column 1: the gate 'x' is on no qubit",
        ),
        (
            "qubit q; rx(pi);",
            "line 1, column 10: the gate 'rx' is on no qubit",
        ),
        (
            "const uint u = -1;",
            "line 1, column 12: the value of the constant 'u' is -1, and a uint is not negative",
        ),
        (
            "const int[8] i = 300;",
            "line 1, column 14: the value of the constant 'i' is 300, which does not fit in int[8]",
        ),
        (
            "const int[8] i = -129;",
            "line 1, column 14: the value of the constant 'i' is -129, which does not fit in int[8]",
        ),
        (
            "const uint[4] u = 16;",
            "line 1, column 15: the value of the constant 'u' is 16, which does not fit in uint[4]",
        ),
        (
            "const int[65] i = 0;",
            "line 1, column 10: a whole number has 1 to 64 bits",
        ),
        (
            "const int i = 2ns;",
            "line 1, column 11: the value of the constant 'i' is a duration, not a whole number",
        ),
        (
            "qubit q; rx(float(2ns)) q;",
            "line 1, column 13: the value that is cast is a duration, not a number",
        ),
        (
            "qubit q; rx(int(1e30)) q;",
            "line 1, column 13: the value that is cast is too large for a whole number",
        ),
        (
            "qubit q; rx(uint(-2.5)) q;",
            "line 1, column 13: the value that is cast is -2, and a uint is not negative",
        ),
        (
            "qubit q; rx(uint[2](7)) q;",
            "line 1, column 13: the value that is cast is 7, which does not fit in uint[2]",
        ),
        (
            "qubit q; { const int j = 3; } rz(j) q;",
            "line 1, column 34: 'j' is not a constant",
        ),
        (
            "qubit q; { const int j = 3; const float j = 1.0; }",
            "line 1, column 41: 'j' is declared twice",
        ),
        (
            "qubit q; { qubit r; }",
            "line 1, column 12: qubits are declared outside every block",
        ),
        (
            "const int n = 1.5;",
            "line 1, column 11: the value of the constant 'n' is not a whole number",
        ),
        (
            "const duration d = 2;",
            "line 1, column 16: the value of the constant 'd' is not a duration",
        ),
        (
            "const float f = 2ns;",
            "line 1, column 13: the value of the constant 'f' is a duration, not a number",
        ),
        (
            "x $99999999999;",
            "line 1, column 3: '$99999999999' is not a hardware qubit; one is written $0, $1, ...",
        ),
    ];
    let mut differences = Vec::new();
    for (program, expected) in cases {
        let actual = match parse(program) {
            Ok(tree) => convert_to_schedule(&tree).expect_err(program),
            Err(error) => error,
        };
        if (actual.kind, actual.message.as_str()) != (ErrorKind::InvalidInput, expected) {
            differences.push(format!(
                "{program}\n  expected {expected}\n  actual   {actual}"
            ));
        }
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

#[test]
fn what_is_not_converted_yet_is_unsupported_with_its_place() {
    let cases = [
        (
            "include \"mygates.inc\";",
            "line 1, column 1: 'mygates.inc' is not read; only \"stdgates.inc\" is known",
        ),
        (
            "qubit[2] q;\npow(0.5) @ swap q[0], q[1];",
            "line 2, column 1: 'swap' to a power that is not a whole number is not converted yet: \
             it is not a gate on one qubit",
        ),
        (
            "qubit q; pow(1000000) @ x q;",
            "line 1, column 10: the statement is more than 100000 gates",
        ),
        (
            "gate mine a { for int i in [0:2] x a; }",
            "line 1, column 15: 'for' in a gate definition is not converted yet",
        ),
        (
            "gate mine a { x[20ns] a; }",
            "line 1, column 16: a gate that is given a duration is not converted yet",
        ),
        (
            "qubit q; x[20ns] q;",
            "line 1, column 11: a gate that is given a duration is not converted yet",
        ),
        (
            "int i = 1;",
            "line 1, column 1: a variable that is not a bit is not converted yet",
        ),
        (
            "bit c = 1;",
            "line 1, column 9: a bit that is given a value is not converted yet",
        ),
        (
            "qubit q; bit c; c = measure q; if (c) x q;",
            "line 1, column 32: 'if' is not converted yet",
        ),
        (
            "qubit q; for int i in [0:2] x q;",
            "line 1, column 10: 'for' is not converted yet",
        ),
        (
            "qubit q; while (true) x q;",
            "line 1, column 10: 'while' is not converted yet",
        ),
        (
            "bit c; c = 1;",
            "line 1, column 8: an assignment is not converted yet",
        ),
        (
            "qubit[2] q; let a = q[0:1];",
            "line 1, column 13: 'let' is not converted yet",
        ),
        (
            "input float theta;",
            "line 1, column 1: 'input' and 'output' is not converted yet",
        ),
        (
            "def f() { }",
            "line 1, column 1: a subroutine is not converted yet",
        ),
        (
            "extern f(int) -> int;",
            "line 1, column 1: 'extern' is not converted yet",
        ),
        (
            "defcalgrammar \"openpulse\";",
            "line 1, column 1: 'defcalgrammar' is not converted yet",
        ),
        ("cal { }", "line 1, column 1: 'cal' is not converted yet"),
        (
            "defcal x $0 { }",
            "line 1, column 1: 'defcal' is not converted yet",
        ),
        (
            "qubit q; box[100ns] { x q; }",
            "line 1, column 10: a 'box' with a duration is not converted yet",
        ),
        (
            "qubit q; delay[10dt] q;",
            "line 1, column 15: the unit 'dt' has no length here; write ns, us, ms or s",
        ),
        (
            "qubit q; rx(1 < 2) q;",
            "line 1, column 13: only +, -, *, /, % and ** are evaluated",
        ),
        (
            "qubit q; rx(!true) q;",
            "line 1, column 13: only numbers, durations, constants and arithmetic are evaluated",
        ),
        (
            "qubit q; rx(popcount(3)) q;",
            "line 1, column 13: the function 'popcount' is not evaluated",
        ),
        (
            "qubit q; rx(bool(1)) q;",
            "line 1, column 13: only a cast to float, angle, int or uint is evaluated",
        ),
        (
            "qubit q; { bit c; }",
            "line 1, column 12: a bit that is declared in a block is not converted yet",
        ),
        (
            "qubit q; { const int q = 1; }",
            "line 1, column 22: 'q' hides a qubit or a bit, which is not converted yet",
        ),
        (
            "const bool b = true;",
            "line 1, column 16: only numbers, durations, constants and arithmetic are evaluated",
        ),
        (
            "const complex z = 1.0;",
            "line 1, column 7: the constant 'z' is not a float, an angle, an int, a uint or a duration",
        ),
    ];
    let mut differences = Vec::new();
    for (program, expected) in cases {
        let (kind, message) = get_refusal(program);
        if (kind, message.as_str()) != (ErrorKind::Unsupported, expected) {
            differences.push(format!(
                "{program}\n  expected {expected}\n  actual   {message}"
            ));
        }
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

#[test]
fn a_long_program_converts() {
    let mut program = String::from("qubit q; bit c;\n");
    for _ in 0..20_000 {
        program.push_str("U(0.1, 0.2, 0.3) q;\n");
    }
    program.push_str("c = measure q;\n");

    let schedule = convert(&program);

    assert_eq!(schedule.operations.len(), 60_001);
}

/// The start of each operation of a program, in nanoseconds, on a device whose `q0` takes
/// 40 ns for a rotation and whose `q1` takes 20 ns, with a CZ of 40 ns between them.
fn get_starts(program: &str) -> Vec<(i64, String)> {
    let device = rfqontrol_schedule::QuantumDevice::from_json(include_str!(
        "../../../tests/reference/devices/two_qubits.json"
    ))
    .unwrap();
    let timed = rfqontrol_schedule::compile_to_device(&convert(program), &device)
        .unwrap_or_else(|error| panic!("{program}: {error}"));
    timed
        .operations
        .iter()
        .filter_map(|timed| {
            let operation = serde_json::to_value(&timed.operation).unwrap();
            let name = operation["name"].as_str().unwrap();
            let place = operation["port"].as_str().unwrap_or_default();
            (name != "ShiftClockPhase" && name != "ResetClockPhase")
                .then(|| ((timed.time * 1e9).round() as i64, format!("{name} {place}")))
        })
        .collect()
}

#[test]
fn statements_on_different_qubits_are_done_at_the_same_time() {
    let operations = get_operations("qubit[2] q;\nx q[0]; x q[0]; x q[1]; y q[1]; z q[0];");

    assert_eq!(
        operations,
        json!([
            {"name": "X", "qubit": "q0", "label": "0"},
            {"name": "X", "qubit": "q0", "label": "1"},
            {"name": "X", "qubit": "q1", "ref_op": "0", "ref_pt": "start"},
            {"name": "Y", "qubit": "q1"},
            {"name": "Z", "qubit": "q0", "ref_op": "1"},
        ])
    );
    assert_eq!(
        get_starts("qubit[2] q;\nx q[0]; x q[0]; x q[1]; y q[1]; x q[0];"),
        [
            (0, "DRAGPulse q0:mw".to_owned()),
            (0, "DRAGPulse q1:mw".to_owned()),
            (20, "DRAGPulse q1:mw".to_owned()),
            (40, "DRAGPulse q0:mw".to_owned()),
            (80, "DRAGPulse q0:mw".to_owned()),
        ]
    );
}

#[test]
fn a_gate_on_two_qubits_waits_for_both() {
    let program = "qubit[2] q;\nx q[0]; x q[1]; cz q[0], q[1]; x q[1]; cx q[1], q[0];";

    assert_eq!(
        get_operations(program),
        json!([
            {"name": "X", "qubit": "q0", "label": "0"},
            {"name": "X", "qubit": "q1", "label": "1", "ref_op": "0", "ref_pt": "start"},
            {"name": "CZ", "qC": "q0", "qT": "q1", "ref_op": "0",
             "timing_constraints": [{"ref_schedulable": "1"}]},
            {"name": "X", "qubit": "q1"},
            {"name": "CNOT", "qC": "q1", "qT": "q0"},
        ])
    );
    assert_eq!(
        get_starts(program),
        [
            (0, "DRAGPulse q0:mw".to_owned()),
            (0, "DRAGPulse q1:mw".to_owned()),
            (40, "SquarePulse q0:fl".to_owned()),
            (80, "DRAGPulse q1:mw".to_owned()),
            // The CNOT: a Hadamard on q0, the flux pulse, a Hadamard on q0.
            (100, "DRAGPulse q0:mw".to_owned()),
            (140, "SquarePulse q0:fl".to_owned()),
            (180, "DRAGPulse q0:mw".to_owned()),
        ]
    );
}

#[test]
fn a_gate_on_two_registers_is_on_each_pair_in_turn() {
    let pairs = |program: &str| -> Vec<(String, String, String)> {
        get_operations(program)
            .as_array()
            .unwrap()
            .iter()
            .map(|operation| {
                let get = |key: &str| operation[key].as_str().unwrap().to_owned();
                (get("name"), get("qC"), get("qT"))
            })
            .collect()
    };
    let pair = |name: &str, control: &str, target: &str| {
        (name.to_owned(), control.to_owned(), target.to_owned())
    };

    assert_eq!(
        pairs("qubit[2] a; qubit[2] b; cz a, b;"),
        [pair("CZ", "q0", "q2"), pair("CZ", "q1", "q3")]
    );
    assert_eq!(
        pairs("qubit a; qubit[3] b; CX a, b[1:2];"),
        [pair("CNOT", "q0", "q2"), pair("CNOT", "q0", "q3")]
    );
    assert_eq!(pairs("cx $2, $7;"), [pair("CNOT", "q2", "q7")]);
    // Pairs that share no qubit are done at the same time.
    assert_eq!(
        get_operations("qubit[2] a; qubit[2] b; cz a, b;")[1],
        json!({"name": "CZ", "qC": "q1", "qT": "q3", "ref_op": "0", "ref_pt": "start"})
    );
}

#[test]
fn a_gate_on_two_qubits_that_makes_no_sense_is_invalid_input() {
    let cases = [
        (
            "qubit[2] q;\ncz q[0];",
            "line 2, column 1: 'cz' is on a control and a target qubit, not on 1 operand",
        ),
        (
            "qubit[3] q;\n cx q[0], q[1], q[2];",
            "line 2, column 2: 'cx' is on a control and a target qubit, not on 3 operands",
        ),
        (
            "qubit[2] q;\ncz(pi) q[0], q[1];",
            "line 2, column 1: 'cz' takes 0 angles, not 1",
        ),
        (
            "qubit[2] q;\ncz q[0], q[0];",
            "line 2, column 1: 'cz' is on one qubit twice",
        ),
        (
            "qubit[2] q;\ncx q, q;",
            "line 2, column 1: 'cx' is on one qubit twice",
        ),
        (
            "qubit[2] a; qubit[3] b;\ncz a, b;",
            "line 2, column 1: 'cz' is on registers of 2 and 3 qubits; they have as many, or \
             one is one qubit",
        ),
        (
            "qubit[2] q;\ncz q[0], r;",
            "line 2, column 10: 'r' is not a declared qubit",
        ),
    ];
    for (program, message) in cases {
        assert_eq!(
            get_refusal(program),
            (ErrorKind::InvalidInput, message.to_owned()),
            "{program}"
        );
    }
}

#[test]
fn a_barrier_makes_qubits_wait_for_each_other() {
    // Without the barrier, q1's gate starts with q0's first.
    assert_eq!(
        get_starts("qubit[2] q;\nx q[0]; x q[0]; barrier q; x q[1];"),
        [
            (0, "DRAGPulse q0:mw".to_owned()),
            (40, "DRAGPulse q0:mw".to_owned()),
            (80, "DRAGPulse q1:mw".to_owned()),
        ]
    );
    // A barrier that names no qubits is on all of them, those not used yet too.
    assert_eq!(
        get_starts("qubit[2] q;\nx q[0]; barrier; x q[1]; x q[0];"),
        [
            (0, "DRAGPulse q0:mw".to_owned()),
            (40, "DRAGPulse q1:mw".to_owned()),
            (40, "DRAGPulse q0:mw".to_owned()),
        ]
    );
    // A barrier on other qubits holds nothing back.
    assert_eq!(
        get_starts("qubit[3] q;\nx q[0]; barrier q[0], q[2]; x q[1];"),
        [
            (0, "DRAGPulse q0:mw".to_owned()),
            (0, "DRAGPulse q1:mw".to_owned()),
        ]
    );
    assert_eq!(
        get_operations("qubit[2] q;\nbarrier q; x q[0]; barrier; nop q[1];"),
        json!([{"name": "X", "qubit": "q0"}])
    );
}

#[test]
fn a_delay_holds_the_qubits_it_names() {
    assert_eq!(
        get_starts("qubit[2] q;\ndelay[100ns] q[0]; x q[0]; x q[1];"),
        [
            (0, "IdlePulse ".to_owned()),
            (0, "DRAGPulse q1:mw".to_owned()),
            (100, "DRAGPulse q0:mw".to_owned()),
        ]
    );
    assert_eq!(
        get_starts("qubit[2] q;\nx q[0]; delay[100ns] q; x q[1];"),
        [
            (0, "DRAGPulse q0:mw".to_owned()),
            (40, "IdlePulse ".to_owned()),
            (140, "DRAGPulse q1:mw".to_owned()),
        ]
    );
    // A delay that names no qubits is on all of them.
    assert_eq!(
        get_starts("qubit[2] q;\nx q[0]; delay[100ns]; x q[1]; x q[0];"),
        [
            (0, "DRAGPulse q0:mw".to_owned()),
            (40, "IdlePulse ".to_owned()),
            (140, "DRAGPulse q1:mw".to_owned()),
            (140, "DRAGPulse q0:mw".to_owned()),
        ]
    );
}

#[test]
fn measurements_into_one_bit_are_done_in_the_order_they_are_written() {
    let program = "qubit[2] q; bit c;\nx q[0]; c = measure q[0]; c = measure q[1];";

    let starts = get_starts(program);

    // q1 is free from the start, and still its measurement waits for the bit: the readout
    // of q0 takes 2 µs from 40 ns.
    assert_eq!(starts[1], (40, "SquarePulse q0:res".to_owned()));
    let second = starts
        .iter()
        .find(|(_, name)| name == "SquarePulse q1:res")
        .unwrap();
    assert!(second.0 >= 2040, "{starts:?}");
    // Into different bits, both start as soon as their qubits are free.
    let apart =
        get_starts("qubit[2] q; bit[2] c;\nx q[0]; c[0] = measure q[0]; c[1] = measure q[1];");
    assert!(
        apart.contains(&(0, "SquarePulse q1:res".to_owned())),
        "{apart:?}"
    );
}

#[test]
fn a_gate_on_a_register_does_not_make_its_qubits_wait_for_each_other() {
    assert_eq!(
        get_starts("qubit[2] q;\nx q[0]; x q; x q[1];"),
        // An X is 40 ns on q0 and 20 ns on q1.
        [
            (0, "DRAGPulse q0:mw".to_owned()),
            (0, "DRAGPulse q1:mw".to_owned()),
            (20, "DRAGPulse q1:mw".to_owned()),
            (40, "DRAGPulse q0:mw".to_owned()),
        ]
    );
    // The pairs of a gate on two registers do not wait for each other either: the second
    // starts with the schedule, not after the X that the first waits for.
    let operations = get_operations("qubit[4] q;\nx q[0];\ncz q[{0, 2}], q[{1, 3}];");
    assert_eq!(
        operations[2],
        json!({"name": "CZ", "qC": "q2", "qT": "q3", "ref_op": "0", "ref_pt": "start"})
    );
}

#[test]
fn a_reset_or_a_measurement_of_a_register_holds_all_its_qubits() {
    let starts = get_starts("qubit[2] q;\nx q[0]; reset q; x q[1];");
    let last = starts.last().unwrap();
    assert_eq!(last.1, "DRAGPulse q1:mw");
    assert!(last.0 > 20, "{starts:?}");
}

#[test]
fn a_long_program_on_two_qubits_converts() {
    let mut program = String::from("qubit[2] q; bit[2] c;\n");
    for _ in 0..10_000 {
        program.push_str("x q[0]; x q[1]; cz q[0], q[1]; c[0] = measure q[0];\n");
    }

    let schedule = convert(&program);

    assert_eq!(schedule.operations.len(), 40_000);
    let most = schedule
        .operations
        .iter()
        .map(|operation| operation.timing_constraints.len())
        .max();
    assert_eq!(most, Some(1));
}
