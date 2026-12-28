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

//! The example C program, built with `cc` and run.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::utils::{CLUSTER, get_chip_folder, start_twin};

#[test]
fn a_c_program_tunes_a_qubit_on_the_twin() {
    let (_twin, address) = start_twin();
    let scratch = tempfile::tempdir().unwrap();
    let library = get_library();
    let libraries = library.parent().unwrap();
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let program = scratch.path().join("tune");

    let compiled = Command::new("cc")
        .arg(crate_dir.join("examples/tune.c"))
        .arg("-I")
        .arg(crate_dir.join("include"))
        .arg("-L")
        .arg(libraries)
        .arg("-lrfqontrol_tuner_ffi")
        .arg(format!("-Wl,-rpath,{}", libraries.display()))
        .arg("-o")
        .arg(&program)
        .output()
        .unwrap();
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let ran = Command::new(&program)
        .arg(get_chip_folder())
        .arg("q06")
        .arg(format!("{CLUSTER}={address}"))
        .arg("rabi_oscillations")
        .output()
        .unwrap();

    let stdout = String::from_utf8_lossy(&ran.stdout);
    assert!(
        ran.status.success(),
        "{stdout}{}",
        String::from_utf8_lossy(&ran.stderr)
    );
    assert!(stdout.contains("events 6"), "{stdout}");
    assert!(
        stdout.contains("rabi_oscillations q06 amp180 = "),
        "{stdout}"
    );
    assert!(
        stdout.contains("\"rabi_oscillations\":\"calibrated\""),
        "{stdout}"
    );
    assert!(stdout.contains("defcal x $0"), "{stdout}");
}

/// The shared library cargo built for this test: the newest of those it put in a folder the test's
/// executable is in, or in that folder's `build/rfqontrol-tuner-ffi/*/out`, where cargo builds a
/// package's libraries without copying them out.
fn get_library() -> PathBuf {
    let name = format!(
        "{}rfqontrol_tuner_ffi{}",
        std::env::consts::DLL_PREFIX,
        std::env::consts::DLL_SUFFIX
    );
    let executable = std::env::current_exe().unwrap();
    let mut candidates = Vec::new();
    for folder in executable.ancestors().skip(1) {
        candidates.push(folder.join(&name));
        if let Ok(builds) = fs::read_dir(folder.join("build/rfqontrol-tuner-ffi")) {
            candidates.extend(
                builds
                    .flatten()
                    .map(|build| build.path().join("out").join(&name)),
            );
        }
    }
    let mut newest = None;
    for path in candidates {
        let Ok(metadata) = fs::metadata(&path) else {
            continue;
        };
        let Ok(modified) = metadata.modified() else {
            continue;
        };
        newest = newest.max(Some((modified, path)));
    }
    let (_, path) = newest.expect("cargo builds the shared library for the tests");
    path
}
