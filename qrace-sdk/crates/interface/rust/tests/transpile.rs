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

//! A fitted circuit against the one it was fitted from: the same state, on the target's gates and
//! couplings.

use alqontrol::evaluator::Instruction;
use alqontrol::{
    Complex64, FittedCircuit, QuantumCircuit, SimulationOptions, Target, TranspileOptions,
    get_statevector, simulate, transpile,
};

/// How close amplitudes are to be the same: a decomposition is good to about 1e-9.
const CLOSE: f64 = 1e-7;
const LEVELS: [u8; 4] = [0, 1, 2, 3];
const BASES: [&[&str]; 7] = [
    &["rx", "ry", "rz", "cz"],
    &["ry", "rz", "cx"],
    &["rx", "rz", "cz"],
    &["rz", "sx", "x", "cx"],
    &["rz", "sx", "cz"],
    &["U", "cx"],
    &["U", "cz"],
];
/// Leaves five qubits in a state in which every amplitude differs from the others.
const START: &str = "qubit[5] q; U(0.3, 0.4, 0.5) q[0]; U(1.1, 0.2, -0.7) q[1]; \
                     U(2.0, -1.3, 0.1) q[2]; U(0.7, 2.3, 1.9) q[3]; U(1.6, 0.9, -2.2) q[4]; \
                     cx q[0], q[3]; cx q[1], q[4]; cx q[3], q[2]; cx q[2], q[1];";
const GATES: [&str; 31] = [
    "id q[0];",
    "x q[0];",
    "y q[1];",
    "z q[2];",
    "h q[0];",
    "s q[0];",
    "tdg q[0];",
    "sx q[3];",
    "p(0.4) q[0];",
    "rx(-0.4) q[0];",
    "ry(3.9) q[0];",
    "rz(0.4) q[1];",
    "U(0.1, 0.2, 0.3) q[4];",
    "cx q[4], q[0];",
    "cz q[0], q[2];",
    "cy q[0], q[4];",
    "ch q[3], q[0];",
    "cp(0.7) q[1], q[3];",
    "crx(0.7) q[0], q[4];",
    "cu(0.1, 0.2, 0.3, 0.4) q[2], q[0];",
    "swap q[0], q[4];",
    "ccx q[0], q[4], q[2];",
    "cswap q[1], q[0], q[3];",
    "ctrl(3) @ x q[0], q[1], q[2], q[4];",
    "ctrl(4) @ x q[3], q[0], q[1], q[2], q[4];",
    "ctrl(4) @ z q[3], q[0], q[1], q[2], q[4];",
    "ctrl(4) @ U(0.1, 0.2, 0.3) q[3], q[0], q[1], q[2], q[4];",
    "ctrl @ negctrl(2) @ rx(0.6) q[4], q[1], q[0], q[3];",
    "negctrl @ ctrl @ swap q[0], q[3], q[4], q[1];",
    "ctrl(2) @ gphase(0.7) q[1], q[4];",
    "pow(0.3) @ h q[2]; gphase(1.0);",
];

/// Five qubits in a row, in a ring, in a star, and in a row of seven of which two are missing.
fn get_targets(basis: &[&str]) -> Vec<Target> {
    let mut sparse = Target::new(7, &[(1, 2), (2, 4), (4, 5), (5, 6)], basis);
    sparse.qubits = vec![1, 2, 4, 5, 6];
    vec![
        Target::new(5, &[(0, 1), (1, 2), (2, 3), (3, 4)], basis),
        Target::new(5, &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 0)], basis),
        Target::new(5, &[(2, 0), (2, 1), (2, 3), (2, 4)], basis),
        sparse,
    ]
}

fn read(program: &str) -> QuantumCircuit {
    QuantumCircuit::from_qasm(program).unwrap_or_else(|error| panic!("{error}\n{program}"))
}

fn fit(circuit: &QuantumCircuit, target: &Target, level: u8) -> FittedCircuit {
    let options = TranspileOptions {
        optimization_level: level,
        ..TranspileOptions::default()
    };
    transpile(circuit, target, &options).unwrap_or_else(|error| panic!("{error}"))
}

/// The state of the circuit's qubits, each read from the qubit of the target it ends on.
fn get_state_of_circuit(fitted: &FittedCircuit) -> Vec<Complex64> {
    let state = get_statevector(&fitted.circuit).unwrap().into_amplitudes();
    let mut amplitudes = Vec::new();
    for value in 0..1 << fitted.final_layout.len() {
        let mut moved = 0;
        for (qubit, place) in fitted.final_layout.iter().enumerate() {
            moved |= ((value >> qubit) & 1) << place;
        }
        // A fitted circuit has no more qubits than it uses: one past them is at 0.
        amplitudes.push(state.get(moved).copied().unwrap_or_default());
    }
    amplitudes
}

/// Two states are the same but for a phase if the overlap of the two has length 1.
fn assert_is_same_state(fitted: &FittedCircuit, expected: &[Complex64], program: &str) {
    let state = get_state_of_circuit(fitted);
    let overlap: Complex64 = state
        .iter()
        .zip(expected)
        .map(|(amplitude, wanted)| amplitude.conj() * wanted)
        .sum();
    assert!(
        (overlap.norm() - 1.0).abs() < CLOSE,
        "overlap {overlap}\n{program}\n{}",
        fitted.circuit.to_qasm()
    );
}

fn assert_fits(fitted: &FittedCircuit, target: &Target) {
    assert_instructions_fit(&fitted.circuit.evaluate().unwrap().instructions, target);
}

fn assert_instructions_fit(instructions: &[Instruction], target: &Target) {
    for instruction in instructions {
        let gate = match instruction {
            Instruction::Gate(gate) => gate,
            Instruction::Branch(branch) => {
                assert_instructions_fit(&branch.if_block, target);
                assert_instructions_fit(&branch.else_block, target);
                continue;
            }
            _ => continue,
        };
        assert!(target.basis_gates.contains(&gate.name), "{}", gate.name);
        if let ([control], [other]) = (gate.controls.as_slice(), gate.targets.as_slice()) {
            let is_coupled = target.coupling_map.contains(&(*control, *other))
                || target.coupling_map.contains(&(*other, *control));
            assert!(is_coupled, "{control} and {other} are not coupled");
        }
    }
}

fn assert_every_gate_leaves_the_same_state(targets: &[Target]) {
    for gate in GATES {
        let program = format!("{START} {gate}");
        let circuit = read(&program);
        let expected = get_statevector(&circuit).unwrap().into_amplitudes();
        for target in targets {
            for level in LEVELS {
                let fitted = fit(&circuit, target, level);

                assert_fits(&fitted, target);
                assert_is_same_state(&fitted, &expected, &program);
            }
        }
    }
}

#[test]
fn every_gate_leaves_the_same_state_whatever_the_couplings() {
    assert_every_gate_leaves_the_same_state(&get_targets(BASES[0]));
}

#[test]
fn every_gate_leaves_the_same_state_whatever_the_gates_of_the_target() {
    let mut rows = Vec::new();
    for basis in &BASES[1..] {
        rows.extend(get_targets(basis).into_iter().next());
    }

    assert_every_gate_leaves_the_same_state(&rows);
}

#[test]
fn a_row_of_gates_leaves_the_same_state_with_fewer_gates_at_a_higher_level() {
    let program = format!("{START} {}", GATES.join(" "));
    let circuit = read(&program);
    let expected = get_statevector(&circuit).unwrap().into_amplitudes();

    for target in get_targets(BASES[0]) {
        let mut sizes = Vec::new();
        for level in [0, 1, 2] {
            let fitted = fit(&circuit, &target, level);

            assert_is_same_state(&fitted, &expected, &program);
            sizes.push(fitted.circuit.size().unwrap());
        }
        assert!(sizes[0] > sizes[1] && sizes[1] > sizes[2], "{sizes:?}");
    }
}

#[test]
fn a_fitted_circuit_counts_what_the_circuit_counts() {
    let program = "qubit[4] q; bit[4] c; x q[0]; ccx q[0], q[3], q[1]; x q[3]; ccx q[0], q[3], q[2]; \
                   c = measure q;";
    let options = SimulationOptions::default();
    let circuit = read(program);
    let expected = simulate(&circuit, &options).unwrap().counts;
    let row = Target::new(4, &[(0, 1), (1, 2), (2, 3)], BASES[0]);

    let fitted = fit(&circuit, &row, 2);

    assert_eq!(
        simulate(&fitted.circuit, &options).unwrap().counts,
        expected
    );
    assert_eq!(expected.keys().collect::<Vec<_>>(), ["1101"]);
}

#[test]
fn a_circuit_that_branches_counts_what_it_did() {
    let branches = [
        "if (c[0]) { x q[3]; }",
        "if (c[0]) { cx q[0], q[3]; } else { cx q[1], q[4]; h q[2]; }",
        "if (c[0] != c[1]) { swap q[0], q[4]; cx q[4], q[2]; } cx q[0], q[4];",
        "if (c[1]) { ccx q[0], q[2], q[4]; if (c[0]) { cx q[4], q[1]; } cx q[1], q[3]; }",
        "switch (c) { case 1 { cx q[0], q[4]; } case 2 { ch q[1], q[3]; } default { x q[2]; } }",
        "if (c[0]) { e[0] = measure q[2]; if (e[0]) { cx q[2], q[4]; } } else { reset q[3]; }",
        "for int i in [0:1] { if (c[i]) { cx q[i], q[4]; h q[4]; } cx q[4], q[i]; }",
    ];
    let options = SimulationOptions {
        shots: 300,
        seed: Some(11),
        ..SimulationOptions::default()
    };
    for branch in branches {
        let program = format!(
            "bit[2] c; bit[1] e; bit[5] d; {START} cx q[0], q[4]; c[0] = measure q[0]; \
             c[1] = measure q[1]; {branch} h q; d = measure q;"
        );
        let circuit = read(&program);
        let expected = simulate(&circuit, &options).unwrap().counts;
        for target in get_targets(BASES[0]) {
            for level in LEVELS {
                // A reset takes a random number, and the seed then gives other shots.
                let transpile_options = TranspileOptions {
                    optimization_level: level,
                    should_reset_qubits: false,
                    ..TranspileOptions::default()
                };

                let fitted = transpile(&circuit, &target, &transpile_options).unwrap();

                assert_fits(&fitted, &target);
                let counts = simulate(&fitted.circuit, &options).unwrap().counts;
                assert_eq!(counts, expected, "level {level}: {branch}");
            }
        }
    }
}
