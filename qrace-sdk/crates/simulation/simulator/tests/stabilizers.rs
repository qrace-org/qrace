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

//! Circuits of Clifford gates on more qubits than there are amplitudes for.

mod utils;

use alqontrol_observables::SparsePauliOp;
use alqontrol_simulator::{
    Counts, NoiseModel, Relaxation, SimulationOptions, get_expectation_value, get_statevector,
    simulate,
};
use utils::parse;

const SHOTS: u64 = 4000;
/// Fewer where each shot is played, which takes long without optimization.
const PLAYED_SHOTS: u64 = 500;
/// Statements of every kind that stabilizers can do, on qubits `a` and `b`.
const STATEMENTS: &[&str] = &[
    "h a;",
    "s a;",
    "sdg a;",
    "x a;",
    "y a;",
    "z a;",
    "sx a;",
    "id a;",
    "rx(pi / 2) a;",
    "ry(-pi / 2) a;",
    "rz(3 * pi / 2) a;",
    "p(pi) a;",
    "U(pi / 2, 0, pi) a;",
    "u2(0, pi / 2) a;",
    "cx a, b;",
    "cy a, b;",
    "cz a, b;",
    "swap a, b;",
    "negctrl @ x a, b;",
    "negctrl @ y a, b;",
    "ctrl @ rz(pi) a, b;",
    "ctrl @ ry(pi) a, b;",
    "ctrl @ gphase(pi / 2) a;",
    "cu(pi, 0, pi, -pi / 2) a, b;",
    "cp(pi) a, b;",
    "inv @ s a;",
    "pow(2) @ sx a;",
];

/// Numbers that look random, the same ones in every run.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (self.0 >> 33) as usize % sides
    }

    /// One of the statements, on two different qubits of `q`.
    fn get_statement(&mut self, num_qubits: usize) -> String {
        let a = self.roll(num_qubits);
        let b = (a + 1 + self.roll(num_qubits - 1)) % num_qubits;
        let statement = STATEMENTS[self.roll(STATEMENTS.len())];
        let statement = statement.replace(" a;", &format!(" q[{a}];"));
        let statement = statement.replace(" a,", &format!(" q[{a}],"));
        statement.replace(" b;", &format!(" q[{b}];"))
    }
}

fn count(text: &str, shots: u64, max_qubits: usize, noise: &NoiseModel) -> Counts {
    let options = SimulationOptions {
        shots,
        seed: Some(11),
        max_qubits,
        noise: noise.clone(),
    };
    simulate(&parse(text), &options).unwrap().counts
}

/// Checks that two counts of as many shots differ by no more than chance makes likely.
fn check_are_close(counts: &Counts, others: &Counts, text: &str) {
    for key in counts.keys().chain(others.keys()) {
        let count = counts.get(key).copied().unwrap_or(0);
        let other = others.get(key).copied().unwrap_or(0);
        // The spread of chance is about 16 at most, and the difference is of two counts.
        assert!(
            count.abs_diff(other) < 100,
            "{key}: {count} {other}\n{text}"
        );
    }
}

#[test]
fn a_circuit_counts_what_its_state_makes_likely() {
    let mut dice = Dice(1);
    for _ in 0..300 {
        let mut gates = String::from("qubit[4] q; bit[4] c;");
        for _ in 0..25 {
            gates += &dice.get_statement(4);
        }
        // Every qubit is used, so that none is left out.
        gates += "x q; x q;";
        let state = get_statevector(&parse(&gates)).unwrap();
        let mut expected = state.probabilities_dict();
        expected.retain(|_, probability| *probability > 1e-9);

        let text = format!("{gates} c = measure q;");
        let counts = count(&text, SHOTS, 1, &NoiseModel::default());

        let keys: Vec<&String> = counts.keys().collect();
        assert_eq!(keys, expected.keys().collect::<Vec<_>>(), "{text}");
        for (key, probability) in expected {
            let difference = counts[&key] as f64 - probability * SHOTS as f64;
            assert!(difference.abs() < 200.0, "{key}: {difference}\n{text}");
        }
    }
}

/// With gates after measurements, resets, an `if` and noise, each shot is played.
#[test]
fn a_circuit_that_is_played_shot_by_shot_counts_the_same_as_with_amplitudes() {
    let noise = NoiseModel {
        bit_flip: 0.01,
        phase_flip: 0.02,
        depolarizing: 0.03,
        depolarizing_two_qubit: 0.05,
        readout_0_as_1: 0.02,
        readout_1_as_0: 0.04,
        ..NoiseModel::default()
    };
    let mut dice = Dice(2);
    for round in 0..20 {
        let mut text = String::from("qubit[4] q; bit[4] c;");
        for place in 0..24 {
            text += &dice.get_statement(4);
            let (qubit, bit) = (dice.roll(4), dice.roll(4));
            match place % 8 {
                2 => text += &format!("c[{bit}] = measure q[{qubit}];"),
                4 => text += &format!("reset q[{qubit}];"),
                6 => {
                    let (one, other) = (dice.get_statement(4), dice.get_statement(4));
                    text += &format!("if (c[{bit}]) {{ {one} }} else {{ {other} }}");
                }
                _ => {}
            }
        }
        text += "x q; c[1] = measure q[1]; c[3] = measure q[3];";
        let noise = if round % 2 == 0 {
            NoiseModel::default()
        } else {
            noise.clone()
        };

        let counts = count(&text, PLAYED_SHOTS, 1, &noise);

        check_are_close(&counts, &count(&text, PLAYED_SHOTS, 28, &noise), &text);
    }
}

#[test]
fn a_thousand_qubits_are_measured_alike() {
    let text = "qubit[1000] q; bit[1000] c; h q[0];
        for int i in [0:998] { cx q[i], q[i + 1]; } c = measure q;";

    let counts = count(text, SHOTS, 28, &NoiseModel::default());

    assert_eq!(counts.len(), 2);
    assert!(counts[&"0".repeat(1000)].abs_diff(SHOTS / 2) < 200);
    assert!(counts.contains_key(&"1".repeat(1000)));
}

#[test]
fn a_large_circuit_with_another_gate_or_with_relaxation_is_refused() {
    let relaxation = Some(Relaxation {
        t1: 1.0,
        t2: 1.0,
        gate_seconds: 0.0,
    });
    let relaxing = NoiseModel {
        relaxation,
        ..NoiseModel::default()
    };
    for (statement, noise) in [
        ("t q[3];", NoiseModel::default()),
        ("rx(0.1) q[3];", NoiseModel::default()),
        ("ccx q[0], q[1], q[2];", NoiseModel::default()),
        ("ch q[0], q[1];", NoiseModel::default()),
        ("cp(pi / 2) q[0], q[1];", NoiseModel::default()),
        ("cswap q[0], q[1], q[2];", NoiseModel::default()),
        ("if (c) { t q[3]; }", NoiseModel::default()),
        ("h q[3];", relaxing),
    ] {
        let text = format!("qubit[40] q; bit c; h q; c = measure q[0]; {statement}");
        let options = SimulationOptions {
            noise,
            ..SimulationOptions::default()
        };

        let refusal = simulate(&parse(&text), &options).unwrap_err();

        assert!(refusal.message.contains("Clifford"), "{refusal}");
    }
}

/// Every string of Pauli matrices on some qubits, each with a number of its own.
fn get_every_pauli_string(num_qubits: usize) -> Vec<(String, f64)> {
    let mut labels = vec![String::new()];
    for _ in 0..num_qubits {
        labels = labels
            .iter()
            .flat_map(|label| ["I", "X", "Y", "Z"].map(|letter| format!("{label}{letter}")))
            .collect();
    }
    let numbers = (1..).map(|place| f64::from(place).sqrt());
    labels.into_iter().zip(numbers).collect()
}

fn get_operator(list: &[(String, f64)]) -> SparsePauliOp {
    let list: Vec<(&str, f64)> = list
        .iter()
        .map(|(label, number)| (label.as_str(), *number))
        .collect();
    SparsePauliOp::from_list(&list).unwrap()
}

#[test]
fn a_large_circuit_is_expected_to_measure_what_its_state_is() {
    let mut dice = Dice(2);
    let on_four = get_every_pauli_string(4);
    // The same strings on 40 qubits, of which 36 are not used.
    let on_forty: Vec<(String, f64)> = on_four
        .iter()
        .map(|(label, number)| ("I".repeat(18) + "Z" + &"I".repeat(17) + label, *number))
        .collect();
    let (on_four, on_forty) = (get_operator(&on_four), get_operator(&on_forty));
    for _ in 0..100 {
        let mut gates = String::new();
        for _ in 0..25 {
            gates += &dice.get_statement(4);
        }
        let state = get_statevector(&parse(&format!("qubit[4] q; {gates}"))).unwrap();
        let expected = state.expectation_value(&on_four).unwrap();

        let large = parse(&format!("qubit[40] q; {gates}"));
        let value = get_expectation_value(&large, &on_forty).unwrap();

        assert!(
            (value - expected).abs() < 1e-9,
            "{value} {expected}\n{gates}"
        );
    }
}

#[test]
fn a_small_circuit_with_any_gate_is_expected_to_measure_what_its_state_is() {
    let program = parse("qubit[2] q; ry(0.4) q[0]; t q[0]; cx q[0], q[1];");
    let operator = get_operator(&get_every_pauli_string(2));

    let value = get_expectation_value(&program, &operator).unwrap();

    let state = get_statevector(&program).unwrap();
    assert_eq!(value, state.expectation_value(&operator).unwrap());
}

#[test]
fn a_thousand_qubits_agree_with_the_strings_of_their_state() {
    let text = "qubit[1000] q; h q[0]; for int i in [0:998] { cx q[i], q[i + 1]; }";
    let program = parse(text);
    let on_others = "X".repeat(998);
    let cases = [
        ("X".repeat(1000), 1.0),
        (format!("YY{on_others}"), -1.0),
        (format!("ZZ{}", "I".repeat(998)), 1.0),
        (format!("Z{}", "I".repeat(999)), 0.0),
    ];

    for (label, expected) in cases {
        let operator = SparsePauliOp::from_list(&[(&label, 1.0)]).unwrap();
        assert_eq!(
            get_expectation_value(&program, &operator).unwrap(),
            expected
        );
    }
}

#[test]
fn a_circuit_with_no_state_or_too_large_a_one_has_no_expectation_value() {
    let cases = [
        (
            "qubit[29] q; t q[0];",
            29,
            "the circuit needs a state of 29 qubits",
        ),
        (
            "qubit[40] q; bit c; h q[0]; c = measure q[0];",
            40,
            "a circuit that measures",
        ),
        (
            "qubit[40] q; h q[0];",
            39,
            "the operator is on 39 qubits, and the circuit on 40",
        ),
    ];

    for (text, num_qubits, message) in cases {
        let operator = SparsePauliOp::from_list(&[(&"Z".repeat(num_qubits), 1.0)]).unwrap();
        let error = get_expectation_value(&parse(text), &operator).unwrap_err();
        assert!(error.message.starts_with(message), "{}", error.message);
    }
}
