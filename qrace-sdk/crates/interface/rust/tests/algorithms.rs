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

//! Ready-made circuits do what the mathematics of each algorithm says.

use std::f64::consts::{PI, TAU};

use alqontrol::{
    Complex64, Entanglement, ErrorKind, QuantumCircuit, SparsePauliOp, adder, efficient_su2,
    get_statevector, grover_operator, grover_oracle, multiplier, optimal_num_iterations,
    phase_estimation, prepare_state, qaoa_ansatz, qft, real_amplitudes,
};

/// A circuit that leaves its qubits as the number `value`, qubit 0 its lowest bit.
fn get_number_circuit(num_qubits: usize, value: usize) -> QuantumCircuit {
    let mut circuit = QuantumCircuit::new(num_qubits, 0).unwrap();
    for qubit in 0..num_qubits {
        if value >> qubit & 1 == 1 {
            circuit.x(qubit).unwrap();
        }
    }
    circuit
}

/// How likely each number is that the first `count` qubits make.
fn get_probabilities_of_first(circuit: &QuantumCircuit, count: usize) -> Vec<f64> {
    let mut probabilities = vec![0.0; 1 << count];
    let state = get_statevector(circuit).unwrap();
    for (value, probability) in state.probabilities().iter().enumerate() {
        probabilities[value % (1 << count)] += probability;
    }
    probabilities
}

#[test]
fn a_fourier_transform_has_the_amplitudes_of_its_definition() {
    for num_qubits in 1..=5 {
        let size = 1 << num_qubits;
        for value in 0..size {
            let circuit = get_number_circuit(num_qubits, value)
                .compose(&qft(num_qubits).unwrap(), &[], &[])
                .unwrap();

            let state = get_statevector(&circuit).unwrap();

            for (index, amplitude) in state.amplitudes().iter().enumerate() {
                let angle = TAU * (value * index) as f64 / size as f64;
                let expected = Complex64::from_polar(1.0 / (size as f64).sqrt(), angle);
                assert!(
                    (amplitude - expected).norm() < 1e-12,
                    "{num_qubits} qubits at {value}: {amplitude} at {index}, not {expected}"
                );
            }
        }
    }
}

#[test]
fn a_fourier_transform_too_large_to_write_is_refused() {
    assert_eq!(qft(1_000_000).unwrap_err().kind, ErrorKind::Unsupported);
}

#[test]
fn a_phase_that_the_evaluation_qubits_can_hold_is_measured_for_sure() {
    for number in 0..16 {
        let mut turn = QuantumCircuit::new(1, 0).unwrap();
        turn.p(TAU * number as f64 / 16.0, 0).unwrap();
        let mut circuit = QuantumCircuit::new(5, 0).unwrap();
        circuit.x(4).unwrap();

        let circuit = circuit
            .compose(&phase_estimation(4, &turn).unwrap(), &[], &[])
            .unwrap();

        let probabilities = get_probabilities_of_first(&circuit, 4);
        assert!((probabilities[number] - 1.0).abs() < 1e-9, "{number}");
    }
}

/// `rz` turns the state 1 by half its angle: a phase of the whole circuit, which shows once it
/// is controlled.
#[test]
fn a_phase_between_two_numbers_is_most_likely_one_of_them() {
    let mut turn = QuantumCircuit::new(1, 0).unwrap();
    turn.rz(2.0 * TAU * 0.3, 0).unwrap();
    let mut circuit = QuantumCircuit::new(6, 0).unwrap();
    circuit.x(5).unwrap();

    let circuit = circuit
        .compose(&phase_estimation(5, &turn).unwrap(), &[], &[])
        .unwrap();

    // 0.3 of a turn is 9.6 of 32.
    let probabilities = get_probabilities_of_first(&circuit, 5);
    assert!(probabilities[10] > 0.5, "{probabilities:?}");
    assert!(probabilities[9] + probabilities[10] > 8.0 / (PI * PI));
}

#[test]
fn phase_estimation_needs_an_evaluation_qubit_and_a_circuit_that_can_be_controlled() {
    let mut measuring = QuantumCircuit::new(1, 1).unwrap();
    measuring.measure(0, 0).unwrap();

    for refused in [
        phase_estimation(0, &qft(1).unwrap()),
        phase_estimation(31, &qft(1).unwrap()),
        phase_estimation(2, &measuring),
    ] {
        assert_eq!(refused.unwrap_err().kind, ErrorKind::InvalidInput);
    }
}

/// Every value of the qubits alike.
fn get_even_state(num_qubits: usize) -> QuantumCircuit {
    let mut circuit = QuantumCircuit::new(num_qubits, 0).unwrap();
    for qubit in 0..num_qubits {
        circuit.h(qubit).unwrap();
    }
    circuit
}

#[test]
fn an_oracle_turns_the_sign_of_the_marked_values_alone() {
    let marked = ["011", "100"];
    let circuit = get_even_state(3)
        .compose(&grover_oracle(&marked).unwrap(), &[], &[])
        .unwrap();

    let state = get_statevector(&circuit).unwrap();

    for (value, amplitude) in state.amplitudes().iter().enumerate() {
        let is_marked = marked.contains(&format!("{value:03b}").as_str());
        let expected = if is_marked { -1.0 } else { 1.0 } / 8_f64.sqrt();
        assert!((amplitude - expected).norm() < 1e-12, "{value}");
    }
}

/// After `k` steps a marked value is measured with a chance of `sin²((2k + 1)·θ)`, where
/// `sin²(θ)` is that of the start.
#[test]
fn each_step_of_a_search_turns_the_state_as_far_as_the_mathematics_says() {
    for marked in [&["10110"][..], &["00000", "11111", "01010"]] {
        let step = grover_operator(&grover_oracle(marked).unwrap(), None).unwrap();
        let turn = (marked.len() as f64 / 32.0).sqrt().asin();

        for steps in 0..=6 {
            let circuit = get_even_state(5)
                .compose(&step.power(steps).unwrap(), &[], &[])
                .unwrap();

            let state = get_statevector(&circuit).unwrap().probabilities_dict();
            let found: f64 = marked.iter().map(|value| state[*value]).sum();
            let expected = (f64::from(2 * steps + 1) * turn).sin().powi(2);
            assert!((found - expected).abs() < 1e-12, "{marked:?} at {steps}");
        }
    }
}

/// The search is counted in advance by estimating the phase of its step, which is right only if
/// the step has the sign it should.
#[test]
fn the_phase_of_a_step_tells_how_likely_the_start_is_to_be_right() {
    let mut start = QuantumCircuit::new(1, 0).unwrap();
    start.ry(2.0 * PI / 8.0, 0).unwrap();
    let step = grover_operator(&grover_oracle(&["1"]).unwrap(), Some(&start)).unwrap();
    let circuit = QuantumCircuit::new(4, 0)
        .unwrap()
        .compose(&start, &[3], &[])
        .unwrap()
        .compose(&phase_estimation(3, &step).unwrap(), &[], &[])
        .unwrap();

    let probabilities = get_probabilities_of_first(&circuit, 3);

    // The step turns the state by 2·π/8 one way or the other: 1/8 or 7/8 of a turn.
    assert!((probabilities[1] - 0.5).abs() < 1e-9, "{probabilities:?}");
    assert!((probabilities[7] - 0.5).abs() < 1e-9, "{probabilities:?}");
}

#[test]
fn the_best_number_of_steps_is_better_than_one_more_or_one_less() {
    let get_chance = |steps: f64, turn: f64| ((2.0 * steps + 1.0) * turn).sin().powi(2);
    for num_qubits in 2..=12 {
        for num_solutions in [1, 2, 3] {
            let steps = optimal_num_iterations(num_solutions, num_qubits).unwrap();
            let turn = (num_solutions as f64 / f64::from(1 << num_qubits))
                .sqrt()
                .asin();
            let best = get_chance(f64::from(steps), turn);
            assert!(best >= get_chance(f64::from(steps) + 1.0, turn) - 1e-12);
            assert!(best >= get_chance(f64::from(steps) - 1.0, turn) - 1e-12);
        }
    }
    assert_eq!(optimal_num_iterations(1, 20).unwrap(), 804);
}

#[test]
fn a_search_that_makes_no_sense_is_refused() {
    let oracle = grover_oracle(&["01"]).unwrap();

    for refused in [
        grover_oracle(&[]),
        grover_oracle(&[""]),
        grover_oracle(&["0é"]),
        grover_oracle(&["01", "011"]),
        grover_oracle(&["01", "01"]),
        grover_operator(&oracle, Some(&qft(3).unwrap())),
    ] {
        assert_eq!(refused.unwrap_err().kind, ErrorKind::InvalidInput);
    }
    for (num_solutions, num_qubits) in [(0, 3), (9, 3)] {
        let refusal = optimal_num_iterations(num_solutions, num_qubits).unwrap_err();
        assert_eq!(refusal.kind, ErrorKind::InvalidInput);
    }
    let refusal = optimal_num_iterations(1, 200).unwrap_err();
    assert_eq!(refusal.kind, ErrorKind::Unsupported);
}

/// The circuit with a value for each parameter, no two the same.
fn give_values(circuit: &QuantumCircuit) -> (QuantumCircuit, Vec<f64>) {
    let names = circuit.parameters();
    let values: Vec<f64> = (0..names.len())
        .map(|index| 0.3 + 0.7 * index as f64)
        .collect();
    let pairs: Vec<(&str, f64)> = names
        .iter()
        .map(String::as_str)
        .zip(values.iter().copied())
        .collect();
    (circuit.assign_parameters(&pairs).unwrap(), values)
}

/// Adds a gate of one name to each qubit, each with an angle of its own.
fn add_layer(circuit: &mut QuantumCircuit, gate: &str, angles: &[f64]) {
    for (qubit, angle) in angles.iter().enumerate() {
        circuit.append(gate, &[*angle], &[qubit]).unwrap();
    }
}

#[test]
fn an_ansatz_is_layers_of_turns_with_the_qubits_tied_between_them() {
    let ansatz = efficient_su2(3, Entanglement::ReverseLinear, 1).unwrap();
    let mut expected = QuantumCircuit::new(3, 0).unwrap();
    let (bound, values) = give_values(&ansatz);
    add_layer(&mut expected, "ry", &values[0..3]);
    add_layer(&mut expected, "rz", &values[3..6]);
    expected.cx(1, 2).unwrap();
    expected.cx(0, 1).unwrap();
    add_layer(&mut expected, "ry", &values[6..9]);
    add_layer(&mut expected, "rz", &values[9..12]);

    assert_eq!(ansatz.parameters()[..2], ["theta_0", "theta_1"]);
    assert_eq!(
        bound.evaluate().unwrap().instructions,
        expected.evaluate().unwrap().instructions
    );
}

#[test]
fn real_amplitudes_are_real_and_tied_from_the_last_pair_they_are_as_tied_in_full() {
    let get_amplitudes = |entanglement| {
        let ansatz = real_amplitudes(4, entanglement, 2).unwrap();
        assert_eq!(ansatz.parameters().len(), 12);
        get_statevector(&give_values(&ansatz).0)
            .unwrap()
            .into_amplitudes()
    };

    let full = get_amplitudes(Entanglement::Full);
    let reverse = get_amplitudes(Entanglement::ReverseLinear);

    for (first, second) in full.iter().zip(&reverse) {
        assert!(first.im.abs() < 1e-12);
        assert!((first - second).norm() < 1e-12);
    }
}

#[test]
fn a_ring_of_two_qubits_is_one_pair() {
    let get_ties = |num_qubits| {
        let ansatz = real_amplitudes(num_qubits, Entanglement::Circular, 1).unwrap();
        let ops = give_values(&ansatz).0.count_ops().unwrap();
        ops.get("cx").copied().unwrap_or(0)
    };

    assert_eq!([get_ties(1), get_ties(2), get_ties(3)], [0, 1, 3]);
}

/// What a Pauli string, qubit 0 last, makes of a state.
fn apply_pauli(label: &str, state: &[Complex64]) -> Vec<Complex64> {
    let mut applied = vec![Complex64::ZERO; state.len()];
    for (value, amplitude) in state.iter().enumerate() {
        let mut target = value;
        let mut factor = Complex64::ONE;
        for (qubit, letter) in label.chars().rev().enumerate() {
            let sign = if value >> qubit & 1 == 1 { -1.0 } else { 1.0 };
            match letter {
                'X' => target ^= 1 << qubit,
                'Y' => {
                    target ^= 1 << qubit;
                    factor *= Complex64::I * sign;
                }
                'Z' => factor *= sign,
                _ => {}
            }
        }
        applied[target] += factor * amplitude;
    }
    applied
}

/// `e^(-i·angle·P)` on a state, which is `cos(angle) - i·sin(angle)·P`.
fn evolve(label: &str, angle: f64, state: &[Complex64]) -> Vec<Complex64> {
    let applied = apply_pauli(label, state);
    let mix = |(before, after): (&Complex64, &Complex64)| {
        before * angle.cos() - Complex64::I * after * angle.sin()
    };
    state.iter().zip(&applied).map(mix).collect()
}

#[test]
fn a_qaoa_ansatz_evolves_under_its_cost_and_its_mixer_in_turn() {
    let terms = [
        ("ZZI", 1.0),
        ("IZZ", -0.5),
        ("XIY", 0.25),
        ("YXZ", 1e-3),
        ("III", 2.0),
        ("IZI", -1.5),
    ];
    let cost = SparsePauliOp::from_list(&terms).unwrap();
    let ansatz = qaoa_ansatz(&cost, 2).unwrap();
    assert_eq!(
        ansatz.parameters(),
        ["beta_0", "beta_1", "gamma_0", "gamma_1"]
    );
    let (bound, values) = give_values(&ansatz);

    let state = get_statevector(&bound).unwrap().into_amplitudes();

    let mut expected = vec![Complex64::from(1.0 / 8_f64.sqrt()); 8];
    for layer in 0..2 {
        for (label, coefficient) in terms {
            expected = evolve(label, values[2 + layer] * coefficient, &expected);
        }
        for label in ["IIX", "IXI", "XII"] {
            expected = evolve(label, values[layer], &expected);
        }
    }
    for (amplitude, expected) in state.iter().zip(&expected) {
        assert!((amplitude - expected).norm() < 1e-12);
    }
}

#[test]
fn an_ansatz_on_no_qubit_or_with_too_many_gates_is_refused() {
    let cost = SparsePauliOp::from_list(&[("ZZ", 1.0)]).unwrap();
    let get_kind = |ansatz: alqontrol::Result<QuantumCircuit>| ansatz.unwrap_err().kind;

    let none = real_amplitudes(0, Entanglement::Linear, 1);
    assert_eq!(get_kind(none), ErrorKind::InvalidInput);
    for refused in [
        real_amplitudes(2, Entanglement::Linear, usize::MAX),
        efficient_su2(50_000, Entanglement::Full, 1),
        real_amplitudes(usize::MAX, Entanglement::Linear, 0),
        qaoa_ansatz(&cost, usize::MAX),
    ] {
        assert_eq!(get_kind(refused), ErrorKind::Unsupported);
    }
}

/// A state with no pattern, with a zero here and there.
fn get_uneven_state(num_qubits: usize) -> Vec<Complex64> {
    let mut amplitudes = Vec::new();
    for value in 0..1_usize << num_qubits {
        let size = if value % 5 == 3 {
            0.0
        } else {
            (value as f64 * 1.7).sin() + 0.2
        };
        amplitudes.push(Complex64::from_polar(size.abs(), value as f64 * 2.3));
    }
    let total: f64 = amplitudes.iter().map(Complex64::norm_sqr).sum();
    amplitudes
        .iter()
        .map(|amplitude| amplitude / total.sqrt())
        .collect()
}

#[test]
fn a_state_is_prepared_with_the_amplitudes_and_the_phases_it_is_given() {
    let mut states: Vec<Vec<Complex64>> = (1..=7).map(get_uneven_state).collect();
    states.push(vec![Complex64::ZERO, -Complex64::I]);
    states.push(vec![
        -Complex64::ONE,
        Complex64::ZERO,
        Complex64::ZERO,
        Complex64::ZERO,
    ]);

    for expected in states {
        let state = get_statevector(&prepare_state(&expected).unwrap()).unwrap();

        for (amplitude, expected) in state.amplitudes().iter().zip(&expected) {
            assert!(
                (amplitude - expected).norm() < 1e-12,
                "{amplitude} not {expected}"
            );
        }
    }
}

#[test]
fn a_state_with_no_phases_is_prepared_with_no_gate_that_makes_one() {
    let half = Complex64::from(0.5);
    let circuit = prepare_state(&[half; 4]).unwrap();

    assert!(!circuit.count_ops().unwrap().contains_key("rz"));
}

#[test]
fn what_is_no_state_is_not_prepared() {
    let nan = Complex64::from(f64::NAN);
    for amplitudes in [
        vec![],
        vec![Complex64::ONE],
        vec![Complex64::ONE; 2],
        vec![Complex64::ONE, Complex64::ZERO, Complex64::ZERO],
        vec![Complex64::ONE, nan],
    ] {
        let refusal = prepare_state(&amplitudes).unwrap_err();
        assert_eq!(refusal.kind, ErrorKind::InvalidInput, "{amplitudes:?}");
    }
    let refusal = prepare_state(&vec![Complex64::ZERO; 1 << 17]).unwrap_err();
    assert_eq!(refusal.kind, ErrorKind::Unsupported);
}

/// The number that a circuit makes of another, where it makes one alone.
fn get_number_after(circuit: &QuantumCircuit, value: usize) -> usize {
    let start = get_number_circuit(circuit.num_qubits(), value);
    let probabilities = get_statevector(&start.compose(circuit, &[], &[]).unwrap())
        .unwrap()
        .probabilities();
    let is_certain = |probability: &f64| (probability - 1.0).abs() < 1e-9;
    probabilities.iter().position(is_certain).unwrap()
}

#[test]
fn numbers_are_added_and_subtracted() {
    for size in 1..=3 {
        let circuit = adder(size).unwrap();
        let subtracter = circuit.inverse().unwrap();
        for a in 0..1 << size {
            for b in 0..1 << size {
                let before = a | b << size;
                let after = a | (a + b) << size;

                assert_eq!(get_number_after(&circuit, before), after, "{a} + {b}");
                assert_eq!(get_number_after(&subtracter, after), before, "{b}");
            }
        }
    }
}

#[test]
fn numbers_are_multiplied() {
    for size in 1..=2 {
        let circuit = multiplier(size).unwrap();
        for a in 0..1 << size {
            for b in 0..1 << size {
                let before = a | b << size;
                let after = before | (a * b) << (2 * size);

                assert_eq!(get_number_after(&circuit, before), after, "{a} * {b}");
            }
        }
    }
    let circuit = multiplier(3).unwrap();
    assert_eq!(get_number_after(&circuit, 0b111_101), 0b100_011_111_101);
}

#[test]
fn numbers_of_no_qubit_or_too_many_are_refused() {
    for (refused, kind) in [
        (adder(0), ErrorKind::InvalidInput),
        (multiplier(0), ErrorKind::InvalidInput),
        (adder(usize::MAX), ErrorKind::Unsupported),
        (multiplier(1_000), ErrorKind::Unsupported),
    ] {
        assert_eq!(refused.unwrap_err().kind, kind);
    }
}

/// A circuit given as a part is of gates only, and what is said of any other names it and why.
#[test]
fn a_part_that_is_not_of_gates_alone_is_refused_with_the_reason() {
    let cases = [
        ("gphase(1);", "is on no qubit"),
        (
            "qubit q; measure q;",
            "measures a qubit, and has to be of gates only",
        ),
        (
            "qubit q; bit b; b = measure q;",
            "measures a qubit, and has to be of gates only",
        ),
        (
            "qubit q; reset q;",
            "resets a qubit, and has to be of gates only",
        ),
        (
            "qubit q; bit b; if (b) { x q; }",
            "has an 'if' on a bit, and has to be of gates only",
        ),
        (
            "qubit q; cal { } x q;",
            "has a 'cal' or a 'defcal', whose pulses would be lost",
        ),
    ];
    let oracle = grover_oracle(&["1"]).unwrap();
    for (program, reason) in cases {
        let part = QuantumCircuit::from_qasm(program).unwrap();

        for (refused, role) in [
            (grover_operator(&part, None), "the oracle"),
            (
                grover_operator(&oracle, Some(&part)),
                "the preparation of the state",
            ),
            (phase_estimation(2, &part), "the unitary"),
        ] {
            assert_eq!(refused.unwrap_err().message, format!("{role} {reason}"));
        }
    }
}

#[test]
fn a_part_may_declare_bits_it_does_not_use() {
    let oracle = QuantumCircuit::from_qasm("qubit q; bit b; z q;").unwrap();

    assert!(grover_operator(&oracle, Some(&oracle)).is_ok());
    assert!(phase_estimation(1, &oracle).is_ok());
}

/// 100,000 gates at most, counted as they are written.
#[test]
fn the_gates_of_an_ansatz_are_counted_before_they_are_written() {
    let ring: Vec<String> = (0..64)
        .map(|node| {
            let is_end = |qubit| qubit == node || qubit == (node + 1) % 64;
            (0..64)
                .map(|qubit| if is_end(qubit) { 'Z' } else { 'I' })
                .collect()
        })
        .collect();
    let terms: Vec<(&str, f64)> = ring.iter().map(|label| (label.as_str(), 1.0)).collect();
    let cost = SparsePauliOp::from_list(&terms).unwrap();
    let size = give_values(&qaoa_ansatz(&cost, 5).unwrap()).0.size();
    // An `h` a qubit, and then five times three gates an edge and an `rx` a qubit.
    assert_eq!(size.unwrap(), 64 + 5 * (3 * 64 + 64));

    assert!(real_amplitudes(2, Entanglement::Linear, 33_332).is_ok());
    let refusal = real_amplitudes(2, Entanglement::Linear, 33_333).unwrap_err();
    assert_eq!(refusal.kind, ErrorKind::Unsupported);
}

#[test]
fn a_circuit_that_would_be_too_long_is_refused_before_it_is_made() {
    let mut turn = QuantumCircuit::new(1, 0).unwrap();
    turn.p(1.0, 0).unwrap();
    let state = "0".repeat(400_001);

    for refused in [
        phase_estimation(20, &turn),
        phase_estimation(30, &qft(100).unwrap()),
        grover_oracle(&[&state]),
    ] {
        assert_eq!(refused.unwrap_err().kind, ErrorKind::Unsupported);
    }
}
