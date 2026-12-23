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

//! The times of the upload check and preprocessing against the Python backend's
//!
//! ```sh
//! BCC_DIFF_PYTHON=.venv/bin/python \
//!     cargo test --release -p bcc-device --test perf -- --ignored --nocapture
//! ```

mod common;

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use bcc_device::{CircuitJobParams, CircuitPool, QasmCircuit, check_upload};
use common::env::root;
use common::{compiler, fixture, gate_level_seed, get_qasm, save_toml};
use serde_json::{Value, json};

/// The median milliseconds of the task's runs, after one to warm up
fn median(mut task: impl FnMut()) -> f64 {
    task();
    let mut times = Vec::new();
    let end = Instant::now() + Duration::from_secs(2);
    while times.len() < 7 || (times.len() < 200 && Instant::now() < end) {
        let start = Instant::now();
        task();
        times.push(start.elapsed().as_secs_f64());
    }
    times.sort_by(f64::total_cmp);
    times[times.len() / 2] * 1e3
}

fn jobs() -> Vec<(&'static str, Vec<QasmCircuit>)> {
    let circuit = |body: String, num_clbits: u64| {
        QasmCircuit::new("c", get_qasm(&body, num_clbits), Some(num_clbits))
    };
    let measure = "c[0] = measure $0;\nc[1] = measure $1;";
    let bell = format!("h $0;\ncx $0, $1;\n{measure}");
    let layer = "rz(0.3) $0;\nsx $0;\nrz(0.7) $1;\nsx $1;\ncz $0, $1;\n";
    let pulses = "defcalgrammar \"openpulse\";\ncal {\n    \
                  play(q12_drive, gaussian(0.4, 40ns, 10ns));\n    \
                  shift_phase(q12_drive, 0.5);\n    play(q12_readout, constant(0.3, 500ns));\n    \
                  c[0] = capture_v1(q12_readout, 400ns);\n}";
    vec![
        ("bell", vec![circuit(bell.clone(), 2)]),
        (
            "20 layers",
            vec![circuit(format!("{}{measure}", layer.repeat(20)), 2)],
        ),
        (
            "200 layers",
            vec![circuit(format!("{}{measure}", layer.repeat(200)), 2)],
        ),
        (
            "loop of 1000",
            vec![circuit(
                format!("for int i in [1:1000] {{ x $0; }}\n{measure}"),
                2,
            )],
        ),
        ("pulse-level", vec![circuit(pulses.to_owned(), 1)]),
        ("job of 100 bells", vec![circuit(bell, 2); 100]),
    ]
}

#[test]
#[ignore = "needs a Python environment of the backend: set BCC_DIFF_PYTHON"]
fn is_not_slower_than_the_python_backend() {
    let python = root().join(std::env::var("BCC_DIFF_PYTHON").expect("BCC_DIFF_PYTHON"));
    let folder = tempfile::tempdir().unwrap();
    let seed = folder.path().join("seed.toml");
    save_toml(&seed, &gate_level_seed());
    let device = json!({
        "backend": fixture("backend_config.toml"),
        "seed": seed,
        "hardware": fixture("dummy-hardware-config.json"),
    });
    let jobs_file = folder.path().join("jobs.json");
    let written: Vec<Value> = jobs()
        .into_iter()
        .map(|(name, circuits)| json!({"name": name, "circuits": circuits}))
        .collect();
    let document = json!({"device": device, "jobs": written});
    std::fs::write(&jobs_file, document.to_string()).unwrap();
    let output = Command::new(python)
        .arg(root().join("crates/bcc-device/tests/python/perf.py"))
        .arg(&jobs_file)
        .env("PYTHONPATH", root())
        .env("BCC_ENV_FILE", "/nonexistent")
        .stderr(Stdio::inherit())
        .output()
        .expect("Python runs");
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    let python: Value = serde_json::from_str(text.lines().last().unwrap()).unwrap();

    let compiler = compiler(common::config_of("backend_config.toml", &gate_level_seed()));
    let pool = CircuitPool::new(1).unwrap();
    println!("ms a circuit      upload: Rust  Python    preprocessing: Rust  Python");
    for (name, circuits) in jobs() {
        let compiler = compiler.clone();
        let (upload, preprocess) = pool
            .run_blocking(move || {
                let count = circuits.len() as f64;
                let params = CircuitJobParams {
                    circuits,
                    shots: 1000,
                    meas_level: 2,
                    meas_return: "single".to_owned(),
                };
                let upload = median(|| {
                    check_upload(compiler.backend_config(), &params, true).unwrap();
                });
                let preprocess = median(|| {
                    compiler.preprocess(&params).unwrap();
                });
                (upload / count, preprocess / count)
            })
            .unwrap();
        let (python_upload, python_preprocess) = (
            python[name][0].as_f64().unwrap(),
            python[name][1].as_f64().unwrap(),
        );
        println!(
            "{name:<18}{upload:>12.3}{python_upload:>8.3}{preprocess:>23.3}{python_preprocess:>8.3}"
        );
        assert!(upload <= python_upload * 1.05, "{name}: upload");
        assert!(
            preprocess <= python_preprocess * 1.05,
            "{name}: preprocessing"
        );
    }
}
