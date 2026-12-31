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

//! The C ABI used as a user uses it: each program of `tests/c` is compiled against the header,
//! linked with the shared library, and run.

use std::env;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::OnceLock;

const CRATE_DIR: &str = env!("CARGO_MANIFEST_DIR");
/// A folder of the tests' own, where cargo lets them write.
const WORK_DIR: &str = env!("CARGO_TARGET_TMPDIR");
/// The C compiler, unless the variable `CC` names another.
const DEFAULT_COMPILER: &str = "cc";
/// The OpenQASM 3 programs a C program of the tests reads from files.
const PROGRAMS_DIR: &str = "tests/qasm";
const REFERENCE_PAGE: &str = "../../../docs/src/reference/c.md";
/// What the example of the reference page starts and ends with.
const EXAMPLE_START: &str = "```c\n";
const EXAMPLE_END: &str = "```\n";

#[test]
fn the_library_says_its_version() {
    run_program("version");
}

#[test]
fn a_program_is_formatted() {
    run_program("format");
}

#[test]
fn an_openqasm_2_program_is_converted() {
    run_program("convert");
}

#[test]
fn a_failure_leaves_its_message_line_and_column() {
    run_program("errors");
}

#[test]
fn a_circuit_is_made_added_to_read_and_written() {
    run_program("circuit");
}

#[test]
fn a_circuit_is_read_from_a_file_and_the_files_it_includes() {
    let programs_dir = Path::new(CRATE_DIR).join(PROGRAMS_DIR);

    run_program_with("files", programs_dir.as_os_str());
}

#[test]
fn the_parameters_of_a_circuit_are_read_and_given_values() {
    run_program("parameters");
}

#[test]
fn circuits_are_made_of_others() {
    run_program("combine");
}

#[test]
fn each_ready_made_circuit_does_what_it_is_for() {
    run_program("algorithms");
}

#[test]
fn a_circuit_is_fitted_to_a_device_and_its_shots_counted() {
    run_program("transpile");
}

#[test]
fn a_circuit_waits_and_says_how_large_it_is() {
    run_program("size");
}

#[test]
fn a_circuit_says_what_each_of_its_instructions_is() {
    run_program("instructions");
}

#[test]
fn a_circuit_is_drawn_folded_or_not() {
    run_program("draw");
}

#[test]
fn a_circuit_and_counts_are_drawn_as_svg() {
    run_program("svg");
}

#[test]
fn a_circuit_is_drawn_as_latex() {
    run_program("latex");
}

#[test]
fn a_circuit_is_simulated_and_its_counts_and_state_are_read() {
    run_program("simulate");
}

#[test]
fn a_circuit_is_simulated_with_noise() {
    run_program("noise");
}

#[test]
fn an_observable_is_made_read_and_asked_of_a_state_and_of_counts() {
    run_program("observables");
}

#[test]
fn a_gradient_has_a_number_for_each_parameter() {
    run_program("gradient");
}

#[test]
fn circuits_are_sent_to_a_backend_as_a_job() {
    let url = qrace_sdk_stand_in::start().expect("a free port");

    run_program_with("provider", OsStr::new(&url));
}

#[test]
fn bookings_projects_and_requests_are_made_and_read() {
    let url = qrace_sdk_stand_in::start().expect("a free port");

    run_program_with("account", OsStr::new(&url));
}

#[test]
fn null_and_text_that_is_not_utf8_are_refused() {
    run_program("nulls");
}

#[test]
fn the_example_of_the_reference_page_runs() {
    let page = fs::read_to_string(Path::new(CRATE_DIR).join(REFERENCE_PAGE)).unwrap();
    let source = Path::new(WORK_DIR).join("example.c");
    fs::write(&source, get_example(&page)).unwrap();

    let output = run(&source);

    let expected = [
        "     ┌───┐     ┌─┐",
        "q_0: ┤ H ├──■──┤M├───",
        "     └───┘┌─┴─┐└╥┘┌─┐",
        "q_1: ─────┤ X ├─╫─┤M├",
        "          └───┘ ║ └╥┘",
        "c: 2/═══════════╩══╩═",
        "                0  1",
        "00: 506",
        "11: 494",
        "",
    ];
    assert_eq!(get_stdout(&output), expected.join("\n"));
}

/// Compiles and runs a program of `tests/c`, which must end with success.
fn run_program(name: &str) -> Output {
    let source = Path::new(CRATE_DIR).join(format!("tests/c/{name}.c"));
    run(&source)
}

/// Compiles and runs a program of `tests/c` that is told one argument.
fn run_program_with(name: &str, argument: &OsStr) -> Output {
    let source = Path::new(CRATE_DIR).join(format!("tests/c/{name}.c"));
    let mut command = Command::new(compile(&source));
    command.arg(argument);
    get_output(command, &source)
}

/// Compiles and runs a C file, which must end with success.
fn run(source: &Path) -> Output {
    let command = Command::new(compile(source));
    get_output(command, source)
}

/// What a program of the tests printed, which must end with success.
fn get_output(mut command: Command, source: &Path) -> Output {
    let output = command.output().expect("the program to run");
    assert!(output.status.success(), "{source:?} failed: {output:?}");
    output
}

/// What a program printed.
fn get_stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("text")
}

/// The first C program a page of the documentation shows.
fn get_example(page: &str) -> &str {
    let start = page.find(EXAMPLE_START).expect("an example") + EXAMPLE_START.len();
    let length = page[start..].find(EXAMPLE_END).expect("its end");
    &page[start..start + length]
}

/// Compiles a C program and links it with the shared library. The program is told where the
/// library is, with `-rpath`, so that it runs from any folder.
fn compile(source: &Path) -> PathBuf {
    let crate_dir = Path::new(CRATE_DIR);
    let library_dir = get_library_dir();
    let program = Path::new(WORK_DIR).join(source.file_stem().expect("a file"));
    let compiler = env::var("CC").unwrap_or(DEFAULT_COMPILER.to_owned());
    let output = Command::new(compiler)
        .args(["-std=c99", "-pthread", "-Wall", "-Wextra", "-Werror"])
        .arg("-I")
        .arg(crate_dir.join("include"))
        .arg(source)
        .arg("-L")
        .arg(library_dir)
        .arg("-lqrace_ffi")
        .arg(format!("-Wl,-rpath,{}", library_dir.display()))
        .arg("-lm")
        .arg("-o")
        .arg(&program)
        .output()
        .expect("a C compiler to run");
    assert!(
        output.status.success(),
        "{source:?} is not compiled: {output:?}"
    );
    program
}

/// The folder the library is in, built on the first call. The tests run at the same time, and
/// `OnceLock` has the others wait for the one that builds.
fn get_library_dir() -> &'static Path {
    static LIBRARY_DIR: OnceLock<PathBuf> = OnceLock::new();
    LIBRARY_DIR.get_or_init(build_library)
}

/// Builds the library as a user does, with `cargo build`, and gives the folder it is in.
///
/// Cargo does not tell a test where it keeps the library the test was built with, so the
/// library is built once more, into a folder of the tests' own.
fn build_library() -> PathBuf {
    let target_dir = Path::new(WORK_DIR).join("library");
    let output = Command::new(env!("CARGO"))
        .args(["build", "--locked", "--package", "qrace-ffi"])
        .arg("--target-dir")
        .arg(&target_dir)
        .output()
        .expect("cargo to run");
    assert!(
        output.status.success(),
        "the library is not built: {output:?}"
    );
    target_dir.join("debug")
}
