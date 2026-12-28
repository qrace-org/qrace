// This code is part of alqontrol.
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

//! How what a circuit is expected to measure changes with its parameters.

use std::f64::consts::{FRAC_PI_2, PI};

use alqontrol::{
    Entanglement, ErrorKind, QuantumCircuit, SparsePauliOp, efficient_su2, get_gradient,
    get_statevector, qaoa_ansatz,
};

/// Every kind of gate that has an angle, some of them with modifiers and with angles that are
/// worked out.
const MANY_GATES: &str = "
    input float a; input float b; input angle c;
    qubit[3] q;
    gate turn(x, y) p, r { rx(x * y) p; cu(x, y, x + y, 2 * x) p, r; }
    h q;
    rx(a) q[0]; ry(2 * a + b) q[1]; rz(sin(a * b)) q[2]; p(b) q[0]; U(a, b, a * a) q[1];
    u2(a, b) q[2]; u3(b, a, 1) q[0]; u1(b) q[1];
    cp(a) q[0], q[1]; crx(b) q[1], q[2]; cry(a - b) q[2], q[0]; crz(3 * a) q[0], q[2];
    turn(a, b) q[1], q[0];
    inv @ U(b, a, b) q[2]; pow(0.5) @ ry(a) q[1]; pow(b) @ x q[0]; pow(-2) @ rx(b) q[2];
    ctrl @ U(a, b, a) q[0], q[1]; negctrl @ rx(a) q[2], q[1]; ctrl(2) @ ry(b) q[0], q[1], q[2];
    ctrl @ gphase(a) q[1]; gphase(b); swap q[0], q[2];
    for int turns in [1:3] { rx(turns * a) q[turns - 1]; }
    rx(c) q[0]; ry(1) q;
";

/// The slope between two values that are close, to hold a gradient against.
fn get_rough_gradient(
    circuit: &QuantumCircuit,
    values: &[(&str, f64)],
    operator: &SparsePauliOp,
) -> Vec<f64> {
    let get_value = |place: usize, distance: f64| {
        let mut moved = values.to_vec();
        moved[place].1 += distance;
        let bound = circuit.assign_parameters(&moved).unwrap();
        let state = get_statevector(&bound).unwrap();
        state.expectation_value(operator).unwrap()
    };
    let get_slope = |place| (get_value(place, 1e-5) - get_value(place, -1e-5)) / 2e-5;
    (0..values.len()).map(get_slope).collect()
}

fn check_gradient(circuit: &QuantumCircuit, values: &[(&str, f64)], operator: &SparsePauliOp) {
    let gradient = get_gradient(circuit, values, operator).unwrap();
    let expected = get_rough_gradient(circuit, values, operator);

    assert_eq!(gradient.len(), expected.len());
    for (slope, expected) in gradient.iter().zip(&expected) {
        assert!(
            (slope - expected).abs() < 1e-7,
            "{gradient:?} not {expected:?}"
        );
    }
}

#[test]
fn a_gradient_is_exact() {
    let circuit = QuantumCircuit::from_qasm("input float a; qubit q; rx(3 * a) q;").unwrap();
    let operator = SparsePauliOp::from_list(&[("Z", 2.0)]).unwrap();

    // An angle near 3,000 is rounded in its thirteenth digit, which a gradient has less of.
    for (angle, tolerance) in [(0.0, 1e-9), (0.4, 1e-9), (-2.0, 1e-9), (1e3, 1e-7)] {
        let gradient = get_gradient(&circuit, &[("a", angle)], &operator).unwrap();

        // What is expected is `2·cos(3a)`.
        let slope = -6.0 * (3.0 * angle).sin();
        assert!(
            (gradient[0] - slope).abs() < tolerance,
            "{gradient:?} not {slope}"
        );
    }
}

/// Between two values that are close such a gate turns whole circles, which look like none.
#[test]
fn a_gate_that_turns_fast_has_its_gradient_or_none() {
    let operator = SparsePauliOp::from_list(&[("Z", 1.0)]).unwrap();
    // For each: what the angle is, the value, and the angle and its slope there.
    for (angle, a, expected_angle, speed) in [
        ("62831.853071795864 * a", 0.25e-4, FRAC_PI_2, 2e4 * PI),
        ("1e5 * a", 0.5, 5e4, 1e5),
        ("2e8 * a", 1e-9, 0.2, 2e8),
        ("a * a * a * a * a", 10.0, 1e5, 5e4),
        ("a * a", 31416.0, 31416.0 * 31416.0, 62832.0),
        ("sin(400 * a)", 0.1, 40.0_f64.sin(), 400.0 * 40.0_f64.cos()),
    ] {
        let text = format!("input float a; qubit q; ry({angle}) q;");
        let circuit = QuantumCircuit::from_qasm(&text).unwrap();

        let gradient = get_gradient(&circuit, &[("a", a)], &operator).unwrap();

        let slope = -speed * expected_angle.sin();
        let error = (gradient[0] - slope).abs() / speed.abs();
        assert!(error < 1e-5, "{angle}: {gradient:?} not {slope}");
    }
    for speed in [
        "6283185307.179586",
        "31415926535.89793",
        "1e10",
        "12345678912",
        "1e15",
    ] {
        let text = format!("input float a; qubit q; ry({speed} * a) q;");
        let circuit = QuantumCircuit::from_qasm(&text).unwrap();

        let refusal = get_gradient(&circuit, &[("a", 1e-9)], &operator).unwrap_err();

        assert!(
            refusal.message.contains("too fast"),
            "{speed}: {}",
            refusal.message
        );
    }
}

#[test]
fn every_kind_of_gate_has_its_part_in_a_gradient() {
    let circuit = QuantumCircuit::from_qasm(MANY_GATES).unwrap();
    let terms = [("ZZI", 1.0), ("IXY", -0.7), ("YIX", 0.4), ("XXZ", 1.3)];
    let operator = SparsePauliOp::from_list(&terms).unwrap();

    for (a, b, c) in [(0.3, 0.8, 1.0), (-1.1, 0.2, 2.0), (2.9, 1.7, 0.5)] {
        check_gradient(&circuit, &[("a", a), ("b", b), ("c", c)], &operator);
    }
}

#[test]
fn the_ansatzes_have_a_gradient() {
    let operator = SparsePauliOp::from_list(&[("ZZI", 1.0), ("IXX", 0.5), ("YIY", -0.3)]).unwrap();
    for circuit in [
        efficient_su2(3, Entanglement::Full, 2).unwrap(),
        qaoa_ansatz(&operator, 2).unwrap(),
    ] {
        let names = circuit.parameters();
        let mut values = Vec::new();
        for (place, name) in names.iter().enumerate() {
            values.push((name.as_str(), 0.3 + 0.7 * place as f64));
        }
        check_gradient(&circuit, &values, &operator);
    }
}

#[test]
fn an_angle_at_the_end_of_its_circle_has_a_gradient() {
    let circuit = QuantumCircuit::from_qasm("input angle a; qubit q; rx(a) q;").unwrap();
    let operator = SparsePauliOp::from_list(&[("Y", 1.0)]).unwrap();

    let gradient = get_gradient(&circuit, &[("a", 0.0)], &operator).unwrap();

    assert!((gradient[0] + 1.0).abs() < 1e-7, "{gradient:?}");
}

#[test]
fn a_controlled_angle_has_no_gradient_where_its_circle_ends() {
    // `crx(a)` just below a whole circle is not nearly `crx(0)`: it changes the sign of its control.
    let program = "input angle a; qubit[2] q; crx(a) q[0], q[1];";
    let circuit = QuantumCircuit::from_qasm(program).unwrap();
    let operator = SparsePauliOp::from_list(&[("IX", 1.0)]).unwrap();

    let refusal = get_gradient(&circuit, &[("a", 0.0)], &operator).unwrap_err();

    assert!(refusal.message.contains("jumps"), "{}", refusal.message);
}

#[test]
fn what_has_no_gradient_is_refused() {
    let half = 0.5;
    for (program, value, reason) in [
        (
            "input float a; qubit q; if (a > 0.5) { x q; }",
            half,
            "comes, goes",
        ),
        (
            "input float a; qubit q; rx(floor(a + 0.5)) q;",
            half,
            "jumps",
        ),
        ("input float a; qubit q; pow(a) @ x q;", 2.0, "comes, goes"),
        (
            "input angle[2] a; qubit q; if (a == pi / 2) { x q; }",
            1.3,
            "comes, goes",
        ),
        (
            "input float a; if (a > 0.5) { angle[2] b = 1; } qubit q; rx(a) q;",
            half,
            "goes another way",
        ),
        ("input float a; qubit q; rx(a) q;", 1e15, "at most"),
        ("input float a; qubit q; rx(a) q;", -1.1e6, "at most"),
        ("input float a; qubit q; rx(sqrt(a)) q;", 0.0, "jumps"),
        (
            "input int a; qubit q; rx(a) q;",
            1.0,
            "with a value close to it, the input 'a' takes a whole number",
        ),
        (
            "input float a; qubit q; rx(a) q; measure q;",
            half,
            "no one state",
        ),
    ] {
        let circuit = QuantumCircuit::from_qasm(program).unwrap();
        let operator = SparsePauliOp::from_list(&[("Z", 1.0)]).unwrap();

        let refusal = get_gradient(&circuit, &[("a", value)], &operator).unwrap_err();

        assert_eq!(refusal.kind, ErrorKind::InvalidInput);
        assert!(refusal.message.contains(reason), "{}", refusal.message);
    }
}

#[test]
fn a_gradient_is_that_of_the_circuit_with_its_angles_rounded() {
    let operator = SparsePauliOp::from_list(&[("Z", 1.0)]).unwrap();
    let eighth = 3.0 * PI / 8.0;
    for (program, turn) in [
        ("input angle[20] a; qubit q; rx(a) q;", 1.3),
        // 1.3 is rounded to three of sixteen steps.
        ("input float a; angle[4] b = a; qubit q; rx(b) q;", eighth),
        ("input float a; qubit q; rx(angle[4](a)) q;", eighth),
        // 1.0 is rounded to a quarter of a turn.
        (
            "input float a; const angle[2] k = 1.0; qubit q; rx(a + k) q;",
            1.3 + PI / 2.0,
        ),
        (
            "input float a; angle[2] k = 1.0; qubit q; rx(k) q; rx(a) q;",
            1.3 + PI / 2.0,
        ),
        (
            "input float a; angle[2] k = 1.0; qubit q; if (k == pi / 2) { x q; } rx(a) q;",
            1.3 + PI,
        ),
    ] {
        let circuit = QuantumCircuit::from_qasm(program).unwrap();

        let gradient = get_gradient(&circuit, &[("a", 1.3)], &operator).unwrap();

        let slope = -turn.sin();
        assert!(
            (gradient[0] - slope).abs() < 1e-5,
            "{program}: {gradient:?}"
        );
    }
}

#[test]
fn a_gradient_needs_every_value_and_an_operator_of_the_qubits() {
    let circuit = QuantumCircuit::from_qasm("input float a; qubit q; rx(a) q;").unwrap();
    let operator = SparsePauliOp::from_list(&[("Z", 1.0)]).unwrap();
    let wider = SparsePauliOp::from_list(&[("ZZ", 1.0)]).unwrap();

    assert!(get_gradient(&circuit, &[], &operator).is_err());
    assert!(get_gradient(&circuit, &[("a", PI), ("b", PI)], &operator).is_err());
    assert!(get_gradient(&circuit, &[("a", PI)], &wider).is_err());
    let still = QuantumCircuit::from_qasm("qubit q; h q;").unwrap();
    assert!(get_gradient(&still, &[], &wider).is_err());
}

#[test]
fn an_array_and_a_complex_input_have_a_gradient_value_by_value() {
    let text = "input array[float, 2] a; input complex z; qubit q; \
                rx(a[0]) q; ry(a[1] * real(z)) q; rx(imag(z)) q;";
    let circuit = QuantumCircuit::from_qasm(text).unwrap();
    let operator = SparsePauliOp::from_list(&[("Z", 1.0)]).unwrap();
    let values = [
        ("a[0]", 0.3),
        ("a[1]", 0.7),
        ("real(z)", 1.1),
        ("imag(z)", -0.4),
    ];

    check_gradient(&circuit, &values, &operator);
}

#[test]
fn a_circuit_with_no_parameters_has_an_empty_gradient() {
    let circuit = QuantumCircuit::from_qasm("qubit q; h q;").unwrap();
    let operator = SparsePauliOp::from_list(&[("Z", 1.0)]).unwrap();

    assert!(get_gradient(&circuit, &[], &operator).unwrap().is_empty());
}
