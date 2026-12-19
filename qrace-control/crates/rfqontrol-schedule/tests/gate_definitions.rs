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

//! Gate definitions, gate modifiers and the gates on several qubits of `stdgates.inc`: each
//! program is run on every state of its qubits and compared with what it should do.

use std::f64::consts::{FRAC_1_SQRT_2, PI};

use num_complex::Complex64;
use rfqontrol_error::{Error, ErrorKind};
use rfqontrol_qasm::parse;
use rfqontrol_schedule::{Schedule, convert_to_schedule};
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
        format!("qubit[17] q;\nctrl(16) @ x {};", get_qubits(17)),
        format!("qubit[33] q;\nnegctrl(32) @ h {};", get_qubits(33)),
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
