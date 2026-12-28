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

use alqontrol_transpiler::Target;

const DRIVE: &str = r#""rxy": {"amp180": 0.1, "beta": 0.0, "duration": 2e-8},
    "clock_freqs": {"f01": 5e9}"#;
const FLUX: &str = r#""cz": {"square_amp": 0.1, "square_duration": 4e-8}"#;

/// An element with a name, and what is calibrated of it.
fn get_element(name: &str, calibrated: &str) -> String {
    format!(r#""{name}": {{"element_type": "BasicTransmonElement", {calibrated}}}"#)
}

/// An edge between two elements, and what is calibrated of it.
fn get_edge(parent: &str, child: &str, calibrated: &str) -> String {
    format!(
        r#""{parent}_{child}": {{"edge_type": "CompositeSquareEdge",
            "parent_element_name": "{parent}", "child_element_name": "{child}", {calibrated}}}"#
    )
}

fn get_config(elements: &[String], edges: &[String], rules: &str) -> String {
    format!(
        r#"{{"elements": {{{}}}, "edges": {{{}}}{rules}}}"#,
        elements.join(", "),
        edges.join(", ")
    )
}

#[test]
fn a_device_configuration_gives_its_qubits_couplings_and_gates() {
    let elements = ["q0", "q1", "q3"].map(|name| get_element(name, DRIVE));
    let edges = [get_edge("q3", "q1", FLUX), get_edge("q0", "q1", FLUX)];

    let target = Target::from_device_config(&get_config(&elements, &edges, "")).unwrap();

    assert_eq!(target.qubits, [0, 1, 3]);
    assert_eq!(target.coupling_map, [(0, 1), (1, 3)]);
    assert_eq!(target.basis_gates, ["rx", "ry", "rz", "cz"]);
}

#[test]
fn what_is_not_calibrated_is_left_out() {
    let elements = [
        get_element("q0", DRIVE),
        get_element("q1", DRIVE),
        get_element("q2", DRIVE),
        get_element("q3", r#""rxy": {"amp180": NaN, "duration": 2e-8}"#),
    ];
    let edges = [
        get_edge("q0", "q1", FLUX),
        get_edge(
            "q1",
            "q2",
            r#""cz": {"square_amp": NaN, "square_duration": 4e-8}"#,
        ),
        get_edge("q2", "q3", FLUX),
    ];

    let target = Target::from_device_config(&get_config(&elements, &edges, "")).unwrap();

    assert_eq!(target.qubits, [0, 1, 2]);
    assert_eq!(target.coupling_map, [(0, 1)]);
}

#[test]
fn program_rules_say_which_qubit_an_element_is() {
    let elements = ["left", "middle", "right"].map(|name| get_element(name, DRIVE));
    let edges = [
        get_edge("left", "middle", FLUX),
        get_edge("middle", "right", FLUX),
    ];
    let rules = r#", "program_rules": {"qubits": ["right", "middle"]}"#;

    let target = Target::from_device_config(&get_config(&elements, &edges, rules)).unwrap();

    assert_eq!(target.qubits, [0, 1]);
    assert_eq!(target.coupling_map, [(0, 1)]);
}

#[test]
fn a_qubit_needs_all_that_a_rotation_is_played_with() {
    let clock = r#""clock_freqs": {"f01": 5e9}"#;
    let elements = [
        get_element(
            "q0",
            &format!(r#""rxy": {{"amp180": 0.1, "duration": 2e-8}}, {clock}"#),
        ),
        get_element(
            "q1",
            r#""rxy": {"amp180": 0.1, "beta": 0.0, "duration": 2e-8}"#,
        ),
        get_element(
            "q2",
            &format!(r#""rxy": {{"samples": [[0.1, 0.0]]}}, {clock}"#),
        ),
    ];

    let target = Target::from_device_config(&get_config(&elements, &[], "")).unwrap();

    assert_eq!(target.qubits, [2]);
}

#[test]
fn a_coupling_is_one_whose_edge_rfqontrol_plays_both_ways_round() {
    let elements = ["q0", "q1", "q2", "q3"].map(|name| get_element(name, DRIVE));
    let rename = |edge: String, name: &str| edge.replacen("q2_q3", name, 1);
    let edges = [
        get_edge("q0", "q1", FLUX),
        get_edge("q1", "q0", r#""cz": {}"#),
        get_edge("q1", "q2", r#""cz": {}"#),
        get_edge("q2", "q1", r#""cz": {}"#),
        rename(get_edge("q2", "q3", FLUX), "a"),
        rename(get_edge("q2", "q3", FLUX), "b"),
    ];
    let named = [&edges[..], &[get_edge("q2", "q3", FLUX)]].concat();

    let target = Target::from_device_config(&get_config(&elements, &edges, "")).unwrap();
    let with_named = Target::from_device_config(&get_config(&elements, &named, "")).unwrap();

    assert!(target.coupling_map.is_empty(), "{target:?}");
    assert_eq!(with_named.coupling_map, [(2, 3)]);
}

#[test]
fn an_element_that_is_no_qubit_is_passed_over() {
    let elements = ["c0", "q0"].map(|name| get_element(name, DRIVE));

    let target = Target::from_device_config(&get_config(&elements, &[], "")).unwrap();

    assert_eq!(target.qubits, [0]);
}

#[test]
fn a_configuration_with_no_known_qubit_is_refused() {
    for name in ["left", "q03", "q"] {
        let config = get_config(&[get_element(name, DRIVE)], &[], "");

        let error = Target::from_device_config(&config).unwrap_err();

        assert!(
            error
                .message
                .contains("no element of the device configuration is named as a qubit"),
            "{error}"
        );
    }
    assert!(Target::from_device_config("{").is_err());
}
