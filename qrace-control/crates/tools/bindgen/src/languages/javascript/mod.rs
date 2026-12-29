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

//! The low layer for JavaScript and TypeScript, on Node and whatever else loads a Node-API
//! addon: an addon in Rust that links the library, and over it `index.js` with a class for
//! each handle and the ABI's error, and `index.d.ts`.

mod addon;
mod script;
mod types;

use super::code::get_file_header;
use super::names::split_words;
use super::names::{check_own_names, get_prefix_words, to_pascal_case, to_upper_snake_case};
use crate::abi::Abi;
use crate::error::Result;
use crate::files::GeneratedFile;

const BUILD_SCRIPT: &str = "\
//! Links the addon as Node loads one.

fn main() {
    napi_build::setup();
}
";

/// The module of the addon is not laid out by rustfmt, which would change what the
/// generator wrote, so that a check of it would fail.
const LIBRARY_ROOT: &str = "\
//! The functions of the library for JavaScript, as a Node-API addon.

#[rustfmt::skip]
mod generated;
";

/// What `index.js` calls the class of the wrapper that a failure is thrown as.
const WRAPPER_ERROR: &str = "WrapperError";

/// The names the files of the layer share, with the ABI they are written from: `'a` is how
/// long the ABI is there, which is longer than this.
pub struct Context<'a> {
    pub abi: &'a Abi,
    /// What the layer's own types start with: `QraceControl`.
    pub prefix: String,
    /// The environment variable that names the addon's file: `QRACE_CONTROL_ADDON`.
    pub addon_variable: String,
    /// What `index.js` calls the class a failure is thrown as: `QraceControlError`, the layer's own, or
    /// `WrapperError` whatever the wrapper calls its class, so that it hides no other name.
    pub error: String,
    /// The module and the name of the wrapper's own class for failures, if it has one.
    pub wrapper_error: Option<(&'a str, &'a str)>,
}

/// The files of the layer for JavaScript and TypeScript: the crate of the addon, `index.js`
/// and `index.d.ts`.
pub fn generate(abi: &Abi) -> Result<Vec<GeneratedFile>> {
    let prefix = to_pascal_case(&get_prefix_words(abi));
    let words = split_words(&abi.name);
    let wrapper_error = split_error_class(abi);
    let error = match wrapper_error {
        Some(_) => WRAPPER_ERROR.to_owned(),
        None => format!("{prefix}Error"),
    };
    let context = Context {
        abi,
        prefix: prefix.clone(),
        addon_variable: format!("{}_ADDON", to_upper_snake_case(&words)),
        error,
        wrapper_error,
    };
    let own_names = [
        context.error.clone(),
        format!("{prefix}Handle"),
        "NativeHandle".to_owned(),
        "Handle".to_owned(),
    ];
    check_own_names(abi, &own_names)?;

    let rust_header = get_file_header(&abi.header, &abi.name, "//");
    let toml_header = get_file_header(&abi.header, &abi.name, "#");
    let generated = addon::write_addon(&context)?;
    Ok(vec![
        get_file("addon/Cargo.toml", &toml_header, write_manifest(&context)),
        get_file("addon/build.rs", &rust_header, BUILD_SCRIPT.to_owned()),
        get_file("addon/src/lib.rs", &rust_header, LIBRARY_ROOT.to_owned()),
        get_file("addon/src/generated.rs", &rust_header, generated),
        get_file("index.js", &rust_header, script::write_script(&context)),
        get_file(
            "index.d.ts",
            &rust_header,
            script::write_declarations(&context),
        ),
    ])
}

/// The module and the name of the wrapper's own class for failures, if it has one.
fn split_error_class(abi: &Abi) -> Option<(&str, &str)> {
    abi.error_classes.javascript.as_deref()?.split_once('#')
}

fn get_file(path: &str, header: &str, text: String) -> GeneratedFile {
    GeneratedFile {
        path: path.to_owned(),
        text: format!("{header}\n{text}"),
    }
}

/// The manifest of the addon's crate, a member of the workspace the library is in. The
/// versions of what it depends on are the workspace's to state.
fn write_manifest(context: &Context) -> String {
    let abi = context.abi;
    let package = format!("{}-node", split_words(&abi.name).join("-"));
    format!(
        "[package]
name = \"{package}\"
description = \"The functions of {name} for JavaScript, as a Node-API addon\"
version.workspace = true
edition.workspace = true
license.workspace = true
publish = false

[lib]
crate-type = [\"cdylib\"]
test = false
doctest = false

[dependencies]
napi.workspace = true
napi-derive.workspace = true
serde_json.workspace = true
{library_package}.workspace = true

[build-dependencies]
napi-build.workspace = true

# Pointers cross to the library here, so unsafe code is allowed, and each use says why it is
# sound.
[lints.clippy]
all = {{ level = \"warn\", priority = -1 }}
undocumented_unsafe_blocks = \"deny\"
",
        name = abi.name,
        library_package = abi.package,
    )
}

#[cfg(test)]
mod tests;
