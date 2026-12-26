// This code is part of rfqontrol.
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

//! The fixtures that `tests/reference/qasm_tree_fixtures.py` writes, for the tests to read.

// Each test file is its own crate and uses only some of this.
#![allow(dead_code)]

use std::fs;
use std::path::PathBuf;

use serde_json::Value;

/// One program of a fixture, with the tree the reference gives for it or the error it
/// refuses it with.
pub struct Case {
    pub place: String,
    pub program: String,
    pub tree: Option<Value>,
    pub error: Option<String>,
}

/// The cases of the fixtures whose file name, without its extension, `is_wanted`.
pub fn get_cases(is_wanted: impl Fn(&str) -> bool) -> Vec<Case> {
    let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut paths: Vec<PathBuf> = fs::read_dir(&directory)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect();
    paths.sort();

    let mut cases = Vec::new();
    for path in paths {
        let file = path.file_stem().unwrap().to_str().unwrap().to_owned();
        if !is_wanted(&file) {
            continue;
        }
        let fixture: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            cases.push(Case {
                place: format!("{file}: {}", case["name"].as_str().unwrap()),
                program: case["program"].as_str().unwrap().to_owned(),
                tree: case.get("tree").cloned(),
                error: case
                    .get("error")
                    .map(|error| error.as_str().unwrap().to_owned()),
            });
        }
    }
    cases
}
