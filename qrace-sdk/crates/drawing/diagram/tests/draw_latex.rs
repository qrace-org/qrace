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

//! Circuits are drawn as LaTeX that has a mark for all that is done. Compile a snapshot with
//! `pdflatex` to look at it.

mod utils;

use alqontrol_diagram::{LatexOptions, draw_latex};

use crate::utils::circuits::{
    BELL, BRANCHES, CONTROLS, HARDWARE_QUBITS, LONG, SWAP_BARRIER_RESET_DELAY, TWO_REGISTERS,
    evaluate,
};
use crate::utils::snapshots::assert_matches_snapshot;

const NAMES: &str = "qubit ψ; h ψ; qubit[2] my_reg; bit[3] my_bits; gate my_gate(a) t { rx(a) t; } \
    my_gate(pi) my_reg[0]; pow(0.5) @ x my_reg[1]; my_bits[0] = measure my_reg[0]; \
    my_bits[1] = measure my_reg[1]; if (my_bits <= 2) { x my_reg[0]; }";

#[test]
fn every_mark_is_drawn() {
    for (name, program) in [
        ("bell.tex", BELL),
        ("branches.tex", BRANCHES),
        ("controls.tex", CONTROLS),
        ("hardware_qubits.tex", HARDWARE_QUBITS),
        ("names.tex", NAMES),
        ("no_gates.tex", "qubit[2] q; bit c;"),
        ("swap_barrier_reset_delay.tex", SWAP_BARRIER_RESET_DELAY),
        ("two_registers.tex", TWO_REGISTERS),
    ] {
        let latex = draw_latex(&evaluate(program), &LatexOptions::default());

        assert_matches_snapshot(name, &latex);
    }
}

#[test]
fn a_circuit_with_no_wire_has_no_table() {
    let latex = draw_latex(&evaluate("gphase(0.3);"), &LatexOptions::default());

    assert!(!latex.contains(r"\begin{quantikz}"), "{latex}");
}

#[test]
fn a_circuit_of_more_columns_than_the_fold_goes_on_in_rows_below() {
    let latex = draw_latex(&evaluate(LONG), &LatexOptions { fold: Some(3) });
    let whole = draw_latex(&evaluate(LONG), &LatexOptions { fold: None });

    assert_matches_snapshot("folded.tex", &latex);
    assert_eq!(latex.matches(r"\begin{quantikz}").count(), 3);
    assert_eq!(whole.matches(r"\begin{quantikz}").count(), 1);
}
