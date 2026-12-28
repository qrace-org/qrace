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

//! A circuit is drawn through the public API alone.

use alqontrol::{
    DrawOptions, HistogramOptions, QuantumCircuit, SimulationOptions, SvgOptions, Theme, draw,
    draw_histogram_svg, draw_svg, simulate,
};

#[test]
fn a_circuit_that_is_built_is_drawn() {
    let mut circuit = QuantumCircuit::new(2, 0).unwrap();
    circuit.h(0).unwrap();
    circuit.cx(0, 1).unwrap();

    let drawing = draw(&circuit, &DrawOptions::default()).unwrap();

    let expected = [
        "     ┌───┐",
        "q_0: ┤ H ├──■──",
        "     └───┘┌─┴─┐",
        "q_1: ─────┤ X ├",
        "          └───┘",
        "",
    ];
    assert_eq!(drawing, expected.join("\n"));
}

#[test]
fn a_circuit_that_is_built_is_drawn_as_svg() {
    let mut circuit = QuantumCircuit::new(2, 0).unwrap();
    circuit.h(0).unwrap();
    circuit.cx(0, 1).unwrap();
    let dark = SvgOptions {
        theme: Theme::Dark,
        ..SvgOptions::default()
    };

    let light_drawing = draw_svg(&circuit, &SvgOptions::default()).unwrap();
    let dark_drawing = draw_svg(&circuit, &dark).unwrap();

    assert!(light_drawing.starts_with("<svg "), "{light_drawing}");
    assert!(light_drawing.ends_with("</svg>\n"), "{light_drawing}");
    for text in [">q_0<", ">q_1<", ">H<"] {
        assert!(light_drawing.contains(text), "{text} in {light_drawing}");
    }
    assert_ne!(dark_drawing, light_drawing);
}

#[test]
fn a_program_that_is_not_evaluated_yet_is_not_drawn() {
    let program = "qubit q; bit c; c = measure q; while (c) { h q; c = measure q; }";
    let circuit = QuantumCircuit::from_qasm(program).unwrap();

    assert!(draw(&circuit, &DrawOptions::default()).is_err());
    assert!(draw_svg(&circuit, &SvgOptions::default()).is_err());
}

#[test]
fn the_counts_of_a_run_are_drawn_as_a_histogram() {
    let mut circuit = QuantumCircuit::new(2, 2).unwrap();
    circuit.h(0).unwrap();
    circuit.cx(0, 1).unwrap();
    circuit.measure(0, 0).unwrap();
    circuit.measure(1, 1).unwrap();
    let result = simulate(&circuit, &SimulationOptions::default()).unwrap();

    let chart = draw_histogram_svg(&result.counts, &HistogramOptions::default());

    assert!(chart.starts_with("<svg "), "{chart}");
    for key in result.counts.keys() {
        assert!(chart.contains(&format!(">{key}<")), "{key} in {chart}");
    }
}
