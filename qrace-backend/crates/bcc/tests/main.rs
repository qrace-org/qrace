// This code is part of Tergite
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE.txt file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! tests/test_main.py: the command's arguments, and the processes `bcc start` runs

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command as Process;

use bcc::cli::{self, Command, WorkerKind};

fn arguments(arguments: &[&str]) -> Vec<OsString> {
    arguments.iter().map(OsString::from).collect()
}

fn parse(line: &[&str]) -> Command {
    cli::parse(arguments(line))
        .expect("valid arguments")
        .command
}

#[test]
fn worker_takes_its_kind_and_each_env_file() {
    let command = parse(&[
        "worker",
        "--kind",
        "light",
        "--env-file",
        "a.env",
        "--env-file",
        "b.env",
    ]);

    let Command::Worker(args) = command else {
        panic!("a worker");
    };
    assert_eq!(args.kind, WorkerKind::Light);
    assert_eq!(
        args.env.env_files,
        [PathBuf::from("a.env"), PathBuf::from("b.env")]
    );
    assert_eq!(args.device, None);
}

#[test]
fn start_runs_one_light_worker_unless_told() {
    let Command::Start(args) = parse(&["start"]) else {
        panic!("start");
    };

    assert_eq!(
        (args.light_workers, args.api.port, args.api.workers),
        (1, None, None)
    );
    assert_eq!(args.api.host, "0.0.0.0");
}

#[test]
fn start_is_the_command_where_none_is_named() {
    for (line, expected) in [
        (&["--port", "8000"][..], &["start", "--port", "8000"][..]),
        (&["serve", "--port", "8000"], &["serve", "--port", "8000"]),
        (&["--help"], &["--help"]),
    ] {
        assert_eq!(
            cli::with_default_command(arguments(line)),
            arguments(expected)
        );
    }
}

#[test]
fn arguments_are_read_as_argparse_reads_them() {
    let Command::Start(args) = parse(&[
        "--port",
        " 8_000 ",
        "--workers=-1",
        "--light-w",
        "2",
        "--host",
        "a",
        "--host",
        "b",
        "--forwarded-allow-ips",
        "*",
    ]) else {
        panic!("start");
    };
    assert_eq!(args.api.port, Some(8000));
    assert_eq!(args.api.workers, Some(-1));
    assert_eq!(args.light_workers, 2);
    assert_eq!(args.api.host, "b");
    assert_eq!(args.api.forwarded_allow_ips.as_deref(), Some("*"));

    let Command::Serve(args) = parse(&["serve", "--reload", "--port", "-1"]) else {
        panic!("serve");
    };
    assert!(args.should_reload);
    assert_eq!(args.api.port, Some(-1));
}

#[test]
fn arguments_argparse_refuses_exit_with_2() {
    for line in [
        &["--light-workers", "0"][..],
        &["start", "--port", "http"],
        &["start", "--port", "1__0"],
        &["start", "--kind", "light"],
        &["serve", "--light-workers", "1"],
        &["worker"],
        &["worker", "--kind", "medium"],
        &["help"],
    ] {
        let error = cli::parse(arguments(line)).expect_err("refused");

        assert_eq!(error.exit_code(), 2, "{line:?}");
    }
    let error = cli::parse(arguments(&["--light-workers", "0"])).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("--light-workers must be at least 1")
    );
}

#[test]
fn a_command_checks_its_settings_before_saying_it_is_not_yet_implemented() {
    let folder = tempfile::tempdir().unwrap();
    let env_file = folder.path().join("broken.env");
    std::fs::write(&env_file, "PORT=1\n").unwrap();

    let output = Process::new(env!("CARGO_BIN_EXE_bcc"))
        .args(["serve", "--env-file"])
        .arg(&env_file)
        .env_clear()
        .current_dir(folder.path())
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(1));
    let printed = String::from_utf8_lossy(&output.stderr);
    assert!(
        printed.contains("PORT must be written BCC_<NAME>"),
        "{printed}"
    );
}

#[test]
#[ignore = "phase 4"]
fn each_device_gets_a_heavy_worker_and_shares_the_light_ones() {}

#[test]
#[ignore = "phase 4"]
fn restart_back_off_doubles_up_to_its_most() {}

#[test]
#[ignore = "phase 4"]
fn restart_back_off_starts_over_after_a_long_run() {}

#[test]
#[ignore = "phase 4"]
fn a_stopped_worker_is_restarted_alone_as_the_others_keep_running() {}

#[test]
#[ignore = "phase 4"]
fn a_worker_past_its_deadline_is_killed_and_restarted() {}

#[test]
#[ignore = "phase 4"]
fn a_worker_stuck_before_its_first_pass_is_killed_at_its_start_up_deadline() {}

#[test]
#[ignore = "phase 4"]
fn an_api_that_stops_answering_its_health_check_is_killed() {}

#[test]
#[ignore = "phase 4"]
fn systemd_is_told_bcc_start_is_alive_while_a_worker_backs_off() {}

#[test]
#[ignore = "phase 4"]
fn a_lone_worker_under_a_watchdog_keeps_it_fed_within_its_start_up_deadline() {}
