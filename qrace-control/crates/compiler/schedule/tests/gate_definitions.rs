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

//! Gate definitions, gate modifiers and the gates on several qubits of `stdgates.inc`: each
//! program is run on every state of its qubits and compared with what it should do.

use std::f64::consts::{FRAC_1_SQRT_2, PI};

use num_complex::Complex64;
use qrace_control_error::{Error, ErrorKind};
use qrace_control_qasm::parse;
use qrace_control_schedule::{Schedule, convert_to_schedule};
use serde_json::Value;

type Matrix = [[Complex64; 2]; 2];
/// A unitary on some qubits, by columns: what each state of the qubits becomes. Qubit `n` is
/// bit `n` of the number of a state.
type Unitary = Vec<Vec<Complex64>>;
/// A gate on one qubit that is done if its control qubits are 1: the controls, the qubit and
/// the matrix.
type Gate = (&'static [usize], usize, Matrix);

const TOLERANCE: f64 = 1e-9;
const ZERO: Complex64 = Complex64::new(0.0, 0.0);
const ONE: Complex64 = Complex64::new(1.0, 0.0);
const I: Complex64 = Complex64::new(0.0, 1.0);
const IDENTITY: Matrix = [[ONE, ZERO], [ZERO, ONE]];
const X: Matrix = [[ZERO, ONE], [ONE, ZERO]];
const Y: Matrix = [[ZERO, Complex64::new(0.0, -1.0)], [I, ZERO]];
const Z: Matrix = [[ONE, ZERO], [ZERO, Complex64::new(-1.0, 0.0)]];
const H: Matrix = [
    [
        Complex64::new(FRAC_1_SQRT_2, 0.0),
        Complex64::new(FRAC_1_SQRT_2, 0.0),
    ],
    [
        Complex64::new(FRAC_1_SQRT_2, 0.0),
        Complex64::new(-FRAC_1_SQRT_2, 0.0),
    ],
];
const SX: Matrix = [
    [Complex64::new(0.5, 0.5), Complex64::new(0.5, -0.5)],
    [Complex64::new(0.5, -0.5), Complex64::new(0.5, 0.5)],
];

fn convert(program: &str) -> Schedule {
    let tree = parse(program).unwrap_or_else(|error| panic!("{program}: {error}"));
    convert_to_schedule(&tree).unwrap_or_else(|error| panic!("{program}: {error}"))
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

fn get_phase(angle: f64) -> Complex64 {
    Complex64::from_polar(1.0, angle)
}

fn scale(matrix: Matrix, angle: f64) -> Matrix {
    matrix.map(|row| row.map(|entry| entry * get_phase(angle)))
}

/// `diag(1, e^(i lambda))`
fn get_p(lambda: f64) -> Matrix {
    [[ONE, ZERO], [ZERO, get_phase(lambda)]]
}

/// The `U` of OpenQASM 2: the one of OpenQASM 3 without its phase of half `theta`.
fn get_old_u(theta: f64, phi: f64, lambda: f64) -> Matrix {
    let (sin, cos) = (theta / 2.0).sin_cos();
    [
        [cos.into(), -get_phase(lambda) * sin],
        [get_phase(phi) * sin, get_phase(phi + lambda) * cos],
    ]
}

fn get_rx(theta: f64) -> Matrix {
    let (sin, cos) = (theta / 2.0).sin_cos();
    [[cos.into(), -I * sin], [-I * sin, cos.into()]]
}

fn get_ry(theta: f64) -> Matrix {
    let (sin, cos) = (theta / 2.0).sin_cos();
    [[cos.into(), (-sin).into()], [sin.into(), cos.into()]]
}

fn get_rz(theta: f64) -> Matrix {
    [
        [get_phase(-theta / 2.0), ZERO],
        [ZERO, get_phase(theta / 2.0)],
    ]
}

/// A rotation by `theta` about the axis in the equator at the angle `phi` from x, in degrees:
/// what the schedule's `Rxy` is.
fn get_rxy(theta: f64, phi: f64) -> Matrix {
    let (sin, cos) = (theta.to_radians() / 2.0).sin_cos();
    let phi = phi.to_radians();
    [
        [cos.into(), -I * get_phase(-phi) * sin],
        [-I * get_phase(phi) * sin, cos.into()],
    ]
}

fn get_identity(qubit_count: usize) -> Unitary {
    let size = 1 << qubit_count;
    let get_column = |state: usize| {
        let mut column = vec![ZERO; size];
        column[state] = ONE;
        column
    };
    (0..size).map(get_column).collect()
}

/// Does a gate on one qubit to every state, if all the control qubits are 1.
fn apply(unitary: &mut Unitary, controls: &[usize], target: usize, gate: &Matrix) {
    let bit = 1 << target;
    for column in unitary.iter_mut() {
        for low in 0..column.len() {
            let is_on = controls.iter().all(|control| low >> control & 1 == 1);
            if low & bit != 0 || !is_on {
                continue;
            }
            let (zero, one) = (column[low], column[low | bit]);
            column[low] = gate[0][0] * zero + gate[0][1] * one;
            column[low | bit] = gate[1][0] * zero + gate[1][1] * one;
        }
    }
}

/// What gates do, one after the other.
fn get_unitary(qubit_count: usize, gates: &[Gate]) -> Unitary {
    let mut unitary = get_identity(qubit_count);
    for (controls, target, gate) in gates {
        apply(&mut unitary, controls, *target, gate);
    }
    unitary
}

/// The number of the element `q<n>`.
fn get_qubit(name: &Value) -> usize {
    let name = name.as_str().expect("a qubit");
    name[1..].parse().expect("a number")
}

/// What the gates of a schedule do, in the order they are in it: those on the same qubit are
/// in the order they are done.
fn run(schedule: &Schedule, qubit_count: usize) -> Unitary {
    let operations = serde_json::to_value(schedule).expect("JSON")["operations"].take();
    let mut unitary = get_identity(qubit_count);
    for operation in operations.as_array().expect("operations") {
        let name = operation["name"].as_str().expect("a name");
        let angle = |key: &str| operation[key].as_f64().expect("an angle");
        if name == "CZ" || name == "CNOT" {
            let (control, target) = (get_qubit(&operation["qC"]), get_qubit(&operation["qT"]));
            let gate = if name == "CZ" { Z } else { X };
            apply(&mut unitary, &[control], target, &gate);
            continue;
        }
        if name == "H" {
            for qubit in operation["qubits"].as_array().expect("qubits") {
                apply(&mut unitary, &[], get_qubit(qubit), &H);
            }
            continue;
        }
        let gate = match name {
            "Rxy" => get_rxy(angle("theta"), angle("phi")),
            "Rz" => get_rz(angle("theta").to_radians()),
            "X" => X,
            "Y" => Y,
            "Z" => Z,
            "X90" => get_rxy(90.0, 0.0),
            "S" => get_p(PI / 2.0),
            "SDagger" => get_p(-PI / 2.0),
            "T" => get_p(PI / 4.0),
            "TDagger" => get_p(-PI / 4.0),
            other => panic!("a gate this test does not know: {other}"),
        };
        apply(&mut unitary, &[], get_qubit(&operation["qubit"]), &gate);
    }
    unitary
}

/// Whether two unitaries do the same but for a phase that all states get.
fn is_same(actual: &Unitary, expected: &Unitary) -> bool {
    let entries = || actual.iter().flatten().zip(expected.iter().flatten());
    let Some((ours, theirs)) = entries().max_by(|a, b| a.1.norm().total_cmp(&b.1.norm())) else {
        return false;
    };
    let phase = ours / theirs;
    (phase.norm() - 1.0).abs() < TOLERANCE
        && entries().all(|(ours, theirs)| (ours - theirs * phase).norm() < TOLERANCE)
}

fn assert_does(program: &str, qubit_count: usize, gates: &[Gate]) {
    let schedule = convert(program);

    let actual = run(&schedule, qubit_count);

    assert!(
        is_same(&actual, &get_unitary(qubit_count, gates)),
        "{program} is {}",
        serde_json::to_string(&schedule).expect("JSON")
    );
}

/// The gates on one qubit, each as a program writes it and as `stdgates.inc` defines it,
/// with its phase.
fn get_one_qubit_gates() -> Vec<(&'static str, Matrix)> {
    vec![
        ("x", X),
        ("y", Y),
        ("z", Z),
        ("h", H),
        ("s", get_p(PI / 2.0)),
        ("sdg", get_p(-PI / 2.0)),
        ("t", get_p(PI / 4.0)),
        ("tdg", get_p(-PI / 4.0)),
        ("sx", SX),
        ("id", IDENTITY),
        ("rx(0.7)", get_rx(0.7)),
        ("ry(-2.1)", get_ry(-2.1)),
        ("rz(3.3)", get_rz(3.3)),
        ("p(0.7)", get_p(0.7)),
        ("phase(-0.4)", get_p(-0.4)),
        ("u1(1.9)", get_p(1.9)),
        (
            "sxdg",
            [
                [SX[0][0].conj(), SX[1][0].conj()],
                [SX[0][1].conj(), SX[1][1].conj()],
            ],
        ),
        ("u0(0.4)", IDENTITY),
        ("u(0.3, 0.5, 0.7)", scale(get_old_u(0.3, 0.5, 0.7), -0.6)),
        ("u2(0.3, 0.5)", scale(get_old_u(PI / 2.0, 0.3, 0.5), -0.4)),
        ("u3(0.3, 0.5, 0.7)", scale(get_old_u(0.3, 0.5, 0.7), -0.6)),
        ("U(0.3, 0.5, 0.7)", scale(get_old_u(0.3, 0.5, 0.7), 0.15)),
        ("U(pi, 0, pi)", scale(X, PI / 2.0)),
    ]
}

#[test]
fn the_gates_on_several_qubits_of_the_standard_library_are_what_it_defines() {
    let cu = scale(get_old_u(0.3, 0.5, 0.7), 0.9);
    let cases: Vec<(&str, Vec<Gate>)> = vec![
        ("cx q[0], q[1];", vec![(&[0], 1, X)]),
        ("CX q[0], q[1];", vec![(&[0], 1, X)]),
        ("cx q[2], q[0];", vec![(&[2], 0, X)]),
        ("cy q[0], q[1];", vec![(&[0], 1, Y)]),
        ("cz q[0], q[1];", vec![(&[0], 1, Z)]),
        ("ch q[0], q[1];", vec![(&[0], 1, H)]),
        ("cp(0.7) q[0], q[1];", vec![(&[0], 1, get_p(0.7))]),
        ("cphase(0.7) q[1], q[0];", vec![(&[1], 0, get_p(0.7))]),
        ("crx(0.7) q[0], q[1];", vec![(&[0], 1, get_rx(0.7))]),
        ("cry(0.7) q[0], q[1];", vec![(&[0], 1, get_ry(0.7))]),
        ("crz(0.7) q[0], q[1];", vec![(&[0], 1, get_rz(0.7))]),
        ("cu(0.3, 0.5, 0.7, 0.9) q[0], q[1];", vec![(&[0], 1, cu)]),
        (
            "swap q[0], q[2];",
            vec![(&[0], 2, X), (&[2], 0, X), (&[0], 2, X)],
        ),
        ("ccx q[0], q[1], q[2];", vec![(&[0, 1], 2, X)]),
        ("ccx q[2], q[0], q[1];", vec![(&[2, 0], 1, X)]),
        (
            "cswap q[0], q[1], q[2];",
            vec![(&[0, 1], 2, X), (&[0, 2], 1, X), (&[0, 1], 2, X)],
        ),
    ];
    for (statement, gates) in cases {
        assert_does(&format!("qubit[3] q;\n{statement}"), 3, &gates);
    }
}

#[test]
fn a_controlled_gate_is_done_if_its_control_is_one() {
    for (gate, matrix) in get_one_qubit_gates() {
        assert_does(
            &format!("qubit[2] q;\nctrl @ {gate} q[0], q[1];"),
            2,
            &[(&[0], 1, matrix)],
        );
        assert_does(
            &format!("qubit[2] q;\nctrl @ {gate} q[1], q[0];"),
            2,
            &[(&[1], 0, matrix)],
        );
    }
}

#[test]
fn a_gate_with_several_controls_is_done_if_all_are_one() {
    for (gate, matrix) in get_one_qubit_gates() {
        let expected: [Gate; 1] = [(&[0, 1], 2, matrix)];
        assert_does(
            &format!("qubit[3] q;\nctrl(2) @ {gate} q[0], q[1], q[2];"),
            3,
            &expected,
        );
        assert_does(
            &format!("qubit[3] q;\nctrl @ ctrl @ {gate} q[0], q[1], q[2];"),
            3,
            &expected,
        );
    }
    assert_does(
        "qubit[4] q;\nctrl(3) @ x q[3], q[1], q[0], q[2];",
        4,
        &[(&[3, 1, 0], 2, X)],
    );
    assert_does(
        "qubit[4] q;\nctrl(2) @ crz(0.7) q[3], q[1], q[0], q[2];",
        4,
        &[(&[3, 1, 0], 2, get_rz(0.7))],
    );
    assert_does(
        "qubit[4] q;\nctrl @ swap q[3], q[1], q[0];",
        4,
        &[(&[3, 1], 0, X), (&[3, 0], 1, X), (&[3, 1], 0, X)],
    );
}

#[test]
fn a_negative_control_is_done_if_its_control_is_zero() {
    assert_does(
        "qubit[2] q;\nnegctrl @ x q[0], q[1];",
        2,
        &[(&[], 0, X), (&[0], 1, X), (&[], 0, X)],
    );
    assert_does(
        "qubit[3] q;\nnegctrl(2) @ z q[0], q[1], q[2];",
        3,
        &[
            (&[], 0, X),
            (&[], 1, X),
            (&[0, 1], 2, Z),
            (&[], 0, X),
            (&[], 1, X),
        ],
    );
    // The control of the first modifier is first.
    assert_does(
        "qubit[3] q;\nctrl @ negctrl @ ry(0.3) q[0], q[1], q[2];",
        3,
        &[(&[], 1, X), (&[0, 1], 2, get_ry(0.3)), (&[], 1, X)],
    );
    assert_does(
        "qubit[3] q;\nnegctrl @ ctrl @ ry(0.3) q[0], q[1], q[2];",
        3,
        &[(&[], 0, X), (&[0, 1], 2, get_ry(0.3)), (&[], 0, X)],
    );
}

#[test]
fn a_controlled_phase_is_a_phase_gate_on_the_control() {
    assert_does(
        "qubit q;\nctrl @ gphase(0.7) q;",
        1,
        &[(&[], 0, get_p(0.7))],
    );
    assert_does(
        "qubit[2] q;\nctrl(2) @ gphase(0.7) q[0], q[1];",
        2,
        &[(&[0], 1, get_p(0.7))],
    );
    assert_does(
        "qubit[2] q;\nnegctrl @ gphase(0.7) q[1];",
        2,
        &[(&[], 1, X), (&[], 1, get_p(0.7)), (&[], 1, X)],
    );
    // Without a control it changes nothing that is measured.
    assert!(convert("qubit q;\ngphase(0.7);").operations.is_empty());
    assert!(
        convert("qubit q;\ninv @ gphase(0.7);")
            .operations
            .is_empty()
    );
}

#[test]
fn an_inverse_undoes_its_gate() {
    for (gate, _) in get_one_qubit_gates() {
        assert_does(&format!("qubit q;\ninv @ {gate} q; {gate} q;"), 1, &[]);
        assert_does(&format!("qubit q;\n{gate} q; inv @ {gate} q;"), 1, &[]);
        // Also where its phase matters.
        assert_does(
            &format!("qubit[2] q;\nctrl @ inv @ {gate} q[0], q[1]; ctrl @ {gate} q[0], q[1];"),
            2,
            &[],
        );
        assert_does(
            &format!("qubit[2] q;\ninv @ ctrl @ {gate} q[0], q[1]; ctrl @ {gate} q[0], q[1];"),
            2,
            &[],
        );
    }
    for gate in [
        "swap q[0], q[1]",
        "ccx q[0], q[1], q[2]",
        "cu(1, 2, 3, 4) q[2], q[0]",
    ] {
        assert_does(&format!("qubit[3] q;\ninv @ {gate}; {gate};"), 3, &[]);
    }
    // The inverse of a gate that has a name is the gate that has the name.
    let operations = serde_json::to_value(convert("qubit q; inv @ s q; inv @ rx(pi/2) q;"))
        .expect("JSON")["operations"]
        .take();
    assert_eq!(
        operations,
        serde_json::json!([
            {"name": "SDagger", "qubit": "q0"},
            {"name": "Rxy", "theta": -90.0, "phi": 0.0, "qubit": "q0"},
        ])
    );
}

#[test]
fn a_power_is_as_many_of_its_gate() {
    // A float that is a whole number is one, however large.
    let x: Gate = (&[], 0, X);
    assert_does("qubit q;\npow(3.0) @ x q;", 1, &[x, x, x]);
    assert_does("qubit q;\npow(-2.0) @ x q; x q; x q;", 1, &[]);
    for exponent in ["1e16", "1e15 + 1", "1e300", "-1e300"] {
        let (kind, message) = get_refusal(&format!("qubit q;\npow({exponent}) @ x q;"));
        assert_eq!(kind, ErrorKind::Unsupported, "{message}");
        assert!(message.ends_with("is more than 100000 gates"), "{message}");
    }
    for (gate, matrix) in get_one_qubit_gates() {
        let matrix_only: Gate = (&[], 0, matrix);
        assert_does(
            &format!("qubit q;\npow(3) @ {gate} q;"),
            1,
            &[matrix_only, matrix_only, matrix_only],
        );
        assert_does(&format!("qubit q;\npow(0) @ {gate} q;"), 1, &[]);
        assert_does(
            &format!("qubit q;\npow(-2) @ {gate} q; {gate} q; {gate} q;"),
            1,
            &[],
        );
        // Two halves are the gate, and so are four quarters, with its phase.
        assert_does(
            &format!("qubit[2] q;\npow(2) @ ctrl @ pow(0.5) @ {gate} q[0], q[1];"),
            2,
            &[(&[0], 1, matrix)],
        );
        assert_does(
            &format!("qubit[2] q;\nctrl @ pow(4) @ pow(1/4.0) @ {gate} q[0], q[1];"),
            2,
            &[(&[0], 1, matrix)],
        );
        assert_does(
            &format!("qubit q;\npow(-0.5) @ {gate} q; pow(0.5) @ {gate} q;"),
            1,
            &[],
        );
    }
    // The roots the standard library has.
    assert_does(
        "qubit[2] q;\nctrl @ pow(0.5) @ x q[0], q[1];",
        2,
        &[(&[0], 1, SX)],
    );
    assert_does(
        "qubit[2] q;\nctrl @ pow(0.5) @ z q[0], q[1];",
        2,
        &[(&[0], 1, get_p(PI / 2.0))],
    );
    assert_does(
        "qubit[2] q;\nctrl @ inv @ pow(0.5) @ s q[0], q[1];",
        2,
        &[(&[0], 1, get_p(-PI / 4.0))],
    );
    // A root of a controlled gate is the root of the gate, controlled.
    assert_does(
        "qubit[2] q;\npow(0.5) @ cx q[0], q[1];",
        2,
        &[(&[0], 1, SX)],
    );
    assert_does(
        "qubit[3] q;\npow(0.5) @ ccx q[0], q[1], q[2];",
        3,
        &[(&[0, 1], 2, SX)],
    );
}

#[test]
fn a_defined_gate_is_its_body_on_the_qubits_it_is_given() {
    let program = "\
        gate bell a, b { h a; cx a, b; }\n\
        gate turn(theta, phi) a { rz(phi) a; rx(theta) a; rz(-phi) a; }\n\
        gate both(theta) a, b { bell b, a; turn(theta, theta / 2) a; turn(2 * theta, pi) b; }\n\
        qubit[3] q;\n\
        both(0.6) q[2], q[0];";

    assert_does(
        program,
        3,
        &[
            (&[], 0, H),
            (&[0], 2, X),
            (&[], 2, get_rz(0.3)),
            (&[], 2, get_rx(0.6)),
            (&[], 2, get_rz(-0.3)),
            (&[], 0, get_rz(PI)),
            (&[], 0, get_rx(1.2)),
            (&[], 0, get_rz(-PI)),
        ],
    );
}

#[test]
fn a_defined_gate_takes_modifiers_as_any_gate_does() {
    let definitions = "\
        gate bell a, b { h a; cx a, b; }\n\
        gate tilted a { gphase(0.3); rx(0.7) a; }\n\
        gate nothing a { }\n\
        gate phased(lambda) a { ctrl @ gphase(lambda) a; }\n\
        qubit[3] q;\n";
    let tilted = scale(get_rx(0.7), 0.3);

    assert_does(
        &format!("{definitions}inv @ bell q[0], q[1]; bell q[0], q[1];"),
        3,
        &[],
    );
    assert_does(
        &format!("{definitions}inv @ bell q[0], q[1];"),
        3,
        &[(&[0], 1, X), (&[], 0, H)],
    );
    assert_does(
        &format!("{definitions}ctrl @ bell q[2], q[0], q[1];"),
        3,
        &[(&[2], 0, H), (&[2, 0], 1, X)],
    );
    assert_does(
        &format!("{definitions}pow(3) @ bell q[0], q[1];"),
        3,
        &[
            (&[], 0, H),
            (&[0], 1, X),
            (&[], 0, H),
            (&[0], 1, X),
            (&[], 0, H),
            (&[0], 1, X),
        ],
    );
    // The phase of a definition counts once it is controlled.
    assert_does(
        &format!("{definitions}ctrl @ tilted q[0], q[1];"),
        3,
        &[(&[0], 1, tilted)],
    );
    assert_does(
        &format!("{definitions}pow(2) @ ctrl @ pow(0.5) @ tilted q[0], q[1];"),
        3,
        &[(&[0], 1, tilted)],
    );
    assert_does(
        &format!("{definitions}ctrl @ inv @ tilted q[0], q[1]; ctrl @ tilted q[0], q[1];"),
        3,
        &[],
    );
    assert_does(&format!("{definitions}ctrl @ nothing q[0], q[1];"), 3, &[]);
    assert_does(
        &format!("{definitions}phased(0.7) q[1];"),
        3,
        &[(&[], 1, get_p(0.7))],
    );
    assert_does(
        &format!("{definitions}ctrl @ phased(0.7) q[0], q[1];"),
        3,
        &[(&[0], 1, get_p(0.7))],
    );
    assert!(
        convert(&format!("{definitions}nothing q; pow(0.5) @ nothing q[0];"))
            .operations
            .is_empty()
    );
}

#[test]
fn a_defined_gate_on_registers_is_on_the_qubits_of_each_in_turn() {
    let program = "\
        gate bell a, b { h a; cx a, b; }\n\
        qubit[2] a; qubit[2] b; qubit c;\n";

    assert_does(
        &format!("{program}bell a, b;"),
        5,
        &[(&[], 0, H), (&[0], 2, X), (&[], 1, H), (&[1], 3, X)],
    );
    assert_does(
        &format!("{program}bell c, b;"),
        5,
        &[(&[], 4, H), (&[4], 2, X), (&[], 4, H), (&[4], 3, X)],
    );
    assert_does(
        &format!("{program}ctrl @ x a, b; inv @ s c; ccx a, c, b[{{1, 0}}];"),
        5,
        &[
            (&[0], 2, X),
            (&[1], 3, X),
            (&[], 4, get_p(-PI / 2.0)),
            (&[0, 4], 3, X),
            (&[1, 4], 2, X),
        ],
    );
}

#[test]
fn a_definition_sees_the_constants_of_the_program_and_its_own_angles() {
    let program = "\
        const float theta = 0.4;\n\
        const float other = 1.1;\n\
        gate mine(theta) a { rx(theta) a; ry(other) a; }\n\
        qubit q;\n\
        { const float other = 2.0; mine(other) q; }";

    // Its angle hides the constant of the same name, and a constant of a block where it is
    // used is not one it sees.
    assert_does(program, 1, &[(&[], 0, get_rx(2.0)), (&[], 0, get_ry(1.1))]);
}

#[test]
fn a_program_defines_a_gate_of_the_standard_library_it_does_not_include() {
    assert_does("gate h a { x a; }\nqubit q;\nh q;", 1, &[(&[], 0, X)]);
    assert_does(
        "gate cx a, b { cz a, b; }\nqubit[2] q;\ncx q[0], q[1];",
        2,
        &[(&[0], 1, Z)],
    );
    assert_eq!(
        get_refusal("include \"stdgates.inc\";\ngate h a { x a; }"),
        (
            ErrorKind::InvalidInput,
            "line 2, column 6: 'h' is a gate of \"stdgates.inc\", which the program includes"
                .to_owned()
        )
    );
}

#[test]
fn gates_on_different_qubits_of_a_definition_are_done_at_the_same_time() {
    let schedule = convert("gate pair a, b { x a; x a; y b; }\nqubit[2] q;\npair q[0], q[1];");

    let operations = serde_json::to_value(&schedule).expect("JSON")["operations"].take();

    assert_eq!(
        operations,
        serde_json::json!([
            {"name": "X", "qubit": "q0", "label": "0"},
            {"name": "X", "qubit": "q0"},
            {"name": "Y", "qubit": "q1", "ref_op": "0", "ref_pt": "start"},
        ])
    );
}

#[test]
fn a_gate_that_makes_no_sense_is_invalid_input_with_its_place() {
    let cases = [
        (
            "gate U a { x a; }",
            "line 1, column 6: 'U' is built in and cannot be defined",
        ),
        (
            "gate mine a { x a; }\ngate mine a { y a; }",
            "line 2, column 6: 'mine' is declared twice",
        ),
        (
            "qubit q;\ngate q a { x a; }",
            "line 2, column 6: 'q' is declared twice",
        ),
        (
            "gate mine a { x a; }\nqubit mine;",
            "line 2, column 7: 'mine' is declared twice",
        ),
        (
            "gate mine(a) a { x a; }",
            "line 1, column 14: the gate 'mine' has 'a' twice",
        ),
        (
            "gate mine a, a { x a; }",
            "line 1, column 14: the gate 'mine' has 'a' twice",
        ),
        (
            "gate mine a { other a; }",
            "line 1, column 15: there is no gate named 'other'",
        ),
        (
            "gate mine a { mine a; }",
            "line 1, column 15: there is no gate named 'mine'",
        ),
        (
            "qubit q;\n{ gate mine a { x a; } }",
            "line 2, column 8: gates are defined outside every block",
        ),
        (
            "gate mine a { x b; }\nqubit q;\nmine q;",
            "line 1, column 17: 'b' is not a qubit of the gate 'mine'",
        ),
        (
            "gate mine a, b { cx a, a; }\nqubit[2] q;\nmine q[0], q[1];",
            "line 1, column 18: 'cx' is on one qubit twice: 'q0'",
        ),
        (
            "gate mine(theta) a { rx(other) a; }\nqubit q;\nmine(1) q;",
            "line 1, column 25: 'other' is not a constant or a variable",
        ),
        (
            "gate mine(theta) a { rx(theta) a; }\nqubit q;\nmine q;",
            "line 3, column 1: 'mine' takes 1 angle, not 0",
        ),
        (
            "gate mine a, b { cx a, b; }\nqubit[3] q;\nmine q[0], q[1], q[2];",
            "line 3, column 1: 'mine' is on 2 qubits, not on 3",
        ),
        (
            "gate mine a, b { cx a, b; }\nqubit[2] q;\nmine q[0], q[0];",
            "line 3, column 1: 'mine' is on one qubit twice: 'q0'",
        ),
        (
            "gate mine a, b { cx a, b; }\nqubit[2] q; qubit[3] r;\nmine q, r;",
            "line 3, column 1: 'mine' is on registers of 2 and 3 qubits; they have as many, or \
             one qubit",
        ),
        (
            "qubit[2] q;\nctrl @ x q[0];",
            "line 2, column 8: 'x' is on 1 qubit, not on 0",
        ),
        (
            "qubit[2] q;\nctrl(2) @ x q[0];",
            "line 2, column 1: 'ctrl' needs 2 control qubits; 'x' is on 1 qubit",
        ),
        (
            "qubit[2] q;\nctrl(0) @ x q[0];",
            "line 2, column 6: 'ctrl' takes 1 control qubit or more",
        ),
        (
            "qubit[2] q;\nctrl(1.5) @ x q[0], q[1];",
            "line 2, column 6: expected a whole number",
        ),
        (
            "qubit[2] q;\nctrl @ x q[0], q[0];",
            "line 2, column 1: 'x' is on one qubit twice: 'q0'",
        ),
        (
            "qubit[2] q;\nnegctrl @ cx q[0], q[1], q[0];",
            "line 2, column 1: 'cx' is on one qubit twice: 'q0'",
        ),
        (
            "qubit q;\npow(10ns) @ x q;",
            "line 2, column 5: expected a number, found a duration",
        ),
        (
            "qubit q;\ngphase(1) q;",
            "line 2, column 1: 'gphase' is on no qubit of its own, only on control qubits",
        ),
        (
            "qubit[2] q;\nctrl @ gphase(1) q[0], q[1];",
            "line 2, column 1: 'gphase' is on no qubit of its own, only on control qubits",
        ),
        (
            "qubit[3] q;\nccx q[0], q[1];",
            "line 2, column 1: 'ccx' is on 3 qubits, not on 2",
        ),
        (
            "qubit[2] q;\ncp q[0], q[1];",
            "line 2, column 1: 'cp' takes 1 angle, not 0",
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
fn what_grows_without_end_is_unsupported() {
    // Each gate is two of the one before it: the fortieth would be 2^40 gates.
    let mut program = String::from("gate g0 a { x a; }\n");
    for index in 1..=40 {
        program.push_str(&format!(
            "gate g{index} a {{ g{} a; g{} a; }}\n",
            index - 1,
            index - 1
        ));
    }
    program.push_str("qubit q;\ng40 q;");
    let (kind, message) = get_refusal(&program);
    assert_eq!(kind, ErrorKind::Unsupported, "{message}");
    assert!(
        message.ends_with("the statement is more than 100000 gates"),
        "{message}"
    );

    // A hundred gates, each of which uses the one before it.
    let mut program = String::from("gate g0 a { x a; }\n");
    for index in 1..=100 {
        program.push_str(&format!("gate g{index} a {{ g{} a; }}\n", index - 1));
    }
    let (kind, message) = get_refusal(&program);
    assert_eq!(kind, ErrorKind::Unsupported, "{message}");
    assert!(message.contains("more than 64 deep"), "{message}");

    let modifiers = "inv @ ".repeat(65);
    let (kind, message) = get_refusal(&format!("qubit q;\n{modifiers}x q;"));
    assert_eq!(kind, ErrorKind::Unsupported, "{message}");
    assert!(
        message.ends_with("a gate with more than 64 modifiers"),
        "{message}"
    );

    let (kind, message) = get_refusal("qubit[9] q;\npow(100) @ ctrl(8) @ rx(1) q;");
    assert_eq!(kind, ErrorKind::InvalidInput, "{message}");
}

#[test]
fn a_gate_with_many_controls_is_refused_before_it_is_worked_out() {
    let get_qubits = |count: usize| {
        let qubits: Vec<String> = (0..count).map(|index| format!("q[{index}]")).collect();
        qubits.join(", ")
    };
    let stacked = "ctrl @ ".repeat(64);
    let programs = [
        format!("qubit[49] q;\nctrl(48) @ x {};", get_qubits(49)),
        format!("qubit[301] q;\nnegctrl(300) @ h {};", get_qubits(301)),
        format!("qubit[65] q;\n{stacked}x {};", get_qubits(65)),
    ];
    for program in programs {
        let start = std::time::Instant::now();

        let (kind, message) = get_refusal(&program);

        assert_eq!(kind, ErrorKind::Unsupported, "{message}");
        assert!(
            message.ends_with("the statement is more than 100000 gates"),
            "{message}"
        );
        // It is not expanded first: that takes minutes, and more memory than there is.
        assert!(start.elapsed().as_secs() < 10, "{program}");
    }
}

/// The qubits `q[0]` to `q[count - 1]`, as the operands of a gate.
fn get_operands(count: usize) -> String {
    let qubits: Vec<String> = (0..count).map(|qubit| format!("q[{qubit}]")).collect();
    qubits.join(", ")
}

/// How many gates on two qubits a program is.
fn count_two_qubit_gates(program: &str) -> usize {
    let operations = serde_json::to_value(convert(program)).expect("JSON")["operations"].take();
    let operations = operations.as_array().expect("operations").iter();
    operations
        .filter(|operation| operation["name"] == "CNOT" || operation["name"] == "CZ")
        .count()
}

const QUBITS: [usize; 8] = [0, 1, 2, 3, 4, 5, 6, 7];

#[test]
fn a_gate_with_many_controls_is_done_if_all_are_one() {
    let gates = [
        ("x", X),
        ("z", Z),
        ("h", H),
        ("rx(0.7)", get_rx(0.7)),
        ("U(0.3, 0.5, 0.7)", scale(get_old_u(0.3, 0.5, 0.7), 0.15)),
    ];
    for count in 3..=6 {
        for (gate, matrix) in gates {
            let program = format!(
                "qubit[{}] q;\nctrl({count}) @ {gate} {};",
                count + 1,
                get_operands(count + 1)
            );
            assert_does(&program, count + 1, &[(&QUBITS[..count], count, matrix)]);
        }
    }
    // With qubits that are not in order, and controls that are 0.
    assert_does(
        "qubit[6] q;\nnegctrl(2) @ ctrl(3) @ x q[5], q[1], q[4], q[0], q[3], q[2];",
        6,
        &[
            (&[], 5, X),
            (&[], 1, X),
            (&[5, 1, 4, 0, 3], 2, X),
            (&[], 5, X),
            (&[], 1, X),
        ],
    );
}

#[test]
fn a_gate_with_many_controls_is_the_square_of_them_in_gates_and_no_more() {
    // Each was three times the one before it when a flip borrowed no qubit.
    let counts = [(3, 18), (4, 58), (5, 146), (6, 294), (7, 490), (8, 734)];
    for (count, expected) in counts {
        for gate in ["x", "rx(0.7)"] {
            let program = format!(
                "qubit[{}] q;\nctrl({count}) @ {gate} {};",
                count + 1,
                get_operands(count + 1)
            );
            assert_eq!(count_two_qubit_gates(&program), expected, "{program}");
        }
    }
}

/// `cos(theta / 2) - i sin(theta / 2) P P` on two qubits, for `P` the gate `x` or `z`.
fn get_two_qubit_rotation(theta: f64, is_of_x: bool) -> Unitary {
    let (sin, cos) = (theta / 2.0).sin_cos();
    let mut unitary = vec![vec![ZERO; 4]; 4];
    for (state, column) in unitary.iter_mut().enumerate() {
        if is_of_x {
            column[state] = cos.into();
            column[state ^ 3] = -I * sin;
        } else {
            let sign = if state == 0 || state == 3 { 1.0 } else { -1.0 };
            column[state] = Complex64::new(cos, -sin * sign);
        }
    }
    unitary
}

#[test]
fn the_gates_of_the_old_library_are_what_it_defines() {
    let old_u = get_old_u(0.3, 0.5, 0.7);
    let cases: Vec<(&str, Vec<Gate>)> = vec![
        ("cu1(0.7) q[0], q[1];", vec![(&[0], 1, get_p(0.7))]),
        ("cu3(0.3, 0.5, 0.7) q[1], q[0];", vec![(&[1], 0, old_u)]),
        ("csx q[0], q[1];", vec![(&[0], 1, SX)]),
        ("c3x q[0], q[1], q[2], q[3];", vec![(&[0, 1, 2], 3, X)]),
        ("c3sqrtx q[3], q[1], q[2], q[0];", vec![(&[3, 1, 2], 0, SX)]),
        (
            "c4x q[0], q[1], q[2], q[3], q[4];",
            vec![(&[0, 1, 2, 3], 4, X)],
        ),
        ("ctrl @ sxdg q[0], q[1]; csx q[0], q[1];", vec![]),
        ("rccx q[0], q[1], q[2]; rccx q[0], q[1], q[2];", vec![]),
        (
            "rc3x q[0], q[1], q[2], q[3]; inv @ rc3x q[0], q[1], q[2], q[3];",
            vec![],
        ),
        ("ctrl @ u0(0.3) q[0], q[1];", vec![]),
    ];
    for (statement, gates) in cases {
        assert_does(&format!("qubit[5] q;\n{statement}"), 5, &gates);
    }
    for (statement, is_of_x) in [
        ("rxx(0.7) q[0], q[1];", true),
        ("rzz(0.7) q[1], q[0];", false),
    ] {
        let actual = run(&convert(&format!("qubit[2] q;\n{statement}")), 2);
        assert!(
            is_same(&actual, &get_two_qubit_rotation(0.7, is_of_x)),
            "{statement}"
        );
    }
    // With a control, the phase of the gate is seen.
    let actual = run(
        &convert("qubit[3] q;\nh q[0];\nctrl @ rzz(0.7) q[0], q[1], q[2];"),
        3,
    );
    let mut expected = get_unitary(3, &[(&[], 0, H)]);
    let rotation = get_two_qubit_rotation(0.7, false);
    for column in &mut expected {
        // The states with the first qubit 1 are the odd ones; the other two qubits are the rest.
        let before = column.clone();
        for row in (1..8).step_by(2) {
            column[row] = (0..4)
                .map(|other| rotation[other][row >> 1] * before[other << 1 | 1])
                .sum();
        }
    }
    assert!(is_same(&actual, &expected));
}

#[test]
fn a_flip_with_signs_flips_as_the_flip_does() {
    let cases: [(&str, usize, Vec<Gate>); 2] = [
        ("rccx q[0], q[1], q[2];", 3, vec![(&[0, 1], 2, X)]),
        ("rc3x q[0], q[1], q[2], q[3];", 4, vec![(&[0, 1, 2], 3, X)]),
    ];
    for (statement, qubit_count, gates) in cases {
        let actual = run(&convert(&format!("qubit[4] q;\n{statement}")), qubit_count);
        let expected = get_unitary(qubit_count, &gates);
        let entries = actual.iter().flatten().zip(expected.iter().flatten());
        for (ours, theirs) in entries {
            assert!(
                (ours.norm() - theirs.norm()).abs() < TOLERANCE,
                "{statement}"
            );
        }
        // Three gates on two qubits for each control, where the flip itself is far more.
        let expected = if qubit_count == 3 { 3 } else { 6 };
        assert_eq!(
            count_two_qubit_gates(&format!("qubit[4] q;\n{statement}")),
            expected
        );
    }
}

#[test]
fn a_power_that_is_not_whole_of_gates_on_several_qubits_is_done_as_its_matrix() {
    let swap: Vec<Gate> = vec![(&[0], 1, X), (&[1], 0, X), (&[0], 1, X)];
    let cswap: Vec<Gate> = vec![(&[2, 0], 1, X), (&[2, 1], 0, X), (&[2, 0], 1, X)];
    let bell = "gate bell a, b { h a; cx a, b; }\n";
    let cases: Vec<(String, Vec<Gate>)> = vec![
        // As often as it takes, it is the gate.
        ("pow(0.5) @ swap q[0], q[1];".repeat(2), swap.clone()),
        ("pow(1 / 3.0) @ swap q[0], q[1];".repeat(3), swap.clone()),
        (
            "pow(0.25) @ cswap q[2], q[0], q[1];".repeat(4),
            cswap.clone(),
        ),
        // A control sees the phase of the root.
        ("ctrl @ pow(0.5) @ swap q[2], q[0], q[1];".repeat(2), cswap),
        (
            format!("{bell}{}", "pow(0.5) @ bell q[0], q[1];".repeat(2)),
            vec![(&[], 0, H), (&[0], 1, X)],
        ),
        // A negative power undoes the positive one, and so does its inverse.
        (
            "pow(0.3) @ swap q[0], q[1]; pow(-0.3) @ swap q[0], q[1];".to_owned(),
            vec![],
        ),
        (
            "pow(0.3) @ cswap q[0], q[1], q[2]; inv @ pow(0.3) @ cswap q[0], q[1], q[2];"
                .to_owned(),
            vec![],
        ),
        (
            "pow(1.5) @ swap q[0], q[1]; pow(0.5) @ swap q[0], q[1];".to_owned(),
            vec![],
        ),
    ];
    for (statements, gates) in cases {
        assert_does(&format!("qubit[3] q;\n{statements}"), 3, &gates);
    }
    let thirds = "pow(1 / 3.0) @ rxx(0.7) q[0], q[1];".repeat(3);
    let actual = run(&convert(&format!("qubit[2] q;\n{thirds}")), 2);
    assert!(is_same(&actual, &get_two_qubit_rotation(0.7, true)));
}

#[test]
fn a_matrix_on_two_qubits_is_the_fewest_cnots_it_takes() {
    let definitions = "gate turns a, b { rx(0.2) a; ry(0.4) b; }\n\
                       gate flips a, b { x a; h b; }\n\
                       gate phases a, b { cz a, b; s a; t b; }\n\
                       gate tangle a, b { U(0.3, 0.5, 0.7) a; cx a, b; ry(0.9) b; rx(0.4) a; cx b, a; rz(1.1) a; }\n";
    let cases = [
        ("pow(0.5) @ turns q[0], q[1];", 0),
        // The principal root of two flips is not a root of each: it takes one `CNOT`.
        ("pow(0.5) @ flips q[0], q[1];", 1),
        // Controlled phases.
        ("pow(0.5) @ phases q[0], q[1];", 2),
        ("pow(0.5) @ tangle q[0], q[1];", 3),
        ("pow(0.5) @ swap q[0], q[1];", 3),
        ("inv @ pow(0.3) @ swap q[1], q[0];", 3),
        // Half of a whole turn of an interaction is the interaction by half the angle.
        ("pow(0.5) @ rxx(0.7) q[0], q[1];", 2),
    ];
    for (statement, count) in cases {
        let program = format!("{definitions}qubit[2] q;\n{statement}");
        assert_eq!(count_two_qubit_gates(&program), count, "{statement}");
    }
    // Twice the root is the gate, whichever way round its qubits are.
    for gate in ["turns", "flips", "phases", "tangle"] {
        for operands in ["q[0], q[1]", "q[1], q[0]"] {
            let root = format!("pow(0.5) @ {gate} {operands};\n");
            let actual = run(
                &convert(&format!("{definitions}qubit[2] q;\n{root}{root}")),
                2,
            );
            let expected = run(
                &convert(&format!("{definitions}qubit[2] q;\n{gate} {operands};")),
                2,
            );
            assert!(is_same(&actual, &expected), "{gate} {operands}");
        }
    }
    // A power of a power.
    let root = "pow(0.5) @ pow(0.5) @ swap q[0], q[1];".repeat(4);
    let swap: Vec<Gate> = vec![(&[0], 1, X), (&[1], 0, X), (&[0], 1, X)];
    assert_does(&format!("qubit[2] q;\n{root}"), 2, &swap);
}

#[test]
fn the_principal_power_of_minus_one_is_one_however_the_gate_is_written() {
    use std::f64::consts::FRAC_PI_2;
    let gates = "gate neg a { x a; x a; gphase(pi); }\ngate m a, b { z a; x a; z a; x a; }\n";
    // The root of a phase of half a turn is a quarter turn, whichever side of half a turn
    // rounding left the phase on.
    let controlled_s: Vec<Gate> = vec![(&[0], 1, get_p(FRAC_PI_2))];
    for gate in [
        "z",
        "p(pi)",
        "p(-pi)",
        "p(3 * pi)",
        "pow(2) @ sdg",
        "pow(2) @ s",
        "u1(-pi)",
    ] {
        let program = format!("qubit[2] q;\nctrl @ pow(0.5) @ {gate} q[0], q[1];");
        assert_does(&program, 2, &controlled_s);
    }
    for gate in ["cz", "cp(-pi)", "cu1(-pi)", "cp(-3 * pi)"] {
        let program = format!("qubit[2] q;\npow(0.5) @ {gate} q[0], q[1];");
        assert_does(&program, 2, &controlled_s);
    }
    // The root of minus one on every state is a quarter turn of them all: under a control, a
    // quarter turn of the control.
    let s_on_the_control: Vec<Gate> = vec![(&[], 0, get_p(FRAC_PI_2))];
    for statement in [
        "ctrl @ pow(0.5) @ rz(2 * pi) q[0], q[1];",
        "ctrl @ pow(0.5) @ neg q[0], q[1];",
        "ctrl @ pow(0.5) @ m q[0], q[1], q[2];",
        "ctrl @ pow(0.5) @ u3(2 * pi, 0, 0) q[0], q[1];",
    ] {
        assert_does(
            &format!("{gates}qubit[3] q;\n{statement}"),
            3,
            &s_on_the_control,
        );
    }
    for statement in [
        "pow(0.5) @ neg q[0];",
        "pow(0.5) @ m q[0], q[1];",
        "pow(1.5) @ neg q[0];",
    ] {
        let schedule = convert(&format!("{gates}qubit[3] q;\n{statement}"));
        assert!(schedule.operations.is_empty(), "{statement}: {schedule:?}");
    }
}

#[test]
fn a_gate_that_does_nothing_leaves_no_rotation_by_next_to_nothing() {
    for statement in [
        "cp(2 * pi) q[0], q[1];",
        "cp(4 * pi) q[0], q[1];",
        "ctrl(3) @ p(2 * pi) q[0], q[1], q[2], q[3];",
        "ctrl @ U(2 * pi, 2 * pi, 2 * pi) q[0], q[1];",
        "pow(0.5) @ cp(2 * pi) q[0], q[1];",
        "ctrl @ rx(4 * pi) q[0], q[1];",
    ] {
        let schedule = convert(&format!("qubit[4] q;\n{statement}"));
        assert!(schedule.operations.is_empty(), "{statement}: {schedule:?}");
    }
}

#[test]
fn a_gate_of_a_library_the_program_does_not_include_may_be_defined() {
    // `rxx` is of "qelib1.inc" alone, and a program that includes "stdgates.inc" defines it.
    let mine = "gate rxx(theta) a, b { cx a, b; }\nqubit[2] q;\nrxx(0.7) q[0], q[1];";
    assert_does(
        &format!("include \"stdgates.inc\";\n{mine}"),
        2,
        &[(&[0], 1, X)],
    );
    assert_does(mine, 2, &[(&[0], 1, X)]);

    let (kind, message) = get_refusal(&format!("include \"qelib1.inc\";\n{mine}"));
    assert_eq!(kind, ErrorKind::InvalidInput);
    assert_eq!(
        message,
        "line 2, column 6: 'rxx' is a gate of \"qelib1.inc\", which the program includes"
    );
    let (_, message) = get_refusal("include \"qelib1.inc\";\ngate h a { }");
    assert_eq!(
        message,
        "line 2, column 6: 'h' is a gate of \"qelib1.inc\", which the program includes"
    );
}

#[test]
fn i_is_the_identity_that_a_program_may_define() {
    let convert = |text: &str| {
        let text = format!("include \"stdgates.inc\";\nqubit q;\n{text}");
        convert_to_schedule(&parse(&text).expect("it parses")).expect("it converts")
    };

    let identity = convert("i q; inv @ i q; for int i in [0:1] { i q; }");
    let defined = convert("gate i a { x a; } i q;");

    assert!(identity.operations.is_empty());
    assert_eq!(defined.operations, convert("x q;").operations);
}
