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

use alqontrol::evaluator::{Branch, Condition, Evaluation, Instruction, Register};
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
fn a_circuit_that_branches_has_no_one_state_and_is_not_undone() {
    let circuit = read_with("if (c[0]) { x q[0]; }");

    assert_eq!(
        get_statevector(&circuit).unwrap_err().kind,
        ErrorKind::InvalidInput
    );
    assert_eq!(circuit.inverse().unwrap_err().kind, ErrorKind::InvalidInput);
}

#[test]
fn a_circuit_that_branches_is_drawn_with_its_condition() {
    let circuit = read("qubit q; bit c; c = measure q; if (c) { x q; }");

    let drawing = draw(&circuit, &DrawOptions::default()).unwrap();

    let expected = [
        "     ┌─┐┌──────┐┌───┐┌─────┐",
        "  q: ┤M├┤ If c ├┤ X ├┤ End ├",
        "     └╥┘└───╥──┘└───┘└─────┘",
        "c: 1/═╩═════■═══════════════",
        "      0",
    ];
    assert_eq!(drawing.lines().collect::<Vec<_>>(), expected);
}

#[test]
fn a_condition_of_any_bits_nested_as_deep_as_it_may_be_is_read_back() {
    for step in [1, 7, 331] {
        // A mix of 0 and 1 with no pattern, in which each step gives another.
        let holds: Vec<bool> = (0..1024_usize)
            .map(|number| (number * number * step + number * 5) % 1009 % 2 == 1)
            .collect();
        let mut block = vec![get_flip()];
        for _ in 0..20 {
            block = vec![get_branch(holds.clone(), block)];
        }

        let written = QuantumCircuit::from_evaluation(&measure_then(block)).unwrap();
        let evaluation = read(&written.to_qasm()).evaluate().unwrap();

        let Some(Instruction::Branch(branch)) = evaluation.instructions.last() else {
            panic!("no branch: {:?}", evaluation.instructions.last());
        };
        for (number, does_hold) in holds.iter().enumerate() {
            assert_eq!(is_held(&branch.condition, number), *does_hold, "{number}");
        }
    }
}

#[test]
fn a_condition_on_many_bits_is_written_short() {
    let start = "qubit[8] q; bit[8] c; h q; c = measure q;";
    let parity = "(c[0] ^ c[1] ^ c[2] ^ c[3] ^ c[4] ^ c[5] ^ c[6] ^ c[7])";
    for condition in ["c < 100", "c >= 37", parity] {
        let circuit = read(&format!(
            "{start} if ({condition}) {{ x q[0]; }} c = measure q;"
        ));

        let written = QuantumCircuit::from_evaluation(&circuit.evaluate().unwrap()).unwrap();

        let program = written.to_qasm();
        assert!(program.len() < 1000, "{condition}: {program}");
        assert_eq!(count(&read(&program)), count(&circuit), "{condition}");
    }
}

#[test]
fn a_circuit_added_to_another_reads_the_bits_as_the_other_left_them() {
    let flip = read("qubit q; bit c; x q; c = measure q;");
    let correct = read("qubit q; bit c; if (c) { x q; } c = measure q;");

    let composed = flip.compose(&correct, &[], &[]).unwrap();
    let repeated = read("qubit q; bit c; if (!c) { x q; } c = measure q;")
        .power(2)
        .unwrap();

    assert_eq!(count(&composed).get("0"), Some(&500));
    assert_eq!(count(&repeated).get("1"), Some(&500));
}

#[test]
fn an_if_on_a_bit_the_circuit_does_not_measure_is_not_left_out() {
    let flip = read("qubit q; bit c; x q; c = measure q;");
    let correct = read("qubit q; bit c; if (c) { x q; }");
    let measure = read("qubit q; bit c; c = measure q;");

    let once = correct.power(1).unwrap();
    let corrected = flip.compose(&once, &[], &[]).unwrap();
    let measured = corrected.compose(&measure, &[], &[]).unwrap();

    assert_eq!(count(&measured).get("0"), Some(&500));
    for (refused, change) in [
        (correct.inverse(), "undone"),
        (correct.control(1), "controlled"),
        (correct.power(-1), "undone"),
    ] {
        let message = format!(
            "a circuit that measures, resets, sets a bit or has an 'if' or a 'switch' on a bit \
             cannot be {change}"
        );
        let refusal = refused.unwrap_err();
        assert_eq!(refusal.kind, ErrorKind::InvalidInput);
        assert_eq!(refusal.message, message);
    }
}

#[test]
fn a_bit_without_a_value_is_not_said_to_be_measured() {
    let circuit = read("qubit q; bit[2] c; int n = int(c); rx(n) q;");

    let refusal = read("qubit q; bit[2] c;")
        .compose(&circuit, &[], &[])
        .unwrap_err();

    assert_eq!(refusal.kind, ErrorKind::Unsupported);
    assert_eq!(
        refusal.message,
        "this reads a bit whose value is known only in a run, and so is what depends on it"
    );
}

/// A circuit of 10 qubits, all measured, and then some instructions.
fn measure_then(block: Vec<Instruction>) -> Evaluation {
    let register = |name: &str| Register {
        name: name.to_owned(),
        size: 10,
        is_indexed: true,
    };
    let mut instructions = Vec::new();
    for number in 0..10 {
        instructions.push(Instruction::Measure {
            qubit: number,
            clbit: Some(number),
        });
    }
    instructions.extend(block);
    Evaluation {
        qregs: vec![register("q")],
        cregs: vec![register("c")],
        instructions,
    }
}

fn get_branch(holds: Vec<bool>, if_block: Vec<Instruction>) -> Instruction {
    Instruction::Branch(Branch {
        condition: Condition {
            clbits: (0..10).collect(),
            holds,
        },
        if_block,
        else_block: Vec::new(),
    })
}

/// Whether a condition holds where bit `n` is digit `n` of a number, the lowest digit first.
fn is_held(condition: &Condition, number: usize) -> bool {
    let mut place = 0;
    for (index, clbit) in condition.clbits.iter().enumerate() {
        place += (number >> clbit & 1) << index;
    }
    condition.holds[place]
}

fn get_flip() -> Instruction {
    let circuit = read("qubit q; x q;");
    circuit.evaluate().unwrap().instructions.remove(0)
}
