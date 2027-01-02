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

//! The `qrace` command is run as a user runs it, on the Bell pair of the examples.

use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::process::{Command, Output, Stdio};

const BELL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../examples/bell.qasm");
const CHIP: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../examples/twin");
const DEVICE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../examples/device.json");

/// Runs `qrace` with some arguments. Cargo builds the command before the tests, and says where.
fn run_qrace(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_qrace"))
        .args(arguments)
        .output()
        .expect("qrace to run")
}

/// Runs `qrace` with a program piped in.
fn pipe_into_qrace(arguments: &[&str], program: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_qrace"))
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("qrace to start");
    let mut stdin = child.stdin.take().expect("a pipe into qrace");
    if let Err(error) = stdin.write_all(program.as_bytes()) {
        // qrace ends without reading when it refuses its options.
        assert_eq!(error.kind(), ErrorKind::BrokenPipe, "{error}");
    }
    // Closing the pipe tells qrace that the program has ended.
    drop(stdin);
    child.wait_with_output().expect("qrace to end")
}

fn get_stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("text")
}

fn get_stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("text")
}

#[test]
fn draw_prints_the_circuit() {
    let output = run_qrace(&["draw", BELL]);

    let expected = [
        "     ┌───┐     ┌─┐",
        "q_0: ┤ H ├──■──┤M├───",
        "     └───┘┌─┴─┐└╥┘┌─┐",
        "q_1: ─────┤ X ├─╫─┤M├",
        "          └───┘ ║ └╥┘",
        "c: 2/═══════════╩══╩═",
        "                0  1",
        "",
    ];
    assert!(output.status.success());
    assert_eq!(get_stdout(&output), expected.join("\n"));
}

#[test]
fn draw_folds_at_the_width_it_is_given_or_not_at_all() {
    let folded = run_qrace(&["draw", BELL, "--fold", "15"]);
    let whole = run_qrace(&["draw", BELL, "--no-fold"]);

    assert!(get_stdout(&folded).contains('»'));
    assert_eq!(get_stdout(&whole).lines().count(), 7);
}

#[test]
fn run_counts_a_bell_pair_as_00_and_11_alone() {
    let output = run_qrace(&["run", BELL, "--shots", "1000", "--seed", "7"]);

    let text = get_stdout(&output);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 3, "{text}");
    assert_eq!(lines[0], "1000 shots, seed 7");
    let mut total = 0;
    for (line, bits) in lines[1..].iter().zip(["00", "11"]) {
        let words: Vec<&str> = line.split_whitespace().collect();
        let count: u64 = words[1].parse().expect("a count");
        assert_eq!(words[0], bits);
        // Half of 1000 shots, give or take five times the spread of chance.
        assert!((420..=580).contains(&count), "{text}");
        total += count;
    }
    assert_eq!(total, 1000);
}

#[test]
fn run_counts_the_same_for_the_same_seed() {
    let arguments = ["run", BELL, "--seed", "3"];

    assert_eq!(
        get_stdout(&run_qrace(&arguments)),
        get_stdout(&run_qrace(&arguments))
    );
}

#[test]
fn fmt_writes_a_statement_a_line_and_leaves_what_it_wrote_as_it_is() {
    let output = pipe_into_qrace(&["fmt", "-"], "qubit[2] q; for int i in [0:1] { h q[i]; }");

    let formatted = get_stdout(&output);
    assert_eq!(
        formatted,
        "qubit[2] q;\nfor int i in [0:1] {\n    h q[i];\n}\n"
    );
    assert_eq!(
        get_stdout(&pipe_into_qrace(&["fmt", "-"], &formatted)),
        formatted
    );
}

#[test]
fn fmt_keeps_comments_also_of_openqasm_2() {
    let program = "OPENQASM 2.0; // old\ninclude \"qelib1.inc\";\nqreg q[1]; h   q[0]; // a coin\n";

    let output = pipe_into_qrace(&["fmt", "-"], program);

    let expected =
        "OPENQASM 3.0; // old\ninclude \"stdgates.inc\";\nqubit[1] q;\nh q[0]; // a coin\n";
    assert_eq!(get_stdout(&output), expected);
}

#[test]
fn fmt_writes_files_back_and_checks_them() {
    let folder = std::env::temp_dir().join(format!("qrace-fmt-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let paths = [folder.join("tidy.qasm"), folder.join("untidy.qasm")];
    std::fs::write(&paths[0], "qubit q;\n").unwrap();
    std::fs::write(&paths[1], "qubit   q; // one\n").unwrap();
    let files = paths.each_ref().map(|path| path.to_str().unwrap());

    let before = run_qrace(&["fmt", "--check", files[0], files[1]]);
    let written = run_qrace(&["fmt", "--write", files[0], files[1]]);
    let after = run_qrace(&["fmt", "--check", files[0], files[1]]);

    let text = std::fs::read_to_string(&paths[1]).unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!(before.status.code(), Some(1));
    assert_eq!(
        get_stderr(&before),
        format!("error: not formatted: {}\n", files[1])
    );
    assert_eq!(
        (written.status.code(), get_stdout(&written)),
        (Some(0), String::new())
    );
    assert_eq!(text, "qubit q; // one\n");
    assert_eq!(after.status.code(), Some(0));
}

#[test]
fn fmt_says_every_file_that_has_a_mistake_and_writes_none() {
    let folder = std::env::temp_dir().join(format!("qrace-fmt-mistakes-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let paths = ["one.qasm", "two.qasm", "three.qasm"].map(|name| folder.join(name));
    for (path, text) in paths.iter().zip(["qubit", "qubit   q;", "bit"]) {
        std::fs::write(path, text).unwrap();
    }
    let files = paths.each_ref().map(|path| path.to_str().unwrap());

    let output = run_qrace(&["fmt", "--write", files[0], files[1], files[2]]);

    let untouched = std::fs::read_to_string(&paths[1]).unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
    let errors = get_stderr(&output);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(errors.lines().count(), 2, "{errors}");
    assert!(
        errors.contains("one.qasm") && errors.contains("three.qasm"),
        "{errors}"
    );
    assert_eq!(untouched, "qubit   q;");
}

#[test]
fn fmt_cannot_write_what_is_piped_in() {
    let output = pipe_into_qrace(&["fmt", "--write", "-"], "qubit   q;");

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        get_stderr(&output),
        "error: what is piped in has no file to write to\n"
    );
}

#[test]
fn a_mistake_in_a_program_is_said_with_its_file_line_and_column() {
    let output = pipe_into_qrace(&["run", "-"], "qubit q;\nbit c;\nh q\nc = measure q;");

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(get_stdout(&output), "");
    assert_eq!(
        get_stderr(&output),
        "error: <stdin>:4:1: expected ';' after a gate, found 'c'\n"
    );
}

#[test]
fn a_file_that_is_not_there_and_a_circuit_with_no_bits_are_refused() {
    let missing = run_qrace(&["draw", "no-such-file.qasm"]);
    let no_bits = pipe_into_qrace(&["run", "-"], "qubit q; h q;");

    assert_eq!(missing.status.code(), Some(1));
    assert!(get_stderr(&missing).starts_with("error: no-such-file.qasm cannot be read: "));
    assert_eq!(no_bits.status.code(), Some(1));
    assert!(get_stderr(&no_bits).starts_with("error: <stdin>: the circuit has no bits to count"));
}

#[test]
fn an_input_of_a_program_is_given_its_value_on_the_command_line() {
    let program = "input float theta; input int turns; qubit q; \
                   for int i in [1:turns] { rx(theta) q; }";

    let drawn = pipe_into_qrace(
        &["draw", "-", "--input", "theta=0.5", "--input", "turns=2"],
        program,
    );
    let unbound = pipe_into_qrace(&["draw", "-", "--input", "turns=2"], program);
    let mistyped = pipe_into_qrace(&["draw", "-", "--input", "theta"], program);

    assert!(drawn.status.success());
    assert_eq!(get_stdout(&drawn).matches("Rx(0.5)").count(), 2);
    assert_eq!(
        get_stderr(&unbound),
        "error: <stdin>:1:13: the input 'theta' has no value: it is given one before the program is run\n"
    );
    assert_eq!(mistyped.status.code(), Some(2));
    assert!(
        get_stderr(&mistyped)
            .contains("an input is a name and a number, as theta=0.5, and not 'theta'")
    );
}

/// A folder for the files of one test, emptied before it is used.
fn make_folder(name: &str) -> std::path::PathBuf {
    let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("qrace-{name}"));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder for the test");
    folder
}

#[test]
fn a_file_a_program_includes_is_read_from_beside_it() {
    let folder = make_folder("include");
    let program = folder.join("main.qasm");
    std::fs::write(
        &program,
        "include \"pairs.inc\";\nqubit[2] q;\npair q[0], q[1];\n",
    )
    .unwrap();
    std::fs::write(
        folder.join("pairs.inc"),
        "gate pair a, b { h a; cx a, b; }\n",
    )
    .unwrap();
    let program = program.to_str().expect("a path that is text");

    let drawn = run_qrace(&["draw", program]);
    std::fs::write(folder.join("pairs.inc"), "gate pair a, b {\n h a\n}\n").unwrap();
    let mistaken = run_qrace(&["draw", program]);
    std::fs::remove_file(folder.join("pairs.inc")).unwrap();
    let missing = run_qrace(&["draw", program]);
    std::fs::remove_dir_all(&folder).unwrap();

    assert!(drawn.status.success());
    assert!(get_stdout(&drawn).contains("┤ H ├──■──"));
    let mistake = format!("error: {program}:1:1: in \"pairs.inc\", line 3, column 1: ");
    assert!(
        get_stderr(&mistaken).starts_with(&mistake),
        "{}",
        get_stderr(&mistaken)
    );
    let absence = format!("error: {program}:1:1: in \"pairs.inc\": the file ");
    assert!(
        get_stderr(&missing).starts_with(&absence),
        "{}",
        get_stderr(&missing)
    );
}

#[test]
fn a_mistake_in_an_included_file_is_told_with_the_file_and_the_place_in_it() {
    let folder = make_folder("include-mistakes");
    let write = |name: &str, text: &str| std::fs::write(folder.join(name), text).unwrap();
    write("nested.qasm", "include \"outer.inc\";\nqubit q;\nbad q;\n");
    write("outer.inc", "\ninclude \"inner.inc\";\n");
    write("inner.inc", "// A gate\ngate bad a { nothere a; }\n");
    write(
        "twice.qasm",
        "include \"flip.inc\";\ninclude \"flip.inc\";\n",
    );
    write("flip.inc", "gate flip a { x a; }\n");
    let nested = folder.join("nested.qasm");
    let twice = folder.join("twice.qasm");
    let (nested, twice) = (nested.to_str().unwrap(), twice.to_str().unwrap());

    let found_when_run = run_qrace(&["draw", nested]);
    let defined_twice = run_qrace(&["draw", twice]);
    std::fs::remove_dir_all(&folder).unwrap();

    assert_eq!(
        get_stderr(&found_when_run),
        format!(
            "error: {nested}:1:1: in \"inner.inc\", line 2, column 14: \
             there is no gate named 'nothere'\n"
        )
    );
    assert_eq!(
        get_stderr(&defined_twice),
        format!(
            "error: {twice}:2:1: in \"flip.inc\", line 1, column 6: \
             the gate 'flip' is defined already\n"
        )
    );
}

#[test]
fn run_prints_json_or_an_svg_histogram_when_asked() {
    let json = run_qrace(&["run", BELL, "--shots", "1000", "--seed", "7", "--json"]);
    let svg = run_qrace(&["run", BELL, "--shots", "1000", "--seed", "7", "--svg"]);
    let both = run_qrace(&["run", BELL, "--json", "--svg"]);

    assert_eq!(
        get_stdout(&json),
        "{\"shots\": 1000, \"seed\": 7, \"counts\": {\"00\": 506, \"11\": 494}}\n"
    );
    assert!(get_stdout(&svg).starts_with("<svg "));
    assert!(get_stdout(&svg).contains(">506<"));
    assert_eq!(both.status.code(), Some(2));
}

#[test]
fn draw_draws_an_svg_when_asked() {
    let svg = run_qrace(&["draw", BELL, "--svg"]);

    assert!(svg.status.success());
    assert!(get_stdout(&svg).starts_with("<svg "));
    assert!(get_stdout(&svg).trim_end().ends_with("</svg>"));
}

#[test]
fn draw_draws_latex_when_asked_and_folds_it_as_asked() {
    let latex = run_qrace(&["draw", BELL, "--latex"]);
    let folded = run_qrace(&["draw", BELL, "--latex", "--fold", "2"]);
    let both = run_qrace(&["draw", BELL, "--latex", "--svg"]);

    assert!(latex.status.success());
    assert!(get_stdout(&latex).starts_with(r"\documentclass"));
    assert_eq!(get_stdout(&latex).matches(r"\begin{quantikz}").count(), 1);
    assert_eq!(get_stdout(&folded).matches(r"\begin{quantikz}").count(), 2);
    assert_eq!(both.status.code(), Some(2));
}

#[test]
fn run_takes_noise_from_the_command_line() {
    let flipped = "qubit q; bit c; x q; c = measure q;";
    let shots = ["--shots", "10", "--seed", "1", "--json"];
    let all_zero = "{\"shots\": 10, \"seed\": 1, \"counts\": {\"0\": 10}}\n";

    let bit_flip = pipe_into_qrace(
        &[&["run", "-", "--bit-flip", "1"], &shots[..]].concat(),
        flipped,
    );
    let misread = pipe_into_qrace(
        &[&["run", "-", "--readout-error", "1"], &shots[..]].concat(),
        flipped,
    );
    let relaxing = [
        "run",
        "-",
        "--t1",
        "1e-9",
        "--t2",
        "2e-9",
        "--gate-seconds",
        "1",
    ];
    let relaxed = pipe_into_qrace(&[&relaxing[..], &shots[..]].concat(), flipped);
    let half_given = pipe_into_qrace(&["run", "-", "--t1", "1e-6"], flipped);
    let no_chance = pipe_into_qrace(&["run", "-", "--depolarizing", "2"], flipped);

    assert_eq!(get_stdout(&bit_flip), all_zero);
    assert_eq!(get_stdout(&misread), all_zero);
    assert_eq!(get_stdout(&relaxed), all_zero);
    assert_eq!(half_given.status.code(), Some(2));
    assert_eq!(no_chance.status.code(), Some(2));
    assert!(get_stderr(&no_chance).contains("a chance is from 0 to 1, and not 2"));
}

#[test]
fn an_option_with_a_value_it_cannot_have_is_a_command_typed_wrongly() {
    let cases: [&[&str]; 6] = [
        &["--shots", "0"],
        &["--bit-flip", "1.5"],
        &["--bit-flip", "-0.1"],
        &["--t1", "0", "--t2", "1e-6"],
        &["--t1", "1e-6", "--t2", "3e-6"],
        &["--gate-seconds", "-1", "--t1", "1e-6", "--t2", "1e-6"],
    ];

    for options in cases {
        let output = run_qrace(&[&["run", BELL], options].concat());

        assert_eq!(output.status.code(), Some(2), "{options:?}");
        assert!(get_stderr(&output).contains("--help"), "{options:?}");
    }
}

#[test]
fn a_t2_of_more_than_twice_t1_is_refused_with_how_run_is_used() {
    let output = run_qrace(&["run", BELL, "--t1", "1e-6", "--t2", "3e-6"]);

    let said = get_stderr(&output);
    assert_eq!(output.status.code(), Some(2));
    assert!(said.contains("--t2 is at most twice --t1"), "{said}");
    assert!(said.contains("Usage: qrace run"), "{said}");
}

#[test]
fn transpile_writes_the_program_in_the_gates_of_a_device() {
    let output = run_qrace(&["transpile", BELL, "--device", DEVICE]);
    let without_reset = run_qrace(&["transpile", BELL, "--device", DEVICE, "--no-reset"]);

    let program = get_stdout(&output);
    assert!(program.contains("reset $0;"));
    assert!(!get_stdout(&without_reset).contains("reset"));
    assert!(output.status.success(), "{}", get_stderr(&output));
    assert_eq!(program.matches("cz $0, $1;").count(), 1);
    assert!(program.ends_with("c[1] = measure $1;\n"), "{program}");
}

#[test]
fn transpile_says_which_file_it_cannot_use() {
    let missing = run_qrace(&["transpile", BELL, "--device", "none.json"]);
    let wrong = run_qrace(&["transpile", BELL, "--device", BELL]);
    let program = "qubit[3] q; h q;";
    let too_large = pipe_into_qrace(&["transpile", "-", "--device", DEVICE], program);

    assert!(get_stderr(&missing).starts_with("error: none.json cannot be read"));
    assert!(get_stderr(&wrong).starts_with(&format!("error: {BELL}:")));
    let expected = "error: <stdin>: the circuit has 3 qubits, and the target 2\n";
    assert_eq!(get_stderr(&too_large), expected);
}

#[test]
fn a_command_that_does_not_exist_is_refused() {
    let output = run_qrace(&["drw", BELL]);

    assert_eq!(output.status.code(), Some(2));
    assert!(get_stderr(&output).contains("'drw'"));
}

#[test]
fn the_help_starts_with_the_logo_in_colours_where_there_are_any() {
    let plain = get_stdout(&run_qrace(&["--help"]));
    let coloured = Command::new(env!("CARGO_BIN_EXE_qrace"))
        .arg("--help")
        .env("CLICOLOR_FORCE", "1")
        .output()
        .expect("qrace to run");

    assert!(plain.starts_with("    ▄▄▄▄▄▄▄\n"), "{plain}");
    assert!(get_stdout(&coloured).starts_with("\u{1b}[38;5;36m    ▄▄▄▄▄▄▄"));
}

#[test]
fn every_command_has_a_page_of_the_manual_and_an_example() {
    let folder = make_folder("manual");
    let written = run_qrace(&["manual", folder.to_str().expect("text")]);
    assert!(written.status.success());

    for command in ["draw", "run", "transpile", "fmt", "completions"] {
        let page = std::fs::read_to_string(folder.join(format!("qrace-{command}.1")));
        assert!(page.expect("a page").contains("Example:"), "{command}");
    }
    assert!(folder.join("qrace.1").exists());
    std::fs::remove_dir_all(&folder).expect("the folder to go");
}

#[test]
fn completions_know_the_commands() {
    for shell in ["bash", "zsh", "fish"] {
        let output = run_qrace(&["completions", shell]);
        assert!(get_stdout(&output).contains("transpile"), "{shell}");
    }
}

#[test]
fn tuner_calibrates_a_chip_and_goes_on_from_what_it_found() {
    let folder = tempfile::tempdir().expect("a folder");
    let results = folder.path().to_str().expect("a path");
    let tune = |node: &str, options: &[&str]| {
        let arguments = [
            "tuner", CHIP, node, "--twin", "--qubit", "q0", "--output", results,
        ];
        run_qrace(&[&arguments, options].concat())
    };

    let first = tune("resonator_spectroscopy", &[]);
    let refused = tune("qubit_01_spectroscopy", &[]);
    let second = tune("qubit_01_spectroscopy", &["--resume"]);

    let text = get_stdout(&first);
    assert!(first.status.success(), "{}", get_stderr(&first));
    assert!(
        text.starts_with("resonator_spectroscopy: q0\n  q0: "),
        "{text}"
    );
    assert!(text.contains("frequency = 6.5"), "{text}");
    assert!(
        text.ends_with(&format!("The results are in {results}\n")),
        "{text}"
    );
    assert!(
        get_stderr(&refused).contains("has results already"),
        "{}",
        get_stderr(&refused)
    );
    let text = get_stdout(&second);
    assert!(second.status.success(), "{}", get_stderr(&second));
    assert!(text.starts_with("qubit_01_spectroscopy: q0\n"), "{text}");
}

#[test]
fn tuner_stops_before_its_next_node_on_ctrl_c() {
    let results = tempfile::tempdir().expect("a folder");
    let mut child = Command::new(env!("CARGO_BIN_EXE_qrace"))
        .args(["tuner", CHIP, "ramsey_correction", "--twin", "--output"])
        .arg(results.path())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("qrace to start");
    let mut lines = BufReader::new(child.stdout.take().expect("a pipe")).lines();
    let first = lines.next().expect("a line").expect("text");

    let status = Command::new("kill")
        .args(["-INT", &child.id().to_string()])
        .status();

    assert!(status.expect("kill to run").success());
    let nodes = lines.filter(|line| !line.as_ref().expect("text").starts_with("  "));
    assert_eq!(nodes.count(), 0, "a node ran after {first}");
    let output = child.wait_with_output().expect("qrace to end");
    assert_eq!(output.status.code(), Some(1));
    assert!(
        get_stderr(&output).contains("--resume"),
        "{}",
        get_stderr(&output)
    );
}

#[test]
fn tuner_measures_a_coupler_and_its_qubits() {
    let results = tempfile::tempdir().expect("a folder");
    let output = Command::new(env!("CARGO_BIN_EXE_qrace"))
        .args(["tuner", CHIP, "resonator_spectroscopy_vs_current", "--twin"])
        .args(["--qubit", "q0", "--coupler", "q0_q1", "--output"])
        .arg(results.path())
        .output()
        .expect("qrace to run");

    let text = get_stdout(&output);
    assert!(output.status.success(), "{}", get_stderr(&output));
    assert!(
        text.starts_with("resonator_spectroscopy: q0, q1\n"),
        "{text}"
    );
    assert!(
        text.contains("resonator_spectroscopy_vs_current: q0_q1\n  q0_q1: "),
        "{text}"
    );
}

#[test]
fn tuner_runs_again_over_results_that_hold_nothing() {
    let results = tempfile::tempdir().expect("a folder");
    let nothing = r#"{"cs": {}, "transmons": {}, "couplers": {}}"#;
    std::fs::write(results.path().join("results.json"), nothing).expect("a file");
    let output = Command::new(env!("CARGO_BIN_EXE_qrace"))
        .args([
            "tuner",
            CHIP,
            "resonator_spectroscopy",
            "--twin",
            "--output",
        ])
        .arg(results.path())
        .output()
        .expect("qrace to run");

    assert!(output.status.success(), "{}", get_stderr(&output));
}

#[test]
fn tuner_says_what_it_needs() {
    let without_cluster = run_qrace(&["tuner", CHIP, "ramsey_correction"]);
    let without_coupler = run_qrace(&["tuner", CHIP, "cz_rb", "--twin"]);

    assert_eq!(without_cluster.status.code(), Some(2));
    assert!(get_stderr(&without_cluster).contains("--cluster <NAME=ADDRESS>"));
    assert_eq!(without_coupler.status.code(), Some(1));
    assert!(get_stderr(&without_coupler).contains("name one with --coupler"));
}

#[test]
fn lsp_answers_an_editor_until_it_says_to_end() {
    let text = frame_message(
        r#"{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":"file:///å.qasm","text":"h q;"}}}"#,
    ) + &frame_message(r#"{"jsonrpc":"2.0","id":1,"method":"shutdown"}"#)
        + &frame_message(r#"{"jsonrpc":"2.0","method":"exit"}"#)
        + "what comes after the end is not read";

    let output = pipe_into_qrace(&["lsp", "--stdio"], &text);

    assert!(output.status.success(), "{}", get_stderr(&output));
    let answers = get_stdout(&output);
    assert!(answers.contains("there is no variable named 'q'"));
    let last = r#"{"id":1,"jsonrpc":"2.0","result":null}"#;
    assert!(answers.ends_with(&frame_message(last)), "{answers}");
}

#[test]
fn lsp_ends_when_the_editor_is_gone_and_refuses_what_is_no_message() {
    assert!(pipe_into_qrace(&["lsp"], "").status.success());

    let end = frame_message(r#"{"jsonrpc":"2.0","method":"exit"}"#);
    assert_eq!(pipe_into_qrace(&["lsp"], &end).status.code(), Some(1));

    let output = pipe_into_qrace(&["lsp"], "Content-Type: json\r\n\r\n{}");

    assert!(!output.status.success());
    assert_eq!(
        get_stderr(&output),
        "error: a message has no Content-Length\n"
    );
}

/// A message as an editor sends it, with its length in bytes before it.
fn frame_message(message: &str) -> String {
    format!("Content-Length: {}\r\n\r\n{message}", message.len())
}
