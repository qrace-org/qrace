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
//! The low layer for Python: a package of functions over `ctypes`, which comes with Python, with a class
//! for each struct, each enum and each handle.
//!
//! The package stands in that of the wrapper over it, whose module `_library` finds the shared library.

mod functions;
mod native;
mod structs;
mod types;

use super::code::{Code, get_file_header, get_template_body};
use super::names::{get_variant_words, to_upper_snake_case};
use crate::abi::{Abi, Enum, Handle};
use crate::error::Result;
use crate::files::GeneratedFile;
use types::get_type_name;

const RUNTIME: &str = include_str!("Runtime.py");
const FAILURE: &str = include_str!("Failure.py");
const INDENT: &str = "    ";

/// The files of the layer for Python.
pub fn generate(abi: &Abi) -> Result<Vec<GeneratedFile>> {
    let mut files = vec![
        get_file(abi, "__init__", write_package(abi)),
        get_file(abi, "runtime", get_template_body(RUNTIME).to_owned()),
        get_file(abi, "native", native::write_native(abi)?),
        get_file(abi, "enums", write_enums(abi)),
        get_file(abi, "handles", write_handles(abi)),
        get_file(abi, "structs", structs::write_structs(abi)),
        get_file(abi, "api", functions::write_functions(abi)?),
    ];
    if abi.error_classes.python.is_none() {
        let failure = get_template_body(FAILURE);
        let status = get_type_name(abi, &abi.status);
        files.push(get_file(
            abi,
            "failure",
            failure.replace("__STATUS__", &status),
        ));
    }
    Ok(files)
}

/// Writes the docstring of a module, a class or a function, if there is anything to say.
fn write_docstring(code: &mut Code, docs: &str) {
    let text = docs.replace('\\', "\\\\").replace('"', "\\\"");
    let lines: Vec<&str> = text.lines().collect();
    match lines.as_slice() {
        [] => {}
        [only] => code.line(&format!("\"\"\"{only}\"\"\"")),
        [first, rest @ ..] => {
            code.line(&format!("\"\"\"{first}"));
            for line in rest {
                code.line(line);
            }
            code.line("\"\"\"");
        }
    }
}

/// Writes the comment above a field or a constant, if there is anything to say.
fn write_comment(code: &mut Code, docs: &str) {
    for line in docs.lines() {
        code.line(format!("# {line}").trim_end());
    }
}

fn get_file(abi: &Abi, name: &str, text: String) -> GeneratedFile {
    let header = get_file_header(&abi.header, &abi.name, "#");
    GeneratedFile {
        path: format!("{name}.py"),
        text: format!("{header}\n{}\n", text.trim_end()),
    }
}

fn write_package(abi: &Abi) -> String {
    let mut code = Code::new(INDENT);
    let docs = format!("The C ABI of {} in Python, as it is: see `api`.", abi.name);
    write_docstring(&mut code, &docs);
    code.finish()
}

fn write_enums(abi: &Abi) -> String {
    let mut code = Code::new(INDENT);
    write_docstring(&mut code, "The enums of the C ABI.");
    code.line("");
    code.line("import enum");
    for item in &abi.enums {
        write_enum(&mut code, abi, item);
    }
    code.finish()
}

/// Writes the class of an enum, whose values are the numbers C has for them.
fn write_enum(code: &mut Code, abi: &Abi, item: &Enum) {
    open_class(
        code,
        &format!("class {}(enum.Enum):", get_type_name(abi, &item.name)),
        &item.docs,
    );
    for (variant, words) in item.variants.iter().zip(get_variant_words(abi, item)) {
        write_comment(code, &variant.docs);
        code.line(&format!(
            "{} = {}",
            to_upper_snake_case(&words),
            variant.value
        ));
    }
    code.close_block();
}

/// A class for each handle, which frees it with the function the ABI has for that.
fn write_handles(abi: &Abi) -> String {
    let mut code = Code::new(INDENT);
    write_docstring(&mut code, "The handles of the C ABI.");
    code.line("");
    code.line("from . import native");
    code.line("from .runtime import NativeHandle");
    for handle in &abi.handles {
        write_handle(&mut code, abi, handle);
    }
    code.finish()
}

fn write_handle(code: &mut Code, abi: &Abi, handle: &Handle) {
    let name = get_type_name(abi, &handle.name);
    open_class(code, &format!("class {name}(NativeHandle):"), &handle.docs);
    code.line(&format!("FREE = native.{}", handle.free));
    let is_shared = if handle.is_shared { "True" } else { "False" };
    code.line(&format!("IS_SHARED = {is_shared}"));
    code.close_block();
}

/// Starts a class, two empty lines below what is above it. `close_block` ends it.
fn open_class(code: &mut Code, line: &str, docs: &str) {
    open_function(code, line, docs);
    if !docs.is_empty() {
        code.line("");
    }
}

/// Starts a function, two empty lines below what is above it. `close_block` ends it.
fn open_function(code: &mut Code, line: &str, docs: &str) {
    code.line("");
    code.line("");
    code.open(line);
    write_docstring(code, docs);
}

#[cfg(test)]
mod tests;
