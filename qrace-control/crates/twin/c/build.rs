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

//! Names the shared library by its file alone, so that a program that links it finds it on the
//! run path it sets rather than where it was built. A package that gives the file another name says
//! which in `QRACE_LIBRARY_NAME`.

use std::env;

fn main() {
    println!("cargo:rerun-if-env-changed=QRACE_LIBRARY_NAME");
    let given = env::var("QRACE_LIBRARY_NAME");
    match env::var("CARGO_CFG_TARGET_OS").as_deref() {
        Ok("macos") => {
            let name = given.unwrap_or("libqrace_twin_ffi.dylib".into());
            println!("cargo:rustc-cdylib-link-arg=-Wl,-install_name,@rpath/{name}");
        }
        Ok("linux") => {
            let name = given.unwrap_or("libqrace_twin_ffi.so".into());
            println!("cargo:rustc-cdylib-link-arg=-Wl,-soname,{name}");
        }
        _ => {}
    }
}
