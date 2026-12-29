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

//! Keeps the `abi.json` of this repository's C ABIs in step with their Rust source.

use std::env;
use std::path::Path;

use qrace_control_bindgen::abi::Abi;
use qrace_control_bindgen::files::{GeneratedFile, find_changed_files, find_leftover_files};
use qrace_control_bindgen::files::{remove_leftover_files, write_files};
use qrace_control_bindgen::languages::{LANGUAGES, generate};
use qrace_control_bindgen::{get_abi_file, read_abi};

/// Set to any value to rewrite what is generated instead of checking it.
const UPDATE_VARIABLE: &str = "QRACE_CONTROL_UPDATE_BINDINGS";
const UPDATE_COMMAND: &str =
    "QRACE_CONTROL_UPDATE_BINDINGS=1 cargo test -p qrace-control-bindgen --test generated";
/// The languages whose wrappers here are written by hand, and have no layer.
const WRITTEN_BY_HAND: [&str; 2] = ["go", "python"];
/// Where the wrappers are, from this crate.
const BINDINGS_DIR: &str = "../../../bindings";

#[test]
fn what_is_generated_for_control_matches_the_source() {
    check_generated("../../interface/c", "qrace_control_");
}

#[test]
fn what_is_generated_for_the_twin_matches_the_source() {
    check_generated("../../twin/c", "qrace_twin_");
}

/// Checks the `abi.json` of a crate and each language's layer over it, or rewrites them.
fn check_generated(crate_dir: &str, prefix: &str) {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(crate_dir);
    let abi = read_abi(&crate_dir, prefix).unwrap_or_else(|error| panic!("{error}"));
    check_folder(&crate_dir, &[get_abi_file(&abi).unwrap()], false);
    for (language, folder) in LANGUAGES {
        if WRITTEN_BY_HAND.contains(&folder) {
            continue;
        }
        let files = generate(&abi, language).unwrap_or_else(|error| panic!("{error}"));
        check_folder(&get_language_dir(&abi, folder), &files, true);
    }
}

fn get_language_dir(abi: &Abi, language_folder: &str) -> std::path::PathBuf {
    let bindings_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(BINDINGS_DIR);
    bindings_dir
        .join(language_folder)
        .join("generated")
        .join(&abi.name)
}

/// Fails if a file of the folder is not as generated, or, in a folder of a language's layer,
/// if it holds a file the generator wrote once and does not write any more.
fn check_folder(folder: &Path, files: &[GeneratedFile], is_all_generated: bool) {
    if env::var_os(UPDATE_VARIABLE).is_some() {
        write_files(folder, files).unwrap();
        if is_all_generated {
            remove_leftover_files(folder, files).unwrap();
        }
        return;
    }

    let mut stale = find_changed_files(folder, files);
    if is_all_generated {
        stale.extend(find_leftover_files(folder, files).unwrap());
    }
    assert!(
        stale.is_empty(),
        "{} is out of date in {}; run `{UPDATE_COMMAND}`",
        stale.join(", "),
        folder.display()
    );
}
