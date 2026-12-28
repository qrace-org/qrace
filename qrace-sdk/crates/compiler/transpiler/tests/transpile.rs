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

use alqontrol_circuit::QuantumCircuit;
use alqontrol_transpiler::{FittedCircuit, Target, TranspileOptions, transpile};

const HEADER: &str = "OPENQASM 3.0;\ninclude \"stdgates.inc\";\n";
const BASIS: [&str; 4] = ["rx", "ry", "rz", "cz"];

fn get_row(num_qubits: usize) -> Target {
    let coupling_map: Vec<_> = (1..num_qubits).map(|qubit| (qubit - 1, qubit)).collect();
    Target::new(num_qubits, &coupling_map, &BASIS)
}

fn read(program: &str) -> QuantumCircuit {
    QuantumCircuit::from_qasm(program).unwrap()
}

fn fit(program: &str, target: &Target) -> FittedCircuit {
    let options = TranspileOptions {
        should_reset_qubits: false,
        ..TranspileOptions::default()
    };
    transpile(&read(program), target, &options).unwrap()
}

/// The statements of a fitted circuit after its version and its include.
fn get_body(fitted: &FittedCircuit) -> String {
    fitted
        .circuit
        .to_qasm()
        .strip_prefix(HEADER)
        .unwrap()
        .to_owned()
}

fn assert_is_refused(program: &str, target: &Target, options: &TranspileOptions, message: &str) {
    let error = transpile(&read(program), target, options).unwrap_err();
    assert!(error.message.contains(message), "{error}");
}

#[test]
fn half_a_turn_about_x_is_one_gate() {
    let fitted = fit("qubit q; x q;", &get_row(1));

    assert_eq!(get_body(&fitted), "rx(3.141592653589793) $0;\n");
}

#[test]
fn gates_that_undo_one_another_are_gone() {
    let program = "qubit[2] q; h q[0]; cx q[0], q[1]; cx q[0], q[1]; h q[0]; swap q[0], q[1]; \
                   swap q[1], q[0];";

    assert_eq!(get_body(&fit(program, &get_row(2))), "");
}

#[test]
fn a_barrier_keeps_the_gates_before_it_apart_from_those_after_it() {
    let program = "qubit[2] q; cx q[0], q[1]; barrier q; cx q[0], q[1];";

    assert_eq!(
        fit(program, &get_row(2)).circuit.count_ops().unwrap()["cz"],
        2
    );
}

#[test]
fn an_rz_before_a_measurement_is_left_out() {
    let fitted = fit("qubit q; bit c; rz(0.3) q; c = measure q;", &get_row(1));

    assert_eq!(get_body(&fitted), "bit c;\nc = measure $0;\n");
}

#[test]
fn what_is_no_gate_is_kept_on_the_qubits_it_was_on() {
    let program = "qubit[3] q; bit[2] c; bit flag; reset q[1]; delay[100ns] q[2]; flag = 1; \
                   c[1] = measure q[2];";
    let options = TranspileOptions {
        initial_layout: Some(vec![2, 0, 1]),
        should_reset_qubits: false,
        ..TranspileOptions::default()
    };

    let fitted = transpile(&read(program), &get_row(3), &options).unwrap();

    assert_eq!(
        get_body(&fitted),
        "bit[2] c;\nbit flag;\nreset $0;\ndelay[100ns] $1;\nflag = 1;\nc[1] = measure $1;\n"
    );
    assert_eq!(fitted.initial_layout, [2, 0, 1]);
    assert_eq!(fitted.final_layout, [2, 0, 1]);
}

#[test]
fn a_circuit_that_fits_as_it_is_has_no_swap() {
    let star = "qubit[4] q; cx q[3], q[0]; cx q[3], q[1]; cx q[3], q[2]; cx q[0], q[3];";
    let target = Target::new(5, &[(0, 1), (1, 2), (1, 4), (3, 4), (1, 3)], &BASIS);

    let fitted = fit(star, &target);

    assert_eq!(fitted.initial_layout[3], 1);
    assert_eq!(fitted.initial_layout, fitted.final_layout);
    assert_eq!(fitted.circuit.count_ops().unwrap()["cz"], 4);
}

#[test]
fn a_qubit_that_is_swapped_is_measured_where_it_then_is() {
    let program = "qubit[3] q; bit[3] c; cx q[0], q[1]; cx q[1], q[2]; cx q[2], q[0]; \
                   c = measure q;";

    let fitted = fit(program, &get_row(3));

    assert_ne!(fitted.initial_layout, fitted.final_layout);
    for (qubit, place) in fitted.final_layout.iter().enumerate() {
        let measurement = format!("c[{qubit}] = measure ${place};\n");
        assert!(get_body(&fitted).contains(&measurement));
    }
}

#[test]
fn qubits_that_meet_are_placed_where_couplings_join_them() {
    let ring = "qubit[3] q; cx q[0], q[1]; cx q[1], q[2]; cx q[2], q[0];";
    let target = Target::new(6, &[(1, 2), (3, 4), (4, 5)], &BASIS);

    let fitted = fit(ring, &target);

    for place in fitted.initial_layout {
        assert!([3, 4, 5].contains(&place));
    }
}

#[test]
fn a_circuit_of_no_qubits_fits_anything() {
    assert_eq!(
        get_body(&fit("bit c;", &Target::new(0, &[], &BASIS))),
        "bit c;\n"
    );
}

#[test]
fn a_circuit_that_does_not_fit_is_refused() {
    let default = TranspileOptions::default();
    let row = get_row(2);

    let too_many = "the circuit has 3 qubits, and the target 2";
    assert_is_refused("qubit[3] q;", &row, &default, too_many);
    let apart = Target::new(3, &[(0, 1)], &BASIS);
    let ring = "qubit[3] q; cx q[0], q[1]; cx q[1], q[2];";
    assert_is_refused(ring, &apart, &default, "no places are found on the target");
    let alone = Target::new(2, &[(0, 1)], &["ry", "rz"]);
    let pair = "qubit[2] q; cx q[0], q[1];";
    assert_is_refused(pair, &alone, &default, "neither 'cz' nor 'cx'");
    let calibrated = "qubit q; cal { } x q;";
    assert_is_refused(calibrated, &row, &default, "'cal' or 'defcal'");
    let parametrized = "input float theta; qubit q; rx(theta) q;";
    assert_is_refused(parametrized, &row, &default, "theta");
}

#[test]
fn a_branch_is_fitted_on_each_of_its_sides() {
    let program = "qubit q; bit c; c = measure q; if (c) { x q; x q; x q; } else { y q; }";

    let fitted = fit(program, &get_row(1));

    assert_eq!(
        get_body(&fitted),
        "bit c;\nc = measure $0;\nif (c) {\n    rx(3.141592653589793) $0;\n} else {\n    \
         ry(3.141592653589793) $0;\n}\n"
    );
}

#[test]
fn a_branch_that_comes_to_nothing_is_left_out() {
    let program = "qubit q; bit c; c = measure q; if (c) { x q; x q; }";

    assert_eq!(
        get_body(&fit(program, &get_row(1))),
        "bit c;\nc = measure $0;\n"
    );
}

#[test]
fn both_sides_of_a_branch_leave_each_qubit_in_one_place() {
    let program = "qubit[4] q; bit c; c = measure q[0]; if (c) { cx q[0], q[3]; }";
    let options = TranspileOptions {
        initial_layout: Some(vec![0, 1, 2, 3]),
        ..TranspileOptions::default()
    };

    let fitted = transpile(&read(program), &get_row(4), &options).unwrap();

    assert_eq!(fitted.final_layout, fitted.initial_layout);
}

#[test]
fn a_target_that_cannot_be_used_is_refused() {
    let default = TranspileOptions::default();
    let mut target = Target::new(2, &[(0, 1)], &["h", "cx"]);
    assert_is_refused(
        "qubit q;",
        &target,
        &default,
        "the gates of a target have 'rz'",
    );

    target = Target::new(2, &[(1, 1)], &BASIS);
    assert_is_refused("qubit q;", &target, &default, "couples qubit 1 to itself");

    target = Target::new(2, &[(0, 2)], &BASIS);
    assert_is_refused("qubit q;", &target, &default, "the target has no qubit 2");

    target.coupling_map.clear();
    target.qubits.push(2048);
    assert_is_refused(
        "qubit q;",
        &target,
        &default,
        "qubits up to 2047, and not 2048",
    );
}

#[test]
fn the_qubits_a_circuit_uses_are_reset_unless_it_resets_them_first() {
    let options = TranspileOptions::default();
    let program = "qubit[4] q; rx(pi) q[0]; rx(pi) q[1]; reset q[2]; rx(pi) q[2];";

    let fitted = transpile(&read(program), &get_row(4), &options).unwrap();
    let again = transpile(&fitted.circuit, &get_row(4), &options).unwrap();

    let text = fitted.circuit.to_qasm();
    assert!(
        text.contains("reset $0;\nreset $1;\nbarrier $0, $1;\n"),
        "{text}"
    );
    assert_eq!(text.matches("reset $2;").count(), 1);
    assert!(!text.contains("$3"), "{text}");
    assert_eq!(again.circuit.count_ops().unwrap()["reset"], 3);
}

#[test]
fn parts_of_a_circuit_are_placed_where_each_has_room() {
    let triangle = "cx q[0], q[1]; cx q[1], q[2]; cx q[0], q[2];";
    let beside_a_lone_qubit = Target::new(6, &[(1, 2), (2, 3), (3, 4), (4, 5)], &BASIS);
    let two_rows = Target::new(7, &[(0, 1), (1, 2), (3, 4), (4, 5), (5, 6)], &BASIS);

    for level in 1..=3 {
        let options = TranspileOptions {
            optimization_level: level,
            ..TranspileOptions::default()
        };
        let pair = read(&format!("qubit[5] q; {triangle} cx q[3], q[4];"));
        let row = read(&format!(
            "qubit[7] q; {triangle} cx q[3], q[4]; cx q[4], q[5]; cx q[5], q[6]; cx q[3], q[6];"
        ));

        assert!(transpile(&pair, &beside_a_lone_qubit, &options).is_ok());
        assert!(transpile(&row, &two_rows, &options).is_ok());
    }
}

#[test]
fn a_part_with_no_room_is_refused() {
    let target = Target::new(4, &[(0, 1), (2, 3)], &BASIS);
    let program = "qubit[3] q; cx q[0], q[1]; cx q[1], q[2];";

    let options = TranspileOptions::default();
    assert_is_refused(program, &target, &options, "no places are found");
}

#[test]
fn a_large_device_with_no_room_is_refused() {
    let mut pairs = Vec::new();
    for first in (0..1024).step_by(4) {
        pairs.extend([
            (first, first + 1),
            (first + 1, first + 2),
            (first + 2, first + 3),
        ]);
    }
    let target = Target::new(1024, &pairs, &BASIS);
    let mut program = "qubit[1022] q;".to_owned();
    for first in (0..768).step_by(3) {
        let (second, third) = (first + 1, first + 2);
        program += &format!("cx q[{first}], q[{second}]; cx q[{second}], q[{third}];");
    }
    for first in (768..1022).step_by(2) {
        program += &format!("cx q[{first}], q[{}];", first + 1);
    }

    let options = TranspileOptions::default();
    assert_is_refused(&program, &target, &options, "no places are found");
}

#[test]
fn a_target_with_a_qubit_twice_is_refused() {
    let mut target = get_row(3);
    target.qubits = vec![0, 0, 1, 2];

    let options = TranspileOptions::default();
    assert_is_refused("qubit q;", &target, &options, "has qubit 0 twice");
}

#[test]
fn a_calibration_in_a_block_is_refused() {
    let cal = "defcalgrammar \"openpulse\"; qubit q;";
    let options = TranspileOptions::default();
    for block in [
        "box { cal { } }",
        "if (true) { cal { } }",
        "for int i in [0:1] { while (false) { cal { } } }",
        "switch (1) { case 0 { } default { cal { } } }",
    ] {
        let program = format!("{cal} {block}");
        assert_is_refused(&program, &get_row(1), &options, "'cal' or 'defcal'");
    }
}

#[test]
fn options_that_cannot_be_used_are_refused() {
    let target = Target::new(4, &[(0, 1), (2, 3)], &BASIS);
    let pair = "qubit[2] q; cx q[0], q[1];";
    let get_options = |layout: &[usize]| TranspileOptions {
        initial_layout: Some(layout.to_vec()),
        ..TranspileOptions::default()
    };

    let level = TranspileOptions {
        optimization_level: 4,
        ..TranspileOptions::default()
    };
    assert_is_refused(pair, &target, &level, "0 to 3, and is given as 4");
    assert_is_refused(pair, &target, &get_options(&[0]), "places 1 qubits");
    assert_is_refused(pair, &target, &get_options(&[0, 4]), "uses qubit 4, which");
    assert_is_refused(pair, &target, &get_options(&[1, 1]), "uses qubit 1 twice");
    assert_is_refused(
        pair,
        &target,
        &get_options(&[1, 2]),
        "no couplings of the target join",
    );
}

#[test]
fn a_gate_with_too_many_controls_is_refused() {
    let qubits: Vec<String> = (0..66).map(|qubit| format!("q[{qubit}]")).collect();
    let program = format!("qubit[66] q; ctrl(65) @ x {};", qubits.join(", "));

    let default = TranspileOptions::default();
    assert_is_refused(&program, &get_row(66), &default, "64 controls at most");
}
