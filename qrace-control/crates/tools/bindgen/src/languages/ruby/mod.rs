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

//! The low layer for Ruby: a module of functions over `fiddle`, which comes with Ruby, with a class for
//! each struct and each handle, and a hash of the symbols of each enum.
//!
//! Each file adds to the module, which is named after the ABI. The wrapper over it says where the shared
//! library is before it loads `api.rb`, which loads the others.

mod functions;
mod native;
mod structs;
mod types;

use super::code::{Code, get_file_header, get_template_body};
use super::names::{get_variant_words, split_words, to_pascal_case};
use crate::abi::{Abi, Enum, Handle};
use crate::error::Result;
use crate::files::GeneratedFile;
use types::{get_enum_name, get_native_name, get_type_name};

const RUNTIME: &str = include_str!("Runtime.rb");
const FAILURE: &str = include_str!("Failure.rb");
const INDENT: &str = "  ";

/// The files of the layer for Ruby.
pub fn generate(abi: &Abi) -> Result<Vec<GeneratedFile>> {
    let mut files = vec![
        get_file(abi, "runtime", fill_template(abi, RUNTIME)),
        get_file(abi, "native", native::write_native(abi)?),
        get_file(abi, "enums", write_enums(abi)),
        get_file(abi, "handles", write_handles(abi)),
        get_file(abi, "structs", structs::write_structs(abi)?),
        get_file(abi, "api", functions::write_functions(abi)?),
    ];
    if abi.error_classes.ruby.is_none() {
        files.push(get_file(abi, "failure", fill_template(abi, FAILURE)));
    }
    Ok(files)
}

/// Starts a file: the module that the layer is in.
pub fn open_module(code: &mut Code, abi: &Abi) {
    code.open(&format!("module {}", get_layer_name(abi)));
}

/// Ends the module, and gives the text of the file.
pub fn finish_module(mut code: Code) -> String {
    code.close("end");
    // Every class and function is followed by an empty line, and the last one by none.
    code.finish().replace("\n\nend\n", "\nend\n")
}

/// Writes the comment above a class or a function, if there is anything to say.
pub fn write_docs(code: &mut Code, docs: &str) {
    for line in docs.lines() {
        code.line(format!("# {line}").trim_end());
    }
}

/// The class that a failure is raised as: the wrapper's, or the layer's own.
pub fn get_error_class(abi: &Abi) -> &str {
    abi.error_classes.ruby.as_deref().unwrap_or("Failure")
}

/// `RfqontrolTwinLayer`.
fn get_layer_name(abi: &Abi) -> String {
    format!("{}Layer", to_pascal_case(&split_words(&abi.name)))
}

fn get_file(abi: &Abi, name: &str, text: String) -> GeneratedFile {
    let header = get_file_header(&abi.header, &abi.name, "#");
    GeneratedFile {
        path: format!("{name}.rb"),
        text: format!("{header}\n{text}"),
    }
}

fn fill_template(abi: &Abi, template: &str) -> String {
    get_template_body(template).replace("__LAYER__", &get_layer_name(abi))
}

fn write_enums(abi: &Abi) -> String {
    let mut code = Code::new(INDENT);
    open_module(&mut code, abi);
    for item in &abi.enums {
        write_enum(&mut code, abi, item);
    }
    finish_module(code)
}

/// Writes the symbols of an enum, each with the number C has for it.
fn write_enum(code: &mut Code, abi: &Abi, item: &Enum) {
    write_docs(code, &item.docs);
    code.open(&format!("{} = {{", get_enum_name(abi, &item.name)));
    for (variant, words) in item.variants.iter().zip(get_variant_words(abi, item)) {
        write_docs(code, &variant.docs);
        code.line(&format!("{}: {},", words.join("_"), variant.value));
    }
    code.close("}.freeze");
    code.line("");
}

/// A class for each handle, which frees it with the function the ABI has for that.
fn write_handles(abi: &Abi) -> String {
    let mut code = Code::new(INDENT);
    code.line("require_relative 'native'");
    code.line("require_relative 'runtime'");
    code.line("");
    open_module(&mut code, abi);
    for handle in &abi.handles {
        write_handle(&mut code, abi, handle);
    }
    finish_module(code)
}

fn write_handle(code: &mut Code, abi: &Abi, handle: &Handle) {
    write_docs(code, &handle.docs);
    let name = get_type_name(abi, &handle.name);
    code.open(&format!("class {name} < NativeHandle"));
    code.line(&format!("FREE = {}", get_native_name(abi, &handle.free)));
    code.line("# Whether several threads may read one at the same time.");
    code.line(&format!("IS_SHARED = {}", handle.is_shared));
    code.close("end");
    code.line("");
}

#[cfg(test)]
mod tests;
