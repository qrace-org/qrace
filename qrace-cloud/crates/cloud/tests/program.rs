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

//! The program, as someone types its commands.

use std::fs;
use std::process::Command;

const PROGRAM: &str = env!("CARGO_BIN_EXE_qrace-cloud");

#[test]
fn every_command_has_a_page_of_the_manual_with_an_example() {
    let folder = tempfile::tempdir().unwrap();

    let written = Command::new(PROGRAM)
        .arg("manual")
        .arg(folder.path())
        .status()
        .unwrap();

    assert!(written.success());
    for command in ["start", "token", "openapi", "completions"] {
        let page = folder.path().join(format!("qrace-cloud-{command}.1"));
        let text = fs::read_to_string(page).unwrap();
        assert!(text.contains("Example:"), "{command} has no example");
    }
}

#[test]
fn a_shell_can_complete_the_commands() {
    let printed = Command::new(PROGRAM)
        .args(["completions", "bash"])
        .output()
        .unwrap();

    let script = String::from_utf8(printed.stdout).unwrap();
    assert!(script.contains("qrace-cloud") && script.contains("token"));
}
