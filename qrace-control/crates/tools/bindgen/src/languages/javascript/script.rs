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

//! `index.js`, which loads the addon and gives its functions the shape JavaScript expects:
//! a class for each handle, the ABI's error thrown, a promise from a function that may take
//! long. And `index.d.ts`, which says the same to TypeScript.

use super::Context;
use super::types::{get_constant_name, get_function_name, get_script_name};
use super::types::{get_parameter_name, get_script_field, get_script_member_type};
use crate::abi::{Abi, Function, Parameter, Pass, Returns, Struct, ValueType, is_called_by_users};
use crate::languages::code::{Code, get_template_body};
use crate::languages::names::{get_variant_words, to_upper_snake_case};
use crate::languages::plan::{Plan, get_plan};

const SCRIPT_RUNTIME: &str = include_str!("runtime.js");
const SCRIPT_ERROR: &str = include_str!("error.js");
const INDENT: &str = "  ";

/// The text of `index.js`: what every layer has, then the constants, enums, classes and
/// functions of the ABI, and the list of all it exports.
pub fn write_script(context: &Context) -> String {
    let abi = context.abi;
    let mut code = Code::new(INDENT);
    let mut exports = vec!["version".to_owned(), format!("{}Handle", context.prefix)];
    write_runtime(&mut code, context);
    write_error(&mut code, context, &mut exports);
    write_constants(&mut code, abi, &mut exports);
    write_enums(&mut code, abi, &mut exports);
    write_handle_classes(&mut code, context, &mut exports);
    write_functions(&mut code, abi, &mut exports);
    write_exports(&mut code, &exports);
    code.finish()
}

/// What every layer has: the loading of the addon and the class of a handle.
fn write_runtime(code: &mut Code, context: &Context) {
    let abi = context.abi;
    let runtime = get_template_body(SCRIPT_RUNTIME)
        .replace("__ADDON_VARIABLE__", &context.addon_variable)
        .replace("__ADDON_FILE__", &format!("{}.node", abi.name))
        .replace("__NAME__", &abi.name)
        .replace("__PREFIX__", &context.prefix)
        .replace("__ERROR__", &context.error)
        .replace("__VERSION__", &abi.version);
    for line in runtime.lines() {
        code.line(line);
    }
}

/// The class of a failure: loaded from the wrapper, or else one of the layer's own.
fn write_error(code: &mut Code, context: &Context, exports: &mut Vec<String>) {
    code.line("");
    if let Some((module, class_name)) = &context.wrapper_error {
        code.line(&format!(
            "const {{ {class_name}: {} }} = require('{module}');",
            context.error
        ));
        return;
    }
    let class = get_template_body(SCRIPT_ERROR).replace("__ERROR__", &context.error);
    for line in class.lines() {
        code.line(line);
    }
    exports.push(context.error.clone());
}

fn write_constants(code: &mut Code, abi: &Abi, exports: &mut Vec<String>) {
    for constant in &abi.constants {
        let name = get_constant_name(abi, &constant.name);
        code.line("");
        code.line(&format!("const {name} = {};", constant.value));
        exports.push(name);
    }
}

/// An object for each enum, that has the number of each variant and cannot be changed.
fn write_enums(code: &mut Code, abi: &Abi, exports: &mut Vec<String>) {
    for item in &abi.enums {
        code.line("");
        code.open(&format!("const {} = Object.freeze({{", item.name));
        let names = get_variant_words(abi, item);
        for (variant, words) in item.variants.iter().zip(names) {
            let name = to_upper_snake_case(&words);
            code.line(&format!("{name}: {},", variant.value));
        }
        code.close("});");
        exports.push(item.name.clone());
    }
}

/// A class for each handle, so that one kind of handle is not taken for another. One whose
/// library says how many bytes it holds tells the collector of them when it is made.
fn write_handle_classes(code: &mut Code, context: &Context, exports: &mut Vec<String>) {
    for handle in &context.abi.handles {
        let extends = format!("class {} extends {}Handle", handle.name, context.prefix);
        code.line("");
        if handle.memory.is_some() {
            code.open(&format!("{extends} {{"));
            code.open("constructor(native) {");
            code.line("super(native);");
            code.line("native.tellMemory();");
            code.close("}");
            code.close("}");
        } else {
            code.line(&format!("{extends} {{}}"));
        }
        exports.push(handle.name.clone());
    }
}

fn write_functions(code: &mut Code, abi: &Abi, exports: &mut Vec<String>) {
    for function in &abi.functions {
        if is_called_by_users(abi, function) {
            code.line("");
            write_function(code, abi, function);
            exports.push(get_function_name(abi, &function.name));
        }
    }
}

fn write_exports(code: &mut Code, exports: &[String]) {
    code.line("");
    code.open("module.exports = {");
    for export in exports {
        code.line(&format!("{export},"));
    }
    code.close("};");
}

/// A function that passes what it is given to the addon, with each handle unwrapped, and
/// wraps the handle it gets back.
fn write_function(code: &mut Code, abi: &Abi, function: &Function) {
    let plan = get_plan(function);
    let name = get_function_name(abi, &function.name);
    let parameters: Vec<String> = (plan.inputs.iter())
        .map(|input| get_parameter_name(&input.name))
        .collect();
    let arguments: Vec<String> = (plan.inputs.iter())
        .map(|input| get_argument(input))
        .collect();
    let keyword = if function.is_long {
        "async function"
    } else {
        "function"
    };
    let wait = if function.is_long { "await " } else { "" };
    let call = format!(
        "{wait}addon.{}({})",
        get_script_name(&function.name),
        arguments.join(", ")
    );
    code.open(&format!("{keyword} {name}({}) {{", parameters.join(", ")));
    code.open("try {");
    let handles_among_results = get_handles_among_results(function, &plan);
    match get_handle_result(function, &plan) {
        Some(type_name) => code.line(&format!("return new {type_name}({call});")),
        None if handles_among_results.is_empty() => code.line(&format!("return {call};")),
        None => {
            code.line(&format!("const results = {call};"));
            for (field, type_name) in handles_among_results {
                code.line(&format!(
                    "results.{field} = new {type_name}(results.{field});"
                ));
            }
            code.line("return results;");
        }
    }
    code.close("} catch (error) {");
    code.line("  throw convert(error);");
    code.line("}");
    code.close("}");
}

/// What the addon is passed for a parameter: the value, or what is inside a handle.
fn get_argument(input: &Parameter) -> String {
    let name = get_parameter_name(&input.name);
    match &input.value {
        ValueType::Handle(type_name) => format!("unwrap({name}, {type_name}, '{name}')"),
        _ => name,
    }
}

/// The type of the handle a function returns, if it returns one.
fn get_handle_result<'a>(function: &'a Function, plan: &Plan<'a>) -> Option<&'a str> {
    let only = match (&function.returns, plan.results.as_slice()) {
        (Returns::Value(value), _) => value,
        (_, [only]) => &only.value,
        (_, _) => return None,
    };
    match only {
        ValueType::Handle(type_name) => Some(type_name),
        _ => None,
    }
}

/// The handles among the several results of a function: the field each is in, and its type.
fn get_handles_among_results<'a>(function: &Function, plan: &Plan<'a>) -> Vec<(String, &'a str)> {
    if matches!(function.returns, Returns::Value(_)) || plan.results.len() < 2 {
        return Vec::new();
    }
    (plan.results.iter())
        .filter_map(|result| match &result.value {
            ValueType::Handle(type_name) => {
                Some((get_script_name(&result.name), type_name.as_str()))
            }
            _ => None,
        })
        .collect()
}

/// The text of `index.d.ts`: the type of everything `index.js` exports, with its docs.
pub fn write_declarations(context: &Context) -> String {
    let abi = context.abi;
    let mut code = Code::new(INDENT);
    declare_constants(&mut code, abi);
    if context.wrapper_error.is_none() {
        declare_error(&mut code, context);
    }
    declare_handle_base(&mut code, &context.prefix);
    declare_enums(&mut code, abi);
    declare_handle_classes(&mut code, context);
    for item in &abi.structs {
        code.line("");
        write_interface(&mut code, item);
    }
    for function in &abi.functions {
        if is_called_by_users(abi, function) {
            code.line("");
            write_declaration(&mut code, abi, function);
        }
    }
    code.finish()
}

fn declare_constants(code: &mut Code, abi: &Abi) {
    code.line("/** The version of the library this was generated from. */");
    code.line("export declare const version: string;");
    for constant in &abi.constants {
        let name = get_constant_name(abi, &constant.name);
        code.line("");
        write_docs(code, &constant.docs);
        code.line(&format!("export declare const {name}: {};", constant.value));
    }
}

fn declare_error(code: &mut Code, context: &Context) {
    code.line("");
    code.line("/** A call the library refused or failed. */");
    code.open(&format!(
        "export declare class {} extends Error {{",
        context.error
    ));
    code.open("constructor(");
    code.line(&format!("kind: {},", context.abi.status));
    code.line("message: string,");
    code.line("line: number,");
    code.line("column: number,");
    code.line("detail: string | null,");
    code.close(");");
    code.line("/** What kind of failure it is. */");
    code.line(&format!("readonly kind: {};", context.abi.status));
    code.line(
        "/** The line of the program's text the failure is at, from 1, or 0 if it is at none. */",
    );
    code.line("readonly line: number;");
    code.line("/** The column of that line, from 1, or 0. */");
    code.line("readonly column: number;");
    code.line("/** What a program was refused for, as JSON text, or null. */");
    code.line("readonly detail: string | null;");
    code.close("}");
}

/// The class every handle's class extends.
fn declare_handle_base(code: &mut Code, prefix: &str) {
    code.line("");
    code.line("/**");
    code.line(
        " * Something the library keeps. It is freed when it is closed, or when nothing holds it",
    );
    code.line(" * any more; closing it twice is safe, and one that is closed cannot be passed on.");
    code.line(" */");
    code.open(&format!("export declare class {prefix}Handle {{"));
    code.line("protected constructor(native: never);");
    code.line("readonly isClosed: boolean;");
    code.line("/** Frees it now, or when the calls that are using it have returned. */");
    code.line("close(): void;");
    code.line("[Symbol.dispose](): void;");
    code.close("}");
}

/// For each enum, the object that has its values, and the type that is one of them.
fn declare_enums(code: &mut Code, abi: &Abi) {
    for item in &abi.enums {
        code.line("");
        write_docs(code, &item.docs);
        code.open(&format!("export declare const {}: {{", item.name));
        let names = get_variant_words(abi, item);
        for (variant, words) in item.variants.iter().zip(names) {
            write_docs(code, &variant.docs);
            let name = to_upper_snake_case(&words);
            code.line(&format!("readonly {name}: {};", variant.value));
        }
        code.close("};");
        code.line(&format!(
            "export type {0} = (typeof {0})[keyof typeof {0}];",
            item.name
        ));
    }
}

fn declare_handle_classes(code: &mut Code, context: &Context) {
    for handle in &context.abi.handles {
        code.line("");
        write_docs(code, &handle.docs);
        code.open(&format!(
            "export declare class {} extends {}Handle {{",
            handle.name, context.prefix
        ));
        // TypeScript tells classes apart by what is in them, so each is given something.
        code.line(&format!("private readonly type: '{}';", handle.name));
        code.close("}");
    }
}

/// An interface for a struct. A text, or a value that may be left out, is a field that may
/// be left out.
fn write_interface(code: &mut Code, item: &Struct) {
    write_docs(code, &item.docs);
    code.open(&format!("export interface {} {{", item.name));
    for field in &item.fields {
        if field.pass == Pass::Length {
            continue;
        }
        write_docs(code, &field.docs);
        let declared = get_script_field(&field.name, &field.value, &field.pass);
        code.line(&format!("{declared};"));
    }
    code.close("}");
}

fn write_declaration(code: &mut Code, abi: &Abi, function: &Function) {
    let plan = get_plan(function);
    let name = get_function_name(abi, &function.name);
    let parameters: Vec<String> = (plan.inputs.iter())
        .map(|input| {
            let script_type = get_script_member_type(&input.value, &input.pass);
            format!("{}: {script_type}", get_parameter_name(&input.name))
        })
        .collect();
    let returned = match (&function.returns, plan.results.as_slice()) {
        (Returns::Value(value), _) => get_script_member_type(value, &Pass::Out),
        (_, []) => "void".to_owned(),
        (_, [only]) => get_script_member_type(&only.value, &only.pass),
        (_, several) => {
            let fields: Vec<String> = (several.iter())
                .map(|result| get_script_field(&result.name, &result.value, &result.pass))
                .collect();
            format!("{{ {} }}", fields.join("; "))
        }
    };
    let returned = if function.is_long {
        format!("Promise<{returned}>")
    } else {
        returned
    };
    write_docs(code, &function.docs);
    code.line(&format!(
        "export declare function {name}({}): {returned};",
        parameters.join(", ")
    ));
}

/// Writes a doc comment, if there is anything to say.
fn write_docs(code: &mut Code, docs: &str) {
    if docs.is_empty() {
        return;
    }
    code.line("/**");
    for line in docs.lines() {
        let escaped = line.replace("*/", "*\\/");
        code.line(format!(" * {escaped}").trim_end());
    }
    code.line(" */");
}
