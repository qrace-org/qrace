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

//! Each gate does to a state what its matrix, written out here by hand, says.

mod utils;

use std::f64::consts::{FRAC_1_SQRT_2, PI};

use alqontrol_simulator::Complex64;
use utils::{assert_is_close, get_state};

const THETA: f64 = 0.7;
const PHI: f64 = -2.1;
const LAMBDA: f64 = 3.3;
const GAMMA: f64 = 0.4;

fn real(value: f64) -> Complex64 {
    Complex64::new(value, 0.0)
}

fn imaginary(value: f64) -> Complex64 {
    Complex64::new(0.0, value)
}

/// `e^(i angle)` times a length.
fn polar(length: f64, angle: f64) -> Complex64 {
    Complex64::from_polar(length, angle)
}

/// The two columns of a gate on one qubit: what it makes of 0, and of 1.
fn get_columns(gate: &str) -> [Vec<Complex64>; 2] {
    let of_zero = get_state(&format!("qubit q; {gate} q;"));
    let of_one = get_state(&format!("qubit q; x q; {gate} q;"));
    [of_zero, of_one]
}

fn assert_has_columns(gate: &str, of_zero: [Complex64; 2], of_one: [Complex64; 2]) {
    let columns = get_columns(gate);

    assert_is_close(&columns[0], &of_zero, gate);
    assert_is_close(&columns[1], &of_one, gate);
}

#[test]
fn the_gates_without_angles_are_their_matrices() {
    let (zero, one, i) = (real(0.0), real(1.0), imaginary(1.0));
    let half = real(FRAC_1_SQRT_2);

    assert_has_columns("x", [zero, one], [one, zero]);
    assert_has_columns("y", [zero, i], [-i, zero]);
    assert_has_columns("z", [one, zero], [zero, -one]);
    assert_has_columns("h", [half, half], [half, -half]);
    assert_has_columns("s", [one, zero], [zero, i]);
    assert_has_columns("sdg", [one, zero], [zero, -i]);
    assert_has_columns("t", [one, zero], [zero, polar(1.0, PI / 4.0)]);
    assert_has_columns("tdg", [one, zero], [zero, polar(1.0, -PI / 4.0)]);
    assert_has_columns("id", [one, zero], [zero, one]);
    let (same, other) = (Complex64::new(0.5, 0.5), Complex64::new(0.5, -0.5));
    assert_has_columns("sx", [same, other], [other, same]);
}

#[test]
fn the_rotations_are_their_matrices() {
    let (cos, sin) = ((THETA / 2.0).cos(), (THETA / 2.0).sin());
    let zero = real(0.0);

    assert_has_columns(
        &format!("rx({THETA})"),
        [real(cos), imaginary(-sin)],
        [imaginary(-sin), real(cos)],
    );
    assert_has_columns(
        &format!("ry({THETA})"),
        [real(cos), real(sin)],
        [real(-sin), real(cos)],
    );
    assert_has_columns(
        &format!("rz({THETA})"),
        [polar(1.0, -THETA / 2.0), zero],
        [zero, polar(1.0, THETA / 2.0)],
    );
    assert_has_columns(
        &format!("p({THETA})"),
        [real(1.0), zero],
        [zero, polar(1.0, THETA)],
    );
}

/// `U` is the matrix OpenQASM 3 gives it, which has a phase of half of theta more than the
/// `u3` of Qiskit.
#[test]
fn the_built_in_gate_is_the_matrix_of_the_specification() {
    let (cos, sin) = ((THETA / 2.0).cos(), (THETA / 2.0).sin());
    let phase = THETA / 2.0;

    assert_has_columns(
        &format!("U({THETA}, {PHI}, {LAMBDA})"),
        [polar(cos, phase), polar(sin, phase + PHI)],
        [
            -polar(sin, phase + LAMBDA),
            polar(cos, phase + PHI + LAMBDA),
        ],
    );
}

#[test]
fn a_controlled_gate_acts_only_where_its_control_is_1() {
    let (zero, one) = (real(0.0), real(1.0));
    let half = real(FRAC_1_SQRT_2);

    // The control is qubit 0, the lowest bit: the states are 00, 01, 10 and 11, read q[1] q[0].
    let untouched = get_state("qubit[2] q; ch q[0], q[1];");
    let turned = get_state("qubit[2] q; x q[0]; ch q[0], q[1];");

    assert_is_close(&untouched, &[one, zero, zero, zero], "ch on 00");
    assert_is_close(&turned, &[zero, half, zero, half], "ch on 01");
}

#[test]
fn a_controlled_u_is_the_matrix_of_qiskit_with_its_phase() {
    let (cos, sin) = ((THETA / 2.0).cos(), (THETA / 2.0).sin());
    let zero = real(0.0);
    let program = format!("qubit[2] q; x q[0]; cu({THETA}, {PHI}, {LAMBDA}, {GAMMA}) q[0], q[1];");

    let state = get_state(&program);

    let expected = [zero, polar(cos, GAMMA), zero, polar(sin, GAMMA + PHI)];
    assert_is_close(&state, &expected, &program);
}

/// The value of three qubits after a program, as the bits `q[2] q[1] q[0]`. Panics unless the
/// state is one value.
fn get_value(gates: &str) -> String {
    let state = get_state(&format!("qubit[3] q; {gates}"));
    let mut found = None;
    for (value, amplitude) in state.iter().enumerate() {
        if amplitude.norm() > 0.5 {
            assert_eq!(found, None, "{gates}");
            found = Some(format!("{value:03b}"));
        }
    }
    found.expect("a state that is one value")
}

#[test]
fn the_gates_that_move_bits_have_their_truth_tables() {
    let cases = [
        ("x q[0]; cx q[0], q[2];", "101"),
        ("x q[1]; cx q[0], q[2];", "010"),
        ("x q[0]; CX q[0], q[1];", "011"),
        ("x q[2]; swap q[2], q[0];", "001"),
        ("x q[0]; x q[1]; ccx q[0], q[1], q[2];", "111"),
        ("x q[0]; ccx q[0], q[1], q[2];", "001"),
        ("x q[0]; x q[1]; cswap q[0], q[1], q[2];", "101"),
        ("x q[1]; cswap q[0], q[1], q[2];", "010"),
    ];

    for (gates, expected) in cases {
        assert_eq!(get_value(gates), expected, "{gates}");
    }
}

#[test]
fn a_controlled_rotation_has_its_phase_and_a_global_phase_is_on_every_amplitude() {
    let (zero, half) = (real(0.0), FRAC_1_SQRT_2);
    let crz = format!("qubit[2] q; x q[0]; h q[1]; crz({THETA}) q[0], q[1];");
    let cp = format!("qubit[2] q; x q[0]; h q[1]; cp({THETA}) q[0], q[1];");
    let phased = format!("qubit q; h q; gphase({THETA});");

    assert_is_close(
        &get_state(&crz),
        &[
            zero,
            polar(half, -THETA / 2.0),
            zero,
            polar(half, THETA / 2.0),
        ],
        &crz,
    );
    assert_is_close(
        &get_state(&cp),
        &[zero, real(half), zero, polar(half, THETA)],
        &cp,
    );
    assert_is_close(
        &get_state(&phased),
        &[polar(half, THETA), polar(half, THETA)],
        &phased,
    );
}

#[test]
fn the_older_names_are_the_gates_they_were() {
    let zero = real(0.0);

    assert_has_columns(
        &format!("phase({THETA})"),
        [real(1.0), zero],
        [zero, polar(1.0, THETA)],
    );
    assert_has_columns(
        &format!("u1({THETA})"),
        [real(1.0), zero],
        [zero, polar(1.0, THETA)],
    );
    // `u3` and `u2` have a phase that makes their determinant 1.
    let (cos, sin) = ((THETA / 2.0).cos(), (THETA / 2.0).sin());
    let (sum, difference) = ((PHI + LAMBDA) / 2.0, (PHI - LAMBDA) / 2.0);
    assert_has_columns(
        &format!("u3({THETA}, {PHI}, {LAMBDA})"),
        [polar(cos, -sum), polar(sin, difference)],
        [-polar(sin, -difference), polar(cos, sum)],
    );
    assert_has_columns(
        &format!("u2({PHI}, {LAMBDA})"),
        [polar(FRAC_1_SQRT_2, -sum), polar(FRAC_1_SQRT_2, difference)],
        [
            -polar(FRAC_1_SQRT_2, -difference),
            polar(FRAC_1_SQRT_2, sum),
        ],
    );
}
