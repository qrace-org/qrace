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

//! Circuits are drawn as SVG that is well formed and has a mark for all that is done.

use qrace::{SvgOptions, Theme, draw_svg};

use crate::utils::circuits::{
    BELL, BRANCHES, CONTROLS, HARDWARE_QUBITS, LONG, SWAP_BARRIER_RESET_DELAY, TWO_REGISTERS, read,
};
use crate::utils::snapshots::assert_matches_snapshot;
use crate::utils::xml::{Element, get_texts, read_drawing};

/// The ink of a light drawing, which the wires of its qubits are drawn in.
const LIGHT_INK: &str = "#191919";
/// The elements a drawing is made of: none runs a script or reads another file.
const ELEMENTS_DRAWN: [&str; 6] = ["svg", "rect", "line", "circle", "path", "text"];

fn draw_default(program: &str) -> String {
    draw_svg(&read(program), &SvgOptions::default()).unwrap()
}

fn draw_in_one_row(program: &str) -> String {
    let options = SvgOptions {
        fold: None,
        ..SvgOptions::default()
    };
    draw_svg(&read(program), &options).unwrap()
}

fn count_qubit_wires(elements: &[Element]) -> usize {
    elements
        .iter()
        .filter(|element| is_qubit_wire(element))
        .count()
}

/// A line drawn across the page in the ink of a light drawing is the wire of a qubit.
fn is_qubit_wire(element: &Element) -> bool {
    let is_across = element.get("y1") == element.get("y2");
    element.name == "line" && is_across && element.get("stroke") == LIGHT_INK
}

#[test]
fn a_bell_pair_is_drawn_with_its_measurements_into_a_register() {
    assert_matches_snapshot("bell.svg", &draw_default(BELL));
}

#[test]
fn an_if_is_boxes_with_a_dot_on_each_register_it_reads() {
    assert_matches_snapshot("branches.svg", &draw_default(BRANCHES));
}

#[test]
fn controls_open_controls_and_modified_gates_are_drawn() {
    assert_matches_snapshot("controls.svg", &draw_default(CONTROLS));
}

#[test]
fn a_swap_a_barrier_a_reset_and_a_delay_are_drawn() {
    assert_matches_snapshot(
        "swap_barrier_reset_delay.svg",
        &draw_default(SWAP_BARRIER_RESET_DELAY),
    );
}

#[test]
fn bits_in_two_registers_and_a_phase_of_the_circuit_are_drawn() {
    assert_matches_snapshot("two_registers.svg", &draw_default(TWO_REGISTERS));
}

#[test]
fn a_circuit_of_more_columns_than_the_fold_goes_on_in_rows_below() {
    let options = SvgOptions {
        fold: Some(3),
        ..SvgOptions::default()
    };

    let svg = draw_svg(&read(LONG), &options).unwrap();

    assert_matches_snapshot("folded.svg", &svg);
    let elements = read_drawing(&svg);
    // 9 columns are 3 rows, each with a wire for each of the 2 qubits.
    assert_eq!(count_qubit_wires(&elements), 6);
    let texts = get_texts(&elements, "text");
    assert_eq!(texts.iter().filter(|text| **text == "»").count(), 4);
    assert_eq!(texts.iter().filter(|text| **text == "«").count(), 4);
}

#[test]
fn a_drawing_is_no_wider_than_it_may_be_but_has_a_column_in_each_row() {
    let draw_within = |width: f64| {
        let options = SvgOptions {
            width: Some(width),
            ..SvgOptions::default()
        };
        read_drawing(&draw_svg(&read(LONG), &options).unwrap())
    };

    let narrow = draw_within(300.0);
    let narrowest = draw_within(1.0);
    let wide = draw_within(2000.0);

    let width: f64 = narrow[0].get("width").parse().unwrap();
    assert!(width <= 300.0, "{width}");
    assert!(count_qubit_wires(&narrow) > 2);
    // 9 columns on 2 qubits.
    assert_eq!(count_qubit_wires(&narrowest), 18);
    assert_eq!(wide, read_drawing(&draw_default(LONG)));
}

#[test]
fn a_drawing_that_fits_its_width_is_not_folded() {
    let unfolded = read_drawing(&draw_default(LONG));
    let options = SvgOptions {
        width: Some(unfolded[0].get("width").parse().unwrap()),
        ..SvgOptions::default()
    };

    let drawn = read_drawing(&draw_svg(&read(LONG), &options).unwrap());

    assert_eq!(drawn, unfolded);
}

#[test]
fn a_gate_has_the_colour_of_its_kind() {
    let elements = read_drawing(&draw_default(
        "qubit q; h q; x q; s q; rx(pi / 2) q; delay[100ns] q;",
    ));

    let mut edges = Vec::new();
    for element in &elements {
        if element.name == "rect" && !element.get("stroke").is_empty() {
            edges.push(element.get("stroke"));
        }
    }

    assert_eq!(
        edges,
        ["#821744", "#257de0", "#22775b", "#c67a10", "#666666"]
    );
}

#[test]
fn a_dark_drawing_has_the_marks_of_a_light_one_in_other_colours() {
    let options = SvgOptions {
        theme: Theme::Dark,
        ..SvgOptions::default()
    };

    let dark = draw_svg(&read(CONTROLS), &options).unwrap();

    assert_matches_snapshot("controls_dark.svg", &dark);
    let dark_elements = read_drawing(&dark);
    let light_elements = read_drawing(&draw_default(CONTROLS));
    assert_eq!(dark_elements.len(), light_elements.len());
    for (dark_element, light_element) in dark_elements.iter().zip(&light_elements) {
        assert_eq!(dark_element.name, light_element.name);
        assert_eq!(dark_element.text, light_element.text);
    }
    assert_eq!(dark_elements[1].get("fill"), "#191919");
    assert_eq!(light_elements[1].get("fill"), "#ffffff");
}

#[test]
fn every_drawing_is_one_svg_element_that_is_well_formed_and_needs_no_other_file() {
    let programs = [
        BELL,
        CONTROLS,
        SWAP_BARRIER_RESET_DELAY,
        TWO_REGISTERS,
        LONG,
        HARDWARE_QUBITS,
        "qubit[2] q; bit c;",
        "int a = 1;",
    ];

    for program in programs {
        let svg = draw_default(program);

        let elements = read_drawing(&svg);
        let root = &elements[0];
        assert_eq!(root.name, "svg", "{program}");
        assert_eq!(root.get("xmlns"), "http://www.w3.org/2000/svg");
        assert!(root.get("viewBox").starts_with("0 0 "), "{program}");
        for element in &elements {
            assert!(
                ELEMENTS_DRAWN.contains(&element.name.as_str()),
                "<{}> in {program}",
                element.name
            );
            assert_eq!(element.get("href"), "", "{program}");
            assert_eq!(element.get("style"), "", "{program}");
        }
    }
}

#[test]
fn a_qubit_has_one_wire_and_a_register_of_bits_a_double_one() {
    let elements = read_drawing(&draw_default(HARDWARE_QUBITS));

    assert_eq!(count_qubit_wires(&elements), 5);
    let texts = get_texts(&elements, "text");
    assert_eq!(texts[..6], ["$0", "$1", "a", "r_0", "r_1", "flag"]);
}

#[test]
fn a_circuit_that_does_nothing_is_its_wires_and_their_names() {
    let elements = read_drawing(&draw_default("qubit[2] q; bit c;"));

    assert_eq!(count_qubit_wires(&elements), 2);
    assert_eq!(get_texts(&elements, "text"), ["q_0", "q_1", "c", "1"]);
}

#[test]
fn a_gate_has_its_label_and_a_controlled_x_has_none() {
    let elements = read_drawing(&draw_default(CONTROLS));

    let texts = get_texts(&elements, "text");
    for label in ["Sdg", "X^0.5", "U_dg(π,0,π)", "Rx(π/2)", "Z"] {
        assert!(texts.contains(&label), "{label} in {texts:?}");
    }
    assert!(!texts.contains(&"X"), "{texts:?}");
}

#[test]
fn a_measurement_says_which_bit_of_its_register_it_is_read_into() {
    let elements = read_drawing(&draw_default(TWO_REGISTERS));

    let texts = get_texts(&elements, "text");
    assert!(texts.contains(&"11"), "{texts:?}");
    assert!(texts.contains(&"global phase: π/4"), "{texts:?}");
    assert!(texts.contains(&"|0⟩"), "{texts:?}");
}

#[test]
fn a_scale_changes_the_size_a_drawing_is_shown_at_and_nothing_of_the_drawing() {
    let options = SvgOptions {
        scale: 2.0,
        ..SvgOptions::default()
    };

    let doubled = read_drawing(&draw_svg(&read(BELL), &options).unwrap());
    let plain = read_drawing(&draw_default(BELL));

    let width: f64 = plain[0].get("width").parse().unwrap();
    let doubled_width: f64 = doubled[0].get("width").parse().unwrap();
    assert_eq!(doubled_width, 2.0 * width);
    assert_eq!(doubled[0].get("viewBox"), plain[0].get("viewBox"));
    assert_eq!(doubled[1..], plain[1..]);
}

#[test]
fn a_circuit_in_one_row_is_as_wide_as_all_its_columns() {
    let whole = read_drawing(&draw_in_one_row(LONG));

    assert_eq!(count_qubit_wires(&whole), 2);
    assert!(!get_texts(&whole, "text").contains(&"»"));
}
