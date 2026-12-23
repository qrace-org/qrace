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

//! Keeps `include/rfqontrol_twin.h` in step with the Rust source.

use std::env;
use std::fs;
use std::path::Path;

/// Set to any value to rewrite the header instead of checking it.
const UPDATE_VARIABLE: &str = "RFQONTROL_UPDATE_HEADER";
const HEADER_PATH: &str = "include/rfqontrol_twin.h";

#[test]
fn the_header_matches_the_source() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let config = cbindgen::Config::from_file(crate_dir.join("cbindgen.toml")).unwrap();
    let mut generated = Vec::new();
    cbindgen::Builder::new()
        .with_crate(crate_dir)
        .with_config(config)
        .generate()
        .expect("the source should be valid input for cbindgen")
        .write(&mut generated);
    let generated = String::from_utf8(generated).unwrap();
    let header_path = crate_dir.join(HEADER_PATH);

    if env::var_os(UPDATE_VARIABLE).is_some() {
        fs::write(&header_path, &generated).unwrap();
        return;
    }

    let header = fs::read_to_string(&header_path).unwrap_or_default();
    assert!(
        header == generated,
        "{HEADER_PATH} is out of date; run `{UPDATE_VARIABLE}=1 cargo test -p rfqontrol-twin-ffi --test header`"
    );
}

/// `RfqFormat` is written by hand in the headers of both libraries, so that a program can include
/// both: each must have it as the other does, and as the Rust source does.
#[test]
fn the_format_is_defined_alike_in_both_headers_and_the_source() {
    use rfqontrol_twin_ffi::RfqFormat;

    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let get_block = |path: &Path| {
        let header = fs::read_to_string(path).unwrap();
        let start = header.find("#ifndef RFQ_FORMAT_DEFINED").unwrap();
        let end = start + header[start..].find("#endif").unwrap();
        header[start..end].to_owned()
    };
    let block = get_block(&crate_dir.join(HEADER_PATH));
    assert_eq!(
        block,
        get_block(&crate_dir.join("../../interface/c/include/rfqontrol.h"))
    );
    for (name, value) in [
        ("RFQ_FORMAT_JSON", RfqFormat::RFQ_FORMAT_JSON),
        ("RFQ_FORMAT_YAML", RfqFormat::RFQ_FORMAT_YAML),
        ("RFQ_FORMAT_TOML", RfqFormat::RFQ_FORMAT_TOML),
    ] {
        let line = format!("{name} = {},", value as i32);
        assert!(block.contains(&line), "{block} lacks {line}");
    }
}
