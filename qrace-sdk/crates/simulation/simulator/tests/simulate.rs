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

//! A circuit is run shot by shot, and what its bits measure is counted.

mod utils;

use qrace_control_error::ErrorKind;
use qrace_sdk_observables::{SparsePauliOp, get_expectation_value_of_counts};
use qrace_sdk_simulator::{
    Complex64, NoiseModel, Relaxation, SimulationOptions, get_statevector, simulate,
};
use utils::{CLOSE, count, list, parse};

const BELL: &str = "qubit[2] q; bit[2] c; h q[0]; cx q[0], q[1]; c = measure q;";

#[test]
fn a_bell_pair_measures_its_qubits_alike() {
    let counts = count(BELL, 1000, 11);

    let keys: Vec<&String> = counts.keys().collect();
    assert_eq!(keys, ["00", "11"]);
    assert_eq!(counts["00"] + counts["11"], 1000);
    // Half of 1000 shots, give or take five times the spread of chance.
    assert!((420..=580).contains(&counts["00"]), "{counts:?}");
}

/// What a seed counts is kept from release to release: a change to it is a change for every
/// caller that has pinned a seed.
#[test]
fn a_seed_counts_what_it_always_did() {
    assert_eq!(list(&count(BELL, 1000, 7)), [("00", 506), ("11", 494)]);
}

#[test]
fn the_first_bit_is_the_last_character_of_a_key() {
    let counts = count("qubit[3] q; bit[3] c; x q[0]; c = measure q;", 10, 1);

    assert_eq!(list(&counts), [("001", 10)]);
}

#[test]
fn registers_are_apart_in_a_key_and_the_first_is_last() {
    let program =
        "qubit[3] q; bit[2] c; bit flag; x q[0]; x q[2]; c = measure q[0:1]; flag = measure q[2];";

    assert_eq!(list(&count(program, 5, 1)), [("1 01", 5)]);
}

#[test]
fn a_bit_nothing_is_measured_into_is_0() {
    let program = "qubit q; bit[2] c; x q; c[1] = measure q; measure q;";

    assert_eq!(list(&count(program, 5, 1)), [("10", 5)]);
}

#[test]
fn a_seed_gives_the_same_counts_again_and_is_named_by_the_result() {
    let evaluation = parse(BELL);
    let seeded = SimulationOptions {
        seed: Some(5),
        ..SimulationOptions::default()
    };

    let first = simulate(&evaluation, &seeded).unwrap();
    let second = simulate(&evaluation, &seeded).unwrap();
    let unseeded = simulate(&evaluation, &SimulationOptions::default()).unwrap();
    let again = SimulationOptions {
        seed: Some(unseeded.seed),
        ..SimulationOptions::default()
    };

    assert_eq!(first, second);
    assert_eq!((first.shots, first.seed), (1024, 5));
    assert_eq!(simulate(&evaluation, &again).unwrap(), unseeded);
    assert_ne!(count(BELL, 1024, 6), first.counts);
}

#[test]
fn a_qubit_measured_then_used_is_played_shot_by_shot() {
    // The second qubit is flipped only in the shots that measured the first as it then is.
    let program = "
        qubit[2] q; bit[3] c;
        h q[0];
        c[0] = measure q[0];
        cx q[0], q[1];
        c[1] = measure q[1];
        reset q[0];
        c[2] = measure q[0];
    ";

    let counts = count(program, 400, 3);

    let keys: Vec<&String> = counts.keys().collect();
    assert_eq!(keys, ["000", "011"]);
    assert!((140..=260).contains(&counts["000"]), "{counts:?}");
}

#[test]
fn what_cannot_be_simulated_is_refused() {
    let no_bits = simulate(&parse("qubit q; h q;"), &SimulationOptions::default());
    let no_shots = SimulationOptions {
        shots: 0,
        ..SimulationOptions::default()
    };
    let too_large = parse("qubit[29] q; bit c; t q; c = measure q[0];");

    let refusal = no_bits.unwrap_err();
    assert_eq!(refusal.kind, ErrorKind::InvalidInput);
    assert!(refusal.message.contains("no bits to count"), "{refusal}");
    assert_eq!(
        simulate(&parse(BELL), &no_shots).unwrap_err().message,
        "a simulation needs 1 shot or more"
    );
    let refusal = simulate(&too_large, &SimulationOptions::default()).unwrap_err();
    assert_eq!(refusal.kind, ErrorKind::Unsupported);
    assert!(
        refusal
            .message
            .starts_with("the circuit needs a state of 29 qubits, and at most 28 are simulated"),
        "{refusal}"
    );
}

#[test]
fn more_qubits_are_simulated_only_if_allowed() {
    let options = SimulationOptions {
        shots: 1,
        max_qubits: 3,
        ..SimulationOptions::default()
    };

    assert!(
        simulate(
            &parse("qubit[3] q; bit c; t q; c = measure q[0];"),
            &options
        )
        .is_ok()
    );
    assert!(
        simulate(
            &parse("qubit[4] q; bit c; t q; c = measure q[0];"),
            &options
        )
        .is_err()
    );
}

/// The same program on three qubits and on three of a thousand, with everything a program does
/// to qubits.
#[test]
fn qubits_that_are_not_used_change_nothing_and_take_no_memory() {
    let body = "
        ry(1) a; ry(2) b; ctrl @ rx(1.7) b, c; negctrl @ x c, a; barrier a, b; delay[1us] a, c;
        x_bits[0] = measure a;
        if (x_bits[0]) { h b; } else { cx b, c; }
        reset a; h a;
        x_bits[1] = measure b; x_bits[2] = measure c; x_bits[3] = measure a;
    ";
    let few = format!("bit[4] x_bits; qubit a; qubit b; qubit c; {body}");
    let many = format!(
        "bit[4] x_bits; qubit[1000] q; let a = q[5]; let b = q[70]; let c = q[999];
         barrier q; delay[1us] q[100:200]; {body}"
    );
    let noise = NoiseModel {
        depolarizing: 0.05,
        relaxation: Some(Relaxation {
            t1: 5e-6,
            t2: 5e-6,
            gate_seconds: 1e-7,
        }),
        ..NoiseModel::default()
    };
    for noise in [NoiseModel::default(), noise] {
        let options = SimulationOptions {
            seed: Some(5),
            noise,
            ..SimulationOptions::default()
        };

        let expected = simulate(&parse(&few), &options).unwrap().counts;
        let counts = simulate(&parse(&many), &options).unwrap().counts;

        assert_eq!(counts, expected);
        assert!(counts.len() > 8, "{counts:?}");
    }
}

#[test]
fn the_state_of_a_circuit_has_an_amplitude_for_each_value_of_its_qubits() {
    let state = get_statevector(&parse("qubit[2] q; x q[1];")).unwrap();
    let measured = get_statevector(&parse(BELL)).unwrap_err();

    let (zero, one) = (Complex64::new(0.0, 0.0), Complex64::new(1.0, 0.0));
    assert_eq!(state.amplitudes(), [zero, zero, one, zero]);
    assert_eq!(state.num_qubits(), 2);
    assert_eq!(
        measured.message,
        "a circuit that measures, or resets a qubit it has used, leaves no one state"
    );
}

#[test]
fn a_reset_changes_the_state_only_of_a_qubit_that_was_used() {
    let fresh = get_statevector(&parse("qubit[2] q; reset q; x q[1];")).unwrap();
    let used = get_statevector(&parse("qubit[2] q; x q[1]; reset q[1];"));

    let expected = get_statevector(&parse("qubit[2] q; x q[1];")).unwrap();
    assert_eq!(fresh.amplitudes(), expected.amplitudes());
    assert!(used.is_err());
}

#[test]
fn a_state_says_how_likely_each_value_is_and_what_an_operator_measures() {
    let state = get_statevector(&parse("qubit[2] q; ry(pi / 3) q[0]; cx q[0], q[1];")).unwrap();
    let energy = SparsePauliOp::from_list(&[("ZZ", 1.0), ("IZ", 2.0), ("XX", 4.0)]).unwrap();

    let probabilities = state.probabilities();
    let named = state.probabilities_dict();
    let value = state.expectation_value(&energy).unwrap();

    // The qubits are both 0 with cos²(π/6), and both 1 with sin²(π/6).
    assert!((probabilities[0] - 0.75).abs() < CLOSE);
    assert!((probabilities[3] - 0.25).abs() < CLOSE);
    assert_eq!(named.keys().collect::<Vec<_>>(), ["00", "11"]);
    assert!((named["11"] - 0.25).abs() < CLOSE);
    // ZZ is 1, Z of qubit 0 is 0.75 - 0.25, and XX is twice cos(π/6) sin(π/6).
    let expected = 1.0 + 2.0 * 0.5 + 4.0 * 3.0_f64.sqrt() / 2.0;
    assert!((value - expected).abs() < CLOSE, "{value}");
}

#[test]
fn counts_give_what_an_operator_of_z_measures_within_chance() {
    let program = "qubit[2] q; bit[2] c; ry(pi / 3) q[0]; cx q[0], q[1]; c = measure q;";
    let parity = SparsePauliOp::from_list(&[("ZZ", 1.0), ("IZ", 2.0)]).unwrap();

    let counts = count(program, 4000, 3);
    let value = get_expectation_value_of_counts(&counts, &parity).unwrap();

    // The state gives 2: a shot gives 3 or -1, and 4000 of them spread by about 0.03.
    assert!((value - 2.0).abs() < 0.15, "{value}");
}
