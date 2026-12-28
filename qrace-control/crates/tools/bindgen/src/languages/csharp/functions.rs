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

//! The static class of functions: each calls C, throws the ABI's exception if the call
//! failed, and returns what the function gives.

use super::arrays::{write_array_from_native, write_array_to_native};
use super::types::{from_native, get_local_name, get_managed_member_type, get_native_local_name};
use super::types::{
    get_constant_name, get_function_name, get_native_type, get_property_name, to_native,
};
use super::{Context, start_file, write_docs};
use crate::abi::{Function, Parameter, Pass, Returns, ValueType, is_called_by_users};
use crate::error::Result;
use crate::languages::code::Code;
use crate::languages::names::check_own_names;
use crate::languages::plan::{Plan, get_arrays_counted_by, get_handles_taken, get_plan};

/// The file of the static class that has a method for each function of the ABI.
pub fn write_functions(context: &Context) -> Result<String> {
    let abi = context.abi;
    let mut code = start_file(context);
    let mut result_records = Vec::new();
    code.line(&format!(
        "/// <summary>The functions of {}, version {}.</summary>",
        abi.library, abi.version
    ));
    code.line(&format!(
        "public static unsafe class {}",
        context.class_name
    ));
    code.open("{");
    write_constants(&mut code, context);
    for function in &abi.functions {
        if !is_called_by_users(abi, function) {
            continue;
        }
        let name = get_function_name(abi, &function.name);
        let plan = get_plan(function);
        let result_name = format!("{}{name}Result", context.prefix);
        if plan.results.len() > 1 {
            check_own_names(abi, std::slice::from_ref(&result_name))?;
            result_records.push(get_result_record(context, &name, &result_name, &plan));
        }
        write_function(&mut code, function, &name, &result_name, &plan)?;
    }
    write_check(&mut code, context);
    write_take_text(&mut code, context);
    code.close("}");
    for record in result_records {
        code.line("");
        code.line(&record);
    }
    Ok(code.finish())
}

fn write_constants(code: &mut Code, context: &Context) {
    let abi = context.abi;
    code.line("/// <summary>The version of the library this was generated from.</summary>");
    code.line(&format!(
        "public const string Version = \"{}\";",
        abi.version
    ));
    code.line("");
    for constant in &abi.constants {
        write_docs(code, &constant.docs);
        let name = get_constant_name(abi, &constant.name);
        code.line(&format!("public const int {name} = {};", constant.value));
        code.line("");
    }
}

/// The record a function with several results returns them in.
fn get_result_record(
    context: &Context,
    function_name: &str,
    result_name: &str,
    plan: &Plan,
) -> String {
    let class_name = &context.class_name;
    let fields: Vec<String> = (plan.results.iter())
        .map(|result| {
            let managed = get_managed_member_type(&result.value, &result.pass);
            format!("{managed} {}", get_property_name(&result.name))
        })
        .collect();
    format!(
        "/// <summary>What <see cref=\"{class_name}.{function_name}\"/> returns.</summary>\n\
         public sealed record {result_name}({});",
        fields.join(", ")
    )
}

fn write_function(
    code: &mut Code,
    function: &Function,
    name: &str,
    result_name: &str,
    plan: &Plan,
) -> Result<()> {
    write_docs(code, &function.docs);
    let parameters: Vec<String> = (plan.inputs.iter())
        .map(|input| {
            let managed = get_managed_member_type(&input.value, &input.pass);
            format!("{managed} {}", get_local_name(&input.name))
        })
        .collect();
    let returned = get_return_type(function, result_name, plan);
    code.line(&format!(
        "public static {returned} {name}({})",
        parameters.join(", ")
    ));
    code.open("{");
    code.line("using var arena = new Arena();");
    let handles: Vec<String> = (get_handles_taken(function).iter())
        .map(|handle| get_local_name(&handle.name))
        .collect();
    if !handles.is_empty() {
        code.line(&format!(
            "using var uses = new HandleUses({});",
            handles.join(", ")
        ));
    }
    for parameter in &function.parameters {
        write_argument_setup(code, function, parameter)?;
    }
    write_call(code, function);
    write_return(code, function, result_name, plan)?;
    code.close("}");
    code.line("");
    Ok(())
}

fn get_return_type(function: &Function, result_name: &str, plan: &Plan) -> String {
    match (&function.returns, plan.results.as_slice()) {
        (Returns::Value(value), _) => get_managed_member_type(value, &Pass::Out),
        (_, []) => "void".to_owned(),
        (_, [only]) => get_managed_member_type(&only.value, &only.pass),
        (_, _) => result_name.to_owned(),
    }
}

/// Writes what must be in place before the call for one parameter: the copy of an array or
/// of a value that may be left out, the local a result is written to.
fn write_argument_setup(code: &mut Code, function: &Function, parameter: &Parameter) -> Result<()> {
    let local = get_local_name(&parameter.name);
    let native_local = get_native_local_name(&parameter.name);
    let native = get_native_type(&parameter.value);
    match (&parameter.pass, &parameter.value) {
        (Pass::Value, _) => {}
        (Pass::Optional, value) => {
            let given = format!("{native_local}Given");
            let copied = to_native(value, &given);
            code.line(&format!(
                "var {native_local} = {local} is {{ }} {given} ? arena.Value({copied}) : null;"
            ));
        }
        (Pass::Required, value) => {
            if matches!(value, ValueType::Struct(_)) {
                code.line(&format!("ArgumentNullException.ThrowIfNull({local});"));
            }
            let copied = to_native(value, &local);
            code.line(&format!("var {native_local} = arena.Value({copied});"));
        }
        (Pass::Array { .. }, value) => {
            write_array_to_native(code, value, &local, &native_local)?;
        }
        (Pass::Length, _) => {
            let arrays = get_arrays_counted_by(function, &parameter.name);
            let lengths: Vec<String> = (arrays.iter())
                .map(|array| format!("{}.Length", get_local_name(array)))
                .collect();
            code.line(&format!(
                "var {native_local} = Arena.Length(\"{}\", {});",
                parameter.name,
                lengths.join(", ")
            ));
        }
        (Pass::Out, ValueType::Text | ValueType::OwnedText) => {
            code.line(&format!("byte* {native_local} = null;"));
        }
        (Pass::Out, _) => code.line(&format!("{native} {native_local} = default;")),
        (Pass::OutArray { .. }, _) => code.line(&format!("{native}* {native_local} = null;")),
        (Pass::OutLength, _) => code.line(&format!("nuint {native_local} = 0;")),
        (Pass::FixedArray { .. }, _) => {}
    }
    Ok(())
}

/// Writes the call, and the check of the status it returns.
fn write_call(code: &mut Code, function: &Function) {
    let arguments: Vec<String> = function.parameters.iter().map(get_argument).collect();
    let call = format!("Native.{}({})", function.name, arguments.join(", "));
    match &function.returns {
        Returns::Status => code.line(&format!("Check({call});")),
        Returns::Nothing => code.line(&format!("{call};")),
        Returns::Value(_) => code.line(&format!("var returned = {call};")),
    }
}

/// What a parameter is passed to C as, after its set-up.
fn get_argument(parameter: &Parameter) -> String {
    let native_local = get_native_local_name(&parameter.name);
    match (&parameter.pass, &parameter.value) {
        (Pass::Value, ValueType::Handle(_)) => {
            format!("uses.GetPointer({})", get_local_name(&parameter.name))
        }
        (Pass::Value, value) => to_native(value, &get_local_name(&parameter.name)),
        (Pass::Out | Pass::OutArray { .. } | Pass::OutLength, _) => format!("&{native_local}"),
        _ => native_local,
    }
}

fn write_return(
    code: &mut Code,
    function: &Function,
    result_name: &str,
    plan: &Plan,
) -> Result<()> {
    if let Returns::Value(value) = &function.returns {
        code.line(&format!("return {};", from_native(value, "returned")));
        return Ok(());
    }
    let mut results = Vec::new();
    for result in &plan.results {
        results.push(get_result(code, result)?);
    }
    match results.as_slice() {
        [] => {}
        [only] => code.line(&format!("return {only};")),
        several => code.line(&format!(
            "return new {result_name}({});",
            several.join(", ")
        )),
    }
    Ok(())
}

/// The expression of one result, after the statements that read it, if it needs any.
fn get_result(code: &mut Code, result: &Parameter) -> Result<String> {
    let native_local = get_native_local_name(&result.name);
    match &result.pass {
        Pass::OutArray { length } => {
            let read = format!("{native_local}Read");
            let count = get_native_local_name(length);
            write_array_from_native(code, &result.value, &native_local, &count, &read)?;
            Ok(read)
        }
        _ => Ok(from_native(&result.value, &native_local)),
    }
}

/// `Check` throws the exception of a call that failed. It reads the message on the thread
/// that made the call, which is where the library keeps it.
fn write_check(code: &mut Code, context: &Context) {
    let errors = &context.abi.errors;
    let read_number = |function: &Option<String>| match function {
        Some(function) => format!("Native.{function}()"),
        None => "0".to_owned(),
    };
    let detail = match &errors.detail {
        Some(function) => format!("Arena.ReadText(Native.{function}())"),
        None => "null".to_owned(),
    };
    code.line("private static void Check(int status)");
    code.open("{");
    code.line("if (status == 0)");
    code.line("{");
    code.line("    return;");
    code.line("}");
    code.line(&format!(
        "var message = Arena.ReadText(Native.{}()) ?? \"\";",
        errors.message
    ));
    code.line(&format!("uint line = {};", read_number(&errors.line)));
    code.line(&format!("uint column = {};", read_number(&errors.column)));
    code.line(&format!("string? detail = {detail};"));
    code.line(&format!(
        "throw new {}(({})status, message, line, column, detail);",
        context.exception, context.abi.status
    ));
    code.close("}");
}

/// `TakeText` reads a text the library gave away, and frees it.
fn write_take_text(code: &mut Code, context: &Context) {
    let Some(free_text) = &context.abi.free_text else {
        return;
    };
    code.line("");
    code.line("private static string? TakeText(byte* text)");
    code.open("{");
    code.line("var read = Arena.ReadText(text);");
    code.line(&format!("Native.{free_text}(text);"));
    code.line("return read;");
    code.close("}");
}
