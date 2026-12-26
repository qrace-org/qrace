// This code is part of rfqontrol-tuner.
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

//! The tuner's speed and memory against the baseline recorded on the same machine, so that a change
//! neither slows it nor grows it
//!
//! Run by hand before a merge, with a release build, as the numbers are the machine's:
//!
//! ```sh
//! cargo test --release -p rfqontrol-tuner --test performance -- --ignored --nocapture
//! ```
//!
//! It fails if a measure is more than a tenth worse than the baseline,
//! `crates/tuner/tests/data/performance/baseline.csv` (an Apple M1 Pro's), or the file
//! `RFQONTROL_TUNER_PERF_BASELINE` names. `RFQONTROL_TUNER_PERF_RECORD=1` records the baseline
//! instead. Each measure is the median of `RFQONTROL_TUNER_PERF_RUNS` runs, 3 unless set.

#[path = "performance/baseline.rs"]
mod baseline;
mod utils;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use baseline::Measures;
use rfqontrol_tuner::Session;
use utils::start_chip;

const BASELINE: &str = "tests/data/performance/baseline.csv";
const CHIP: &str = "two_transmons";
/// How many runs a measure is the median of, unless the environment says.
const RUNS: &str = "3";

#[test]
#[ignore = "run by hand with --release: the baseline is a machine's"]
fn performance_is_no_worse_than_the_baseline() {
    let measures: Vec<Measures> = (0..get_run_count()).map(|_| tune()).collect();
    let run = baseline::get_medians(&measures);
    let file = get_baseline_file();
    if std::env::var_os("RFQONTROL_TUNER_PERF_RECORD").is_some() {
        baseline::write(&file, &run);
        println!("recorded {}", file.display());
        return;
    }
    let base = baseline::read(&file);
    baseline::print(&base, &run);
    let worse = baseline::get_worse(&base, &run);
    assert!(
        worse.is_empty(),
        "worse than the baseline:\n{}",
        worse.join("\n")
    );
}

/// How many times to tune, from `RFQONTROL_TUNER_PERF_RUNS`
fn get_run_count() -> usize {
    std::env::var("RFQONTROL_TUNER_PERF_RUNS")
        .unwrap_or_else(|_| RUNS.to_owned())
        .parse()
        .expect("a number of runs")
}

/// The baseline's file: `RFQONTROL_TUNER_PERF_BASELINE`'s, or the one in the repository
fn get_baseline_file() -> PathBuf {
    match std::env::var_os("RFQONTROL_TUNER_PERF_BASELINE") {
        Some(file) => PathBuf::from(file),
        None => Path::new(env!("CARGO_MANIFEST_DIR")).join(BASELINE),
    }
}

/// Tuning a fresh twin's two qubits to a pi pulse, then their coupler to a benchmarked CZ, and the
/// memory the process then holds
fn tune() -> Measures {
    let chip = start_chip(CHIP);
    let mut config = chip.get_session_config(&["q06", "q07"]);
    config.couplers = vec!["q06_q07".into()];
    let mut session = Session::open(config).expect("a session");
    let mut measures = Measures::new();
    for (name, target) in [("pi pulse", "ramsey_correction"), ("CZ", "cz_rb")] {
        let started = Instant::now();
        session.tune(target).expect("tuned");
        measures.push((
            format!("tune to a {name} s"),
            started.elapsed().as_secs_f64(),
        ));
    }
    measures.push(("tuning memory MiB".to_owned(), get_resident_mib()));
    measures
}

/// The memory this process holds
fn get_resident_mib() -> f64 {
    let output = Command::new("ps")
        .args(["-o", "rss=", "-p", &std::process::id().to_string()])
        .output()
        .expect("ps");
    let kib: f64 = String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse()
        .expect("a size");
    kib / 1024.0
}
