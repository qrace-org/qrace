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

//! The low layer for Dart: a file of functions over `dart:ffi`, with a class for each struct and each
//! handle beside it. A function that may take long gives a `Future`, and runs in an isolate of its own.
//!
//! It is under `lib/src` of the package of the wrapper over it, which is what a user of the package is
//! not to import.

mod functions;
mod native;
mod structs;
mod types;

use super::code::{Code, get_file_header, get_template_body};
use super::names::{get_prefix_words, get_variant_words, to_pascal_case};
use crate::abi::{Abi, Enum, Handle};
use crate::error::Result;
use crate::files::GeneratedFile;
use types::{get_function_name, get_type_name, get_variant_name};

const RUNTIME: &str = include_str!("Runtime.dart");
const FAILURE: &str = include_str!("Failure.dart");
const INDENT: &str = "  ";

/// The files of the layer for Dart.
pub fn generate(abi: &Abi) -> Result<Vec<GeneratedFile>> {
    let mut files = vec![
        get_file(abi, "runtime", fill_template(abi, RUNTIME)),
        get_file(abi, "native", native::write_native(abi)),
        get_file(abi, "enums", write_enums(abi)),
        get_file(abi, "handles", write_handles(abi)),
        get_file(abi, "structs", structs::write_structs(abi)),
        get_file(abi, "api", functions::write_functions(abi)?),
    ];
    if abi.error_classes.dart.is_none() {
        files.push(get_file(abi, "failure", fill_template(abi, FAILURE)));
    }
    Ok(files)
}

/// Writes a doc comment, if there is anything to say.
pub fn write_docs(code: &mut Code, docs: &str) {
    for line in docs.lines() {
        code.line(format!("/// {line}").trim_end());
    }
}

/// The file that has what a failure is thrown as, and its name there: the wrapper's, or the layer's own.
pub fn get_error_class(abi: &Abi) -> (String, String) {
    let stated = abi.error_classes.dart.as_ref();
    match stated.and_then(|class| class.split_once('#')) {
        Some((file, name)) => (file.to_owned(), name.to_owned()),
        None => {
            let prefix = to_pascal_case(&get_prefix_words(abi));
            ("failure.dart".to_owned(), format!("{prefix}Exception"))
        }
    }
}

fn get_file(abi: &Abi, name: &str, text: String) -> GeneratedFile {
    let header = get_file_header(&abi.header, &abi.name, "//");
    GeneratedFile {
        path: format!("{name}.dart"),
        text: format!("{header}\n{text}"),
    }
}

fn fill_template(abi: &Abi, template: &str) -> String {
    get_template_body(template)
        .replace("__LIBRARY_FILE__", &abi.library)
        .replace("__ERROR__", &get_error_class(abi).1)
}

fn write_enums(abi: &Abi) -> String {
    let mut code = Code::new(INDENT);
    for item in &abi.enums {
        write_enum(&mut code, abi, item);
    }
    code.finish()
}

fn write_enum(code: &mut Code, abi: &Abi, item: &Enum) {
    let name = get_type_name(abi, &item.name);
    write_docs(code, &item.docs);
    code.open(&format!("enum {name} {{"));
    let last = item.variants.len().saturating_sub(1);
    let variants = item.variants.iter().zip(get_variant_words(abi, item));
    for (index, (variant, words)) in variants.enumerate() {
        write_docs(code, &variant.docs);
        let end = if index == last { ";" } else { "," };
        let variant_name = get_variant_name(&words);
        code.line(&format!("{variant_name}({}){end}", variant.value));
    }
    code.line("");
    code.line(&format!("const {name}(this.value);"));
    code.line("");
    code.line("final int value;");
    code.line("");
    code.open(&format!("static {name} read(int value) {{"));
    code.line("return values.firstWhere(");
    code.open_block();
    code.line("(item) => item.value == value,");
    code.line(&format!(
        "orElse: () => throw StateError('the library gave $value, which is no {name}: it is of another version'),"
    ));
    code.close(");");
    code.close("}");
    code.close("}");
    code.line("");
}

/// A class for each handle, which frees it with the function the ABI has for that.
fn write_handles(abi: &Abi) -> String {
    let mut code = Code::new(INDENT);
    code.line("import 'dart:ffi';");
    code.line("");
    code.line("import 'native.dart' as native;");
    code.line("import 'runtime.dart';");
    code.line("");
    for handle in &abi.handles {
        write_handle(&mut code, abi, handle);
    }
    code.finish()
}

fn write_handle(code: &mut Code, abi: &Abi, handle: &Handle) {
    let name = get_type_name(abi, &handle.name);
    let free = get_function_name(abi, &handle.free);
    write_docs(code, &handle.docs);
    code.open(&format!("final class {name} extends NativeHandle {{"));
    code.line(&format!(
        "{name}(int address) : super(address, _finalizer, native.{free}, isShared: {});",
        handle.is_shared
    ));
    code.line("");
    code.line(&format!(
        "static final _finalizer = NativeFinalizer(library.lookup('{}'));",
        handle.free
    ));
    code.close("}");
    code.line("");
}

#[cfg(test)]
mod tests;
