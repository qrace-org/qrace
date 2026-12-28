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

//! The file of the functions: one for each function of the ABI, which users of the layer call, over
//! one that calls C, throws if the call failed, and returns what the function gives. The second takes
//! and gives nothing but what can be sent to another isolate, where a long call runs.

use super::types::{get_c_type, get_constant_name, get_copy, get_from_native, get_function_name};
use super::types::{get_local_name, get_member_type, get_native_local_name, get_read_all};
use super::types::{get_to_native, get_type, get_type_name};
use super::{INDENT, get_error_class, write_docs};
use crate::abi::{Abi, Function, Parameter, Pass, Returns, ValueType, is_called_by_users};
use crate::error::{Error, Result};
use crate::languages::code::Code;
use crate::languages::plan::{Plan, get_arrays_counted_by, get_handles_taken, get_plan};

/// The file of the functions of the ABI.
pub fn write_functions(abi: &Abi) -> Result<String> {
    let mut code = Code::new(INDENT);
    write_imports(&mut code, abi);
    write_constants(&mut code, abi);
    write_check(&mut code, abi);
    write_take_text(&mut code, abi);
    for function in &abi.functions {
        if is_called_by_users(abi, function) {
            let plan = get_plan(function);
            check_handle_is_the_only_result(function, &plan)?;
            write_function(&mut code, abi, function, &plan);
            write_call_of_c(&mut code, abi, function, &plan);
        }
    }
    Ok(code.finish())
}

fn write_imports(code: &mut Code, abi: &Abi) {
    let (file, error) = get_error_class(abi);
    code.line("import 'dart:ffi';");
    code.line("");
    code.line(&format!("import '{file}' show {error};"));
    for file in ["enums", "handles", "structs"] {
        code.line(&format!("import '{file}.dart';"));
    }
    code.line("import 'native.dart' as native;");
    code.line("import 'runtime.dart';");
    code.line("");
    for file in ["enums", "handles", "structs"] {
        code.line(&format!("export '{file}.dart';"));
    }
    code.line("");
}

fn write_constants(code: &mut Code, abi: &Abi) {
    code.line("/// The version of the library this was generated from.");
    code.line(&format!("const version = '{}';", abi.version));
    code.line("");
    for constant in &abi.constants {
        write_docs(code, &constant.docs);
        let name = get_constant_name(abi, &constant.name);
        code.line(&format!("const {name} = {};", constant.value));
        code.line("");
    }
}

/// `check` throws the error of a call that failed. It reads the message right after the call, on the
/// thread that made it, which is where the library keeps it.
fn write_check(code: &mut Code, abi: &Abi) {
    let errors = &abi.errors;
    let call = |function: &str| format!("native.{}()", get_function_name(abi, function));
    let read_number = |function: &Option<String>| match function {
        Some(function) => call(function),
        None => "0".to_owned(),
    };
    let detail = match &errors.detail {
        Some(function) => format!("readText({})", call(function)),
        None => "null".to_owned(),
    };
    code.open("void check(int status) {");
    code.open("if (status == 0) {");
    code.line("return;");
    code.close("}");
    code.open(&format!("throw {}(", get_error_class(abi).1));
    code.line(&format!(
        "{}.read(status),",
        get_type_name(abi, &abi.status)
    ));
    code.line(&format!("readText({}) ?? '',", call(&errors.message)));
    code.line(&format!("{},", read_number(&errors.line)));
    code.line(&format!("{},", read_number(&errors.column)));
    code.line(&format!("{detail},"));
    code.close(");");
    code.close("}");
    code.line("");
}

/// `takeText` reads a text the library gave away, and frees it.
fn write_take_text(code: &mut Code, abi: &Abi) {
    let Some(free_text) = &abi.free_text else {
        return;
    };
    code.open("String? takeText(Pointer<Char> text) {");
    code.open("try {");
    code.line("return readText(text);");
    code.close("} finally {");
    code.open_block();
    code.line(&format!(
        "native.{}(text);",
        get_function_name(abi, free_text)
    ));
    code.close("}");
    code.close("}");
    code.line("");
}

/// A handle is made here from an address that another isolate gave, and no address is taken out of a
/// record of several results.
fn check_handle_is_the_only_result(function: &Function, plan: &Plan) -> Result<()> {
    let gives_handle =
        (plan.results.iter()).any(|result| matches!(result.value, ValueType::Handle(_)));
    if gives_handle && plan.results.len() > 1 {
        return Err(Error::new(format!(
            "{}: a handle among several results is not written for Dart yet",
            function.name
        )));
    }
    Ok(())
}

/// Writes what a user of the layer calls. A handle is given on as its address.
fn write_function(code: &mut Code, abi: &Abi, function: &Function, plan: &Plan) {
    let name = get_function_name(abi, &function.name);
    let parameters: Vec<String> = (plan.inputs.iter())
        .map(|input| {
            let taken = get_member_type(abi, &input.value, &input.pass);
            // Whether a handle must be given is for the library to say.
            let mark = if is_handle(&input.value) { "?" } else { "" };
            format!("{taken}{mark} {}", get_local_name(&input.name))
        })
        .collect();
    let handles = get_handles_taken(function);
    let used: Vec<String> = handles
        .iter()
        .map(|handle| get_local_name(&handle.name))
        .collect();
    let arguments: Vec<String> = (plan.inputs.iter())
        .map(|input| get_sendable_name(input))
        .collect();

    let returned = get_return_type(abi, function, plan, false);
    let (returned, run) = if function.is_long {
        (format!("Future<{returned}>"), "runApart")
    } else {
        (returned, "runNow")
    };
    let call = format!(
        "{run}([{}], () => {}({}))",
        used.join(", "),
        get_c_caller_name(&name),
        arguments.join(", ")
    );
    write_docs(code, &function.docs);
    let mark = if function.is_long { " async" } else { "" };
    write_signature(code, &format!("{returned} {name}"), &parameters, mark);
    for handle in &used {
        code.line(&format!("final {handle}Address = getAddress({handle});"));
    }
    let wait = if function.is_long { "await " } else { "" };
    code.line(&match plan.results.as_slice() {
        [
            Parameter {
                value: ValueType::Handle(handle),
                ..
            },
        ] => format!("return {}({wait}{call});", get_type_name(abi, handle)),
        _ => format!("return {wait}{call};"),
    });
    code.close("}");
    code.line("");
}

/// Writes the function that calls C, with the memory it needs until it is done.
fn write_call_of_c(code: &mut Code, abi: &Abi, function: &Function, plan: &Plan) {
    let name = get_c_caller_name(&get_function_name(abi, &function.name));
    let parameters: Vec<String> = (plan.inputs.iter())
        .map(|input| {
            let taken = if is_handle(&input.value) {
                "int".to_owned()
            } else {
                get_member_type(abi, &input.value, &input.pass)
            };
            format!("{taken} {}", get_sendable_name(input))
        })
        .collect();
    let returned = get_return_type(abi, function, plan, true);
    write_signature(code, &format!("{returned} {name}"), &parameters, "");
    let needs_arena = needs_arena(plan);
    if needs_arena {
        code.line("final arena = Arena();");
        code.open("try {");
    }
    for parameter in &function.parameters {
        write_argument_setup(code, abi, function, parameter);
    }
    write_c_call(code, abi, function);
    write_return(code, abi, function, plan);
    if needs_arena {
        code.close("} finally {");
        code.open_block();
        code.line("arena.freeAll();");
        code.close("}");
    }
    code.close("}");
    code.line("");
}

/// Opens a function, on one line if it fits and with a line for each parameter if not.
fn write_signature(code: &mut Code, start: &str, parameters: &[String], mark: &str) {
    const MAX_WIDTH: usize = 110;
    let line = format!("{start}({}){mark} {{", parameters.join(", "));
    if line.len() <= MAX_WIDTH {
        code.open(&line);
        return;
    }
    code.open(&format!("{start}("));
    for parameter in parameters {
        code.line(&format!("{parameter},"));
    }
    code.close(&format!("){mark} {{"));
    code.open_block();
}

/// The type of what a function gives: none, one result, or a record of several. What can be sent to
/// another isolate is the address of a handle in its place.
fn get_return_type(abi: &Abi, function: &Function, plan: &Plan, is_sendable: bool) -> String {
    if let Returns::Value(value) = &function.returns {
        return get_type(abi, value);
    }
    match plan.results.as_slice() {
        [] => "void".to_owned(),
        [only] if is_sendable && is_handle(&only.value) => "int".to_owned(),
        [only] => get_member_type(abi, &only.value, &only.pass),
        several => {
            let members: Vec<String> = (several.iter())
                .map(|result| {
                    let member = get_member_type(abi, &result.value, &result.pass);
                    format!("{member} {}", get_local_name(&result.name))
                })
                .collect();
            format!("({{{}}})", members.join(", "))
        }
    }
}

fn is_handle(value: &ValueType) -> bool {
    matches!(value, ValueType::Handle(_))
}

/// `_getLine`, which calls C for `getLine`.
fn get_c_caller_name(name: &str) -> String {
    format!("_{name}")
}

/// The name of what is given on for an input: the address of a handle, or the value itself.
fn get_sendable_name(input: &Parameter) -> String {
    let local = get_local_name(&input.name);
    if is_handle(&input.value) {
        return format!("{local}Address");
    }
    local
}

/// Whether a call needs memory: for a copy that C reads, or for a result that it writes.
fn needs_arena(plan: &Plan) -> bool {
    let copies_any = plan.inputs.iter().any(|input| {
        let is_copied = matches!(input.value, ValueType::Text | ValueType::Struct(_));
        input.pass != Pass::Value || is_copied
    });
    copies_any || !plan.results.is_empty()
}

/// Writes what must be in place before the call for one parameter: the value or the copy C reads, or
/// the memory a result is written to.
fn write_argument_setup(code: &mut Code, abi: &Abi, function: &Function, parameter: &Parameter) {
    let name = &parameter.name;
    let source = get_sendable_name(parameter);
    let native_local = get_native_local_name(name);
    let c_type = match &parameter.value {
        ValueType::Struct(_) => format!("native.{}", get_c_type(abi, &parameter.value)),
        value => get_c_type(abi, value),
    };
    let given = match &parameter.pass {
        Pass::Value if is_handle(&parameter.value) => {
            code.line(&format!(
                "final {native_local} = Pointer<Void>.fromAddress({source});"
            ));
            return;
        }
        Pass::Value => get_to_native(abi, &parameter.value, &source, name),
        Pass::Optional => get_copy(abi, &parameter.value, &format!("[?{source}]"), name),
        Pass::Required => get_copy(abi, &parameter.value, &format!("[{source}]"), name),
        Pass::Array { .. } => get_copy(abi, &parameter.value, &source, name),
        Pass::FixedArray { size, .. } => {
            code.line(&format!(
                "checkFits({source}.length, {size}, '{name}', isWhole: true);"
            ));
            get_copy(abi, &parameter.value, &source, name)
        }
        Pass::Length => {
            let lengths: Vec<String> = (get_arrays_counted_by(function, name).iter())
                .map(|array| format!("{}.length", get_local_name(array)))
                .collect();
            format!("getLength('{name}', [{}])", lengths.join(", "))
        }
        Pass::Out | Pass::OutLength => format!("arena<{c_type}>()"),
        Pass::OutArray { .. } => format!("arena<Pointer<{c_type}>>()"),
    };
    code.line(&format!("final {native_local} = {given};"));
}

/// Writes the call, and the check of the status it returns.
fn write_c_call(code: &mut Code, abi: &Abi, function: &Function) {
    let arguments: Vec<String> = (function.parameters.iter())
        .map(|parameter| get_native_local_name(&parameter.name))
        .collect();
    let name = get_function_name(abi, &function.name);
    let call = format!("native.{name}({})", arguments.join(", "));
    code.line(&match &function.returns {
        Returns::Status => format!("check({call});"),
        Returns::Nothing => format!("{call};"),
        Returns::Value(value) => format!("return {};", get_from_native(abi, value, &call)),
    });
}

fn write_return(code: &mut Code, abi: &Abi, function: &Function, plan: &Plan) {
    if let Returns::Value(_) = &function.returns {
        return;
    }
    match plan.results.as_slice() {
        [] => {}
        [only] => code.line(&format!("return {};", get_result(abi, only))),
        several => {
            let members: Vec<String> = (several.iter())
                .map(|result| {
                    format!(
                        "{}: {}",
                        get_local_name(&result.name),
                        get_result(abi, result)
                    )
                })
                .collect();
            code.line(&format!("return ({});", members.join(", ")));
        }
    }
}

/// The expression of one result, read from the memory C wrote it to.
fn get_result(abi: &Abi, result: &Parameter) -> String {
    let native_local = get_native_local_name(&result.name);
    match (&result.pass, &result.value) {
        (Pass::OutArray { length }, value) => {
            let count = format!("{}.value", get_native_local_name(length));
            get_read_all(abi, value, &format!("{native_local}.value"), &count)
        }
        (_, ValueType::Struct(name)) => {
            format!("{}.read({native_local}.ref)", get_type_name(abi, name))
        }
        (_, value) => get_from_native(abi, value, &format!("{native_local}.value")),
    }
}
