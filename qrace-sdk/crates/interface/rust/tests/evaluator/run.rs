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
//! A program is run on a device, which says what each measurement gave.

use qrace::evaluator::{Device, Gate, Runner, evaluate_static};
use qrace_control::ErrorKind;

use crate::utils::{get_refusal, run};

/// A device that measures what a test says it does, and notes what it is told to do.
struct ScriptedDevice {
    /// What each measurement gives, in order. Once they are used up, 0.
    measurements: Vec<bool>,
    done: Vec<String>,
}

impl ScriptedDevice {
    fn new(measurements: &[bool]) -> Self {
        Self {
            measurements: measurements.to_vec(),
            done: Vec::new(),
        }
    }
}

impl Device for ScriptedDevice {
    fn apply(&mut self, gate: &Gate) {
        self.done.push(format!("{} {:?}", gate.name, gate.targets));
    }

    fn add_phase(&mut self, angle: f64) {
        self.done.push(format!("gphase({angle})"));
    }

    fn measure(&mut self, qubit: usize) -> bool {
        self.done.push(format!("measure {qubit}"));
        if self.measurements.is_empty() {
            return false;
        }
        self.measurements.remove(0)
    }

    fn reset(&mut self, qubit: usize) {
        self.done.push(format!("reset {qubit}"));
    }

    fn delay(&mut self, qubits: &[usize], seconds: f64) {
        self.done.push(format!("delay {qubits:?} {seconds}"));
    }
}

/// Runs a program on a device that measures what it is told to. Gives what the device was
/// asked to do, and the bits of the program at its end.
fn run_on_device(text: &str, measurements: &[bool]) -> (Vec<String>, Vec<bool>) {
    let program = qrace_control::qasm::parse(text).expect("a program that parses");
    let runner = Runner::new(&program).expect("a program that can be run");
    let mut device = ScriptedDevice::new(measurements);
    let bits = runner.run(&mut device).expect("a program that runs");
    (device.done, bits)
}

#[test]
fn a_gate_is_done_only_if_the_bit_it_depends_on_was_measured_as_1() {
    let program = "qubit q; bit c; c = measure q; if (c) { x q; } else { h q; }";

    let (when_one, bits) = run_on_device(program, &[true]);
    let (when_zero, _) = run_on_device(program, &[false]);

    assert_eq!(when_one, ["measure 0", "x [0]"]);
    assert_eq!(bits, [true]);
    assert_eq!(when_zero, ["measure 0", "h [0]"]);
}

#[test]
fn a_loop_goes_on_until_a_measurement_ends_it() {
    let program = "qubit q; bit c; while (!c) { h q; c = measure q; } reset q;";

    let (done, bits) = run_on_device(program, &[false, false, true]);

    let expected = [
        "h [0]",
        "measure 0",
        "h [0]",
        "measure 0",
        "h [0]",
        "measure 0",
        "reset 0",
    ];
    assert_eq!(done, expected);
    assert_eq!(bits, [true]);
}

#[test]
fn a_register_is_read_as_a_number_whose_lowest_bit_is_its_first() {
    let program = "
        qubit[3] q; bit[3] c;
        c = measure q;
        if (c == 6) { x q[0]; }
        if (c[1:2] == 3) { y q[0]; }
        if (c[0] == 0 && c[2] == 1) { z q[0]; }
        switch (c) { case 1, 2 { s q[0]; } case 6 { t q[0]; } default { h q[0]; } }
    ";

    let (done, bits) = run_on_device(program, &[false, true, true]);

    assert_eq!(done[3..], ["x [0]", "y [0]", "z [0]", "t [0]"]);
    assert_eq!(bits, [false, true, true]);
}

#[test]
fn a_qubit_is_measured_into_one_bit_of_a_variable() {
    let program = "
        qubit[2] q; bit[3] c;
        if (true) {
            bit[3] d;
            d[2] = measure q[0];
            d[0:1] = measure q;
            c = d;
        }
    ";

    let (_, bits) = run_on_device(program, &[true, false, true]);

    assert_eq!(bits, [false, true, true]);
}

#[test]
fn a_measurement_goes_into_an_integer_and_a_bool() {
    let program = "
        qubit[3] q; bit[8] c; bit d;
        uint[8] n = measure q;
        int m;
        m = measure q[0:1];
        bool b = measure q[0];
        c = n + m;
        d = bit(b);
    ";

    // 6, 2 and true.
    let measured = [false, true, true, false, true, true];
    let (_, bits) = run_on_device(program, &measured);

    let eight = [false, false, false, true, false, false, false, false];
    assert_eq!(bits[..8], eight);
    assert!(bits[8]);
}

#[test]
fn an_end_in_a_subroutine_ends_the_program() {
    let program = "
        qubit q; bit c;
        def stop_at_one() -> int { bit b = measure q; if (b) { end; } return 1; }
        int n = 0;
        while (true) { n += stop_at_one(); x q; }
        h q;
    ";
    let program = program
        .replace("measure q;", "measure $0;")
        .replace("x q;", "x $0;");
    let program = program.replace("h q;", "h $0;").replace("qubit q; ", "");

    let (done, _) = run_on_device(&program, &[false, false, true]);

    let expected = ["measure 0", "x [0]", "measure 0", "x [0]", "measure 0"];
    assert_eq!(done, expected);
}

#[test]
fn bits_are_given_values_the_program_works_out() {
    let program = "
        qubit q; bit[3] c = \"110\"; bit d;
        c[0] = 1;
        c ^= 4;
        d = c == 3;
    ";

    let (done, bits) = run_on_device(program, &[]);

    assert_eq!(done, Vec::<String>::new());
    assert_eq!(bits, [true, true, false, true]);
}

#[test]
fn a_program_that_reads_no_measured_bit_comes_to_one_list() {
    let fixed = "qubit q; bit[2] c = 2; if (c[1]) { x q; } c[0] = measure q;";

    assert_eq!(
        run(fixed),
        ["set 0 = 0", "set 1 = 1", "x 0", "measure 0 -> 0"]
    );
}

#[test]
fn a_program_that_reads_a_measured_bit_comes_to_no_one_list() {
    let parse = |text| qrace_control::qasm::parse(text).expect("a program that parses");
    let fixed = parse("qubit q; bit c; h q; c = measure q;");
    let dynamic = parse("qubit q; bit c; c = measure q; if (c) { x q; }");
    let wrong = parse("qubit q; bit c; c = measure q; if (c) { x r; }");
    let wrong_before = parse("qubit q; bit c; x r; c = measure q; if (c) { x q; }");

    assert!(evaluate_static(&fixed).unwrap().is_some());
    assert_eq!(evaluate_static(&dynamic).unwrap(), None);
    // What is wrong after a bit is read is found when the program is run.
    assert_eq!(evaluate_static(&wrong).unwrap(), None);
    assert_eq!(
        evaluate_static(&wrong_before).unwrap_err().kind,
        ErrorKind::InvalidInput
    );
    assert!(
        Runner::new(&wrong)
            .unwrap()
            .run(&mut ScriptedDevice::new(&[true]))
            .is_err()
    );
}

#[test]
fn bits_are_not_given_what_does_not_fit_them() {
    let cases = [
        ("bit[2] c = 4;", "4 does not fit in 2 bits"),
        ("bit c; c = 0.5;", "a float is not given to bits"),
        ("bit c; c[1] = 1;", "'c' is one bit, with no members"),
    ];

    for (program, message) in cases {
        let refusal = get_refusal(program);

        assert_eq!(refusal.kind, ErrorKind::InvalidInput, "{program}");
        assert_eq!(refusal.message, message, "{program}");
    }
}

#[test]
fn a_bit_of_a_block_has_what_is_measured_into_it() {
    let program = "
        qubit[2] q; bit c;
        for int i in [0:1] {
            bit seen = measure q[i];
            if (seen) { x q[i]; }
            bit[2] both;
            both = measure q;
            if (both == 1) { c = 1; }
        }
    ";

    let measurements = [true, false, false, false, true, false];
    let (done, bits) = run_on_device(program, &measurements);

    let expected = [
        "measure 0",
        "x [0]",
        "measure 0",
        "measure 1",
        "measure 1",
        "measure 0",
        "measure 1",
    ];
    assert_eq!(done, expected);
    assert_eq!(bits, [true]);
}

#[test]
fn an_alias_of_bits_of_a_block_and_of_the_program_has_what_is_measured_into_it() {
    let program = "
        qubit[2] q; bit c;
        if (true) {
            bit seen;
            let both = seen ++ c;
            both = measure q;
            if (seen) { x q[0]; }
        }
    ";

    let (done, bits) = run_on_device(program, &[true, true]);

    assert_eq!(done, ["measure 0", "measure 1", "x [0]"]);
    assert_eq!(bits, [true]);
}

#[test]
fn measuring_into_a_bit_of_a_block_needs_a_run() {
    let program = "qubit q; if (true) { bit seen = measure q; }";

    let refusal = get_refusal(program);
    let parsed = qrace_control::qasm::parse(program).expect("a program that parses");

    assert_eq!(refusal.kind, ErrorKind::Unsupported);
    assert_eq!(
        refusal.message,
        "this measures into what is no register of the program, which is known only in a run"
    );
    assert_eq!(evaluate_static(&parsed), Ok(None));
}

#[test]
fn a_subroutine_returns_what_it_measured() {
    let program = "
        qubit[2] q; bit c; bit[2] both;
        def measure_x(qubit target) -> bit { h target; return measure target; }
        def measure_pair(qubit[2] pair) -> bit[2] {
            bit[2] seen = measure pair;
            return seen;
        }
        c = measure_x(q[1]);
        both = measure_pair(q);
    ";

    let (done, bits) = run_on_device(program, &[true, false, true]);

    assert_eq!(done, ["h [1]", "measure 1", "measure 0", "measure 1"]);
    assert_eq!(bits, [true, false, true]);
}
