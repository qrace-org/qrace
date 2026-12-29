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

//! OpenQASM 2 programs are read as the OpenQASM 3 they are converted to.

use std::fs;
use std::path::Path;

use qrace_control_error::{Error, ErrorKind};
use qrace_sdk_circuit::{QuantumCircuit, convert_qasm2};
use qrace_sdk_evaluator::{Instruction, evaluate};

/// The gates an OpenQASM 2 program comes to: each with its name, its angles and its qubits.
fn run(text: &str) -> Vec<(String, Vec<f64>, Vec<usize>)> {
    let circuit = QuantumCircuit::from_qasm(text).expect("a circuit");
    let evaluation = evaluate(circuit.get_program()).expect("a program that evaluates");
    let mut gates = Vec::new();
    for instruction in evaluation.instructions {
        if let Instruction::Gate(gate) = instruction {
            let qubits = [gate.controls, gate.targets].concat();
            gates.push((gate.name, gate.params, qubits));
        }
    }
    gates
}

fn get_gate(name: &str, params: &[f64], qubits: &[usize]) -> (String, Vec<f64>, Vec<usize>) {
    (name.to_owned(), params.to_vec(), qubits.to_vec())
}

#[test]
fn a_name_makes_way_for_one_that_is_given_an_underscore() {
    let text = "OPENQASM 2.0; include \"qelib1.inc\"; qreg p[1]; qreg p_[1]; h p[0]; x p_[0];";

    let circuit = QuantumCircuit::from_qasm(text).expect("a circuit");

    let qasm = circuit.to_qasm();
    assert!(
        qasm.contains("qubit[1] p_;\nqubit[1] p__;\nh p_[0];\nx p__[0];"),
        "{qasm}"
    );
}

#[test]
fn what_openqasm_3_lacks_is_changed_where_it_is() {
    let old = "OPENQASM 2.0;\ninclude \"qelib1.inc\";\n// kept\nqreg q[2];\ncreg c[2];\n\
               rx(2^3 + ln(2)) q[0];\nmeasure q -> c;\nif (c == 3) x q[1];\n";

    let new = convert_qasm2(old).unwrap();

    assert_eq!(
        new,
        "OPENQASM 3.0;\ninclude \"stdgates.inc\";\n// kept\nqreg q[2];\ncreg c[2];\n\
         rx(2.0**3.0 + log(2.0)) q[0];\nmeasure q -> c;\nif (c == 3) x q[1];\n"
    );
}

#[test]
fn a_circuit_read_from_openqasm_2_is_written_as_openqasm_3() {
    let old = "OPENQASM 2.0; include \"qelib1.inc\"; qreg q[2]; creg c[2]; \
               h q[0]; cx q[0], q[1]; measure q -> c;";

    let circuit = QuantumCircuit::from_qasm(old).unwrap();

    assert_eq!(
        circuit.to_qasm(),
        "OPENQASM 3.0;\ninclude \"stdgates.inc\";\nqubit[2] q;\nbit[2] c;\nh q[0];\n\
         cx q[0], q[1];\nc = measure q;\n"
    );
    assert_eq!((circuit.num_qubits(), circuit.num_clbits()), (2, 2));
}

#[test]
fn a_whole_number_among_angles_divides_as_a_float() {
    let old = "OPENQASM 2.0; include \"qelib1.inc\"; qreg q[4]; \
               rx(1/2) q[0]; rx(3/2^2) q[2/2]; U(0, 0, (1+2)/4) q[3];";

    let gates = run(old);

    let expected = [
        get_gate("rx", &[0.5], &[0]),
        get_gate("rx", &[0.75], &[1]),
        get_gate("U", &[0.0, 0.0, 0.75], &[3]),
    ];
    assert_eq!(gates, expected);
}

#[test]
fn a_gate_of_qelib1_that_stdgates_lacks_is_defined_if_it_is_used() {
    let old = "OPENQASM 2.0; include \"qelib1.inc\"; qreg q[2]; rzz(pi) q[0], q[1];";
    let own = "OPENQASM 2.0; include \"qelib1.inc\"; qreg q[2]; \
               gate rzz(theta) a, b { cz a, b; } rzz(pi) q[0], q[1];";

    let converted = convert_qasm2(old).unwrap();
    let converted_own = convert_qasm2(own).unwrap();

    assert!(converted.contains("gate rzz(theta) a, b { cx a, b; rz(theta) b; cx a, b; }"));
    assert!(!converted.contains("gate cu1"));
    assert_eq!(converted_own.matches("gate rzz").count(), 1);
    assert_eq!(run(own), [get_gate("cz", &[], &[0, 1])]);
}

#[test]
fn every_gate_of_qelib1_is_one_the_program_can_call() {
    let calls = [
        "u3(1, 2, 3) q[0]",
        "u2(1, 2) q[0]",
        "u1(1) q[0]",
        "cx q[0], q[1]",
        "id q[0]",
        "u0(1) q[0]",
        "u(1, 2, 3) q[0]",
        "p(1) q[0]",
        "x q[0]",
        "y q[0]",
        "z q[0]",
        "h q[0]",
        "s q[0]",
        "sdg q[0]",
        "t q[0]",
        "tdg q[0]",
        "rx(1) q[0]",
        "ry(1) q[0]",
        "rz(1) q[0]",
        "sx q[0]",
        "sxdg q[0]",
        "cz q[0], q[1]",
        "cy q[0], q[1]",
        "swap q[0], q[1]",
        "ch q[0], q[1]",
        "ccx q[0], q[1], q[2]",
        "cswap q[0], q[1], q[2]",
        "crx(1) q[0], q[1]",
        "cry(1) q[0], q[1]",
        "crz(1) q[0], q[1]",
        "cu1(1) q[0], q[1]",
        "cp(1) q[0], q[1]",
        "cu3(1, 2, 3) q[0], q[1]",
        "csx q[0], q[1]",
        "cu(1, 2, 3, 4) q[0], q[1]",
        "rxx(1) q[0], q[1]",
        "rzz(1) q[0], q[1]",
        "rccx q[0], q[1], q[2]",
        "rc3x q[0], q[1], q[2], q[3]",
        "c3x q[0], q[1], q[2], q[3]",
        "c3sqrtx q[0], q[1], q[2], q[3]",
        "c4x q[0], q[1], q[2], q[3], q[4]",
    ];

    for call in calls {
        let old = format!("OPENQASM 2.0; include \"qelib1.inc\"; qreg q[5]; {call};");

        let circuit = QuantumCircuit::from_qasm(&old).expect(call);

        assert!(evaluate(circuit.get_program()).is_ok(), "{call}");
    }
}

#[test]
fn a_name_that_openqasm_3_keeps_has_an_underscore_added() {
    let old = "OPENQASM 2.0; include \"qelib1.inc\"; qreg input[1]; creg output[1]; \
               x input[0]; measure input -> output;";

    let circuit = QuantumCircuit::from_qasm(old).unwrap();

    assert_eq!(circuit.qregs()[0].name, "input_");
    assert_eq!(circuit.cregs()[0].name, "output_");
}

#[test]
fn a_gate_that_only_stdgates_has_is_the_programs_own_with_an_underscore() {
    let old = "OPENQASM 2.0; include \"qelib1.inc\"; qreg q[2]; \
               gate cphase(t) a, b { cu1(t) a, b; } cphase(1) q[0], q[1];";

    let circuit = QuantumCircuit::from_qasm(old).unwrap();

    assert!(circuit.to_qasm().contains("cphase_(1.0) q[0], q[1];"));
    assert_eq!(circuit.size(), Ok(1));
}

#[test]
fn a_number_that_starts_with_its_point_stays_as_it_is() {
    let old = "OPENQASM 2.0; include \"qelib1.inc\"; qreg q[1]; rx(.5) q[0]; rx(1.) q[0];";

    let converted = convert_qasm2(old).unwrap();

    assert!(converted.ends_with("rx(.5) q[0]; rx(1.) q[0];"));
    assert!(QuantumCircuit::from_qasm(old).is_ok());
}

#[test]
fn a_mistake_is_told_where_it_is_in_the_openqasm_2_program() {
    let start = "OPENQASM 2.0;\ninclude \"qelib1.inc\";\nqreg q[1];\n\n";
    let unknown = format!("{start}rx(1/2) q[0]; rx(2^3) q[0]; nothing q[0];\n");
    let misspelt = format!("{start}rx(1/2) q[0]; rx(2^3) q[0]; cx q[0] q[0];\n");

    let found_later = QuantumCircuit::from_qasm(&unknown)
        .unwrap()
        .evaluate()
        .unwrap_err();
    let found_at_once = QuantumCircuit::from_qasm(&misspelt).unwrap_err();

    // The converted line is `rx(1.0/2.0) q[0]; rx(2.0**3.0) q[0]; …`, which is longer.
    assert_eq!(get_place(&found_later), (5, 29));
    assert_eq!(get_place(&found_at_once), (5, 37));
}

#[test]
fn a_text_in_openqasm_2_that_includes_a_file_of_its_own_is_refused() {
    let old = "OPENQASM 2.0;\ninclude \"qelib1.inc\";\ninclude \"mine.inc\";\nqreg q[1];";

    let error = QuantumCircuit::from_qasm(old).unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unsupported);
    assert_eq!(
        error.message,
        "\"mine.inc\" is included only by a program that is read from a file itself"
    );
    assert_eq!(get_place(&error), (3, 1));
}

/// Writes files into a folder of a test's own, and reads the circuit of the first.
fn read_files(folder: &str, files: &[(&str, &str)]) -> Result<QuantumCircuit, Error> {
    // A folder cargo gives the tests to write in.
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(folder);
    fs::create_dir_all(&folder).unwrap();
    for (name, text) in files {
        fs::write(folder.join(name), text).unwrap();
    }
    QuantumCircuit::from_qasm_file(&folder.join(files[0].0))
}

#[test]
fn the_files_an_openqasm_2_program_includes_are_converted_with_it() {
    let program = "OPENQASM 2.0;\ninclude \"qelib1.inc\";\nqreg input[1];\ninclude \"gates.inc\";\n\
                   half input[0];\ninclude \"last.inc\";";
    let gates = "include \"inner.inc\";\ngate half a { turn(1/2) a; }";
    let inner = "gate turn(t) a { rx(t) a; }";

    let circuit = read_files(
        "qasm2_included",
        &[
            ("main.qasm", program),
            ("gates.inc", gates),
            ("inner.inc", inner),
            ("last.inc", "x input[0];"),
        ],
    )
    .unwrap();

    let expected = "OPENQASM 3.0;\ninclude \"stdgates.inc\";\nqubit[1] input_;\n\
                    gate turn(t) a {\n    rx(t) a;\n}\ngate half a {\n    turn(1.0 / 2.0) a;\n}\n\
                    half input_[0];\nx input_[0];\n";
    assert_eq!(circuit.to_qasm(), expected);
    assert_eq!(circuit.count_ops().unwrap()["rx"], 1);
}

#[test]
fn a_comment_ends_at_the_next_star_and_slash() {
    let old = "OPENQASM 2.0;\ninclude \"qelib1.inc\";\nqreg q[1];\n/*/ opaque g a; */ x q[0];";

    assert_eq!(run(old), [("x".to_owned(), vec![], vec![0])]);
}

#[test]
fn a_library_that_two_files_include_is_defined_once() {
    let program = "OPENQASM 2.0;\ninclude \"qelib1.inc\";\ninclude \"stdgates.inc\";\nqreg q[2];\n\
                   include \"part.inc\";";
    let part = "include \"qelib1.inc\";\nrzz(0.5) q[0], q[1];";

    let circuit = read_files(
        "qasm2_library",
        &[("main.qasm", program), ("part.inc", part)],
    )
    .unwrap();

    assert_eq!(circuit.count_ops().unwrap()["cx"], 2);
}

#[test]
fn a_mistake_in_a_file_an_openqasm_2_program_includes_is_placed_there() {
    let program = "OPENQASM 2.0;\ninclude \"qelib1.inc\";\nqreg q[1];\n  include \"part.inc\";";

    for (folder, part, message) in [
        (
            "qasm2_wrong",
            "x q[0];\nrx(1/2) q[0]; y q[1];",
            "in \"part.inc\", line 2, column 17: ",
        ),
        (
            "qasm2_opaque",
            "\nopaque g a;",
            "in \"part.inc\", line 2, column 1: an opaque gate",
        ),
        (
            "qasm2_comment",
            "include \"none.inc\";\nx q[0]; /* not closed",
            "in \"part.inc\", line 2, column 9: a comment is not closed",
        ),
        (
            "qasm2_statement",
            "include \"none.inc\";\nif (c == 1)",
            "in \"part.inc\", line 2, column 11: the last statement does not end",
        ),
        (
            "qasm2_missing",
            "include \"none.inc\";",
            "in \"none.inc\": the file ",
        ),
        (
            "qasm2_itself",
            "include \"part.inc\";",
            "files include files more than 16 deep",
        ),
    ] {
        let files = [("main.qasm", program), ("part.inc", part)];

        let refusal = match read_files(folder, &files) {
            Ok(circuit) => circuit.evaluate().unwrap_err(),
            Err(error) => error,
        };

        assert!(refusal.message.contains(message), "{}", refusal.message);
        assert_eq!(get_place(&refusal), (4, 3), "{folder}");
    }
}

#[test]
fn an_opaque_gate_and_a_program_of_another_version_are_refused() {
    let opaque = convert_qasm2("OPENQASM 2.0;\nqreg q[1];\n  opaque magic q;").unwrap_err();
    let newer = convert_qasm2("OPENQASM 3.0; qubit q;").unwrap_err();

    assert_eq!(opaque.kind, ErrorKind::Unsupported);
    assert_eq!(
        opaque.message,
        "an opaque gate is not converted: nothing says what it does"
    );
    let place = opaque
        .position
        .map(|position| (position.line, position.column));
    assert_eq!(place, Some((3, 3)));
    assert_eq!(newer.kind, ErrorKind::InvalidInput);
    assert_eq!(
        newer.message,
        "the program does not say that it is OpenQASM 2: OPENQASM 2.0;"
    );
}

#[test]
fn a_register_named_as_a_newer_gate_gets_another_name() {
    let program = r#"OPENQASM 2.0; include "qelib1.inc"; qreg p[1]; gate sx a { h a; } sx p[0];"#;
    let own = "OPENQASM 2.0; gate x a { U(pi,0,pi) a; } qreg q[1]; x q[0];";

    let converted = convert_qasm2(program).unwrap();

    let expected = "qreg p_[1]; gate sx_ a { h a; } sx_ p_[0];";
    assert!(converted.ends_with(expected), "{converted}");
    assert!(
        QuantumCircuit::from_qasm(program)
            .unwrap()
            .evaluate()
            .is_ok()
    );
    assert!(convert_qasm2(own).unwrap().contains("gate x a"));
}

#[test]
fn a_mistake_after_a_version_that_is_written_shorter_is_placed_where_it_was() {
    let circuit = QuantumCircuit::from_qasm("OPENQASM 2.00; qreg q[1]; foo q[0];")
        .expect("a program that is read");

    let error = circuit.evaluate().expect_err("a gate that is not defined");

    assert_eq!(get_place(&error), (1, 27));
}

/// The line and column of a mistake, each counted from 1.
fn get_place(error: &Error) -> (u32, u32) {
    let position = error.position.expect("a mistake with a place");
    (position.line, position.column)
}
