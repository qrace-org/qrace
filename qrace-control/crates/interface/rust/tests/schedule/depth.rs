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

//! Tests of how deep a program nests: the deepest one that is accepted is converted in a
//! small stack, and a deeper one is refused.

use std::collections::BTreeMap;

use qrace_control::qasm::parse;
use qrace_control::schedule::{
    ConversionOptions, QuantumDevice, convert_to_schedule_with, inspect_program,
};
use qrace_control::{Detail, Error, ErrorKind};

const MAX: usize = 64;
/// The stack that is promised for the build.
const STACK: usize = if cfg!(debug_assertions) {
    1024 * 1024
} else {
    256 * 1024
};
const DEVICE: &str = include_str!("../../../../../tests/reference/devices/one_qubit.json");
const OPENPULSE: &str = "defcalgrammar \"openpulse\"; ";

/// Runs `run` on a thread that has the stack that is promised, and no more.
fn run_on_a_small_stack<T: Send>(run: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .stack_size(STACK)
            .spawn_scoped(scope, run)
            .unwrap()
            .join()
            .unwrap()
    })
}

/// The options that `set` changes.
fn with(set: impl FnOnce(&mut ConversionOptions)) -> ConversionOptions {
    let mut options = ConversionOptions::default();
    set(&mut options);
    options
}

/// Parses and converts a program, and drops what comes of it, on a small stack.
fn convert(program: &str, options: &ConversionOptions) -> Result<(), Error> {
    run_on_a_small_stack(|| {
        let tree = parse(program)?;
        let schedule = convert_to_schedule_with(&tree, options)?;
        serde_json::to_string(&schedule.clone()).unwrap();
        Ok(())
    })
}

fn get_blocks(count: usize, inside: &str) -> String {
    format!("{}{inside}{}", "{ ".repeat(count), " }".repeat(count))
}

/// A program that is `MAX` levels deep where `call` is in no block is accepted so, and
/// refused with one block around the call.
fn check(name: &str, definitions: &str, call: &str, options: &ConversionOptions) {
    let program = format!("{definitions} {call}");
    if let Err(error) = convert(&program, options) {
        panic!("{name}: {error}");
    }
    let deeper = format!("{definitions} {}", get_blocks(1, call));
    check_is_too_deep(name, convert(&deeper, options));
}

fn check_is_too_deep<T: std::fmt::Debug>(name: &str, result: Result<T, Error>) {
    let error = result.expect_err(name);
    assert_eq!(error.kind, ErrorKind::Unsupported, "{name}: {error}");
    assert_eq!(
        error.detail.as_deref(),
        Some(&Detail::TooDeep { max: MAX as u64 }),
        "{name}: {error}"
    );
    let message = "a program that nests blocks, calls and calibrations more than 64 deep";
    assert!(error.to_string().contains(message), "{name}: {error}");
}

/// The definitions `get(0)` to `get(count - 1)`.
fn get_each(count: usize, get: impl Fn(usize) -> String) -> String {
    (0..count).map(get).collect::<Vec<_>>().join(" ")
}

/// Subroutines `f0` to `f{count - 1}`, each of which calls the next in `around`, and the
/// last of which does `last`.
fn get_chain(count: usize, around: (&str, &str), last: &str) -> String {
    let (open, close) = around;
    let chain = get_each(count - 1, |index| {
        format!("def f{index}() {{ {open} f{}(); {close} }}", index + 1)
    });
    format!("{chain} def f{}() {{ {last} }}", count - 1)
}

/// An expression about as deep as the parser takes one where it is in a few blocks.
fn get_deep_sum() -> String {
    format!("{}1{}", "-(".repeat(20), " + 1)".repeat(20))
}

#[test]
fn a_subroutine_that_recurses_in_an_if_and_a_for_is_refused_and_does_not_overflow() {
    // Each call is its body, the `if` and the `for`: 21 calls and the body of the next.
    let define = |calls: usize| {
        format!("def f(int n) {{ if (n < {calls}) {{ for int i in [0:0] {{ f(n + 1); }} }} }}")
    };
    let options = ConversionOptions::default();
    check("if and for", &define(21), "f(0);", &options);
    check_is_too_deep(
        "endless",
        convert(&format!("{} f(0);", define(1000)), &options),
    );
}

#[test]
fn subroutines_and_calibrations_that_use_one_another_are_bounded_together() {
    let definitions = format!(
        "{OPENPULSE}{} {} defcal a31 $0 {{ f31(); }} def f31() {{ x $1; }}",
        get_each(31, |index| format!(
            "def f{index}() {{ a{} $0; }}",
            index + 1
        )),
        get_each(31, |index| format!("defcal a{index} $0 {{ f{index}(); }}")),
    );
    let options = ConversionOptions::default();
    check("def and defcal", &definitions, "a0 $0;", &options);
    let endless = format!("{OPENPULSE}def f() {{ x $0; }} defcal x $0 {{ f(); }} x $0;");
    check_is_too_deep("endless", convert(&endless, &options));
}

#[test]
fn the_deepest_calibrations_are_converted() {
    let definitions = format!(
        "{OPENPULSE}{} defcal a63 $0 {{ float v = {}; }}",
        get_each(63, |index| format!(
            "defcal a{index} $0 {{ a{} $0; }}",
            index + 1
        )),
        get_deep_sum(),
    );
    let options = ConversionOptions::default();
    check("calibrations", &definitions, "a0 $0;", &options);
}

#[test]
fn the_deepest_waveform_in_the_deepest_calibration_is_converted() {
    // Waveforms made of waveforms, about as deep as the parser takes them.
    let waveform = "constant(0.1, 16ns)";
    let mixed = format!(
        "{}{waveform}{}",
        "mix(".repeat(59),
        format!(", {waveform})").repeat(59)
    );
    let definitions = format!(
        "{OPENPULSE}cal {{ port q0_mw; frame f = newframe(q0_mw, 5.1e9, 0.0); }} \
         {} defcal a63 $0 {{ play(f, {mixed}); }}",
        get_each(63, |index| format!(
            "defcal a{index} $0 {{ a{} $0; }}",
            index + 1
        )),
    );
    let options = ConversionOptions::default();
    check("waveforms", &definitions, "a0 $0;", &options);
}

#[test]
fn the_deepest_gate_definitions_are_converted() {
    let chain = |count: usize, modifiers: &str| {
        get_each(count, |index| {
            format!("gate g{} a {{ {modifiers}g{index} a; }}", index + 1)
        })
    };
    let options = ConversionOptions::default();
    // Worked out as gates, with all the modifiers a gate has.
    let gates = format!(
        "gate g0 a {{ U(0, 0, 0) a; }} {} qubit q;",
        chain(63, "inv @ ")
    );
    let call = format!("{}g63 q;", "inv @ ".repeat(64));
    check("gates", &gates, &call, &options);
    // Done gate by gate, to the `defcal` at the bottom.
    let steps = format!(
        "{OPENPULSE}defcal x $0 {{ }} gate g0 a {{ x a; }} {}",
        chain(62, "")
    );
    let steps = format!("{steps} def f() {{ g62 $0; }}");
    check("gate by gate", &steps, "f();", &options);
}

#[test]
fn gate_definitions_that_come_to_name_one_another_are_refused() {
    // A body may name a gate that the language has, which is then defined anew.
    let options = ConversionOptions::default();
    for program in [
        "gate a q { x q; } gate x q { a q; } qubit q; a q;",
        "def h() -> int { return 1; } gate a q { rx(h()) q; x q; } gate x q { a q; }
         qubit q; a q;",
    ] {
        check_is_too_deep(program, convert(program, &options));
    }
}

#[test]
fn the_deepest_blocks_and_boxes_are_converted() {
    let options = ConversionOptions::default();
    for around in [
        ("box { box[1ms] {", "} }"),
        ("if (true) { switch (1) { case 1 {", "} } }"),
        ("while (true) { {", "} break; }"),
    ] {
        // Each call is its body and the two around the next call.
        let definitions = get_chain(22, around, "x $0;");
        check(around.0, &definitions, "f0();", &options);
    }
    // A gate that is given a duration is a level, as a box is.
    let definitions = format!(
        "{OPENPULSE}{} defcal a32 $0 {{ }}",
        get_each(32, |index| format!(
            "defcal a{index} $0 {{ a{}[1ms] $0; }}",
            index + 1
        )),
    );
    check("durations of gates", &definitions, "a0 $0;", &options);
}

#[test]
fn the_deepest_expression_in_every_call_is_converted() {
    let sum = get_deep_sum();
    let chain = get_each(63, |index| {
        format!(
            "def f{index}() -> int {{ return -(f{}() + {sum}) + 0; }}",
            index + 1
        )
    });
    let definitions = format!("{chain} def f63() -> int {{ return {sum}; }}");
    let options = ConversionOptions::default();
    check("expressions", &definitions, "int v = f0();", &options);
    // Calls in the arguments of calls: a level for each call that another is given to,
    // inside 34 calls.
    let definitions = format!(
        "def g(int n) -> int {{ return n; }} {} def f33() {{ int v = {}1{}; }}",
        get_each(33, |index| format!(
            "def f{index}() {{ f{}(); }}",
            index + 1
        )),
        "g(".repeat(30),
        ")".repeat(30),
    );
    check("arguments", &definitions, "f0();", &options);
}

#[test]
fn durations_of_calls_are_bounded() {
    // Each call is its body, the `durationof` and the `defcal`.
    let definitions = format!(
        "{OPENPULSE}{} def f21() {{ delay[4ns] $0; }}",
        get_each(21, |index| {
            format!(
                "def f{index}() {{ duration d = durationof({{ a{index} $0; }}); }} \
                 defcal a{index} $0 {{ f{}(); }}",
                index + 1
            )
        })
    );
    // The `defcal`s are before what calls them.
    let options = with(|options| options.device = Some(QuantumDevice::from_json(DEVICE).unwrap()));
    let program = format!("{definitions} f0();");
    let deeper = format!("{definitions} {{ f0(); }}");
    for options in [&ConversionOptions::default(), &options] {
        check_is_too_deep("durationof", convert(&deeper, options));
        // Whether it can be timed is another matter: it does not overflow.
        if let Err(error) = convert(&program, options) {
            assert_ne!(
                error.detail.as_deref(),
                Some(&Detail::TooDeep { max: MAX as u64 }),
                "{error}"
            );
        }
    }
}

/// `count` files, each of which includes the next in `around`, and the last of which is
/// `last`.
fn get_files(count: usize, around: (&str, &str), last: &str) -> BTreeMap<String, String> {
    let (open, close) = around;
    let mut files: BTreeMap<String, String> = (0..count - 1)
        .map(|index| {
            let text = format!("{open}include \"{}\";{close}", index + 1);
            (index.to_string(), text)
        })
        .collect();
    files.insert((count - 1).to_string(), last.to_owned());
    files
}

#[test]
fn the_deepest_includes_are_converted_whatever_the_last_one_holds() {
    // As deep as the parser takes a file, in what is not converted where it is written.
    let deep = format!(
        "def f() {{ if (false) x $0; {}else x $0; }} float v = {}1{};",
        "else if (false) x $0; ".repeat(60),
        "-(".repeat(30),
        " + 1)".repeat(30),
    );
    let options = with(|options| options.includes = get_files(63, ("", ""), &deep));
    let program = "include \"0\";";
    convert(program, &options).unwrap();
    let options = with(|options| options.includes = get_files(64, ("", ""), "{ x $0; }"));
    check_is_too_deep("includes", convert(program, &options));
}

#[test]
fn a_program_that_is_only_inspected_is_bounded_too() {
    let inspect = |files: &BTreeMap<String, String>| {
        run_on_a_small_stack(|| inspect_program("include \"0\";", files))
    };
    // 32 files, each included in a block: 32 includes and 32 blocks.
    let files = get_files(32, ("{ ", " }"), "{ qubit q; }");
    inspect(&files).unwrap();
    let files = get_files(33, ("{ ", " }"), "qubit q;");
    check_is_too_deep("inspected", inspect(&files));
    let deep = get_files(63, (&"{ ".repeat(60), &" }".repeat(60)), "qubit q;");
    check_is_too_deep("inspected, far too deep", inspect(&deep));
}

#[test]
fn files_that_include_the_next_one_twice_are_refused_soon() {
    let program = "include \"0\";";
    let files: BTreeMap<String, String> = (0..40)
        .map(|i| (i.to_string(), format!("include \"{}\";", i + 1).repeat(2)))
        .chain([("40".to_owned(), String::new())])
        .collect();

    let inspected = inspect_program(program, &files).unwrap_err();
    let converted = convert(program, &with(|options| options.includes = files)).unwrap_err();

    for error in [inspected, converted] {
        assert_eq!(error.kind, ErrorKind::Unsupported);
        let reason = "files that are included more than 100 times together";
        assert!(error.message.ends_with(reason), "{error}");
    }
}

#[test]
fn a_program_includes_files_100_times() {
    let files = BTreeMap::from([("empty".to_owned(), String::new())]);
    let options = with(|options| options.includes = files.clone());
    for (count, is_taken) in [(100, true), (101, false)] {
        let program = "include \"empty\";\n".repeat(count);

        assert_eq!(inspect_program(&program, &files).is_ok(), is_taken);
        assert_eq!(convert(&program, &options).is_ok(), is_taken);
    }
}
