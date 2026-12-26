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

//! A gate under modifiers leaves the state that the same gates, written without them, leave.

mod utils;

use utils::{assert_is_close, get_state};

/// Three qubits in a state with no two amplitudes alike, and gates to put under modifiers.
const START: &str = "
    qubit[3] q;
    ry(0.7) q[0]; rz(0.3) q[0];
    ry(1.9) q[1]; rz(-1.2) q[1];
    ry(2.4) q[2]; rz(0.9) q[2];
    cx q[0], q[1]; cx q[1], q[2];
    gate pair(a) first, second { gphase(a); rx(a) first; cx first, second; t second; }
    gate nested first, second { ctrl @ inv @ s first, second; pow(2) @ t second; }
";

fn assert_are_same(modified: &str, plain: &str) {
    let state = get_state(&format!("{START}{modified}"));
    let expected = get_state(&format!("{START}{plain}"));

    assert_is_close(&state, &expected, modified);
}

#[test]
fn a_control_is_the_controlled_gate() {
    assert_are_same("ctrl @ x q[0], q[1];", "cx q[0], q[1];");
    assert_are_same("ctrl @ rx(0.4) q[2], q[0];", "crx(0.4) q[2], q[0];");
    assert_are_same("ctrl(2) @ x q[0], q[1], q[2];", "ccx q[0], q[1], q[2];");
    assert_are_same("ctrl @ ctrl @ x q[0], q[1], q[2];", "ccx q[0], q[1], q[2];");
    assert_are_same("ctrl @ cx q[2], q[1], q[0];", "ccx q[2], q[1], q[0];");
    assert_are_same("ctrl @ swap q[0], q[1], q[2];", "cswap q[0], q[1], q[2];");
}

#[test]
fn an_open_control_acts_where_its_qubit_is_0() {
    assert_are_same("negctrl @ x q[0], q[1];", "x q[0]; cx q[0], q[1]; x q[0];");
    assert_are_same(
        "negctrl @ ctrl @ x q[0], q[1], q[2];",
        "x q[0]; ccx q[0], q[1], q[2]; x q[0];",
    );
    assert_are_same(
        "negctrl @ swap q[2], q[0], q[1];",
        "x q[2]; cswap q[2], q[0], q[1]; x q[2];",
    );
}

#[test]
fn an_inverse_undoes_its_gate() {
    assert_are_same("inv @ s q[0];", "sdg q[0];");
    assert_are_same("inv @ rx(0.4) q[0];", "rx(-0.4) q[0];");
    assert_are_same("inv @ U(0.7, -2.1, 3.3) q[1];", "U(-0.7, -3.3, 2.1) q[1];");
    assert_are_same("inv @ inv @ t q[2];", "t q[2];");
    assert_are_same("U(0.7, -2.1, 3.3) q[1]; inv @ U(0.7, -2.1, 3.3) q[1];", "");
    assert_are_same("swap q[0], q[2]; inv @ swap q[0], q[2];", "");
}

#[test]
fn a_whole_power_repeats_its_gate_and_one_below_zero_its_inverse() {
    assert_are_same("pow(2) @ s q[0];", "z q[0];");
    assert_are_same("pow(3) @ t q[1];", "t q[1]; s q[1];");
    assert_are_same("pow(-1) @ t q[1];", "tdg q[1];");
    assert_are_same("pow(-2) @ t q[1];", "sdg q[1];");
    assert_are_same("pow(0) @ x q[0];", "");
    assert_are_same("pow(3) @ swap q[0], q[1];", "swap q[0], q[1];");
}

#[test]
fn a_phase_of_the_whole_state_is_part_of_the_gate_a_power_is_taken_of() {
    // The principal root of -X and then that of X are a quarter turn of phase and no gate.
    assert_are_same(
        "gate minus_x a { gphase(pi); x a; } pow(0.5) @ minus_x q[0]; sx q[0];",
        "gphase(pi / 2);",
    );
    assert_are_same(
        "ctrl @ pow(0.5) @ gphase(3 * pi) q[0];",
        "pow(0.5) @ ctrl @ gphase(3 * pi) q[0];",
    );
    assert_are_same("pow(0.5) @ gphase(3 * pi);", "gphase(pi / 2);");
}

#[test]
fn a_power_that_is_not_whole_is_the_principal_one() {
    assert_are_same("pow(0.5) @ z q[0];", "s q[0];");
    assert_are_same("pow(0.5) @ x q[0];", "sx q[0];");
    assert_are_same("pow(0.25) @ z q[2];", "t q[2];");
    assert_are_same("pow(0.5) @ cz q[0], q[1];", "cp(pi / 2) q[0], q[1];");
    assert_are_same("pow(0.5) @ h q[1]; pow(0.5) @ h q[1];", "h q[1];");
    assert_are_same("pow(-0.5) @ z q[0];", "sdg q[0];");
}

#[test]
fn a_controlled_phase_is_a_phase_gate_on_its_last_control() {
    assert_are_same("ctrl @ gphase(0.6) q[0];", "p(0.6) q[0];");
    assert_are_same("ctrl(2) @ gphase(0.6) q[0], q[1];", "cp(0.6) q[0], q[1];");
    assert_are_same(
        "negctrl @ gphase(0.6) q[0];",
        "x q[0]; p(0.6) q[0]; x q[0];",
    );
    assert_are_same(
        "negctrl @ ctrl @ gphase(0.6) q[0], q[1];",
        "x q[0]; cp(0.6) q[0], q[1]; x q[0];",
    );
    assert_are_same("inv @ gphase(0.6);", "gphase(-0.6);");
    assert_are_same("pow(3) @ gphase(0.2);", "gphase(0.6);");
}

#[test]
fn modifiers_are_applied_from_the_gate_outwards() {
    assert_are_same("inv @ pow(2) @ s q[0];", "z q[0];");
    assert_are_same("ctrl @ inv @ s q[0], q[1];", "cp(-pi / 2) q[0], q[1];");
    assert_are_same("inv @ ctrl @ s q[0], q[1];", "cp(-pi / 2) q[0], q[1];");
    assert_are_same("ctrl @ pow(0.5) @ z q[2], q[0];", "cp(pi / 2) q[2], q[0];");
    assert_are_same("pow(2) @ ctrl @ s q[2], q[0];", "cz q[2], q[0];");
}

#[test]
fn a_gate_a_program_defines_is_modified_as_a_whole() {
    assert_are_same("pair(0.4) q[0], q[1]; inv @ pair(0.4) q[0], q[1];", "");
    assert_are_same(
        "pow(2) @ pair(0.4) q[0], q[1];",
        "pair(0.4) q[0], q[1]; pair(0.4) q[0], q[1];",
    );
    assert_are_same(
        "ctrl @ pair(0.4) q[2], q[0], q[1];",
        "p(0.4) q[2]; crx(0.4) q[2], q[0]; ccx q[2], q[0], q[1]; cp(pi / 4) q[2], q[1];",
    );
    assert_are_same("nested q[0], q[1];", "cp(-pi / 2) q[0], q[1]; s q[1];");
    assert_are_same("nested q[0], q[1]; inv @ nested q[0], q[1];", "");
}
