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

//! The gates of `qelib1.inc` that `stdgates.inc` lacks do what Qiskit says they do.

use std::f64::consts::FRAC_1_SQRT_2;

use alqontrol::{Complex64, QuantumCircuit, get_statevector};

const CLOSE: f64 = 1e-12;
const HEADER: &str = "OPENQASM 2.0; include \"qelib1.inc\";";

/// The state an OpenQASM 2 program leaves.
fn get_state(statements: &str) -> Vec<Complex64> {
    let circuit = QuantumCircuit::from_qasm(&format!("{HEADER} {statements}")).expect("a circuit");
    get_statevector(&circuit)
        .expect("a circuit with one state")
        .into_amplitudes()
}

fn assert_is_close(state: &[Complex64], expected: &[Complex64], statements: &str) {
    assert_eq!(state.len(), expected.len(), "{statements}");
    for (amplitude, wanted) in state.iter().zip(expected) {
        assert!(
            (amplitude - wanted).norm() < CLOSE,
            "{statements}\n{state:?}\n{expected:?}"
        );
    }
}

/// The statements that put the qubits of `q` at the bits of a number, with an X on each 1.
fn prepare(value: usize, num_qubits: usize) -> String {
    let mut statements = format!("qreg q[{num_qubits}];");
    for qubit in 0..num_qubits {
        if value >> qubit & 1 == 1 {
            statements.push_str(&format!(" x q[{qubit}];"));
        }
    }
    statements
}

/// Checks that a gate flips its last qubit where all the others are 1, and nowhere else.
/// `phases` has the values of the qubits that the gate also gives a phase, each with the
/// phase: any other value is given none.
fn assert_flips_last_where_others_are_1(
    call: &str,
    num_qubits: usize,
    phases: &[(usize, Complex64)],
) {
    let target_bit = 1 << (num_qubits - 1);
    let all_controls = target_bit - 1;
    for value in 0..1 << num_qubits {
        let statements = format!("{} {call};", prepare(value, num_qubits));
        let flipped = if value & all_controls == all_controls {
            value ^ target_bit
        } else {
            value
        };
        let mut expected = vec![Complex64::ZERO; 1 << num_qubits];
        expected[flipped] = find_phase(phases, value);

        assert_is_close(&get_state(&statements), &expected, &statements);
    }
}

/// The phase a gate gives a value of its qubits: the one listed for it, or none.
fn find_phase(phases: &[(usize, Complex64)], value: usize) -> Complex64 {
    for (phased, phase) in phases {
        if *phased == value {
            return *phase;
        }
    }
    Complex64::ONE
}

#[test]
fn the_gates_with_many_controls_flip_their_last_qubit_where_the_others_are_1() {
    assert_flips_last_where_others_are_1("c3x q[0], q[1], q[2], q[3]", 4, &[]);
    assert_flips_last_where_others_are_1("c4x q[0], q[1], q[2], q[3], q[4]", 5, &[]);
}

#[test]
fn the_simplified_gates_flip_as_the_full_ones_and_keep_their_phases() {
    let (minus, i) = (-Complex64::ONE, Complex64::I);

    // What the definitions of `qelib1.inc` give: a plain `ccx` or `c3x` in their place fails.
    let rccx_phases = [(0b011, i), (0b101, minus), (0b111, -i)];
    let rc3x_phases = [(0b0011, i), (0b1011, -i), (0b0111, minus)];
    assert_flips_last_where_others_are_1("rccx q[0], q[1], q[2]", 3, &rccx_phases);
    assert_flips_last_where_others_are_1("rc3x q[0], q[1], q[2], q[3]", 4, &rc3x_phases);
}

#[test]
fn the_gates_on_two_qubits_have_the_matrices_of_qiskit() {
    let zero = Complex64::ZERO;
    let half = Complex64::new(0.5, 0.0);
    let half_i = Complex64::new(0.0, 0.5);
    let turn = Complex64::from_polar(0.5, std::f64::consts::FRAC_PI_4);
    let cases = [
        (
            "qreg q[2]; rxx(pi/2) q[0], q[1];",
            vec![
                Complex64::new(FRAC_1_SQRT_2, 0.0),
                zero,
                zero,
                Complex64::new(0.0, -FRAC_1_SQRT_2),
            ],
        ),
        (
            "qreg q[2]; h q; rzz(pi/2) q[0], q[1];",
            vec![turn.conj(), turn, turn, turn.conj()],
        ),
        (
            "qreg q[2]; x q; cu1(pi/2) q[0], q[1];",
            vec![zero, zero, zero, Complex64::I],
        ),
        (
            "qreg q[2]; x q[0]; cu3(pi, 0, pi) q[0], q[1];",
            vec![zero, zero, zero, Complex64::ONE],
        ),
        (
            "qreg q[2]; x q[0]; csx q[0], q[1];",
            vec![zero, half + half_i, zero, half - half_i],
        ),
        (
            "qreg q[2]; csx q[0], q[1];",
            vec![Complex64::ONE, zero, zero, zero],
        ),
        ("qreg q[1]; sx q[0]; sxdg q[0];", vec![Complex64::ONE, zero]),
        ("qreg q[1]; u0(1) q[0];", vec![Complex64::ONE, zero]),
        (
            "qreg q[1]; u(pi/2, 0, pi) q[0];",
            vec![
                Complex64::new(FRAC_1_SQRT_2, 0.0),
                Complex64::new(FRAC_1_SQRT_2, 0.0),
            ],
        ),
    ];

    for (statements, expected) in cases {
        assert_is_close(&get_state(statements), &expected, statements);
    }
}

#[test]
fn three_controls_on_the_root_of_x_turn_the_last_qubit_half_way() {
    let statements = format!("{} c3sqrtx q[0], q[1], q[2], q[3];", prepare(0b0111, 4));
    let half = Complex64::new(0.5, 0.0);
    let half_i = Complex64::new(0.0, 0.5);

    let state = get_state(&statements);

    assert!((state[0b0111] - (half + half_i)).norm() < CLOSE);
    assert!((state[0b1111] - (half - half_i)).norm() < CLOSE);
}
