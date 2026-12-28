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

//! The low layer for R: a file of C that R calls, and a file of R with a function for each function of
//! the ABI, which stops with a condition if the call failed.
//!
//! R has a struct as a named list, an enum as a string and any number as a double. A package has one
//! namespace, so each name is the one that C has, with the prefix of the ABI.

mod conversions;
mod functions;
mod script;
mod types;

use super::code::{get_file_header, get_template_body};
use crate::abi::Abi;
use crate::error::Result;
use crate::files::GeneratedFile;

const RUNTIME: &str = include_str!("Runtime.c");

/// The files of the layer for R.
pub fn generate(abi: &Abi) -> Result<Vec<GeneratedFile>> {
    let conversions = conversions::write_conversions(abi)?;
    let functions = functions::write_functions(abi);
    let runtime = get_template_body(RUNTIME).replace("__HEADER__", &abi.name);
    Ok(vec![
        get_file(
            abi,
            "c",
            "//",
            &format!("{runtime}\n{conversions}{functions}"),
        ),
        get_file(abi, "R", "#", &script::write_script(abi)),
    ])
}

/// A file of the layer. R keeps all files of one kind in one folder, so each is named after the ABI.
fn get_file(abi: &Abi, extension: &str, comment_mark: &str, text: &str) -> GeneratedFile {
    let header = get_file_header(&abi.header, &abi.name, comment_mark);
    GeneratedFile {
        path: format!("{}_layer.{extension}", abi.name),
        text: format!("{header}\n{text}"),
    }
}

#[cfg(test)]
mod tests;
