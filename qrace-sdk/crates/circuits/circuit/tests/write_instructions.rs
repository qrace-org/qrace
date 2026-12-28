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
use alqontrol_evaluator::Instruction;

const HEADER: &str = "OPENQASM 3.0;\ninclude \"stdgates.inc\";\n";

/// A program written again from its instructions, without its version and its include.
fn rewrite(program: &str) -> String {
    let evaluation = QuantumCircuit::from_qasm(program).unwrap().evaluate();
    let circuit = QuantumCircuit::from_evaluation(&evaluation.unwrap()).unwrap();
    circuit.to_qasm().strip_prefix(HEADER).unwrap().to_owned()
}

#[test]
fn a_loop_is_written_as_its_passes() {
    let text = rewrite("qubit[2] q; for int i in [0:1] { rz(i / 2.0) q[i]; } swap q[0], q[1];");

    assert_eq!(
        text,
        "qubit[2] q;\nrz(0.0) q[0];\nrz(0.5) q[1];\nswap q[0], q[1];\n"
    );
}

#[test]
fn what_is_no_gate_is_written_as_it_was() {
    let program = "qubit a;\nqubit[2] q;\nbit flag;\nbit[2] c;\nreset a;\nbarrier a, q[1];\n\
                   delay[100ns] q[0];\nflag = 1;\nc[1] = measure a;\nmeasure q[0];\n";

    assert_eq!(rewrite(program), program);
}

#[test]
fn a_delay_too_long_for_nanoseconds_is_written_in_seconds() {
    let mut evaluation = QuantumCircuit::from_qasm("qubit q; delay[1s] q;")
        .unwrap()
        .evaluate()
        .unwrap();
    evaluation.instructions = vec![Instruction::Delay {
        qubits: vec![0],
        seconds: 1e300,
    }];

    let text = QuantumCircuit::from_evaluation(&evaluation)
        .unwrap()
        .to_qasm();

    assert!(text.ends_with("s] q;\n") && !text.contains("inf"), "{text}");
}

#[test]
fn hardware_qubits_are_used_without_being_declared() {
    let program = "cx $2, $0;\nbarrier $0, $1, $2;\n";

    assert_eq!(rewrite(program), program);
}

#[test]
fn a_gate_the_library_does_not_have_is_a_controlled_one() {
    let text = rewrite(
        "qubit[4] q; ctrl @ negctrl @ rx(0.5) q[0], q[1], q[2]; ctrl(2) @ swap q[0], q[1], q[2], q[3];",
    );

    assert!(text.contains("ctrl(1) @ negctrl(1) @ U("), "{text}");
    assert!(text.contains("ctrl(1) @ negctrl(1) @ gphase("), "{text}");
    assert!(text.ends_with("ctrl(2) @ swap q[0], q[1], q[2], q[3];\n"));
}
