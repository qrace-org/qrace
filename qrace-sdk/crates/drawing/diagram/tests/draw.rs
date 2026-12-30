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

//! Circuits are drawn as the text a terminal shows.

use qrace_sdk_diagram::{DrawOptions, draw};

/// The drawing of a program, on lines as long as the circuit.
fn draw_whole(text: &str) -> String {
    draw_folded(text, None)
}

fn draw_folded(text: &str, fold: Option<usize>) -> String {
    let program = qrace_control::qasm::parse(text).expect("a program that parses");
    let evaluation = qrace_sdk_evaluator::evaluate(&program).expect("a program that evaluates");
    draw(&evaluation, &DrawOptions { fold })
}

/// Lines as one text, each ended by a line break.
fn join(lines: &[&str]) -> String {
    let mut text = String::new();
    for line in lines {
        text.push_str(line);
        text.push('\n');
    }
    text
}

#[test]
fn a_bell_pair_is_drawn_with_its_measurements_into_a_register() {
    let drawing = draw_whole("qubit[2] q; bit[2] c; h q[0]; cx q[0], q[1]; c = measure q;");

    let expected = [
        "     ┌───┐     ┌─┐",
        "q_0: ┤ H ├──■──┤M├───",
        "     └───┘┌─┴─┐└╥┘┌─┐",
        "q_1: ─────┤ X ├─╫─┤M├",
        "          └───┘ ║ └╥┘",
        "c: 2/═══════════╩══╩═",
        "                0  1",
    ];
    assert_eq!(drawing, join(&expected));
}

#[test]
fn controls_are_dots_tied_to_their_gate_and_a_swap_is_two_crosses() {
    let drawing = draw_whole(
        "qubit[3] q; h q; ccx q[0], q[2], q[1]; swap q[0], q[2]; cswap q[1], q[0], q[2]; cz q[0], q[2];",
    );

    let expected = [
        "     ┌───┐",
        "q_0: ┤ H ├──■───X──X───■──",
        "     ├───┤┌─┴─┐ │  │   │",
        "q_1: ┤ H ├┤ X ├─┼──■───┼──",
        "     ├───┤└─┬─┘ │  │ ┌─┴─┐",
        "q_2: ┤ H ├──■───X──X─┤ Z ├",
        "     └───┘           └───┘",
    ];
    assert_eq!(drawing, join(&expected));
}

#[test]
fn angles_barriers_resets_and_a_second_register_are_drawn() {
    let drawing = draw_whole(
        "qubit[2] q; bit[2] c; bit[12] m;
         rz(pi/2) q[0]; h q[1]; sx q[0]; U(0.1, -pi, 2) q[1];
         barrier q; reset q[0]; measure q[1];
         m[11] = measure q[0]; c[1] = measure q[1];",
    );

    let expected = [
        "      ┌─────────┐    ┌────┐      ░      ┌─┐",
        " q_0: ┤ Rz(π/2) ├────┤ √X ├──────░──|0>─┤M├───",
        "      └──┬───┬──┘┌───┴────┴────┐ ░  ┌─┐ └╥┘┌─┐",
        " q_1: ───┤ H ├───┤ U(0.1,-π,2) ├─░──┤M├──╫─┤M├",
        "         └───┘   └─────────────┘ ░  └─┘  ║ └╥┘",
        " c: 2/═══════════════════════════════════╬══╩═",
        "                                         ║  1",
        "m: 12/═══════════════════════════════════╩════",
        "                                        11",
    ];
    assert_eq!(drawing, join(&expected));
}

#[test]
fn hardware_qubits_come_first_and_a_phase_of_the_circuit_is_said_above() {
    let drawing = draw_whole(
        "qubit a; qubit[2] r; bit flag;
         x $1; cx r[1], $0; barrier $0, r[0]; x a; gphase(pi/4); flag = measure a;",
    );

    let expected = [
        "global phase: π/4",
        "             ┌───┐  ░",
        "    $0: ─────┤ X ├──░─────",
        "        ┌───┐└─┬─┘  ░",
        "    $1: ┤ X ├──┼──────────",
        "        └───┘  │  ┌───┐┌─┐",
        "     a: ───────┼──┤ X ├┤M├",
        "               │  └───┘└╥┘",
        "   r_0: ───────┼────░───╫─",
        "               │    ░   ║",
        "   r_1: ───────■────────╫─",
        "                        ║",
        "flag: 1/════════════════╩═",
        "                        0",
    ];
    assert_eq!(drawing, join(&expected));
}

#[test]
fn a_circuit_that_does_nothing_is_its_wires() {
    let drawing = draw_whole("qubit[2] q; bit c;");

    let expected = ["q_0: ──", "", "q_1: ──", "", "c: 1/══"];
    assert_eq!(drawing, join(&expected));
    assert_eq!(draw_whole("int a = 1;"), "");
}

#[test]
fn a_circuit_wider_than_the_fold_goes_on_below() {
    let program = "qubit q; for int i in [0:5] { h q; }";

    let folded = draw_folded(program, Some(20));
    let whole = draw_whole(program);

    let expected = [
        "   ┌───┐┌───┐┌───┐»",
        "q: ┤ H ├┤ H ├┤ H ├»",
        "   └───┘└───┘└───┘»",
        "«   ┌───┐┌───┐┌───┐",
        "«q: ┤ H ├┤ H ├┤ H ├",
        "«   └───┘└───┘└───┘",
    ];
    assert_eq!(folded, join(&expected));
    assert_eq!(whole.lines().count(), 3);
}

#[test]
fn a_line_is_no_longer_than_the_fold_unless_one_column_is() {
    let wide = "qubit[2] q; for int i in [0:11] { h q[0]; cx q[0], q[1]; rx(0.5) q[1]; }";
    let boxes = "qubit q; for int i in [0:11] { h q; }";

    let folded = draw_folded(wide, Some(60));
    let narrow = draw_folded(boxes, Some(4));

    assert!(
        folded.lines().all(|line| line.chars().count() <= 60),
        "{folded}"
    );
    // A page has one column at least, however narrow the fold: 12 boxes of 3 lines.
    assert_eq!(narrow.lines().count(), 36);
}

#[test]
fn an_open_control_is_a_ring_and_a_modified_gate_has_the_name_of_what_it_became() {
    let drawing = draw_whole(
        "qubit[3] q; negctrl @ ctrl @ x q[0], q[2], q[1]; ctrl @ inv @ s q[0], q[1]; \
         pow(0.5) @ x q[2]; negctrl @ swap q[1], q[0], q[2]; inv @ U(pi, 0, pi) q[2];",
    );

    let expected = [
        "q_0: ──o──────■─────X────────────────",
        "     ┌─┴─┐ ┌──┴──┐  │",
        "q_1: ┤ X ├─┤ Sdg ├──o────────────────",
        "     └─┬─┘┌┴─────┴┐ │ ┌─────────────┐",
        "q_2: ──■──┤ X^0.5 ├─X─┤ U_dg(π,0,π) ├",
        "          └───────┘   └─────────────┘",
    ];
    assert_eq!(drawing, join(&expected));
}

/// Each box is as far left as its qubit allows, as a gate is.
#[test]
fn a_delay_is_a_box_on_each_of_its_qubits_with_how_long_it_lasts() {
    let drawing = draw_whole("qubit[2] q; h q[0]; delay[100ns] q; delay[2500ns] q[1];");

    let expected = [
        "          ┌───┐      ┌──────────────┐",
        "q_0: ─────┤ H ├──────┤ Delay(100ns) ├",
        "     ┌────┴───┴─────┐├──────────────┤",
        "q_1: ┤ Delay(100ns) ├┤ Delay(2.5us) ├",
        "     └──────────────┘└──────────────┘",
    ];
    assert_eq!(drawing, join(&expected));
}

#[test]
fn an_if_is_a_box_over_its_qubits_before_each_side_and_one_at_its_end() {
    let drawing = draw_whole(
        "qubit[3] q; bit[2] c; c[0] = measure q[0]; c[1] = measure q[1];
         if (c == 2) { x q[0]; } else { h q[1]; } x q[2];",
    );

    let expected = [
        "     ┌─┐   ┌───────────┐┌───┐┌──────┐     ┌─────┐",
        "q_0: ┤M├───┤           ├┤ X ├┤      ├─────┤     ├",
        "     └╥┘┌─┐│ If c == 2 │└───┘│ Else │┌───┐│ End │",
        "q_1: ─╫─┤M├┤           ├─────┤      ├┤ H ├┤     ├",
        "      ║ └╥┘└─────╥─────┘┌───┐└──────┘└───┘└─────┘",
        "q_2: ─╫──╫───────╫──────┤ X ├────────────────────",
        "      ║  ║       ║      └───┘",
        "c: 2/═╩══╩═══════■═══════════════════════════════",
        "      0  1",
    ];
    assert_eq!(drawing, join(&expected));
}

#[test]
fn an_if_in_an_if_is_drawn_between_its_boxes() {
    let drawing = draw_whole(
        "qubit q; bit[2] c; bit d; c[1] = measure q; d = measure q;
         if (c[1]) { if (!d) { x q; } h q; }",
    );

    let boxes = drawing.lines().nth(1).unwrap();
    assert_eq!(
        boxes,
        "  q: ┤M├┤M├┤ If c[1] ├┤ If !d ├┤ X ├┤ End ├┤ H ├┤ End ├"
    );
}

/// Neither value of a bit nor a phase is drawn on a wire, so there is nothing to put a box on.
#[test]
fn an_if_that_does_nothing_to_a_qubit_is_not_drawn() {
    let drawing = draw_whole("qubit q; bit[2] c; c[0] = measure q; if (c[0]) { c[1] = 1; }");

    assert!(!drawing.contains("If"), "{drawing}");
}

#[test]
fn a_condition_is_written_with_the_lowest_bit_first() {
    let cases = [
        ("c[2] && !c[0]", "If c[0] ++ c[2] == 2"),
        ("c[0] || c[1] || c[2]", "If c != 0"),
        ("c[0] ^ c[1]", "If c[0] ++ c[1] in {1, 2}"),
        ("int(c) > 4", "If c >= 5"),
        ("!c[1]", "If !c[1]"),
    ];

    for (condition, expected) in cases {
        let drawing = draw_whole(&format!(
            "qubit[3] q; bit[3] c; c = measure q; if ({condition}) {{ x q[0]; }}"
        ));

        assert!(drawing.contains(&format!("┤ {expected} ├")), "{drawing}");
    }
}
