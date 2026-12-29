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

//! The low layer for C++17, all of it headers: a struct for each struct, a `std::unique_ptr` for
//! each handle, and a function for each function, which throws the error of the ABI.

mod functions;
mod structs;
mod types;

use super::code::{Code, get_file_header, get_template_body};
use super::names::get_variant_words;
use crate::abi::{Abi, Enum};
use crate::error::Result;
use crate::files::GeneratedFile;
use types::{get_type_name, get_variant_name};

const RUNTIME: &str = include_str!("Runtime.hpp");
const ERROR: &str = include_str!("Error.hpp");
const INDENT: &str = "    ";

/// The files of the layer for C++. `api.hpp` includes the others.
pub fn generate(abi: &Abi) -> Result<Vec<GeneratedFile>> {
    let mut files = vec![
        get_file(abi, "runtime.hpp", fill_template(abi, RUNTIME)),
        get_file(abi, "enums.hpp", write_enums(abi)),
        get_file(abi, "handles.hpp", write_handles(abi)),
        get_file(abi, "structs.hpp", structs::write_structs(abi)?),
        get_file(abi, "api.hpp", functions::write_functions(abi)?),
    ];
    if abi.error_classes.cpp.is_none() {
        files.push(get_file(abi, "error.hpp", fill_template(abi, ERROR)));
    }
    Ok(files)
}

/// Starts a header: what it includes, with an empty line for each empty one, and the namespace
/// of the layer.
pub fn start_file(abi: &Abi, includes: &[&str]) -> Code {
    let mut code = Code::new(INDENT);
    code.line("#pragma once");
    code.line("");
    for include in includes {
        match *include {
            "" => code.line(""),
            header => code.line(&format!("#include {header}")),
        }
    }
    code.line("");
    code.line(&format!("namespace {} {{", get_namespace(abi)));
    code.line("");
    code
}

/// Ends a header: closes the namespace of the layer.
pub fn finish_file(abi: &Abi, mut code: Code) -> String {
    code.line(&format!("}}  // namespace {}", get_namespace(abi)));
    code.finish()
}

/// The header of the C ABI, as its library installs it.
pub fn get_c_header(abi: &Abi) -> String {
    format!("<{}.h>", abi.name)
}

/// Writes a doc comment, if there is anything to say.
pub fn write_docs(code: &mut Code, docs: &str) {
    for line in docs.lines() {
        code.line(format!("/// {line}").trim_end());
    }
}

/// `qrace_control::generated`.
fn get_namespace(abi: &Abi) -> String {
    format!("{}::generated", abi.name)
}

fn get_file(abi: &Abi, name: &str, text: String) -> GeneratedFile {
    let header = get_file_header(&abi.header, &abi.name, "//");
    GeneratedFile {
        path: name.to_owned(),
        text: format!("{header}\n{text}"),
    }
}

fn fill_template(abi: &Abi, template: &str) -> String {
    get_template_body(template).replace("__NAMESPACE__", &get_namespace(abi))
}

fn write_enums(abi: &Abi) -> String {
    let c_header = get_c_header(abi);
    let includes = ["<stdexcept>", "", &c_header, "", "\"runtime.hpp\""];
    let mut code = start_file(abi, &includes);
    for item in &abi.enums {
        let names: Vec<String> = (get_variant_words(abi, item).iter())
            .map(|words| get_variant_name(words))
            .collect();
        write_enum(&mut code, abi, item, &names);
        write_enum_conversion(&mut code, abi, item, &names);
    }
    finish_file(abi, code)
}

fn write_enum(code: &mut Code, abi: &Abi, item: &Enum, names: &[String]) {
    write_docs(code, &item.docs);
    code.open(&format!("enum class {} {{", get_type_name(abi, &item.name)));
    for (variant, name) in item.variants.iter().zip(names) {
        write_docs(code, &variant.docs);
        code.line(&format!("{name} = {},", variant.value));
    }
    code.close("};");
    code.line("");
}

/// Writes how an enum crosses. A cast makes an enum of any number, and the library must be given
/// one it has, so each is looked for by name.
fn write_enum_conversion(code: &mut Code, abi: &Abi, item: &Enum, names: &[String]) {
    let name = get_type_name(abi, &item.name);
    let native = format!("::{}", item.name);
    code.line("template <>");
    code.open(&format!("struct Convert<{name}> {{"));
    code.line(&format!("using Native = {native};"));
    code.line("");
    code.open(&format!(
        "static {native} to_native({name} value, Arena&) {{"
    ));
    code.line("switch (value) {");
    for (variant, variant_name) in item.variants.iter().zip(names) {
        code.line(&format!("case {name}::{variant_name}:"));
        code.line(&format!("    return ::{};", variant.name));
    }
    code.line("}");
    code.line(&format!(
        "throw std::invalid_argument(\"no value of {name} is \" + std::to_string(static_cast<int>(value)));"
    ));
    code.close("}");
    code.line("");
    code.open(&format!("static {name} from_native({native} native) {{"));
    code.line(&format!("return static_cast<{name}>(native);"));
    code.close("}");
    code.close("};");
    code.line("");
}

/// A pointer for each handle, which frees it with the function the ABI has for that.
fn write_handles(abi: &Abi) -> String {
    let mut code = start_file(abi, &["<memory>", "", &get_c_header(abi)]);
    for handle in &abi.handles {
        let name = get_type_name(abi, &handle.name);
        let native = format!("::{}", handle.name);
        code.open(&format!("struct Free{name} {{"));
        code.open(&format!("void operator()({native}* pointer) const {{"));
        code.line(&format!("::{}(pointer);", handle.free));
        code.close("}");
        code.close("};");
        code.line("");
        write_docs(&mut code, &handle.docs);
        code.line(&format!(
            "using {name} = std::unique_ptr<{native}, Free{name}>;"
        ));
        code.line("");
    }
    finish_file(abi, code)
}

#[cfg(test)]
mod tests;
