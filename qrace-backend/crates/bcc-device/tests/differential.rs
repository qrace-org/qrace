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
//! bcc-device against the Python backend: what each makes of every circuit of the Python
//! tests, of a few more and of rfqontrol's backend corpus
//!
//! Needs a Python environment of the backend, its rfqontrol at the revision the workspace
//! pins, and takes a few minutes:
//!
//! ```sh
//! BCC_DIFF_PYTHON=.venv/bin/python BCC_DIFF_CORPUS=…/backend_corpus/corpus.json.xz \
//!     cargo test --release -p bcc-device --test differential -- --ignored --nocapture
//! ```

mod common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use bcc_config::device_parameters::BackendConfig;
use bcc_config::hardware::load_hardware_config;
use bcc_device::defcals::get_pulse_calibration;
use bcc_device::gate_level::check_configs;
use bcc_device::{
    CircuitError, CircuitJobParams, CircuitPool, Compiler, QasmCircuit, check_upload, read_circuit,
};
use common::env::root;
use serde_json::{Value, json};

#[test]
#[ignore = "needs a Python environment of the backend: set BCC_DIFF_PYTHON"]
fn reads_and_compiles_every_circuit_as_the_python_backend_does() {
    let python = std::env::var("BCC_DIFF_PYTHON").expect("BCC_DIFF_PYTHON");
    let python = root().join(python);
    let folder = tempfile::tempdir().unwrap();
    let folder = std::env::var_os("BCC_DIFF_FOLDER")
        .map_or_else(|| folder.path().to_path_buf(), PathBuf::from);
    let mut command = Command::new(python);
    command
        .arg(root().join("crates/bcc-device/tests/python/differential.py"))
        .arg(&folder)
        .env("PYTHONPATH", root())
        .env("BCC_ENV_FILE", "/nonexistent");
    if let Some(corpus) = std::env::var_os("BCC_DIFF_CORPUS") {
        command.arg(corpus);
    }
    assert!(command.status().expect("Python runs").success());
    let text = std::fs::read_to_string(folder.join("cases.json")).unwrap();
    let document: Value = serde_json::from_str(&text).unwrap();

    let pool = CircuitPool::new(1).unwrap();
    let differences = pool.run_blocking(move || compare(&document)).unwrap();

    for difference in differences.iter().take(40) {
        eprintln!("{difference}\n");
    }
    assert!(differences.is_empty(), "{} differences", differences.len());
}

struct Device {
    config: Arc<BackendConfig>,
    compiler: Compiler,
}

fn load_device(device: &Value) -> Device {
    let file = |key: &str| Path::new(device[key].as_str().unwrap()).to_path_buf();
    let config = BackendConfig::from_toml(&file("backend"), &file("seed")).unwrap();
    let config = Arc::new(config);
    let hardware = load_hardware_config(&file("hardware")).unwrap();
    let compiler = Compiler::new(config.clone(), hardware).unwrap();
    Device { config, compiler }
}

fn compare(document: &Value) -> Vec<String> {
    let mut differences = Vec::new();
    let mut devices = BTreeMap::new();
    for (key, written) in document["devices"].as_object().unwrap() {
        let device = load_device(written);
        let hardware = device.compiler.hardware_document();
        let (frames, defcals) = get_pulse_calibration(&device.config, Some(hardware)).unwrap();
        let findings: Vec<Value> = check_configs(&device.config, hardware)
            .unwrap()
            .into_iter()
            .map(|f| json!([f.is_error, f.subject, f.message]))
            .collect();
        for (name, got) in [
            ("frames", serde_json::to_value(frames).unwrap()),
            ("defcals", serde_json::to_value(defcals).unwrap()),
            ("findings", Value::Array(findings)),
        ] {
            check(
                &mut differences,
                &format!("{key} {name}"),
                &got,
                &written[name],
            );
        }
        devices.insert(key.clone(), device);
    }
    let cases = document["cases"].as_array().unwrap();
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for case in cases {
        let key = case["device"].as_str().unwrap();
        let device = &devices[key];
        let circuit: QasmCircuit = serde_json::from_value(case["circuit"].clone()).unwrap();
        let params = CircuitJobParams {
            circuits: vec![circuit.clone()],
            shots: case["shots"].as_u64().unwrap(),
            meas_level: 2,
            meas_return: "single".to_owned(),
        };
        let what = format!("{key}, shots {}:\n{}", params.shots, shorten(&circuit.qasm));
        let python = &case["python"];
        let read = outcome(
            read_circuit(&circuit, &device.config).map(|read| serde_json::to_value(read).unwrap()),
        );
        check(
            &mut differences,
            &format!("read on {what}"),
            &read,
            &python["read"],
        );
        for (is_allowed, name) in [(true, "true"), (false, "false")] {
            let upload = match check_upload(&device.config, &params, is_allowed) {
                Ok(()) => Value::Null,
                Err(error) => json!([error.status(), error.detail()]),
            };
            let what = format!("upload ({name}) on {what}");
            check(&mut differences, &what, &upload, &python["upload"][name]);
        }
        let preprocessed = outcome(device.compiler.preprocess(&params).map(|preprocessed| {
            let experiments: Vec<Value> = preprocessed
                .experiments
                .into_iter()
                .map(|experiment| {
                    json!({
                        "name": experiment.name,
                        "duration": experiment.duration,
                        "shot_duration": experiment.schedule.shot_duration,
                        "readout": experiment.readout,
                        "labels": experiment.schedule.labels,
                        "instructions": experiment.schedule.instructions,
                    })
                })
                .collect();
            json!({"duration": preprocessed.duration, "experiments": experiments})
        }));
        let kind = preprocessed.as_object().unwrap().keys().next().unwrap();
        *counts.entry(kind.clone()).or_default() += 1;
        let what = format!("preprocessing on {what}");
        check(
            &mut differences,
            &what,
            &preprocessed,
            &python["preprocess"],
        );
    }
    eprintln!(
        "{} cases on {} devices; preprocessing: {counts:?}",
        cases.len(),
        devices.len()
    );
    differences
}

fn outcome(result: Result<Value, CircuitError>) -> Value {
    match result {
        Ok(value) => json!({ "ok": value }),
        Err(CircuitError::Unsupported(refusal)) => {
            json!({"unsupported": [refusal.message, refusal.line, refusal.column]})
        }
        Err(CircuitError::Internal(message)) => {
            eprintln!("internal: {message}");
            json!({"internal": true})
        }
    }
}

fn check(differences: &mut Vec<String>, what: &str, got: &Value, python: &Value) {
    if got != python {
        differences.push(format!("{what}\n  {}", first_difference(got, python, "")));
    }
}

/// Where the two first differ, and how
fn first_difference(got: &Value, python: &Value, path: &str) -> String {
    match (got, python) {
        (Value::Object(a), Value::Object(b)) if a.len() == b.len() => {
            for (key, value) in a {
                match b.get(key) {
                    Some(other) if other == value => {}
                    Some(other) => {
                        return first_difference(value, other, &format!("{path}.{key}"));
                    }
                    None => break,
                }
            }
        }
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => {
            for (index, (value, other)) in a.iter().zip(b).enumerate() {
                if value != other {
                    return first_difference(value, other, &format!("{path}[{index}]"));
                }
            }
        }
        _ => {}
    }
    format!(
        "at {path}: Rust {}\n  Python {}",
        shorten(&got.to_string()),
        shorten(&python.to_string())
    )
}

fn shorten(text: &str) -> String {
    let mut short: String = text.chars().take(400).collect();
    if short.len() < text.len() {
        short.push('…');
    }
    short
}
