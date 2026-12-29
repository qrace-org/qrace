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

//! Each circuit of tergite-backend's corpus compiles to the instructions it compiled to when the
//! snapshot was taken, or is refused with the same error: what qrace-control sends to an instrument
//! changes only on purpose.
//!
//! After a change that is meant to change what is sent, write the snapshot again and say what
//! changed in the changelog:
//!
//! ```sh
//! QRACE_CONTROL_UPDATE_SNAPSHOTS=1 cargo test -p qrace-control --test snapshots
//! ```

mod corpus;

use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Map, Value, json};

const SNAPSHOT: &str = "crates/interface/rust/tests/fixtures/snapshots/backend_corpus.json.xz";
/// The relative difference of two numbers that is the last bits of a float, as a platform's
/// mathematics differs in them
const TOLERANCE: f64 = 1e-9;

#[test]
fn the_corpus_compiles_to_what_it_compiled_to_before() {
    let corpus = corpus::read();
    let compiled: Map<String, Value> = corpus
        .cases
        .iter()
        .map(|case| {
            let device = &corpus.devices[case.device];
            let options = corpus::get_options(device);
            let instructions = qrace_control::compile_with(
                &case.circuit,
                corpus::REPETITIONS,
                device,
                &corpus.hardware,
                &options,
            );
            let value = match instructions {
                Ok(instructions) => serde_json::to_value(instructions).expect("JSON"),
                Err(error) => json!({"error": format!("{:?}: {}", error.kind, error.message)}),
            };
            (case.name.clone(), value)
        })
        .collect();
    let file = corpus::get_path(SNAPSHOT);
    if std::env::var_os("QRACE_CONTROL_UPDATE_SNAPSHOTS").is_some() {
        write(&file, &Value::Object(compiled));
        return;
    }
    let snapshot = read(&file);
    let snapshot = snapshot.as_object().expect("cases by their names");
    let mut differences = Vec::new();
    for (name, value) in &compiled {
        match snapshot.get(name) {
            None => differences.push(format!("{name}: not in the snapshot")),
            Some(before) => differences.extend(
                get_difference(before, value, name.clone()).map(|path| format!("{path} differs")),
            ),
        }
    }
    differences.extend(
        (snapshot.keys())
            .filter(|name| !compiled.contains_key(*name))
            .map(|name| format!("{name}: no longer in the corpus")),
    );
    assert!(
        differences.is_empty(),
        "{} of {} circuits compile to something else:\n{}",
        differences.len(),
        compiled.len(),
        differences.join("\n")
    );
}

/// The path of the first place where two values differ, if they do
fn get_difference(before: &Value, now: &Value, path: String) -> Option<String> {
    match (before, now) {
        (Value::Number(before), Value::Number(now)) => {
            let (before, now) = (before.as_f64()?, now.as_f64()?);
            let scale = before.abs().max(now.abs()).max(1.0);
            ((before - now).abs() > TOLERANCE * scale).then_some(path)
        }
        (Value::Array(before), Value::Array(now)) => {
            if before.len() != now.len() {
                return Some(format!(
                    "{path} (length {} against {})",
                    now.len(),
                    before.len()
                ));
            }
            (before.iter().zip(now).enumerate()).find_map(|(index, (before, now))| {
                get_difference(before, now, format!("{path}[{index}]"))
            })
        }
        (Value::Object(before), Value::Object(now)) => {
            let keys = before
                .keys()
                .chain(now.keys().filter(|key| !before.contains_key(*key)));
            keys.into_iter().find_map(|key| {
                let path = format!("{path}.{key}");
                match (before.get(key), now.get(key)) {
                    (Some(before), Some(now)) => get_difference(before, now, path),
                    _ => Some(path),
                }
            })
        }
        _ => (before != now).then_some(path),
    }
}

fn read(file: &std::path::Path) -> Value {
    let output = Command::new("xz")
        .arg("-dc")
        .arg(file)
        .output()
        .expect("xz, to decompress the snapshot");
    assert!(
        output.status.success(),
        "{}: {}; write it with QRACE_CONTROL_UPDATE_SNAPSHOTS=1",
        file.display(),
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("the snapshot's JSON")
}

fn write(file: &std::path::Path, value: &Value) {
    std::fs::create_dir_all(file.parent().expect("a folder")).expect("a folder");
    let mut xz = Command::new("xz")
        .args(["-z", "-9", "-c"])
        .stdin(Stdio::piped())
        .stdout(std::fs::File::create(file).expect("the snapshot"))
        .spawn()
        .expect("xz, to compress the snapshot");
    let text = serde_json::to_vec(value).expect("JSON");
    xz.stdin
        .take()
        .expect("its input")
        .write_all(&text)
        .expect("the snapshot written");
    assert!(xz.wait().expect("xz").success(), "xz failed");
}
