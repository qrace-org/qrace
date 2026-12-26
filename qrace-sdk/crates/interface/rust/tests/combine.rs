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

use std::f64::consts::FRAC_1_SQRT_2;

use alqontrol::{
    Complex64, ErrorKind, QuantumCircuit, SimulationOptions, get_statevector, simulate,
};

/// A circuit that leaves three qubits in a state with eight different amplitudes.
const STATE: &str = "qubit[3] q; ry(0.4) q[0]; ry(0.9) q[1]; ry(1.3) q[2]; cx q[0], q[1]; \
                     rz(0.7) q[1]; cp(1.1) q[1], q[2]; rx(0.3) q[0];";
/// Gates that together need every rule there is for a gate's name and angles.
const GATES: [&str; 14] = [
    "s q[0]; t q[1]; sdg q[2]; tdg q[0];",
    "sx q[1];",
    "h q[0]; x q[1]; y q[2]; z q[0]; id q[1];",
    "p(0.3) q[0]; rx(0.4) q[1]; ry(0.5) q[2]; rz(0.6) q[0];",
    "U(0.3, 0.5, 0.7) q[1]; u3(0.2, 0.4, 0.6) q[0]; u2(0.1, 0.2) q[2];",
    "cx q[0], q[1]; cy q[1], q[2]; cz q[2], q[0]; ch q[0], q[2];",
    "cp(0.3) q[0], q[1]; crx(0.4) q[1], q[2]; cry(0.5) q[2], q[0]; crz(0.6) q[0], q[2];",
    "cu(0.3, 0.5, 0.7, 0.9) q[0], q[2];",
    "swap q[0], q[2]; cswap q[1], q[0], q[2]; ccx q[2], q[0], q[1];",
    "negctrl @ x q[0], q[1]; ctrl @ negctrl @ ry(0.5) q[0], q[1], q[2];",
    "negctrl @ swap q[0], q[1], q[2]; pow(0.5) @ y q[1];",
    "gphase(0.8);",
    "ctrl @ gphase(0.8) q[1]; barrier q[0], q[1]; delay[10ns] q[2];",
    "for int i in [0:1] { h q[i]; cx q[i], q[i + 1]; }",
];

fn read(program: &str) -> QuantumCircuit {
    QuantumCircuit::from_qasm(program).unwrap()
}

fn get_amplitudes(circuit: &QuantumCircuit) -> Vec<Complex64> {
    get_statevector(circuit).unwrap().amplitudes().to_vec()
}

fn assert_are_close(left: &[Complex64], right: &[Complex64], gates: &str) {
    assert_eq!(left.len(), right.len());
    for (left, right) in left.iter().zip(right) {
        assert!((left - right).norm() < 1e-9, "{gates}: {left} and {right}");
    }
}

#[test]
fn a_circuit_after_another_does_its_gates_on_the_qubits_given() {
    let state = read(STATE);
    for gates in GATES {
        let added = read(&format!("qubit[3] q; {gates}"));

        let first = state.compose(&added, &[], &[]).unwrap();
        let moved = state.compose(&added, &[2, 0, 1], &[]).unwrap();

        let expected = read(&format!("{STATE} {gates}"));
        let renamed = gates.replace("q[", "r[");
        let aliased = read(&format!("{STATE} let r = q[{{2, 0, 1}}]; {renamed}"));
        assert_are_close(&get_amplitudes(&first), &get_amplitudes(&expected), gates);
        assert_are_close(&get_amplitudes(&moved), &get_amplitudes(&aliased), gates);
    }
}

#[test]
fn an_inverse_undoes_a_circuit_with_its_phase() {
    let state = read(STATE);
    let expected = get_amplitudes(&state);
    for gates in GATES {
        let circuit = read(&format!("qubit[3] q; {gates}"));

        let done = state.compose(&circuit, &[], &[]).unwrap();
        let undone = done.compose(&circuit.inverse().unwrap(), &[], &[]);

        assert_are_close(&get_amplitudes(&undone.unwrap()), &expected, gates);
    }
}

#[test]
fn a_controlled_circuit_acts_where_its_controls_are_1() {
    let state = read(STATE);
    let unchanged = get_amplitudes(&state);
    for gates in GATES {
        let circuit = read(&format!("qubit[3] q; {gates}"));
        let changed = get_amplitudes(&state.compose(&circuit, &[], &[]).unwrap());

        // The controls are 1 and 0 or 1, so half of the state is changed.
        let start = read("qubit[5] q; x q[0]; h q[1];");
        let start = start.compose(&state, &[2, 3, 4], &[]).unwrap();
        let end = start.compose(&circuit.control(2).unwrap(), &[], &[]);
        let amplitudes = get_amplitudes(&end.unwrap());

        for value in 0..8 {
            let left = [amplitudes[value * 4 + 1], amplitudes[value * 4 + 3]];
            let right = [unchanged[value], changed[value]].map(|part| part * FRAC_1_SQRT_2);
            assert_are_close(&left, &right, gates);
        }
    }
}

#[test]
fn gates_keep_the_names_of_the_library() {
    let circuit = read("qubit[2] q; s q[0]; rx(0.5) q[1]; cx q[0], q[1]; swap q[0], q[1];");

    let inverse = circuit.inverse().unwrap().to_qasm();
    let controlled = circuit.control(1).unwrap().to_qasm();

    assert!(inverse.ends_with("swap q[0], q[1];\ncx q[0], q[1];\nrx(-0.5) q[1];\nsdg q[0];\n"));
    assert!(
        controlled.contains("qubit[1] control;\nqubit[2] q;\n"),
        "{controlled}"
    );
    assert!(controlled.contains("crx(0.5) control[0], q[1];\nccx control[0], q[0], q[1];\n"));
    assert!(controlled.ends_with("cswap control[0], q[0], q[1];\n"));
}

#[test]
fn a_circuit_is_controlled_again_and_on_hardware_qubits() {
    let circuit = read("bit q; x $1;");

    let twice = circuit.control(1).unwrap().control(1).unwrap();

    let program = twice.to_qasm();
    assert!(
        program.ends_with("ccx control_1[0], control[0], q_1[1];\n"),
        "{program}"
    );
}

#[test]
fn a_power_repeats_a_circuit_or_its_inverse() {
    let state = read(STATE);
    let turn = read("qubit[3] q; ry(0.2) q[0]; cx q[0], q[1];");

    for (exponent, gates) in [
        (0, ""),
        (
            3,
            "ry(0.2) q[0]; cx q[0], q[1]; ry(0.2) q[0]; cx q[0], q[1]; ry(0.2) q[0]; cx q[0], q[1];",
        ),
        (
            -2,
            "cx q[0], q[1]; ry(-0.2) q[0]; cx q[0], q[1]; ry(-0.2) q[0];",
        ),
    ] {
        let power = turn.power(exponent).unwrap();
        let done = state.compose(&power, &[], &[]).unwrap();
        let expected = read(&format!("{STATE} {gates}"));
        assert_are_close(&get_amplitudes(&done), &get_amplitudes(&expected), gates);
    }
    assert!(turn.power(i32::MAX).is_err());
}

#[test]
fn measurements_go_into_the_bits_given() {
    let flip = read("qubit q; bit[2] c; x q; c[1] = 1; c[0] = measure q;");
    let circuit = QuantumCircuit::new(2, 3).unwrap();

    let composed = circuit.compose(&flip, &[1], &[2, 0]).unwrap();

    let counts = simulate(&composed, &SimulationOptions::default())
        .unwrap()
        .counts;
    assert_eq!(counts.keys().collect::<Vec<_>>(), ["101"]);
}

#[test]
fn a_circuit_that_others_are_added_to_keeps_its_parameters() {
    let ansatz = read("input float theta; qubit q; rx(theta) q;");
    let change = read("qubit q; h q;");

    let circuit = ansatz.compose(&change, &[], &[]).unwrap();

    assert_eq!(circuit.parameters(), ["theta"]);
    assert!(change.compose(&ansatz, &[], &[]).is_err());
}

#[test]
fn what_cannot_be_combined_is_refused() {
    let pair = read("qubit[2] q; cx q[0], q[1];");
    let three = QuantumCircuit::new(3, 0).unwrap();
    let measured = read("qubit q; bit c; c = measure q;");
    let own_gate = read("gate x a { h a; } qubit[2] q;");

    let messages = [
        (
            three.compose(&pair, &[0], &[]),
            "has 2 qubits, and is given 1",
        ),
        (three.compose(&pair, &[1, 1], &[]), "both put on 1"),
        (three.compose(&pair, &[0, 3], &[]), "there is no qubit 3"),
        (three.compose(&measured, &[], &[]), "there is no bit 0"),
        (own_gate.compose(&pair, &[], &[]), "a gate 'x' of its own"),
        (measured.inverse(), "cannot be undone"),
        (measured.control(1), "cannot be controlled"),
        (pair.control(0), "1 control or more"),
        (pair.control(usize::MAX), "qubits at most"),
    ];
    for (result, message) in messages {
        let error = result.unwrap_err();
        assert!(error.message.contains(message), "{error}");
    }
}

#[test]
fn a_circuit_with_calibrations_keeps_them_or_is_refused() {
    let programs = [
        "defcalgrammar \"openpulse\"; qubit q; defcal x $0 { } x q;",
        "defcalgrammar \"openpulse\"; qubit q; box { cal { } } x q;",
    ];
    for program in programs {
        let calibrated = read(program);
        let plain = read("qubit q; x q;");

        for result in [
            calibrated.inverse(),
            calibrated.control(1),
            calibrated.power(2),
            plain.compose(&calibrated, &[], &[]),
        ] {
            assert_eq!(result.unwrap_err().kind, ErrorKind::Unsupported);
        }
        let composed = calibrated.compose(&plain, &[], &[]).unwrap();
        assert!(composed.has_calibrations());
    }
}

#[test]
fn nothing_is_added_after_an_end() {
    let flip = read("qubit q; x q;");
    for program in ["qubit q; end;", "qubit q; if (true) { end; }"] {
        let mut ended = read(program);

        let composed = ended.compose(&flip, &[], &[]).unwrap_err();
        let added = ended.x(0).unwrap_err();

        assert_eq!(composed.kind, ErrorKind::InvalidInput);
        assert_eq!(added.message, composed.message);
        assert_eq!(ended, read(program));
    }
    let ended_early = read("qubit q; h q; end; x q;");
    let composed = flip.compose(&ended_early, &[], &[]).unwrap();
    assert!(composed.to_qasm().ends_with("x q;\nh q;\n"));
}

#[test]
fn a_circuit_that_would_take_too_much_memory_is_refused() {
    let empty = read("qubit q;");
    let wide = read("qubit[2000] q; barrier q;");
    let long = read("qubit q; for int i in [1:1000] { x q; }");

    assert_eq!(empty.power(i32::MAX).unwrap().size().unwrap(), 0);
    for result in [
        wide.power(1_000_000),
        long.control(60_000),
        long.power(i32::MIN),
    ] {
        assert_eq!(result.unwrap_err().kind, ErrorKind::Unsupported);
    }
}
