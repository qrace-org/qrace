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

//! A circuit is built, written as OpenQASM 3 and read back.

use qrace_control_error::ErrorKind;
use qrace_sdk_circuit::{QuantumCircuit, parse_qasm};
use qrace_sdk_evaluator::{evaluate, get_names};

const HEADER: &str = "OPENQASM 3.0;\ninclude \"stdgates.inc\";\n";

/// The statements a circuit of 3 qubits and 2 bits has after its declarations.
fn get_body(circuit: &QuantumCircuit) -> String {
    let declarations = format!("{HEADER}qubit[3] q;\nbit[2] c;\n");
    let text = circuit.to_qasm();
    text.strip_prefix(&declarations)
        .unwrap_or_else(|| panic!("{text}"))
        .to_owned()
}

#[test]
fn a_new_circuit_declares_its_qubits_and_bits() {
    let circuit = QuantumCircuit::new(2, 1).unwrap();

    assert_eq!(
        circuit.to_qasm(),
        format!("{HEADER}qubit[2] q;\nbit[1] c;\n")
    );
    assert_eq!((circuit.num_qubits(), circuit.num_clbits()), (2, 1));
    assert_eq!(QuantumCircuit::new(0, 0).unwrap().to_qasm(), HEADER);
}

#[test]
fn a_bell_pair_is_the_program_one_would_write() {
    let mut circuit = QuantumCircuit::new(2, 2).unwrap();
    circuit.h(0).unwrap();
    circuit.cx(0, 1).unwrap();
    circuit.measure(0, 0).unwrap();
    circuit.measure(1, 1).unwrap();

    let expected = "qubit[2] q;\nbit[2] c;\nh q[0];\ncx q[0], q[1];\nc[0] = measure q[0];\nc[1] = measure q[1];\n";
    assert_eq!(circuit.to_qasm(), format!("{HEADER}{expected}"));
}

#[test]
fn a_gate_takes_its_angles_then_its_controls_then_its_targets() {
    let mut circuit = QuantumCircuit::new(3, 2).unwrap();
    circuit.rz(0.5, 1).unwrap();
    circuit.rx(-0.25, 0).unwrap();
    circuit.u(0.1, 0.2, 0.3, 2).unwrap();
    circuit.cp(1.5, 0, 2).unwrap();
    circuit.cu(0.1, 0.2, 0.3, 0.4, 2, 1).unwrap();
    circuit.ccx(0, 1, 2).unwrap();
    circuit.cswap(2, 0, 1).unwrap();

    let expected = "rz(0.5) q[1];\nrx(-0.25) q[0];\nU(0.1, 0.2, 0.3) q[2];\ncp(1.5) q[0], q[2];\n\
                    cu(0.1, 0.2, 0.3, 0.4) q[2], q[1];\nccx q[0], q[1], q[2];\ncswap q[2], q[0], q[1];\n";
    assert_eq!(get_body(&circuit), expected);
}

#[test]
fn every_gate_method_writes_a_gate_that_evaluates() {
    let mut circuit = QuantumCircuit::new(3, 2).unwrap();
    circuit.h(0).unwrap();
    circuit.x(0).unwrap();
    circuit.y(0).unwrap();
    circuit.z(0).unwrap();
    circuit.s(0).unwrap();
    circuit.sdg(0).unwrap();
    circuit.t(0).unwrap();
    circuit.tdg(0).unwrap();
    circuit.sx(0).unwrap();
    circuit.id(0).unwrap();
    circuit.p(0.1, 0).unwrap();
    circuit.rx(0.1, 0).unwrap();
    circuit.ry(0.1, 0).unwrap();
    circuit.rz(0.1, 0).unwrap();
    circuit.u(0.1, 0.2, 0.3, 0).unwrap();
    circuit.cx(0, 1).unwrap();
    circuit.cy(0, 1).unwrap();
    circuit.cz(0, 1).unwrap();
    circuit.ch(0, 1).unwrap();
    circuit.cp(0.1, 0, 1).unwrap();
    circuit.crx(0.1, 0, 1).unwrap();
    circuit.cry(0.1, 0, 1).unwrap();
    circuit.crz(0.1, 0, 1).unwrap();
    circuit.cu(0.1, 0.2, 0.3, 0.4, 0, 1).unwrap();
    circuit.swap(0, 1).unwrap();
    circuit.ccx(0, 1, 2).unwrap();
    circuit.cswap(0, 1, 2).unwrap();

    let evaluation = evaluate(circuit.get_program()).expect("a program that evaluates");

    assert_eq!(evaluation.instructions.len(), 27);
}

#[test]
fn measurements_resets_and_barriers_are_written() {
    let mut circuit = QuantumCircuit::new(3, 2).unwrap();
    circuit.reset(1).unwrap();
    circuit.barrier(&[0, 2]).unwrap();
    circuit.barrier(&[]).unwrap();
    circuit.measure(2, 1).unwrap();

    assert_eq!(
        get_body(&circuit),
        "reset q[1];\nbarrier q[0], q[2];\nbarrier;\nc[1] = measure q[2];\n"
    );
}

#[test]
fn measure_all_adds_a_register_for_what_it_measures() {
    let mut circuit = QuantumCircuit::new(2, 1).unwrap();
    circuit.measure_all().unwrap();

    let expected = "qubit[2] q;\nbit[1] c;\nbit[2] meas;\nbarrier;\nmeas[0] = measure q[0];\nmeas[1] = measure q[1];\n";
    assert_eq!(circuit.to_qasm(), format!("{HEADER}{expected}"));
    assert_eq!(get_names(circuit.cregs()), ["c[0]", "meas[0]", "meas[1]"]);
}

#[test]
fn registers_are_added_after_those_there_are() {
    let mut circuit = QuantumCircuit::new(1, 0).unwrap();
    circuit.add_quantum_register(2, "ancilla").unwrap();
    circuit.add_classical_register(1, "flag").unwrap();
    circuit.x(2).unwrap();
    circuit.measure(2, 0).unwrap();

    let expected = "qubit[1] q;\nqubit[2] ancilla;\nbit[1] flag;\nx ancilla[1];\nflag[0] = measure ancilla[1];\n";
    assert_eq!(circuit.to_qasm(), format!("{HEADER}{expected}"));
}

#[test]
fn what_a_circuit_writes_is_read_back_as_the_same_circuit() {
    let mut circuit = QuantumCircuit::new(2, 2).unwrap();
    circuit.h(0).unwrap();
    circuit.rz(-1e-7, 1).unwrap();
    circuit.measure_all().unwrap();

    let read = QuantumCircuit::from_qasm(&circuit.to_qasm()).expect("a circuit");

    assert_eq!(read.to_qasm(), circuit.to_qasm());
    assert_eq!(
        (read.qregs(), read.cregs()),
        (circuit.qregs(), circuit.cregs())
    );
}

#[test]
fn a_program_that_is_read_keeps_all_of_itself_and_is_added_to() {
    let text = "OPENQASM 3.0;\ndefcalgrammar \"openpulse\";\nqubit a;\nqubit[2] r;\nbit c;\n\
                defcal x $1 {\n    play(drive, gaussian(1.0, 20ns, 5ns));\n}\n\
                for int i in [0:1] {\n    h r[i];\n}\n";
    let mut circuit = QuantumCircuit::from_qasm(text).expect("a circuit");

    circuit.x(1).unwrap();
    circuit.x(2).unwrap();
    circuit.cx(4, 0).unwrap();
    circuit.measure(2, 0).unwrap();

    assert_eq!(
        get_names(circuit.qregs()),
        ["$0", "$1", "a", "r[0]", "r[1]"]
    );
    assert_eq!(
        circuit.to_qasm(),
        format!("{text}x $1;\nx a;\ncx r[1], $0;\nc = measure a;\n")
    );
}

#[test]
fn a_gate_the_program_defines_is_applied_by_its_name() {
    let mut circuit = QuantumCircuit::from_qasm("gate pair a, b { h a; cx a, b; } qubit[2] q;")
        .expect("a circuit");

    circuit.append("pair", &[], &[1, 0]).unwrap();

    assert!(circuit.to_qasm().ends_with("pair q[1], q[0];\n"));
}

#[test]
fn more_qubits_or_bits_than_a_program_may_have_are_refused() {
    let mut circuit = QuantumCircuit::new(65536, 65536).unwrap();

    let refusals = [
        QuantumCircuit::new(usize::MAX, 0).unwrap_err(),
        QuantumCircuit::new(0, 65537).unwrap_err(),
        circuit.add_quantum_register(1, "more").unwrap_err(),
        circuit
            .add_classical_register(usize::MAX, "more")
            .unwrap_err(),
    ];

    let messages: Vec<&str> = refusals
        .iter()
        .map(|error| error.message.as_str())
        .collect();
    assert_eq!(
        messages,
        [
            "a circuit has 65536 qubits at most, and the register 'q' of 18446744073709551615 \
             gives it more",
            "a circuit has 65536 bits at most, and the register 'c' of 65537 gives it more",
            "a circuit has 65536 qubits at most, and the register 'more' of 1 gives it more",
            "a circuit has 65536 bits at most, and the register 'more' of 18446744073709551615 \
             gives it more",
        ]
    );
    assert_eq!(circuit.num_qubits(), 65536);
}

#[test]
fn what_cannot_be_added_is_refused_and_leaves_the_circuit_as_it_was() {
    let mut circuit = QuantumCircuit::new(2, 1).unwrap();
    let before = circuit.clone();

    let refusals = [
        circuit.h(2).unwrap_err(),
        circuit.cx(1, 1).unwrap_err(),
        circuit.rz(f64::NAN, 0).unwrap_err(),
        circuit.append("cx", &[0.5], &[0, 1]).unwrap_err(),
        circuit.append("h; x", &[], &[0]).unwrap_err(),
        circuit.measure(0, 1).unwrap_err(),
        circuit.add_quantum_register(1, "c").unwrap_err(),
        circuit.add_classical_register(0, "d").unwrap_err(),
        QuantumCircuit::new(0, 0)
            .unwrap()
            .measure_all()
            .unwrap_err(),
    ];

    let messages: Vec<&str> = refusals
        .iter()
        .map(|error| error.message.as_str())
        .collect();
    assert_eq!(
        messages,
        [
            "there is no qubit 2: the circuit has 2",
            "the gate 'cx' is on qubit 1 twice",
            "the gate 'rz' is given NaN, which is no angle",
            "the gate 'cx' takes 0 angles and 2 qubits, and is given 1 and 2",
            "'h; x' is not a name a program can use",
            "there is no bit 1: the circuit has 1",
            "the circuit has a register 'c' already",
            "the register 'd' needs 1 member or more",
            "the circuit has no qubits to measure",
        ]
    );
    assert!(
        refusals
            .iter()
            .all(|error| error.kind == ErrorKind::InvalidInput)
    );
    assert_eq!(circuit, before);
}

#[test]
fn a_name_the_language_keeps_or_the_program_uses_is_refused() {
    let text = "const int n = 2; qubit[n] q; float meas = 0.5; gate pair a, b { cx a, b; }";
    let mut circuit = QuantumCircuit::from_qasm(text).expect("a circuit");
    let before = circuit.clone();

    let refusals = [
        circuit.add_quantum_register(2, "if").unwrap_err(),
        circuit.add_classical_register(1, "bit").unwrap_err(),
        circuit.append("while", &[], &[0]).unwrap_err(),
        circuit.add_quantum_register(1, "n").unwrap_err(),
        circuit.add_classical_register(1, "pair").unwrap_err(),
        circuit.measure_all().unwrap_err(),
    ];

    let messages: Vec<&str> = refusals
        .iter()
        .map(|error| error.message.as_str())
        .collect();
    assert_eq!(
        messages,
        [
            "'if' is not a name a program can use",
            "'bit' is not a name a program can use",
            "'while' is not a name a program can use",
            "the program of the circuit uses the name 'n' already",
            "the program of the circuit uses the name 'pair' already",
            "the program of the circuit uses the name 'meas' already",
        ]
    );
    assert_eq!(circuit, before);
    assert!(QuantumCircuit::from_qasm(&circuit.to_qasm()).is_ok());
}

#[test]
fn the_inputs_of_a_program_are_parameters_that_are_given_values() {
    let text = "input float theta; input int turns; qubit q; \
                for int i in [1:turns] { rx(theta) q; }";
    let circuit = QuantumCircuit::from_qasm(text).expect("a circuit");

    let half_bound = circuit.assign_parameters(&[("turns", 2.0)]).unwrap();
    let bound = half_bound.assign_parameters(&[("theta", -0.5)]).unwrap();

    assert_eq!(circuit.parameters(), ["theta", "turns"]);
    assert_eq!(half_bound.parameters(), ["theta"]);
    assert!(bound.parameters().is_empty());
    assert!(bound.to_qasm().contains("const float theta = -0.5;"));
    assert!(bound.to_qasm().contains("const int turns = 2;"));
    let instructions = evaluate(bound.get_program()).unwrap().instructions;
    assert_eq!(instructions.len(), 2);
}

#[test]
fn an_array_and_a_complex_input_are_parameters_value_by_value() {
    let text = "input array[float, 2, 2] a; input complex z; qubit q; \
                rx(a[1][0]) q; ry(imag(z)) q;";
    let circuit = QuantumCircuit::from_qasm(text).expect("a circuit");
    let names = [
        "a[0][0]", "a[0][1]", "a[1][0]", "a[1][1]", "real(z)", "imag(z)",
    ];
    let values = [1.0, 2.0, -3.0, 4.0, 0.5, -0.25];
    let given: Vec<(&str, f64)> = names.into_iter().zip(values).collect();

    let bound = circuit.assign_parameters(&given).unwrap();
    let in_part = circuit.assign_parameters(&given[..1]).unwrap_err();

    assert_eq!(circuit.parameters(), names);
    assert!(bound.parameters().is_empty());
    let angles: Vec<Vec<f64>> = evaluate(bound.get_program())
        .unwrap()
        .instructions
        .iter()
        .map(|instruction| instruction.params())
        .collect();
    assert_eq!(angles, [[-3.0], [-0.25]]);
    assert!(QuantumCircuit::from_qasm(&bound.to_qasm()).is_ok());
    assert_eq!(
        in_part.message,
        "the input 'a' takes all its values at once, and 'a[0][1]' is not given"
    );
}

#[test]
fn an_input_that_is_a_size_gives_the_circuit_its_qubits_when_it_is_given() {
    let text = "input int n; input array[float, n] a; qubit[n] q; bit[n] c; \
                rx(a[n - 1]) q[n - 1];";
    let circuit = QuantumCircuit::from_qasm(text).expect("a circuit");

    let sized = circuit.assign_parameters(&[("n", 2.0)]).unwrap();
    let at_once = circuit
        .assign_parameters(&[("a[0]", 1.0), ("n", 2.0), ("a[1]", 2.0)])
        .unwrap();
    let empty = circuit.assign_parameters(&[("n", 0.0)]).unwrap_err();

    assert_eq!(circuit.parameters(), ["n", "a"]);
    assert_eq!((circuit.num_qubits(), circuit.num_clbits()), (0, 0));
    assert_eq!(sized.parameters(), ["a[0]", "a[1]"]);
    assert_eq!((sized.num_qubits(), sized.num_clbits()), (2, 2));
    assert_eq!(
        evaluate(at_once.get_program()).unwrap().instructions.len(),
        1
    );
    assert!(empty.message.contains("1 to 65536"), "{empty}");
}

#[test]
fn nothing_is_added_while_a_size_is_an_input_without_a_value() {
    let text = "input int n; input int m; qubit[n] q; qubit[m] r;";
    let mut circuit = QuantumCircuit::from_qasm(text).expect("a circuit");

    let mut in_part = circuit.assign_parameters(&[("n", 2.0)]).unwrap();
    let refusals = [
        circuit.add_quantum_register(1, "extra").unwrap_err(),
        in_part.add_classical_register(1, "extra").unwrap_err(),
        in_part.append("h", &[], &[0]).unwrap_err(),
        in_part.barrier(&[]).unwrap_err(),
    ];
    let mut bound = in_part.assign_parameters(&[("m", 1.0)]).unwrap();

    for refusal in refusals {
        assert!(refusal.message.contains("give it a value"), "{refusal}");
    }
    bound.add_quantum_register(1, "extra").unwrap();
    assert_eq!(bound.num_qubits(), 4);
}

#[test]
fn a_size_may_be_a_constant_worked_out_from_an_input() {
    let text = "input uint[4] n; const int m = 2 * n; const int k = m; input array[float, k] a; \
                const int low = n[0:1]; qubit[k] q; qubit[low] r; rx(a[1]) q;";
    let circuit = QuantumCircuit::from_qasm(text).expect("a circuit");

    let at_once = circuit.assign_parameters(&[("n", 1.0), ("a[0]", 1.0), ("a[1]", 2.0)]);

    assert_eq!(circuit.parameters(), ["n", "a"]);
    assert_eq!(at_once.unwrap().num_qubits(), 3);
}

#[test]
fn an_input_array_of_a_size_no_array_has_is_refused_with_the_limit() {
    let text = "input int n; input array[float, n] a; qubit q;";
    let circuit = QuantumCircuit::from_qasm(text).expect("a circuit");
    let many = "input array[float, 65536] a; input array[float, 1] b; qubit q;";

    let refusals = [
        circuit.assign_parameters(&[("n", 0.0)]).unwrap_err(),
        circuit.assign_parameters(&[("n", 70000.0)]).unwrap_err(),
        QuantumCircuit::from_qasm(many).unwrap_err(),
        QuantumCircuit::from_qasm("input array[int, 2] d; qubit[d[0]] q;").unwrap_err(),
    ];

    let messages = refusals.map(|refusal| refusal.message);
    assert!(messages[0].contains("1 to 65536 values"), "{}", messages[0]);
    assert!(messages[1].contains("1 to 65536 values"), "{}", messages[1]);
    assert!(
        messages[2].contains("65536 numbers at most"),
        "{}",
        messages[2]
    );
    assert!(
        messages[3].contains("a size cannot be read from it"),
        "{}",
        messages[3]
    );
}

#[test]
fn an_angle_may_have_parameters_in_it_which_are_declared_once() {
    let mut circuit = QuantumCircuit::new(1, 0).unwrap();
    circuit
        .append_expressions("rx", &["2 * theta + pi / 4"], &[0])
        .unwrap();
    circuit
        .append_expressions("U", &["-theta", "sin(phi)", "0.5"], &[0])
        .unwrap();

    assert_eq!(circuit.parameters(), ["theta", "phi"]);
    assert_eq!(
        circuit.to_qasm(),
        format!(
            "{HEADER}input float theta;\ninput float phi;\nqubit[1] q;\n\
             rx(2 * theta + pi / 4) q[0];\nU(-theta, sin(phi), 0.5) q[0];\n"
        )
    );
    let bound = circuit.assign_parameters(&[("theta", 1.0), ("phi", 0.0)]);
    assert_eq!(bound.unwrap().evaluate().unwrap().instructions.len(), 2);
}

#[test]
fn what_is_no_angle_is_refused_and_changes_nothing() {
    let mut circuit = QuantumCircuit::new(1, 0).unwrap();
    let before = circuit.clone();

    for (angle, expected) in [
        ("", "the angle '' cannot be read"),
        (
            "theta; x q[0]",
            "the angle 'theta; x q[0]' is no expression",
        ),
        ("2 *", "the angle '2 *' cannot be read"),
        (
            "theta; phi",
            "the angle 'theta; phi' is not made of numbers",
        ),
        ("{1, 2}", "the angle '{1, 2}' "),
        ("10ns", "the angle '10ns' is not made of numbers"),
        ("-Infinity", "'Infinity' is no angle"),
        ("x", "'x' is a gate, and cannot be the name of a parameter"),
        ("$0 + 1", "'$0' is a qubit, and no angle"),
    ] {
        let error = circuit
            .append_expressions("rx", &[angle], &[0])
            .unwrap_err();
        assert!(error.message.starts_with(expected), "{}", error.message);
        assert_eq!(error.kind, ErrorKind::InvalidInput);
    }
    assert!(circuit.append_expressions("rx", &["a", "b"], &[0]).is_err());
    assert!(circuit.append_expressions("rx", &["a"], &[1]).is_err());
    assert_eq!(circuit, before);
}

#[test]
fn what_could_not_be_evaluated_is_refused_when_it_is_added() {
    let mut circuit = QuantumCircuit::new(1, 0).unwrap();
    let before = circuit.clone();

    let as_register = circuit.add_quantum_register(1, "rx").unwrap_err();
    let as_angle = circuit.append_expressions("rx", &["q"], &[0]).unwrap_err();

    assert_eq!(
        as_register.message,
        "'rx' is a gate of \"stdgates.inc\", and cannot be the name of a register"
    );
    assert_eq!(as_angle.message, "'q' is a qubit, and no angle");
    assert_eq!(circuit, before);
}

#[test]
fn a_parameter_is_given_a_value_of_its_type_before_the_circuit_is_evaluated() {
    let text = "input float theta; input int turns; input bool is_on; qubit q; rx(theta) q;";
    let circuit = QuantumCircuit::from_qasm(text).expect("a circuit");

    let refusals = [
        evaluate(circuit.get_program()).unwrap_err(),
        circuit.assign_parameters(&[("phi", 1.0)]).unwrap_err(),
        circuit.assign_parameters(&[("turns", 1.5)]).unwrap_err(),
        circuit
            .assign_parameters(&[("theta", f64::NAN)])
            .unwrap_err(),
        circuit
            .assign_parameters(&[("theta", 1.0), ("theta", 2.0)])
            .unwrap_err(),
    ];

    let messages: Vec<&str> = refusals
        .iter()
        .map(|error| error.message.as_str())
        .collect();
    assert_eq!(
        messages,
        [
            "the input 'theta' has no value: it is given one before the program is run",
            "the program has no input named 'phi' to give a value",
            "the input 'turns' takes a whole number, and is given 1.5",
            "the input 'theta' is given NaN, which is no number",
            "the input 'theta' is given a value twice",
        ]
    );
    assert!(
        refusals
            .iter()
            .all(|error| error.kind == ErrorKind::InvalidInput)
    );
    let bound = circuit.assign_parameters(&[("is_on", 1.0)]).unwrap();
    assert!(bound.to_qasm().contains("const bool is_on = true;"));
}

#[test]
fn a_delay_is_written_in_its_unit_on_the_qubits_it_is_given() {
    let mut circuit = QuantumCircuit::new(2, 0).unwrap();

    circuit.delay(100.0, &[0], "ns").unwrap();
    circuit.delay(2.5, &[], "us").unwrap();

    assert!(
        circuit
            .to_qasm()
            .ends_with("delay[100ns] q[0];\ndelay[2.5us];\n")
    );
    let refusals = [
        circuit.delay(1.0, &[0], "dt").unwrap_err().message,
        circuit.delay(-1.0, &[0], "ns").unwrap_err().message,
        circuit.delay(f64::NAN, &[0], "ns").unwrap_err().message,
    ];
    assert_eq!(
        refusals,
        [
            "a delay is in ns, us, ms or s, and not in 'dt'",
            "a delay lasts 0 or more, and not -1",
            "a delay lasts 0 or more, and not NaN",
        ]
    );
}

#[test]
fn the_depth_is_the_longest_row_of_operations_that_wait_for_one_another() {
    let mut circuit = QuantumCircuit::new(3, 3).unwrap();
    assert_eq!(circuit.depth().unwrap(), 0);

    circuit.h(0).unwrap();
    circuit.x(2).unwrap();
    circuit.cx(0, 1).unwrap();
    circuit.barrier(&[]).unwrap();
    circuit.delay(10.0, &[1], "ns").unwrap();
    circuit.measure(1, 0).unwrap();
    circuit.measure(2, 0).unwrap();

    // h, cx, delay and measure on qubit 1, then the measure of qubit 2 into the same bit.
    assert_eq!(circuit.depth().unwrap(), 5);
    assert_eq!(circuit.size().unwrap(), 6);
}

#[test]
fn operations_are_counted_by_name_as_the_program_comes_to_them() {
    let text = "qubit[2] q; bit[2] c; gate pair a, b { h a; cx a, b; } \
                for int i in [1:3] { pair q[0], q[1]; } reset q[0]; barrier q; c = measure q;";
    let circuit = QuantumCircuit::from_qasm(text).unwrap();

    let counts = circuit.count_ops().unwrap();

    let expected = [
        ("barrier", 1),
        ("cx", 3),
        ("h", 3),
        ("measure", 2),
        ("reset", 1),
    ];
    let counted: Vec<(&str, usize)> = counts
        .iter()
        .map(|(name, count)| (name.as_str(), *count))
        .collect();
    assert_eq!(counted, expected);
    assert_eq!(circuit.depth().unwrap(), 8);
}

#[test]
fn circuits_of_one_program_are_equal_whether_read_from_text_or_a_syntax_tree() {
    let text = "qubit[2] q; h q[0]; cx q[0], q[1];";
    let program = parse_qasm(text).expect("a program that parses");

    let read = QuantumCircuit::from_qasm(text).expect("a circuit");
    let wrapped = QuantumCircuit::from_program(program).expect("a circuit");

    assert_eq!(read, wrapped);
}
