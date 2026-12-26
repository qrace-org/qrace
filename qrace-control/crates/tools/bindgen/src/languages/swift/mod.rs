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

//! The low layer for Swift: an enum that all of it is in, with a struct for each struct, a class for
//! each handle, and a function for each function, which throws the error of the ABI.
//!
//! It is compiled into the module of the wrapper over it, and nothing of it is `public`, so that a
//! user of the wrapper does not see it. A module takes no two files of one name, so each file is
//! named after the ABI.

mod functions;
mod structs;
mod types;

use super::code::{Code, get_file_header, get_template_body};
use super::names::{get_variant_words, split_words, to_pascal_case};
use crate::abi::{Abi, Enum};
use crate::error::Result;
use crate::files::GeneratedFile;
use types::{get_type_name, get_variant_name};

const RUNTIME: &str = include_str!("Runtime.swift");
const FAILURE: &str = include_str!("Failure.swift");
const INDENT: &str = "    ";

/// The files of the layer for Swift.
pub fn generate(abi: &Abi) -> Result<Vec<GeneratedFile>> {
    let mut files = vec![
        get_file(abi, "Runtime", fill_template(abi, RUNTIME)),
        get_file(abi, "Enums", write_enums(abi)),
        get_file(abi, "Handles", write_handles(abi)),
        get_file(abi, "Structs", structs::write_structs(abi)),
        get_file(abi, "Api", functions::write_functions(abi)),
    ];
    if abi.error_classes.swift.is_none() {
        files.push(get_file(abi, "Failure", fill_template(abi, FAILURE)));
    }
    Ok(files)
}

/// Starts a file: the module of the C header, and the enum that the layer is in.
pub fn start_file(abi: &Abi) -> Code {
    let mut code = Code::new(INDENT);
    code.line(&format!("import C{}", get_module_name(abi)));
    code.line("");
    code.open(&format!("extension {} {{", get_layer_name(abi)));
    code
}

/// Ends a file: closes the enum that the layer is in.
pub fn finish_file(mut code: Code) -> String {
    code.close("}");
    code.finish()
}

/// Writes a doc comment, if there is anything to say.
pub fn write_docs(code: &mut Code, docs: &str) {
    for line in docs.lines() {
        code.line(format!("/// {line}").trim_end());
    }
}

/// The type that makes what a failure is thrown as: the wrapper's, or the layer's own.
pub fn get_error_type(abi: &Abi) -> &str {
    abi.error_classes.swift.as_deref().unwrap_or("Failure")
}

/// A type of the C header, with its module: the layer may have one of the same name.
pub fn get_c_type(abi: &Abi, name: &str) -> String {
    format!("C{}.{name}", get_module_name(abi))
}

/// `RfqontrolTwin`, which the module of the C header has with a `C` before it.
fn get_module_name(abi: &Abi) -> String {
    to_pascal_case(&split_words(&abi.name))
}

/// `RfqontrolTwinLayer`.
fn get_layer_name(abi: &Abi) -> String {
    format!("{}Layer", get_module_name(abi))
}

fn get_file(abi: &Abi, name: &str, text: String) -> GeneratedFile {
    let header = get_file_header(&abi.header, &abi.name, "//");
    GeneratedFile {
        path: format!("{}{name}.swift", get_module_name(abi)),
        text: format!("{header}\n{text}"),
    }
}

fn fill_template(abi: &Abi, template: &str) -> String {
    get_template_body(template)
        .replace("__LAYER__", &get_layer_name(abi))
        .replace("__LIBRARY__", &abi.name)
        .replace("__ERROR__", get_error_type(abi))
}

fn write_enums(abi: &Abi) -> String {
    let mut code = start_file(abi);
    for item in &abi.enums {
        write_enum(&mut code, abi, item);
    }
    finish_file(code)
}

fn write_enum(code: &mut Code, abi: &Abi, item: &Enum) {
    let name = get_type_name(abi, &item.name);
    write_docs(code, &item.docs);
    code.open(&format!("enum {name}: Int {{"));
    for (variant, words) in item.variants.iter().zip(get_variant_words(abi, item)) {
        write_docs(code, &variant.docs);
        code.line(&format!(
            "case {} = {}",
            get_variant_name(&words),
            variant.value
        ));
    }
    code.line("");
    write_enum_conversion(code, abi, item, &name);
    code.close("}");
    code.line("");
}

/// Writes how an enum crosses. Swift has the status as a number, and any other enum of C as a
/// struct around one.
fn write_enum_conversion(code: &mut Code, abi: &Abi, item: &Enum, name: &str) {
    let is_status = item.name == abi.status;
    let (native, number) = if is_status {
        ("Int32".to_owned(), "native")
    } else {
        (get_c_type(abi, &item.name), "native.rawValue")
    };
    code.open(&format!(
        "static func read(_ native: {native}) -> {name} {{"
    ));
    code.open(&format!(
        "guard let value = {name}(rawValue: Int({number})) else {{"
    ));
    code.line(&format!(
        "fatalError(\"the library gave \\({number}), which is no {name}: it is of another version\")"
    ));
    code.close("}");
    code.line("return value");
    code.close("}");
    if !is_status {
        code.line("");
        code.open(&format!("var native: {native} {{"));
        code.line(&format!("{native}(rawValue: numericCast(rawValue))"));
        code.close("}");
    }
}

/// A class for each handle, which frees it with the function the ABI has for that.
fn write_handles(abi: &Abi) -> String {
    let mut code = start_file(abi);
    for handle in &abi.handles {
        write_docs(&mut code, &handle.docs);
        code.open(&format!(
            "final class {} {{",
            get_type_name(abi, &handle.name)
        ));
        code.line("let pointer: OpaquePointer?");
        code.line("");
        code.open("init(_ pointer: OpaquePointer?) {");
        code.line("self.pointer = pointer");
        code.close("}");
        code.line("");
        code.open("deinit {");
        code.line(&format!("{}(pointer)", handle.free));
        code.close("}");
        code.close("}");
        code.line("");
    }
    finish_file(code)
}

#[cfg(test)]
mod tests;
