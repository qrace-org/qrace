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

//! A program is evaluated to the gates, measurements, resets and barriers it does.

use std::f64::consts::PI;

use qrace::evaluator::{
    Instruction, Operation, Register, bind_inputs, evaluate, get_names, get_registers, get_size,
};
use qrace_control::ErrorKind;
use qrace_control::gates::one_qubit;

use crate::utils::{describe, evaluate_text, get_refusal, list, run};

fn get_register(name: &str, size: usize, is_indexed: bool) -> Register {
    Register {
        name: name.to_owned(),
        size,
        is_indexed,
    }
}

#[test]
fn a_gate_is_on_the_qubits_it_names() {
    let evaluation = evaluate_text("qubit[2] q; h q[0]; cx q[0], q[1];");

    let Instruction::Gate(cx) = &evaluation.instructions[1] else {
        panic!("{:?}", evaluation.instructions);
    };
    assert_eq!((cx.name.as_str(), cx.base.as_str()), ("cx", "x"));
    assert_eq!(
        (cx.controls.as_slice(), cx.targets.as_slice()),
        (&[0][..], &[1][..])
    );
    assert_eq!(cx.operation, Operation::Unitary(one_qubit::X));
}

#[test]
fn an_instruction_says_its_name_its_numbers_its_qubits_and_its_bits() {
    let evaluation = evaluate_text(
        "qubit[3] q; bit[2] c; negctrl @ rx(0.5) q[2], q[0]; negctrl @ ctrl @ x q[0], q[1], q[2];
        gphase(pi); barrier q[0], q[1];
        c[1] = measure q[1]; delay[2s] q[0]; if (c[1]) { x q[2]; c[0] = 1; } else { reset q[0]; }",
    );

    let mut found = Vec::new();
    for instruction in &evaluation.instructions {
        found.push((
            instruction.name(),
            instruction.params(),
            instruction.qubits(),
            instruction.clbits(),
        ));
    }

    let expected = [
        ("crx_o0", vec![0.5], vec![2, 0], vec![]),
        // The closed control comes first, so the two are to make the number 1.
        ("ccx_o1", vec![], vec![1, 0, 2], vec![]),
        ("gphase", vec![PI], vec![], vec![]),
        ("barrier", vec![], vec![0, 1], vec![]),
        ("measure", vec![], vec![1], vec![1]),
        ("delay", vec![2.0], vec![0], vec![]),
        ("if_else", vec![], vec![2, 0], vec![1, 0]),
    ];
    let expected = expected.map(|(name, params, qubits, clbits)| {
        let name: String = name.to_owned();
        (name, params, qubits, clbits)
    });
    assert_eq!(found, expected);
}

#[test]
fn a_condition_lists_the_numbers_it_holds_for() {
    let evaluation = evaluate_text("qubit[2] q; bit[2] c; c = measure q; if (c != 1) { x q[0]; }");

    let Some(Instruction::Branch(branch)) = evaluation.instructions.last() else {
        panic!("{:?}", evaluation.instructions);
    };
    assert_eq!(branch.condition.clbits, [0, 1]);
    assert_eq!(branch.condition.values(), [0, 2, 3]);
}

#[test]
fn qubits_and_bits_are_numbered_in_the_order_they_are_declared() {
    let evaluation = evaluate_text("qubit a; bit[2] c; qubit[2] q; bit d; x q[1]; x a;");

    assert_eq!(list(&evaluation), ["x 2", "x 0"]);
    assert_eq!(
        evaluation.qregs,
        [get_register("a", 1, false), get_register("q", 2, true)]
    );
    assert_eq!(get_names(&evaluation.cregs), ["c[0]", "c[1]", "d"]);
    assert_eq!(get_size(&evaluation.qregs), 3);
}

#[test]
fn hardware_qubits_come_first_and_are_numbered_as_they_are_named() {
    let evaluation = evaluate_text("qubit q; x $2; x q;");

    assert_eq!(list(&evaluation), ["x 2", "x 3"]);
    assert_eq!(get_names(&evaluation.qregs), ["$0", "$1", "$2", "q"]);
}

#[test]
fn a_gate_on_registers_is_applied_to_each_of_their_members() {
    let program = "qubit[2] q; qubit[2] r; qubit a; h q; cx q, r; cx a, q;";

    assert_eq!(
        run(program),
        ["h 0", "h 1", "cx 0 2", "cx 1 3", "cx 4 0", "cx 4 1"]
    );
}

#[test]
fn an_index_picks_one_member_or_several() {
    let program = "qubit[4] q; x q[-1]; x q[1:2]; x q[{0, 3}]; x q[:1]; x q[0:2:3];";

    assert_eq!(
        run(program),
        [
            "x 3", "x 1", "x 2", "x 0", "x 3", "x 0", "x 1", "x 0", "x 2"
        ]
    );
}

#[test]
fn a_range_counts_from_the_end_below_zero() {
    let program = "qubit[4] q; x q[0:-2]; y q[-2:-1]; z q[-1:-2:0]; h q[2:1];";

    assert_eq!(
        run(program),
        ["x 0", "x 1", "x 2", "y 2", "y 3", "z 3", "z 1"]
    );
}

#[test]
fn a_for_loop_is_run_over_its_range_or_its_set() {
    let program = "
        qubit[4] q;
        for int i in [0:2] { h q[i]; }
        for int i in [3:-2:0] { x q[i]; }
        for uint i in {2, 0} { z q[i]; }
    ";

    assert_eq!(
        run(program),
        ["h 0", "h 1", "h 2", "x 3", "x 1", "z 2", "z 0"]
    );
}

#[test]
fn break_and_continue_and_end_leave_where_they_say() {
    let program = "
        qubit[5] q;
        for int i in [0:4] {
            if (i == 1) { continue; }
            if (i == 3) { break; }
            h q[i];
        }
        x q[0];
        end;
        x q[1];
    ";

    assert_eq!(run(program), ["h 0", "h 2", "x 0"]);
}

#[test]
fn a_while_loop_runs_until_its_condition_is_false() {
    let program = "qubit q; int n = 0; while (n < 3) { x q; n += 1; }";

    assert_eq!(run(program), ["x 0", "x 0", "x 0"]);
}

#[test]
fn an_if_runs_the_branch_its_condition_picks() {
    let program = "
        qubit q;
        const int n = 3;
        if (n % 2 == 1 && n > 2) { x q; } else { y q; }
        if (!true) { z q; } else { h q; }
    ";

    assert_eq!(run(program), ["x 0", "h 0"]);
}

#[test]
fn the_angles_of_a_gate_are_worked_out_in_radians() {
    let evaluation = evaluate_text(
        "qubit q; const float half = pi / 2; angle a = 2 * half; rz(half) q; rx(-a + sin(0)) q;",
    );

    let mut angles = Vec::new();
    for instruction in &evaluation.instructions {
        if let Instruction::Gate(gate) = instruction {
            angles.push(gate.params[0]);
        }
    }
    assert_eq!(angles, [PI / 2.0, -PI]);
}

#[test]
fn a_defined_gate_is_opened_into_the_gates_of_its_body() {
    let program = "
        gate turn(theta) a { rz(theta / 2) a; }
        gate pair(theta) a, b { h a; cx a, b; turn(theta) b; }
        qubit[3] q;
        pair(1.0) q[2], q[0];
    ";

    assert_eq!(run(program), ["h 2", "cx 2 0", "rz(0.5) 0"]);
}

#[test]
fn a_defined_gate_is_applied_to_each_member_of_a_register() {
    let program = "gate flip a { x a; } qubit[2] q; flip q;";

    assert_eq!(run(program), ["x 0", "x 1"]);
}

#[test]
fn a_program_defines_a_standard_gate_only_if_it_does_not_include_them() {
    let own = "gate h a { x a; } qubit q; h q;";
    let included = "include \"stdgates.inc\"; gate h a { x a; } qubit q; h q;";

    assert_eq!(run(own), ["x 0"]);
    assert_eq!(
        get_refusal(included).message,
        "'h' is a gate of \"stdgates.inc\", which the program includes"
    );
}

#[test]
fn the_body_of_a_gate_sees_constants_and_not_variables() {
    let with_constant = "const float turn = 0.25; gate g a { rz(turn) a; } qubit q; g q;";
    let with_variable = "float turn = 0.25; gate g a { rz(turn) a; } qubit q; g q;";

    assert_eq!(run(with_constant), ["rz(0.25) 0"]);
    assert_eq!(
        get_refusal(with_variable).message,
        "there is no variable named 'turn'"
    );
}

#[test]
fn the_name_of_an_included_gate_is_not_free() {
    let include = "include \"stdgates.inc\";";
    for declaration in [
        "int x;",
        "const float p = 1;",
        "output bit t;",
        "bit h;",
        "qubit[2] s;",
        "def x() { }",
        "gate x a { }",
    ] {
        for text in [
            format!("{include} {declaration}"),
            format!("{declaration} {include}"),
        ] {
            let refusal = get_refusal(&text);

            assert_eq!(refusal.kind, ErrorKind::InvalidInput, "{text}");
            assert!(refusal.message.contains("stdgates.inc"), "{refusal}");
        }
    }
}

#[test]
fn a_block_may_hide_the_name_of_an_included_gate() {
    let evaluation = evaluate_text(
        "include \"stdgates.inc\"; qubit q; for int x in [1:2] { int h = x; if (h == 2) z q; }",
    );

    assert_eq!(evaluation.instructions.len(), 1);
}

#[test]
fn a_gate_that_applies_itself_is_refused() {
    let refusal = get_refusal("gate again a { again a; } qubit q; again q;");

    assert_eq!(refusal.kind, ErrorKind::InvalidInput);
    assert!(refusal.message.contains("may apply itself"), "{refusal}");
}

#[test]
fn a_measurement_goes_into_the_bits_it_names() {
    let program = "
        qubit[2] q; bit[2] c; bit d;
        measure q -> c;
        d = measure q[1];
        measure q[0];
        bit[2] e = measure q;
    ";

    assert_eq!(
        run(program),
        [
            "measure 0 -> 0",
            "measure 1 -> 1",
            "measure 1 -> 2",
            "measure 0",
            "measure 0 -> 3",
            "measure 1 -> 4"
        ]
    );
}

#[test]
fn a_barrier_has_each_qubit_once_in_the_order_they_are_named() {
    assert_eq!(run("qubit[3] q; barrier q[2], q, q[0];"), ["barrier 2 0 1"]);
}

#[test]
fn resets_barriers_and_phases_are_kept() {
    let program = "qubit[2] q; qubit a; reset q; barrier q[1], a; barrier; gphase(0.5);";

    assert_eq!(
        run(program),
        [
            "reset 0",
            "reset 1",
            "barrier 1 2",
            "barrier 0 1 2",
            "gphase(0.5)"
        ]
    );
}

#[test]
fn what_only_pulses_need_is_passed_over() {
    let program = "
        defcalgrammar \"openpulse\";
        pragma keep this;
        cal { port d0; }
        defcal x $0 { }
        qubit q;
        box { x q; }
        nop q;
    ";

    assert_eq!(run(program), ["x 1"]);
}

#[test]
fn a_variable_ends_with_its_block() {
    let refusal = get_refusal("qubit q; { int n = 1; } if (n == 1) { x q; }");

    assert_eq!(refusal.message, "there is no variable named 'n'");
}

#[test]
fn a_refusal_says_where_in_the_program_it_is() {
    let refusal = get_refusal("qubit q;\n  hh q;");

    assert_eq!(
        refusal.to_string(),
        "invalid input: line 2, column 3: there is no gate named 'hh'"
    );
}

#[test]
fn what_a_program_may_not_say_is_invalid() {
    let cases = [
        (
            "qubit[2] q; cx q[0];",
            "the gate 'cx' takes 0 angles and 2 qubits, and is given 0 and 1",
        ),
        (
            "qubit[2] q; cx q[1], q[1];",
            "the gate 'cx' is on 'q[1]' twice",
        ),
        ("qubit[2] q; x q[2];", "'q' has 2 members, and none at 2"),
        (
            "array[int, 3] a = {1, 2};",
            "an array of 3 values is given 2",
        ),
        (
            "array[int, 2] a = {1, 2.5};",
            "a float is not given to an int without a cast",
        ),
        (
            "array[int, 2, 2] a = {{1, 2}, {3}};",
            "an array of 2 values is given 1",
        ),
        (
            "array[int, 2, 2] a; array[int, 4] b; a = b;",
            "an array of 2 x 2 values is given 4",
        ),
        (
            "array[int, 2, 2] a; int b = a[0];",
            "this is a part of the array 'a', and no value",
        ),
        (
            "array[int, 2] a; a[0, 1] = 1;",
            "'a' has fewer dimensions than indices",
        ),
        (
            "array[int, 2] a; a[1:0] = a;",
            "a range names no member of 'a'",
        ),
        (
            "array[int, 2] a; a = 1;",
            "an array is given values in braces, as {1, 2, 3}, or another array",
        ),
        (
            "array[int, 2] a; a += a;",
            "an array is changed one value at a time",
        ),
        (
            "array[int, 2] a; int b = sizeof(a, 1);",
            "this has 1 dimensions, and none at 1",
        ),
        (
            "array[int, 2, 2] a; for int b in a { }",
            "a loop is over an array of one dimension",
        ),
        (
            "def f(readonly array[int, 2] b) { b[0] = 1; } array[int, 2] a; f(a);",
            "'b' is readonly, and keeps its values",
        ),
        (
            "def g(mutable array[int, 2] c) { }
             def f(readonly array[int, 2] b) { g(b); } array[int, 2] a; f(a);",
            "'b' is readonly, and keeps its values",
        ),
        (
            "def f(mutable array[int, 2] b, readonly array[int, 2] c) { }
             array[int, 3] a; f(a[0:1], a[1:2]);",
            "a value of the array 'a' is given twice, and the subroutine may change it",
        ),
        (
            "def f(readonly array[int, 2] b) { } array[int, 3] a; f(a);",
            "the argument 'b' takes an array of 2 values, and is given one of 3",
        ),
        (
            "def f(readonly array[int, #dim = 2] b) { } array[int, 3] a; f(a);",
            "the argument 'b' takes an array of 2 dimensions, and is given one of 1",
        ),
        (
            "def f(readonly array[int, 2] b) { } array[float, 2] a; f(a);",
            "the argument 'b' takes an array of another type",
        ),
        (
            "def f(readonly array[int, 2] b) { } f(1);",
            "the argument 'b' is given an array by its name",
        ),
        (
            "int i = 1; int j = rotl(i, 1);",
            "'i' has no bits to pick: it has no size",
        ),
        (
            "int i = 1; int j = popcount(i + 1);",
            "this needs bits, or a uint of a size, such as uint[8](x)",
        ),
        (
            "const uint[4] i = 1; i[0] = 0;",
            "'i' is a constant, and keeps its value",
        ),
        (
            "uint[2] i = 1; int j = rotl(i);",
            "there is no function 'rotl' of 1 arguments",
        ),
        (
            "int i = 1; int j = i[0];",
            "'i' has no bits to pick: it has no size",
        ),
        ("uint[4] i = 1; i[0] = 2;", "2 does not fit in 1 bits"),
        (
            "uint[4] i; i[0] = 1;",
            "'i' is read before it is given a value",
        ),
        (
            "uint[4] i = 1; i[4] = 1;",
            "'i' has 4 members, and none at 4",
        ),
        (
            "array[int, 2] a; a[2] = 1;",
            "'a' has 2 members, and none at 2",
        ),
        (
            "qubit q; array[int, 2] a; rx(a) q;",
            "'a' is an array, and has a value at each index",
        ),
        (
            "qubit q; delay[1] q;",
            "a duration is needed here, as 100ns is",
        ),
        (
            "qubit q; delay[10ns - 20ns] q;",
            "nothing lasts less than no time",
        ),
        ("qubit q; x[1] q;", "a duration is needed here, as 100ns is"),
        (
            "qubit q; box[unknown] { x q; }",
            "there is no variable named 'unknown'",
        ),
        (
            "qubit q; duration d = 10ns; rx(d) q;",
            "a duration is here where a number is needed",
        ),
        (
            "qubit q; gate g a { delay[10ns] a; } g q;",
            "a delay is in the body of a gate, which only applies gates",
        ),
        (
            "qubit q; let other = 1;",
            "an alias is of qubits or bits by their names: let pair = q[0:1];",
        ),
        (
            "qubit q; let other = q; qubit other;",
            "'other' is declared already",
        ),
        (
            "def f(int n) { } f(1, 2);",
            "'f' takes 1 arguments, and is given 2",
        ),
        (
            "def f() { } def f() { }",
            "the subroutine 'f' is defined already",
        ),
        (
            "qubit q; def f() { } rx(f()) q;",
            "'f' returns nothing to use here",
        ),
        (
            "def f() -> int { } f();",
            "'f' ends without the value it says it returns",
        ),
        (
            "def f() { return 1; } f();",
            "'f' returns a value, and says it returns none",
        ),
        (
            "def f() -> int { return f(); } f();",
            "subroutines call subroutines more than 64 deep: one of them may call itself without end",
        ),
        (
            "qubit[2] q; def f(qubit[2] pair) { } f(q[0]);",
            "the argument 'pair' takes 2 qubits, and is given 1",
        ),
        (
            "qubit q; def f(qubit target) { } f(1);",
            "the argument 'target' is given qubits by their name",
        ),
        (
            "int v = 1; def f() -> int { return v; } f();",
            "there is no variable named 'v'",
        ),
        (
            "qubit q; gate g a { f(); } def f() { } g q;",
            "a subroutine is called in the body of a gate, which only applies gates",
        ),
        (
            "qubit[2] q; ctrl @ x q[0];",
            "the gate 'x' takes 0 angles and 2 qubits, 1 of them for its modifiers to control, and is given 0 and 1",
        ),
        (
            "qubit[2] q; ctrl @ x q[0], q[0];",
            "the gate 'x' is on 'q[0]' twice",
        ),
        (
            "qubit[2] q; ctrl(0) @ x q[0];",
            "a gate is controlled by 1 qubit or more, and not 0",
        ),
        (
            "qubit q; ctrl @ gphase(1);",
            "'gphase' takes the 1 qubits its modifiers control, and is given 0",
        ),
        (
            "qubit[2] q; x q[0:99999999999];",
            "'q' has 2 members, and none at 99999999999",
        ),
        (
            "qubit[2] q; x q[-3:1];",
            "'q' has 2 members, and none at -3",
        ),
        (
            "qubit q; gate g a { end; } g q;",
            "the body of a gate only applies gates: it neither ends the program nor leaves a loop",
        ),
        ("qubit q; x q[0];", "'q' is one qubit, with no members"),
        ("qubit q; x r;", "there is no qubit named 'r'"),
        ("qubit q; bit c; x c;", "'c' is not a qubit"),
        (
            "qubit[2] q; qubit[3] r; cx q, r;",
            "a gate is on registers of different sizes",
        ),
        (
            "qubit[2] q; bit c; measure q -> c;",
            "2 qubits are measured into 1 bits",
        ),
        ("qubit q; qubit q;", "'q' is declared already"),
        ("qubit[0] q;", "a size is 1 or more, and this is 0"),
        (
            "qubit q; int n; rz(n) q;",
            "'n' is read before it is given a value",
        ),
        (
            "qubit q; const int n = 1; n = 2;",
            "'n' is a constant, and keeps its value",
        ),
        (
            "qubit q; int n = 1.5;",
            "a float is not given to an int without a cast",
        ),
        ("qubit q; rz(1 / 0) q;", "a division by zero"),
        (
            "const duration d = 10ns; d = 5ns;",
            "'d' is a constant, and keeps its value",
        ),
        (
            "duration d = 10ns; d &= 2;",
            "an operator on bits is for integers",
        ),
        (
            "qubit[2] q; let pair = q[0] ++ q[0];",
            "the alias 'pair' has the same qubit twice",
        ),
        ("gate g a { } def g() { }", "'g' is a gate already"),
        ("def f() { } gate f a { }", "'f' is a subroutine already"),
        ("def f() { } int f = 2;", "'f' is a subroutine already"),
        ("int f = 2; def f() { }", "'f' is declared already"),
        ("gate g a { } qubit g;", "'g' is a gate already"),
        ("duration d = 1e300s;", "this duration is too long"),
        (
            "duration d = 10ns; d *= 5ns;",
            "this operator is not for durations",
        ),
        (
            "duration d = 10ns; bool b = d < 5;",
            "a duration is here where a number is needed",
        ),
        (
            "float f = 10ns;",
            "a duration is not given to a float without a cast",
        ),
        (
            "qubit q; duration d = 1ns; if (d) { x q; }",
            "a duration is neither true nor false",
        ),
        (
            "int[8] i = 1; i <<= -1;",
            "a shift is by 0 places or more, and not -1",
        ),
        (
            "int n = 9223372036854775807; n += 1;",
            "the result is too large for an integer",
        ),
        (
            "gate U(a, b, c) q { } qubit q;",
            "'U' is built in and cannot be defined",
        ),
        (
            "qubit q; { qubit r; }",
            "qubits are declared outside every block and gate",
        ),
    ];

    for (program, message) in cases {
        let refusal = get_refusal(program);

        assert_eq!(refusal.kind, ErrorKind::InvalidInput, "{program}");
        assert_eq!(refusal.message, message, "{program}");
    }
}

#[test]
fn what_is_not_evaluated_yet_is_unsupported_and_says_so() {
    let cases = [
        (
            "qubit q; bit c; c = measure q; while (c) { x q; c = measure q; }",
            "this reads a bit whose value is known only in a run, and so is what depends on it",
        ),
        (
            "qubit[2] q; pow(0.5) @ swap q[0], q[1];",
            "a swap is raised to whole powers only, and not to 0.5",
        ),
        (
            "qubit[2] q; gate g a, b { h a; cx a, b; } pow(0.5) @ g q[0], q[1];",
            "the power 0.5 is not a whole number, and is taken of a gate made of 2 gates: only one gate has such a power",
        ),
        (
            "qubit q; pow(1000000000) @ x q;",
            "a power comes to more than 1000000 instructions",
        ),
        (
            "qubit q; bit c; def f() { end; } c = measure q; if (c) { f(); }",
            "an 'end' depends on a bit whose value is known only in a run",
        ),
        (
            "qubit q; bit c; def f(bit b) -> bool { if (b) { end; } return true; } \
             c = measure q; if (f(c)) { x q; }",
            "an 'end' depends on a bit whose value is known only in a run",
        ),
        (
            "qubit q; delay[10dt] q;",
            "a duration in steps of a device, dt, is not evaluated yet",
        ),
        (
            "bit[2] c; for bit b in c[0:1] { }",
            "a loop over what is no range, set or array is not evaluated yet",
        ),
        ("stretch s;", "a variable of this type is not evaluated yet"),
        (
            "array[int, 2] a; int b = a[{0, 1}];",
            "a set of the members of an array is not evaluated yet",
        ),
        ("uint[65] n;", "a size here is 1 to 64, and this is 65"),
        (
            "if (true) { bit[64] a; bit b; let all = a ++ b; int m = all; }",
            "more than 64 bits are not used as one number",
        ),
        (
            "qubit q; duration d = durationof({x q;});",
            "durationof is not evaluated yet",
        ),
        (
            "array[int, 70000] a;",
            "an array has 1 to 65536 values, and one of this size not",
        ),
        (
            "include \"other.inc\";",
            "the file \"other.inc\" is not here to include: a program read from its file has the files beside it",
        ),
        (
            "qubit[65536] q; qubit r;",
            "a program has 65536 qubits at most, and as many bits",
        ),
        (
            "bit[65537] c;",
            "a program has 65536 qubits at most, and as many bits",
        ),
    ];

    for (program, message) in cases {
        let refusal = get_refusal(program);

        assert_eq!(refusal.kind, ErrorKind::Unsupported, "{program}");
        assert_eq!(refusal.message, message, "{program}");
    }
}

#[test]
fn the_registers_of_a_program_are_read_without_running_it() {
    let text = "
        const int n = 2;
        qubit[n + 1] q;
        bit[n] c;
        int count = 0;
        c[0] = measure q[0];
        if (c[0]) { x $1; }
    ";
    let program = qrace_control::qasm::parse(text).expect("a program that parses");

    let registers = get_registers(&program).expect("registers");

    assert_eq!(
        get_names(&registers.qregs),
        ["$0", "$1", "q[0]", "q[1]", "q[2]"]
    );
    assert_eq!(registers.cregs, [get_register("c", 2, true)]);
}

#[test]
fn a_gate_under_modifiers_is_named_for_what_it_became() {
    let cases = [
        ("ctrl @ x q[0], q[1];", vec!["cx 0 1"]),
        ("ctrl(2) @ x q[0], q[1], q[2];", vec!["ccx 0 1 2"]),
        ("negctrl @ x q[0], q[1];", vec!["cx o0 1"]),
        ("negctrl @ ctrl @ x q[0], q[1], q[2];", vec!["ccx 1 o0 2"]),
        ("ctrl @ x q, r;", vec!["cx 0 3", "cx 1 4", "cx 2 5"]),
        ("inv @ s q[0];", vec!["sdg 0"]),
        ("inv @ h q[0];", vec!["h 0"]),
        ("inv @ cx q[0], q[1];", vec!["cx 0 1"]),
        ("inv @ rx(0.5) q[0];", vec!["rx(-0.5) 0"]),
        ("inv @ U(1, 2, 3) q[0];", vec!["U_dg(1, 2, 3) 0"]),
        ("inv @ inv @ U(1, 2, 3) q[0];", vec!["U(1, 2, 3) 0"]),
        ("ctrl @ inv @ s q[0], q[1];", vec!["csdg 0 1"]),
        ("pow(2) @ x q[0];", vec!["x 0", "x 0"]),
        ("pow(-2) @ s q[0];", vec!["sdg 0", "sdg 0"]),
        ("pow(0.5) @ x q[0];", vec!["x^0.5 0"]),
        ("ctrl @ gphase(0.5) q[0];", vec!["p(0.5) 0"]),
        ("ctrl(2) @ gphase(0.5) q[0], q[1];", vec!["cp(0.5) 0 1"]),
        (
            "negctrl @ gphase(0.5) q[0];",
            vec!["x 0", "p(0.5) 0", "x 0"],
        ),
        (
            "pair q[0], q[1]; inv @ pair q[0], q[1];",
            vec!["h 0", "cx 0 1", "cx 0 1", "h 0"],
        ),
    ];

    for (statement, instructions) in cases {
        let program =
            format!("qubit[3] q; qubit[3] r; gate pair a, b {{ h a; cx a, b; }} {statement}");

        assert_eq!(run(&program), instructions, "{statement}");
    }
}

#[test]
fn a_sized_integer_wraps_around_and_a_plain_one_does_not() {
    let program = "
        qubit q;
        uint[4] count = 14;
        for int i in [0:3] { count += 1; }
        if (count == 2) { x q; }
        int[8] signed = 127;
        signed += 1;
        if (signed == -128) { y q; }
        int[3] narrowed = int[3](11.7);
        if (narrowed == 3) { z q; }
        uint[32] squared = 4294967295;
        squared *= squared;
        if (squared == 1) { h q; }
        uint[63] largest = 9223372036854775807;
        largest += 1;
        if (largest == 0) { s q; }
        uint[8] raised = 3;
        raised **= 70;
        if (raised == 217) { t q; }
    ";

    assert_eq!(run(program), ["x 0", "y 0", "z 0", "h 0", "s 0", "t 0"]);
}

#[test]
fn a_sized_integer_keeps_its_size_through_an_expression() {
    let cases = [
        "uint[8] a = 200; uint[8] b = 100; uint c = a + b; if (c == 44)",
        "uint[8] a = 200; uint[8] b = 100; if ((a + b) / 2 == 22)",
        "uint[8] a = 200; uint[16] b = 100; if (a + b == 300)",
        "uint[4] a = 15; if (a + 1 == 16)",
        "uint[4] a = 0; if (~a == 15)",
        "uint[4] a = 1; if (-a == 15)",
        "uint[4] a = 9; if (a << 1 == 2)",
        "int[8] a = 100; if (a + a == -56)",
        "int[8] a = -1; uint[8] b = 2; if (a / b == 127)",
        "uint[8] a = 255; if (uint[8](300) + a == 43)",
    ];

    for case in cases {
        let program = format!("qubit q; {case} {{ x q; }}");

        assert_eq!(run(&program), ["x 0"], "{case}");
    }
}

#[test]
fn an_integer_may_be_of_64_bits() {
    let cases = [
        "uint[64] a = 18446744073709551615; uint[64] b = a + 1; if (b == 0)",
        "uint[64] a = 18446744073709551615; if (a + 2 == 1)",
        "uint[64] a = 0; a -= 1; if (a == 18446744073709551615)",
        "uint[64] a = 1; a <<= 63; if (a == 9223372036854775808)",
        "uint[64] a = 18446744073709551615; if (popcount(a) == 64)",
        "uint[64] a = 18446744073709551615; if (a[63] == 1)",
        "int[64] a = 9223372036854775807; if (a + 1 < 0)",
        "int a = -9223372036854775808; if (a < 0)",
        "const bit[64] b = 18446744073709551615; if (popcount(b) == 64)",
    ];

    for case in cases {
        let program = format!("qubit q; {case} {{ x q; }}");

        assert_eq!(run(&program), ["x 0"], "{case}");
    }
}

#[test]
fn a_bit_register_of_64_with_its_top_bit_set_takes_every_bit_operator() {
    let cases = [
        "bit[64] c = b & b; if (c == b)",
        "bit[64] c = b | b; if (c == b)",
        "bit[64] c = b ^ b; if (c == 0)",
        "bit[64] c = ~b; if (c == 0)",
        "b = ~b; b = ~b; if (popcount(b) == 64)",
        "if (b >> 0 == b)",
        "if ((b << 0) > 0)",
        "if (b >> 63 == 1)",
        "bit[64] c = b << 1; if (popcount(c) == 63)",
        "bit[64] c = rotl(b, 1) & b; if (c == b)",
        "if (rotr(b, 1) >> 0 == b)",
        "b &= b; b |= 0; b ^= 0; b >>= 0; b <<= 0; if (popcount(b) == 64)",
        "bit[64] c = b[0:63] >> 0; if (c == b)",
        "bit[64] c = b + 1; if (c == 0)",
        "if (18446744073709551615 >> 0 == b)",
        "if (~18446744073709551615 == 0)",
    ];

    for case in cases {
        let program = format!("qubit q; if (true) {{ bit[64] b = ~0; {case} {{ x q; }} }}");

        assert_eq!(run(&program), ["x 0"], "{case}");
    }
}

#[test]
fn the_bits_of_a_program_and_a_switch_take_a_top_bit_too() {
    let program = "
        qubit q; bit[64] b;
        b = ~0;
        b = b & b;
        switch (b) { case 18446744073709551615 { x q; } default { y q; } }
    ";

    let gates = run(program);

    assert_eq!(gates.last().map(String::as_str), Some("x 0"));
}

#[test]
fn an_array_of_a_sized_type_starts_with_zeros_of_that_size() {
    let program = "qubit q; array[uint[8], 1] a; if (~a[0] == 255) { x q; }";

    assert_eq!(run(program), ["x 0"]);
}

#[test]
fn an_integer_without_a_size_does_not_pass_64_bits() {
    let programs = [
        "int a = 9223372036854775807; int b = a + 1;",
        "int a = 18446744073709551615;",
        "uint a = 9223372036854775808;",
        "int a = 1 << 64;",
    ];

    for program in programs {
        let error = get_refusal(program);

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{program}");
    }
}

#[test]
fn an_integer_of_more_than_64_bits_is_refused() {
    for program in ["int[128] a;", "uint[65] a;", "bit[65] a; int b = a;"] {
        let error = get_refusal(program);

        assert!(error.to_string().contains("64"), "{program}: {error}");
    }
}

#[test]
fn bits_keep_their_lowest_bits_of_a_shift_and_of_a_not() {
    let program = "
        qubit q; bit[2] c = \"01\";
        if (true) {
            bit[2] pair = \"11\";
            pair <<= 1;
            if (pair == 2) { x q; }
            pair = ~pair;
            if (pair == 1) { y q; }
        }
        c = ~c;
        if (c == 2) { z q; }
        c <<= 1;
        if (c == 0) { h q; }
    ";

    let mut gates = run(program);
    gates.retain(|instruction| !instruction.starts_with("set"));
    assert_eq!(gates, ["x 0", "y 0", "z 0", "h 0"]);
}

#[test]
fn a_constant_duration_is_seen_in_a_subroutine() {
    let program = "
        qubit q;
        const duration step = 10ns;
        def wait(qubit a) { delay[2 * step] a; }
        wait(q);
    ";

    let evaluation = evaluate_text(program);

    let [Instruction::Delay { seconds, .. }] = evaluation.instructions.as_slice() else {
        panic!("{:?} is not one delay", evaluation.instructions);
    };
    assert!((seconds - 20e-9).abs() < 1e-18);
}

#[test]
fn a_duration_is_added_to_taken_from_and_scaled() {
    let program = "
        qubit q;
        duration wait = 10ns;
        wait += 30ns;
        wait -= 20ns;
        wait *= 4;
        wait /= 4;
        delay[wait] q;
    ";

    let evaluation = evaluate_text(program);

    let [Instruction::Delay { seconds, .. }] = evaluation.instructions.as_slice() else {
        panic!("{:?} is not one delay", evaluation.instructions);
    };
    assert!((seconds - 20e-9).abs() < 1e-18);
}

#[test]
fn a_duration_is_a_value_like_any_other() {
    let program = "
        qubit q;
        array[duration, 2] waits = {100ns, 0.2us};
        def get_longer(duration a, duration b) -> duration { if (a < b) { return b; } return a; }
        for duration wait in waits { if (wait == 100ns) { x q; } }
        rx(get_longer(waits[0], waits[1]) / 50ns) q;
        for duration wait in {1ms, 1s} { rz(wait / 1ms) q; }
    ";

    assert_eq!(run(program), ["x 0", "rx(4) 0", "rz(1) 0", "rz(1000) 0"]);
}

#[test]
fn bits_of_a_block_are_a_value_and_no_part_of_what_is_measured_out() {
    let program = "
        qubit q; bit[2] c;
        if (true) {
            bit[2] pair = \"10\";
            bit one;
            if (pair == 2 && !one) { x q; }
            pair = 1;
            c = pair;
        }
    ";

    let evaluation = evaluate_text(program);

    assert_eq!(list(&evaluation), ["x 0", "set 0 = 1", "set 1 = 0"]);
    assert_eq!(evaluation.cregs, [get_register("c", 2, true)]);
}

#[test]
fn a_subroutine_is_run_where_it_is_called_with_what_it_is_given() {
    let program = "
        qubit[3] q; qubit a;
        const int turns = 2;
        def spin(qubit target, int times) { for int i in [1:times] { x target; } }
        def entangle(qubit[2] pair) { h pair[0]; cx pair[0], pair[1]; }
        def double(int n) -> int { return 2 * n; }
        def find(int n) -> int {
            for int i in [0:10] { if (i == n) { return i * turns; } }
            return -1;
        }
        spin(a, double(1));
        entangle(q[0:1]);
        if (find(3) == 6 && find(11) == -1) { z q[2]; }
        rz(double(2)) q[2];
    ";

    let expected = ["x 3", "x 3", "h 0", "cx 0 1", "z 2", "rz(4) 2"];
    assert_eq!(run(program), expected);
}

#[test]
fn a_subroutine_has_its_own_copy_of_a_value_and_may_call_itself() {
    let program = "
        qubit q;
        int n = 1;
        def raise(int n) { n += 1; }
        def get_factorial(int n) -> int {
            if (n <= 1) { return 1; }
            return n * get_factorial(n - 1);
        }
        def narrow(int n) -> uint[2] { return n; }
        raise(n);
        if (n == 1) { x q; }
        rx(get_factorial(4)) q;
        rz(narrow(7)) q;
    ";

    assert_eq!(run(program), ["x 0", "rx(24) 0", "rz(3) 0"]);
}

#[test]
fn a_subroutine_sees_the_hardware_qubits_and_the_constants_of_the_program() {
    let program = "const float theta = 0.5; def turn() { rx(theta) $1; } turn();";

    assert_eq!(run(program), ["rx(0.5) 1"]);
}

#[test]
fn an_alias_is_another_name_for_qubits_or_bits() {
    let program = "
        qubit[3] q; qubit a; bit[3] c;
        let ends = q[{0, 2}];
        let all = q ++ a;
        let one = q[1];
        let low = c[0:1];
        x ends;
        cx all[3], all[0];
        h one;
        low[1] = measure ends[1];
    ";

    let expected = ["x 0", "x 2", "cx 3 0", "h 1", "measure 2 -> 1"];
    assert_eq!(run(program), expected);
}

#[test]
fn an_alias_of_the_bits_of_a_block_reads_and_changes_them() {
    let program = r#"
        qubit[16] q;
        if (true) {
            bit[4] b = "0001";
            bit a = 1;
            let high = b[2:3];
            let all = high ++ a;
            let last = all[2];
            high[0] = 1;
            last = 0;
            x q[b];
            x q[int(all)];
            x q[popcount(all)];
            if (true) {
                int b = 0;
                all = 7;
            }
            x q[b];
            x q[a];
            let again = b[0:1];
            again ^= 3;
            x q[b];
        }
    "#;

    assert_eq!(run(program), ["x 5", "x 1", "x 1", "x 13", "x 1", "x 14"]);
}

#[test]
fn an_alias_joins_the_bits_of_a_block_with_those_of_the_program() {
    let program = r#"
        qubit[16] q; bit[2] c = "01";
        if (true) {
            bit[2] b = "10";
            let all = c ++ b;
            x q[int(all)];
            all[{1, 2}] = 3;
            x q[int(all)];
            x q[b];
            let ends = all[{0, 3}];
            ends = 0;
            x q[int(all)];
        }
        x q[c];
    "#;

    // What the program declares is set at its start, and what the block declares is no part of the circuit.
    let expected = [
        "set 0 = 1",
        "set 1 = 0",
        "x 9",
        "set 1 = 1",
        "x 15",
        "x 3",
        "set 0 = 0",
        "x 6",
        "x 2",
    ];
    assert_eq!(run(program), expected);
}

#[test]
fn an_alias_gives_a_measured_bit_another_value() {
    let program = "
        qubit q; bit c; c = measure q;
        if (true) { bit b; let both = b ++ c; both = 2; }
    ";

    assert_eq!(run(program), ["measure 0 -> 0", "set 0 = 1"]);
}

#[test]
fn the_size_of_a_cast_that_bits_are_counted_in_is_worked_out_once() {
    let program = "
        qubit q;
        def get_size(qubit a) -> int { x a; return 4; }
        int n = popcount(uint[get_size(q)](3));
    ";

    assert_eq!(run(program), ["x 0"]);
}

#[test]
fn a_gate_or_a_box_does_the_same_in_any_duration() {
    let program = "
        qubit[2] q;
        duration wait = 100ns;
        x[wait] q[0];
        ctrl @ rx(pi)[20dt] q[0], q[1];
        box[2 * wait] { h[40ns] q; }
    ";
    let without = "qubit[2] q; x q[0]; ctrl @ rx(pi) q[0], q[1]; h q;";

    assert_eq!(run(program), run(without));
}

#[test]
fn a_delay_lasts_what_its_duration_comes_to_in_seconds() {
    let program = "
        qubit[2] q; qubit a;
        const duration step = 100ns;
        duration wait = 2 * step + 50ns;
        delay[wait] q[0];
        wait = (wait - step) / 3;
        delay[wait] q;
        delay[1ms];
    ";

    let instructions = evaluate_text(program).instructions;

    let expected = [
        (vec![0], 250e-9),
        (vec![0, 1], 50e-9),
        (vec![0, 1, 2], 1e-3),
    ];
    assert_eq!(instructions.len(), expected.len());
    for (instruction, (qubits, wanted)) in instructions.iter().zip(expected) {
        let Instruction::Delay {
            qubits: delayed,
            seconds,
        } = instruction
        else {
            panic!("{instruction:?} is no delay");
        };
        assert_eq!(*delayed, qubits);
        assert!(
            (seconds - wanted).abs() < 1e-15,
            "{seconds} is not {wanted}"
        );
    }
}

#[test]
fn an_array_keeps_a_value_at_each_index() {
    let program = "
        qubit[2] q;
        array[float, 3] angles = {0.5, 1.5, 2.5};
        array[uint[2], 2] counts;
        angles[1] = 4;
        angles[-1] += 1;
        counts[0] = 5;
        for float turn in angles { rx(turn) q[0]; }
        rz(counts[0] + counts[1]) q[1];
        ry(sizeof(angles)) q[1];
    ";

    let expected = ["rx(0.5) 0", "rx(4) 0", "rx(3.5) 0", "rz(1) 1", "ry(3) 1"];
    assert_eq!(run(program), expected);
}

#[test]
fn an_array_of_two_dimensions_is_used_whole_or_in_part() {
    let program = "
        qubit q;
        array[int, 2, 3] grid = {{1, 2, 3}, {4, 5, 6}};
        rx(grid[1, 0] + grid[-1][-1]) q;
        for int cell in grid[0:1, 1] { ry(cell) q; }
        array[float, 3] backwards = grid[0][2:-1:0];
        rz(backwards[0]) q;
        array[int, 3] row = {7, 8, 9};
        grid[1] = row;
        grid[0, 0:2:2] = grid[1, 1:2];
        for int cell in grid[0] { u1(cell) q; }
        rx(sizeof(grid) + 10 * sizeof(grid, 1) + 100 * sizeof(grid[0])) q;
    ";

    let expected = [
        "rx(10) 0",
        "ry(2) 0",
        "ry(5) 0",
        "rz(3) 0",
        "u1(8) 0",
        "u1(2) 0",
        "u1(9) 0",
        "rx(332) 0",
    ];
    assert_eq!(run(program), expected);
}

#[test]
fn a_subroutine_reads_and_changes_the_arrays_it_is_given() {
    let program = "
        def sum(readonly array[int, #dim = 1] numbers) -> int {
            int total = 0;
            for int number in numbers { total += number; }
            return total;
        }
        def swap(mutable array[int, 2] row, mutable array[int, 2] other) {
            for int column in [0:1] {
                int kept = row[column];
                row[column] = other[column];
                other[column] = kept;
            }
        }
        qubit q;
        array[int, 2, 2] grid = {{1, 2}, {3, 4}};
        swap(grid[0], grid[1]);
        rx(sum(grid[0]) + 10 * sum(grid[0:1, 1])) q;
    ";

    assert_eq!(run(program), ["rx(67) 0"]);
}

#[test]
fn an_array_is_given_as_the_other_arguments_leave_it() {
    let program = "
        def add_ten(mutable array[int, 1] a) -> int { a[0] += 10; return 1; }
        def add(mutable array[int, 1] a, int number) { a[0] += number; }
        qubit q;
        array[int, 1] total = {0};
        uint[4] bits = 6;
        add(total, add_ten(total));
        rx(total[0]) q;
        rx(popcount(bits[add_ten(total)])) q;
        rx(total[0]) q;
    ";

    assert_eq!(run(program), ["rx(11) 0", "rx(1) 0", "rx(21) 0"]);
}

#[test]
fn bits_of_a_variable_are_read_and_given_values() {
    let program = "
        qubit q;
        uint[4] number = 5;
        number[1] = 1;
        number[0] ^= 1;
        rx(number) q;
        rx(number[1:2]) q;
        rx(number[{2, 0}]) q;
        int[4] signed = 0;
        signed[-1] = 1;
        ry(signed) q;
        if (true) { bit[3] flags; flags[2] = 1; if (flags[2]) { z q; } }
    ";

    let expected = ["rx(6) 0", "rx(3) 0", "rx(1) 0", "ry(-8) 0", "z 0"];
    assert_eq!(run(program), expected);
}

#[test]
fn bits_are_counted_and_rotated_within_their_size() {
    let program = "
        qubit q;
        uint[4] number = 9;
        bit[3] c = \"011\";
        int plain = 6;
        rx(popcount(number)) q;
        rx(popcount(~c)) q;
        rx(popcount(\"1011\")) q;
        ry(rotl(number, 1)) q;
        ry(rotl(number, -1)) q;
        ry(rotr(c, 1)) q;
        ry(rotr(c, 3)) q;
        rz(rotl(uint[3](plain), 1)) q;
        rz(rotr(number[0:1], 1)) q;
        const bit[4] MASK = \"0101\";
        rx(popcount(MASK)) q;
        rx(MASK[0]) q;
        int least = -9223372036854775807;
        rx(rotl(number, least - 1)) q;
    ";

    let expected = [
        "rx(2) 0", "rx(1) 0", "rx(3) 0", "ry(3) 0", "ry(12) 0", "ry(5) 0", "ry(3) 0", "rz(5) 0",
        "rz(2) 0", "rx(2) 0", "rx(1) 0", "rx(9) 0",
    ];
    let gates = run(program).split_off(3);
    assert_eq!(gates, expected);
}

#[test]
fn an_output_is_a_variable_or_bits_of_the_program() {
    let program = "qubit q; output bit[2] c; output int count; count = 2; c[1] = measure q;";

    let evaluation = evaluate_text(program);

    assert_eq!(evaluation.cregs, [get_register("c", 2, true)]);
    assert_eq!(list(&evaluation), ["measure 0 -> 1"]);
    let parsed = qrace_control::qasm::parse(program).expect("a program that parses");
    assert_eq!(get_registers(&parsed).unwrap().cregs, evaluation.cregs);
}

#[test]
fn a_defcal_says_how_a_gate_is_played_and_not_what_it_does() {
    let calibrated = "
        defcalgrammar \"openpulse\";
        cal { port d0; frame drive = newframe(d0, 5.1e9, 0.0); }
        defcal x $0 { play(drive, gaussian(0.5, 20ns, 5ns)); }
        defcal flip $0 { play(drive, gaussian(0.5, 20ns, 5ns)); }
        x $0;
    ";
    let defined = format!("{calibrated} gate flip a {{ x a; }} flip $0;");
    let undefined = format!("{calibrated} flip $0;");

    let refusal = evaluate(&qrace_control::qasm::parse(&undefined).unwrap()).unwrap_err();

    assert_eq!(run(calibrated), ["x 0"]);
    assert_eq!(run(&defined), ["x 0", "x 0"]);
    assert_eq!(refusal.kind, ErrorKind::Unsupported);
    assert_eq!(
        refusal.message,
        "the gate 'flip' has only a defcal, which says how it is played and not what it does: a gate definition says that"
    );
}

#[test]
fn an_if_on_what_is_measured_has_both_its_sides() {
    let start = "qubit[2] q; bit[2] c; c = measure q;";
    let cases = [
        ("if (c[0]) { x q[0]; }", "if [0] is 1 { x 0 } else {  }"),
        (
            "if (!c[1]) { x q[0]; } else { y q[0]; h q[1]; }",
            "if [1] is 0 { x 0 } else { y 0; h 1 }",
        ),
        (
            "if (c == 2) { x q[0]; }",
            "if [0, 1] is 2 { x 0 } else {  }",
        ),
        (
            "if (c[1] || c[0]) { x q[0]; }",
            "if [1, 0] is 1, 2, 3 { x 0 } else {  }",
        ),
        (
            "if (c[0]) { if (c[1]) { x q[0]; } }",
            "if [0] is 1 { if [1] is 1 { x 0 } else {  } } else {  }",
        ),
        (
            "switch (c) { case 0, 3 { x q[0]; } case 1 { y q[0]; } default { z q[0]; } }",
            "if [0, 1] is 0, 3 { x 0 } else { if [0, 1] is 1 { y 0 } else { z 0 } }",
        ),
        (
            "for int i in [0:1] { if (c[i]) { x q[i]; } }",
            "if [0] is 1 { x 0 } else {  }|if [1] is 1 { x 1 } else {  }",
        ),
    ];

    for (program, expected) in cases {
        let instructions = run(&format!("{start} {program}"));

        assert_eq!(instructions[2..].join("|"), expected, "{program}");
    }
}

#[test]
fn an_if_that_comes_to_the_same_whatever_is_measured_is_no_branch() {
    let start = "qubit q; bit[2] c; c[0] = measure q;";

    let always = run(&format!("{start} if (c[0] || !c[0]) {{ x q; }}"));
    let never = run(&format!("{start} if (c[0] && c[1]) {{ x q; }}"));
    let empty = run(&format!("{start} if (c[0]) {{ }}"));

    assert_eq!(always, ["measure 0 -> 0", "x 0"]);
    assert_eq!(never, ["measure 0 -> 0"]);
    assert_eq!(empty, ["measure 0 -> 0"]);
}

#[test]
fn a_bit_is_known_after_an_if_only_where_both_sides_leave_it_the_same() {
    let start = "qubit q; bit[3] c; c[0] = measure q; c[2] = 0;";
    let branch = "if (c[0]) { c[1] = 1; c[2] = 1; } else { c[2] = 1; }";

    let instructions = run(&format!(
        "{start} {branch} if (c[1]) {{ x q; }} if (c[2]) {{ y q; }}"
    ));

    assert_eq!(
        instructions[2..],
        [
            "if [0] is 1 { set 1 = 1; set 2 = 1 } else { set 2 = 1 }",
            "if [1] is 1 { x 0 } else {  }",
            "y 0",
        ]
    );
}

#[test]
fn what_an_if_on_a_measurement_cannot_do_is_unsupported() {
    let start = "qubit[11] q; bit[11] c; int n = 0; c = measure q;";
    let cases = [
        (
            "if (c[0]) { n = 1; }",
            "a variable is given a value here that depends on a bit whose value is known only in a run",
        ),
        (
            "for int i in [0:1] { if (c[0]) { break; } }",
            "a 'break', 'continue', 'return' or 'end' depends on a bit whose value is known only in a run",
        ),
        (
            "if (c == 5) { x q[0]; }",
            "a condition reads more than 10 bits whose values are known only in a run",
        ),
        (
            "def f(qubit a) -> int { x a; return 1; } if (c[0] && f(q[0]) == 1) { x q[1]; }",
            "a condition on a bit does something to the circuit",
        ),
        (
            "def f(mutable array[int, 1] a) -> int { a[0] += 1; return a[0]; }
             array[int, 1] a = {0}; if (c[0] == f(a)) { x q[1]; }",
            "a condition on a bit calls a subroutine that changes an array",
        ),
        (
            "def f(mutable array[int, 1] a) -> int { a[0] += 1; return a[0]; }
             array[int, 1] a = {0}; switch (f(a) + c[0]) { case 1 { x q[1]; } }",
            "a condition on a bit calls a subroutine that changes an array",
        ),
    ];

    for (program, message) in cases {
        let refusal = get_refusal(&format!("{start} {program}"));

        assert_eq!(refusal.kind, ErrorKind::Unsupported, "{program}");
        assert_eq!(refusal.message, message, "{program}");
    }
}

#[test]
fn the_target_of_a_switch_is_worked_out_once() {
    let start = "def f(qubit a) -> int { x a; return 3; } qubit q;";
    for (cases, expected) in [
        ("default { }", "x 0"),
        ("case 1 { } case 2 { }", "x 0"),
        ("case 1 { } case 3 { y q; }", "x 0|y 0"),
    ] {
        let instructions = run(&format!("{start} switch (f(q)) {{ {cases} }}"));

        assert_eq!(instructions.join("|"), expected, "{cases}");
    }
    let error = get_refusal("switch (nothing) { default { } }");
    assert_eq!(error.kind, ErrorKind::InvalidInput);
}

#[test]
fn a_switch_on_what_is_measured_has_a_branch_for_each_case_that_is_reached() {
    let start = "qubit[2] q; bit c; bit[2] d; c = measure q[0]; d = measure q;";
    let cases = [
        (
            "switch (c) { case 0 { x q[0]; } case 7 { z q[0]; } case 1 { y q[0]; } }",
            "if [0] is 0 { x 0 } else { y 0 }",
        ),
        (
            "switch (d) { case 9 { x q[0]; } default { z q[0]; } }",
            "z 0",
        ),
        (
            "switch (d) { case 1 { x q[0]; } case 1, 2 { y q[0]; } }",
            "if [1, 2] is 1 { x 0 } else { if [1, 2] is 1, 2 { y 0 } else {  } }",
        ),
    ];

    for (program, expected) in cases {
        let instructions = run(&format!("{start} {program}"));

        assert_eq!(instructions[3..].join("|"), expected, "{program}");
    }
}

#[test]
fn a_switch_of_many_cases_does_not_fill_the_stack() {
    let mut cases = String::new();
    for number in 0..20_000 {
        cases.push_str(&format!("case {number} {{ x q[0]; }} "));
    }

    let known = run(&format!(
        "qubit q0; qubit[1] q; switch (19999) {{ {cases} }}"
    ));
    let measured = evaluate_text(&format!(
        "qubit[10] q; bit[10] c; c = measure q; switch (c) {{ {cases} }}"
    ));

    assert_eq!(known, ["x 1"]);
    let last = measured.instructions.last().expect("a branch");
    // 1024 cases are halved 7 times, down to 8 that are each in the `else` of the one before.
    assert_eq!(get_depth(last), 7 + 8);
}

#[test]
fn a_switch_of_many_cases_does_the_one_a_measured_value_leads_to() {
    let mut cases = String::new();
    for number in 0..30 {
        cases.push_str(&format!("case {number} {{ rx({number}) q[0]; }} "));
    }
    let evaluation = evaluate_text(&format!(
        "qubit[5] q; bit[5] c; c = measure q; switch (c) {{ {cases} default {{ x q[0]; }} }}"
    ));
    let last = evaluation.instructions.last().expect("a branch");

    for number in 0..30 {
        assert_eq!(get_reached(last, number), format!("rx({number}) 0"));
    }
    assert_eq!(get_reached(last, 30), "x 0");
    assert_eq!(get_reached(last, 31), "x 0");
}

#[test]
fn a_duration_is_given_to_an_input_in_seconds() {
    let text = "input duration wait; qubit q; delay[2 * wait] q;";
    let program = qrace_control::qasm::parse(text).unwrap();

    let bound = bind_inputs(&program, &[("wait", 5e-7)]).unwrap();
    let refusal = bind_inputs(&program, &[("wait", -1.0)]).unwrap_err();

    assert_eq!(list(&evaluate(&bound).unwrap()), ["delay(0.000001) 0"]);
    assert_eq!(
        refusal.message,
        "the input 'wait' takes seconds, and is given -1"
    );
}

#[test]
fn a_complex_number_is_computed_with_and_gives_its_parts() {
    let program = "
        qubit q;
        complex[float[64]] a = 3 + 4im;
        complex b = a * -1im;
        b += 2;
        const complex half = sqrt(complex(-0.25));
        if (b == 6 - 3im && a != b) { rx(real(b)) q; ry(imag(b)) q; rz(imag(half)) q; }
        rx(real(1im ** 2)) q;
    ";

    let gates = run(program);

    assert_eq!(gates[..3], ["rx(6) 0", "ry(-3) 0", "rz(0.5) 0"]);
    let Instruction::Gate(turn) = &evaluate_text(program).instructions[3] else {
        panic!("a gate");
    };
    assert!((turn.params[0] + 1.0).abs() < 1e-15);
}

#[test]
fn an_angle_is_kept_within_a_turn() {
    let program = "
        qubit q;
        angle a = -pi / 2;
        rx(a / pi) q;
        a += pi;
        rx(a / pi) q;
        angle[2] quarters = 1.7;
        rx(quarters / pi) q;
        angle[2] tie = pi / 4;
        rx(tie) q;
        angle whole = 2 * pi;
        rx(whole) q;
        angle[4] pattern = pi;
        if (pattern == pi) { x q; }
    ";

    let expected = [
        "rx(1.5) 0",
        "rx(0.5) 0",
        "rx(0.5) 0",
        "rx(0) 0",
        "rx(0) 0",
        "x 0",
    ];
    assert_eq!(run(program), expected);
}

/// How many branches are one inside the other.
fn get_depth(instruction: &Instruction) -> usize {
    let Instruction::Branch(branch) = instruction else {
        return 0;
    };
    let inside = branch.if_block.iter().chain(&branch.else_block);
    1 + inside.map(get_depth).max().unwrap_or(0)
}

/// The one instruction that a branch comes to where its bits make a number.
fn get_reached(instruction: &Instruction, number: usize) -> String {
    let Instruction::Branch(branch) = instruction else {
        return describe(instruction);
    };
    let block = if branch.condition.holds[number] {
        &branch.if_block
    } else {
        &branch.else_block
    };
    get_reached(&block[0], number)
}
