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

//! The class of the functions: one static method for each function of the ABI, which copies
//! what it is given to where C reads it, calls, throws the ABI's exception if the call
//! failed, and returns what the function gives.

use super::arrays::{write_array_from_native, write_array_to_native};
use super::types::{from_native, get_alignment, get_local_name, get_managed_member_type};
use super::types::{get_native_local_name, get_size, read_value, to_native, write_value};
use super::{Context, start_file, write_docs};
use crate::abi::{Function, Parameter, Pass, Returns, ValueType, is_called_by_users};
use crate::error::Result;
use crate::languages::code::Code;
use crate::languages::names::{check_own_names, get_constant_words, get_function_words};
use crate::languages::names::{to_camel_case, to_pascal_case, to_upper_snake_case};
use crate::languages::plan::{Plan, get_arrays_counted_by, get_handles_taken, get_plan};

/// The file of the class that has a static method for each function of the ABI.
pub fn write_functions(context: &Context) -> Result<String> {
    let abi = context.abi;
    let mut code = start_file(context);
    code.line(&format!(
        "/** The functions of {}, version {}. */",
        abi.library, abi.version
    ));
    code.open(&format!("public final class {} {{", context.class_name));
    write_constants(&mut code, context);
    code.open(&format!("private {}() {{", context.class_name));
    code.close("}");
    for function in &abi.functions {
        if !is_called_by_users(abi, function) {
            continue;
        }
        let words = get_function_words(abi, &function.name);
        let result_name = format!("{}Result", to_pascal_case(&words));
        let plan = get_plan(function);
        code.line("");
        if plan.results.len() > 1 {
            check_own_names(abi, std::slice::from_ref(&result_name))?;
            write_result_record(&mut code, &to_camel_case(&words), &result_name, &plan);
        }
        write_function(
            &mut code,
            function,
            &to_camel_case(&words),
            &result_name,
            &plan,
        )?;
    }
    write_check(&mut code, context);
    write_take_text(&mut code, context);
    code.close("}");
    Ok(code.finish())
}

fn write_constants(code: &mut Code, context: &Context) {
    let abi = context.abi;
    code.line("/** The version of the library this was generated from. */");
    code.line(&format!(
        "public static final String VERSION = \"{}\";",
        abi.version
    ));
    code.line("");
    for constant in &abi.constants {
        write_docs(code, &constant.docs);
        let name = to_upper_snake_case(&get_constant_words(abi, &constant.name));
        code.line(&format!(
            "public static final int {name} = {};",
            constant.value
        ));
        code.line("");
    }
}

/// The record a function with several results returns them in.
fn write_result_record(code: &mut Code, function_name: &str, result_name: &str, plan: &Plan) {
    let fields: Vec<String> = (plan.results.iter())
        .map(|result| {
            let managed = get_managed_member_type(&result.value, &result.pass);
            format!("{managed} {}", get_local_name(&result.name))
        })
        .collect();
    code.line(&format!("/** What {{@link #{function_name}}} returns. */"));
    code.open(&format!(
        "public record {result_name}({}) {{",
        fields.join(", ")
    ));
    code.close("}");
    code.line("");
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
    code.open(&format!(
        "public static {returned} {name}({}) {{",
        parameters.join(", ")
    ));
    let resources = get_resources(function);
    if !resources.is_empty() {
        code.open(&format!("try ({}) {{", resources.join("; ")));
    }
    for parameter in &function.parameters {
        write_argument_setup(code, function, parameter)?;
    }
    write_call(code, function)?;
    write_return(code, function, result_name, plan)?;
    if !resources.is_empty() {
        code.close("}");
    }
    code.close("}");
    Ok(())
}

/// What a call opens and closes after: the arena its arguments are copied to, if any is
/// copied, and the hold on its handles, all at once, if it takes any.
fn get_resources(function: &Function) -> Vec<String> {
    let is_copied = |parameter: &&Parameter| match (&parameter.pass, &parameter.value) {
        (Pass::Value, ValueType::Text | ValueType::OwnedText | ValueType::Struct(_)) => true,
        (Pass::Value | Pass::Length, _) => false,
        (_, _) => true,
    };
    let mut resources = Vec::new();
    if function
        .parameters
        .iter()
        .any(|parameter| is_copied(&parameter))
    {
        resources.push("Arena arena = Arena.ofConfined()".to_owned());
    }
    let handles: Vec<String> = (get_handles_taken(function).iter())
        .map(|handle| get_local_name(&handle.name))
        .collect();
    if !handles.is_empty() {
        resources.push(format!(
            "Memory.Uses uses = new Memory.Uses({})",
            handles.join(", ")
        ));
    }
    resources
}

fn get_return_type(function: &Function, result_name: &str, plan: &Plan) -> String {
    match (&function.returns, plan.results.as_slice()) {
        (Returns::Value(value), _) => get_managed_member_type(value, &Pass::Out),
        (_, []) => "void".to_owned(),
        (_, [only]) => get_managed_member_type(&only.value, &only.pass),
        (_, _) => result_name.to_owned(),
    }
}

/// Writes what must be in place before the call for one parameter: the copy of an array, of
/// a struct or of a value that may be left out, the pointer of a handle, the memory a result is
/// written to.
fn write_argument_setup(code: &mut Code, function: &Function, parameter: &Parameter) -> Result<()> {
    let local = get_local_name(&parameter.name);
    let native_local = get_native_local_name(&parameter.name);
    let size = get_size(&parameter.value);
    let alignment = get_alignment(&parameter.value);
    match (&parameter.pass, &parameter.value) {
        (Pass::Value, ValueType::Handle(_)) => {
            code.line(&format!(
                "MemorySegment {native_local} = uses.getPointer({local});"
            ));
        }
        (Pass::Value, ValueType::Struct(_)) => {
            code.line(&format!(
                "MemorySegment {native_local} = arena.allocate({size}, {alignment});"
            ));
            code.line(&write_value(&parameter.value, &native_local, "0", &local)?);
        }
        (Pass::Value, _) => {}
        (Pass::Optional, value) => {
            code.line(&format!(
                "MemorySegment {native_local} = MemorySegment.NULL;"
            ));
            code.open(&format!("if ({local} != null) {{"));
            code.line(&format!(
                "{native_local} = arena.allocate({size}, {alignment});"
            ));
            code.line(&write_value(value, &native_local, "0", &local)?);
            code.close("}");
        }
        (Pass::Array { .. }, value) => {
            write_array_to_native(code, value, &local, &native_local)?;
        }
        (Pass::Length, _) => {
            let arrays = get_arrays_counted_by(function, &parameter.name);
            let lengths: Vec<String> = (arrays.iter())
                .map(|array| format!("{}.length", get_local_name(array)))
                .collect();
            code.line(&format!(
                "long {native_local} = Memory.length(\"{}\", {});",
                parameter.name,
                lengths.join(", ")
            ));
        }
        (Pass::Out, _) => {
            code.line(&format!(
                "MemorySegment {native_local} = arena.allocate({size}, {alignment});"
            ));
        }
        (Pass::OutArray { .. } | Pass::OutLength, _) => {
            code.line(&format!(
                "MemorySegment {native_local} = arena.allocate(8L, 8L);"
            ));
        }
        (Pass::FixedArray { .. }, _) => {}
    }
    Ok(())
}

/// Writes the call, and the check of the status it returns.
fn write_call(code: &mut Code, function: &Function) -> Result<()> {
    let mut arguments = Vec::new();
    for parameter in &function.parameters {
        arguments.push(get_argument(parameter)?);
    }
    let call = format!("Native.{}({})", function.name, arguments.join(", "));
    match &function.returns {
        Returns::Status => code.line(&format!("check({call});")),
        Returns::Nothing => code.line(&format!("{call};")),
        Returns::Value(value) => {
            code.line(&format!("return {};", from_native(value, &call)?));
        }
    }
    Ok(())
}

/// What is passed to C for a parameter: the value itself, or the local set up for it.
fn get_argument(parameter: &Parameter) -> Result<String> {
    let is_passed_as_is = parameter.pass == Pass::Value
        && !matches!(parameter.value, ValueType::Handle(_) | ValueType::Struct(_));
    if is_passed_as_is {
        return to_native(&parameter.value, &get_local_name(&parameter.name));
    }
    Ok(get_native_local_name(&parameter.name))
}

/// Writes the reading of the results, and the return of them.
fn write_return(
    code: &mut Code,
    function: &Function,
    result_name: &str,
    plan: &Plan,
) -> Result<()> {
    if let Returns::Value(_) = function.returns {
        return Ok(());
    }
    let mut values = Vec::new();
    for result in &plan.results {
        values.push(write_result(code, result)?);
    }
    match values.as_slice() {
        [] => {}
        [only] => code.line(&format!("return {only};")),
        several => code.line(&format!(
            "return new {result_name}({});",
            several.join(", ")
        )),
    }
    Ok(())
}

/// Writes what a result needs read before it is returned, and gives the expression of it.
fn write_result(code: &mut Code, result: &Parameter) -> Result<String> {
    let native_local = get_native_local_name(&result.name);
    match &result.pass {
        Pass::OutArray { length } => {
            let read = format!("{native_local}Read");
            let pointer = format!("{native_local}.get(ADDRESS, 0)");
            let count = format!("{}.get(JAVA_LONG, 0)", get_native_local_name(length));
            write_array_from_native(code, &result.value, &pointer, &count, &read)?;
            Ok(read)
        }
        _ => read_value(&result.value, &native_local, "0"),
    }
}

/// `check` throws the ABI's exception for a status that is not success, with what the
/// library says of the failure on this thread.
fn write_check(code: &mut Code, context: &Context) {
    let errors = &context.abi.errors;
    let read_number = |function: &Option<String>| match function {
        Some(function) => format!("Integer.toUnsignedLong(Native.{function}())"),
        None => "0".to_owned(),
    };
    let detail = match &errors.detail {
        Some(function) => format!("Memory.readText(Native.{function}())"),
        None => "null".to_owned(),
    };
    code.line("");
    code.open("private static void check(int status) {");
    code.open("if (status == 0) {");
    code.line("return;");
    code.close("}");
    code.line(&format!(
        "String message = Memory.readText(Native.{}());",
        errors.message
    ));
    code.line(&format!("long line = {};", read_number(&errors.line)));
    code.line(&format!("long column = {};", read_number(&errors.column)));
    code.line(&format!("String detail = {detail};"));
    code.line(&format!(
        "throw new {}Exception({}.of(status), message == null ? \"\" : message, line, column, detail);",
        context.prefix, context.abi.status
    ));
    code.close("}");
}

/// `takeText` reads a text the library gave away, and frees it.
fn write_take_text(code: &mut Code, context: &Context) {
    let Some(free_text) = &context.abi.free_text else {
        return;
    };
    code.line("");
    code.open("private static String takeText(MemorySegment text) {");
    code.line("String read = Memory.readText(text);");
    code.line(&format!("Native.{free_text}(text);"));
    code.line("return read;");
    code.close("}");
}
