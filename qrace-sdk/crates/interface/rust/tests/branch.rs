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

use alqontrol::{
    Counts, DrawOptions, ErrorKind, QuantumCircuit, SimulationOptions, draw, get_statevector,
    simulate,
};

/// Three qubits measured, each 0 or 1 in its own share of the shots, and all then turned back
/// to 0 so that what a branch does shows in the bits `d`.
const START: &str = "qubit[3] q; bit[3] c; bit[3] d; ry(1.0) q[0]; ry(1.5) q[1]; ry(2.0) q[2]; \
                     c = measure q; reset q;";
const END: &str = "d = measure q;";
/// Each kind of condition there is.
const BRANCHES: [&str; 12] = [
    "if (c[0]) { x q[0]; } else { x q[1]; }",
    "if (!c[0]) { x q[0]; }",
    "if (c[0] && c[1]) { x q[0]; }",
    "if (c[0] || c[2]) { x q[0]; }",
    "if (!c[0] && !c[1]) { x q[0]; }",
    "if (!c[0] || !c[1]) { x q[0]; }",
    "if (c[0] != c[1]) { x q[0]; } else { h q[0]; }",
    "if (c[2] == c[1]) { x q[0]; }",
    "if (c == 5) { x q[0]; }",
    "if (c != 2) { x q[0]; }",
    "if (c > 2) { x q[0]; if (c[1]) { x q[1]; } }",
    "switch (c) { case 1, 4 { x q[0]; } case 2 { x q[1]; } default { x q[2]; } }",
];

fn read(program: &str) -> QuantumCircuit {
    QuantumCircuit::from_qasm(program).unwrap()
}

fn read_with(branch: &str) -> QuantumCircuit {
    read(&format!("{START} {branch} {END}"))
}

fn count(circuit: &QuantumCircuit) -> Counts {
    let options = SimulationOptions {
        shots: 500,
        seed: Some(7),
        ..SimulationOptions::default()
    };
    simulate(circuit, &options).unwrap().counts
}

#[test]
fn a_circuit_written_from_its_instructions_branches_as_it_did() {
    for branch in BRANCHES {
        let circuit = read_with(branch);

        let written = QuantumCircuit::from_evaluation(&circuit.evaluate().unwrap()).unwrap();

        // Both measure the same qubits in the same order, so the seed gives them the same shots.
        assert_eq!(count(&written), count(&circuit), "{branch}");
    }
}

#[test]
fn a_condition_a_cluster_plays_on_is_written_as_one() {
    let cases = [
        ("c[0] && c[1]", "if (c[0] && c[1])"),
        ("c == 7", "if (c[0] && c[1] && c[2])"),
        ("c != 0", "if (c[0] || c[1] || c[2])"),
        ("c == 0", "if (!c[0] && !c[1] && !c[2])"),
        ("c != 7", "if (!c[0] || !c[1] || !c[2])"),
        ("c[0] ^ c[1]", "if (c[0] != c[1])"),
        ("c[0] == c[1]", "if (c[0] == c[1])"),
    ];

    for (condition, expected) in cases {
        let circuit = read_with(&format!("if ({condition}) {{ x q[0]; }}"));

        let written = QuantumCircuit::from_evaluation(&circuit.evaluate().unwrap()).unwrap();

        let program = written.to_qasm();
        assert!(program.contains(expected), "{condition}: {program}");
    }
}

#[test]
fn a_circuit_that_branches_is_composed_with_another() {
    let start = read("qubit[4] q; bit[3] c; bit[3] d; x q[3];");
    let branching = read_with("if (c[0]) { x q[0]; } else { x q[1]; }");

    let composed = start.compose(&branching, &[3, 0, 1], &[3, 4, 5, 0, 1, 2]);

    let program = composed.unwrap().to_qasm();
    let expected = "if (d[0]) {\n    x q[3];\n} else {\n    x q[0];\n}\nc[0] = measure q[3];";
    assert!(program.contains(expected), "{program}");
}

#[test]
fn a_branch_is_one_operation_on_all_it_reads_and_does() {
    let circuit = read(
        "qubit[3] q; bit c; h q[0]; c = measure q[0]; if (c) { x q[1]; h q[1]; } else { x q[2]; }
         h q[2];",
    );

    assert_eq!(circuit.count_ops().unwrap()["if_else"], 1);
    assert_eq!(circuit.size().unwrap(), 4);
    assert_eq!(circuit.depth().unwrap(), 4);
}

#[test]
fn a_circuit_that_branches_has_no_one_state_and_is_not_undone_or_drawn() {
    let circuit = read_with("if (c[0]) { x q[0]; }");

    assert_eq!(
        get_statevector(&circuit).unwrap_err().kind,
        ErrorKind::InvalidInput
    );
    assert_eq!(circuit.inverse().unwrap_err().kind, ErrorKind::InvalidInput);
    let refusal = draw(&circuit, &DrawOptions::default()).unwrap_err();
    assert_eq!(
        refusal.message,
        "a circuit whose gates depend on what it measures is not drawn yet"
    );
}
