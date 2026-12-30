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

//! Drawings kept as files in `tests/diagram/snapshots`, which a browser shows.

use std::path::PathBuf;
use std::{env, fs};

/// Set to write the snapshots anew rather than compare with them. Look at what is written
/// before it is committed.
const UPDATE_VARIABLE: &str = "UPDATE_SNAPSHOTS";

/// Fails unless a drawing is the text of the snapshot of a name: `bell.svg`.
pub fn assert_matches_snapshot(name: &str, drawing: &str) {
    let path = get_path(name);
    if env::var_os(UPDATE_VARIABLE).is_some() {
        fs::write(&path, drawing).expect("a snapshot that is written");
        return;
    }
    let expected = fs::read_to_string(&path).unwrap_or_default();
    assert_eq!(
        drawing, expected,
        "{name} is not drawn as its snapshot is. If the drawing is right, run the tests with \
         {UPDATE_VARIABLE}=1 and look at the file."
    );
}

fn get_path(name: &str) -> PathBuf {
    let crate_folder = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    crate_folder.join("tests/diagram/snapshots").join(name)
}
