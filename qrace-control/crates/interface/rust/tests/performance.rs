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

//! qrace-control's speed and memory against the baseline recorded on the same machine, so that a
//! change neither slows it nor grows it
//!
//! Run by hand before a merge, with a release build, as the numbers are the machine's:
//!
//! ```sh
//! cargo test --release -p qrace-control --test performance -- --ignored --nocapture
//! ```
//!
//! It fails if a measure is more than a tenth worse than the baseline,
//! `crates/interface/rust/tests/fixtures/performance/baseline.csv` (an Apple M1 Pro's), or the
//! file `QRACE_CONTROL_PERF_BASELINE` names. `QRACE_CONTROL_PERF_RECORD=1` records the baseline instead.
//! Each measure is the median of `QRACE_CONTROL_PERF_RUNS` runs, 3 unless set.

#[path = "performance/baseline.rs"]
mod baseline;
mod corpus;

use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};

use baseline::Measures;
use qrace_control::qblox::{self, Cluster, HardwareConfig};
use qrace_control::schedule::{self, QuantumDevice};
use qrace_control::{compile, qasm};
use qrace_twin::{Options, Twin};

const BASELINE: &str = "crates/interface/rust/tests/fixtures/performance/baseline.csv";
/// The twin's two transmons and their coupler, which a CZ program recalibrates
const TWIN: &str = "crates/twin/twin/tests/data/deep";
const TWIN_SHOTS: u32 = 100;
const TIMEOUT: Duration = Duration::from_secs(3600);

#[test]
#[ignore = "run by hand with --release: the baseline is a machine's"]
fn performance_is_no_worse_than_the_baseline() {
    let runs: usize = std::env::var("QRACE_CONTROL_PERF_RUNS")
        .unwrap_or_else(|_| "3".to_owned())
        .parse()
        .expect("a number of runs");
    let measures: Vec<Measures> = (0..runs)
        .map(|_| {
            let mut run = compile_corpus();
            run.extend(run_twin());
            run
        })
        .collect();
    let run = baseline::medians(&measures);
    let file = std::env::var_os("QRACE_CONTROL_PERF_BASELINE")
        .map_or_else(|| corpus::get_path(BASELINE), PathBuf::from);
    if std::env::var_os("QRACE_CONTROL_PERF_RECORD").is_some() {
        baseline::write(&file, &run);
        println!("recorded {}", file.display());
        return;
    }
    let base = baseline::read(&file);
    baseline::print(&base, &run);
    let worse = baseline::worse(&base, &run);
    assert!(
        worse.is_empty(),
        "worse than the baseline:\n{}",
        worse.join("\n")
    );
}

/// Each stage's time over tergite-backend's corpus, and the memory its instructions take
fn compile_corpus() -> Measures {
    let corpus = corpus::read();
    let mut seconds = [0.0; 4];
    let mut time =
        |stage: usize, started: Instant| seconds[stage] += started.elapsed().as_secs_f64();
    let mut compiled = Vec::new();
    for case in &corpus.cases {
        let device = &corpus.devices[case.device];
        let started = Instant::now();
        let Ok(tree) = qasm::parse(&case.circuit) else {
            continue;
        };
        time(0, started);
        let options = corpus::get_options(device);
        let started = Instant::now();
        let Ok(mut converted) = schedule::convert_to_schedule_with(&tree, &options) else {
            continue;
        };
        time(1, started);
        converted.repetitions = corpus::REPETITIONS;
        let started = Instant::now();
        let Ok(timed) = schedule::compile_to_device(&converted, device) else {
            continue;
        };
        time(2, started);
        let started = Instant::now();
        let Ok(instructions) = qblox::compile(&timed, &corpus.hardware) else {
            continue;
        };
        time(3, started);
        compiled.push(instructions);
    }
    assert!(
        compiled.len() * 2 > corpus.cases.len(),
        "most of the corpus compiles"
    );
    let memory = get_resident_mib();
    drop(compiled);
    let names = ["parse", "convert", "compile to device", "Qblox compile"];
    let mut measures: Measures = (names.iter().zip(seconds))
        .map(|(name, seconds)| (format!("corpus {name} ms"), seconds * 1e3))
        .collect();
    measures.push(("corpus memory MiB".to_owned(), memory));
    measures
}

/// A twin's two runs of 20 CZs, the first recalibrating its coupled pair and the second keeping
/// what the first played, and the memory it then takes
fn run_twin() -> Measures {
    let read = |name: &str| {
        std::fs::read_to_string(corpus::get_path(TWIN).join(name)).expect("the twin's data")
    };
    let options = Options {
        cluster: "clusterA".to_owned(),
        ..Options::default()
    };
    let emulators =
        Twin::start_from_text(&read("chip.toml"), &read("wiring.toml"), &options).expect("a twin");
    let hardware = HardwareConfig::from_json_or_yaml(&read("hardware_config.json"))
        .expect("a hardware config");
    let device =
        QuantumDevice::from_json_or_yaml(r#"{"elements": {}, "edges": {}}"#).expect("a device");
    let compiled =
        compile(&read("cz_20.qasm"), TWIN_SHOTS, &device, &hardware).expect("instructions");
    let instructions = &compiled.clusters["clusterA"];
    let mut measures = Measures::new();
    for run in ["first", "second"] {
        let started = Instant::now();
        let mut cluster = Cluster::connect(&emulators.cluster.get_address(), TIMEOUT)
            .expect("the twin's cluster");
        cluster.prepare(instructions).expect("prepared");
        cluster.start(instructions).expect("started");
        cluster.wait_done(instructions, TIMEOUT).expect("done");
        cluster.get_results(instructions).expect("results");
        measures.push((
            format!("twin 20 CZs {run} run s"),
            started.elapsed().as_secs_f64(),
        ));
    }
    measures.push(("twin memory MiB".to_owned(), get_resident_mib()));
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
