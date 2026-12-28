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
//! The file of the functions: one for each function of the ABI, which calls C, raises if the call failed,
//! and returns what the function gives.

use super::types::{get_all_to_native, get_constant_name, get_from_native, get_function_name};
use super::types::{get_input_type, get_local_name, get_native_local_name, get_native_type};
use super::types::{get_reader, get_record_name, get_result_name, get_result_type};
use super::types::{get_to_native, get_type_name};
use super::{INDENT, open_class, open_function, write_comment, write_docstring};
use crate::abi::{Abi, Function, Parameter, Pass, Returns, ValueType, is_called_by_users};
use crate::error::{Error, Result};
use crate::languages::code::Code;
use crate::languages::plan::{Plan, get_arrays_counted_by, get_handles_taken, get_plan};

/// What the functions of `structs.py` are called through in this file.
const SCOPE: &str = "structs.";

/// The file of the functions of the ABI, which has every class of it too.
pub fn write_functions(abi: &Abi) -> Result<String> {
    let mut code = Code::new(INDENT);
    write_docstring(
        &mut code,
        "The functions of the C ABI, and its enums, structs and handles.",
    );
    write_imports(&mut code, abi);
    write_constants(&mut code, abi);
    write_check(&mut code, abi);
    write_take_text(&mut code, abi);
    for function in &abi.functions {
        if is_called_by_users(abi, function) {
            write_function(&mut code, abi, function)?;
        }
    }
    Ok(code.finish())
}

/// Writes what the functions use. A class that is imported `as` its own name is one that the file offers.
fn write_imports(code: &mut Code, abi: &Abi) {
    code.line("");
    code.line("from __future__ import annotations");
    code.line("");
    code.line("import array");
    code.line("import ctypes");
    code.line("from collections.abc import Sequence");
    code.line("from typing import NamedTuple");
    code.line("");
    let (module, name) = get_error_class(abi);
    code.line(&format!("from {module} import {name}"));
    code.line("from . import native, runtime, structs");
    let enums = abi.enums.iter().map(|item| ("enums", &item.name));
    let handles = abi.handles.iter().map(|item| ("handles", &item.name));
    let structs = abi.structs.iter().map(|item| ("structs", &item.name));
    for (module, name) in enums.chain(handles).chain(structs) {
        let class = get_type_name(abi, name);
        code.line(&format!("from .{module} import {class} as {class}"));
    }
}

/// The module and the class that a failure is raised as: the wrapper's, or the layer's own.
fn get_error_class(abi: &Abi) -> (&str, &str) {
    let named = abi.error_classes.python.as_deref();
    let split = named.and_then(|class| class.split_once('#'));
    split.unwrap_or((".failure", "Failure"))
}

fn write_constants(code: &mut Code, abi: &Abi) {
    code.line("");
    code.line("# The version of the library this was generated from.");
    code.line(&format!("VERSION = \"{}\"", abi.version));
    for constant in &abi.constants {
        write_comment(code, &constant.docs);
        let name = get_constant_name(abi, &constant.name);
        code.line(&format!("{name} = {}", constant.value));
    }
}

/// `check` raises the error of a call that failed. It reads the message on the thread that made the call,
/// which is where the library keeps it.
fn write_check(code: &mut Code, abi: &Abi) {
    let errors = &abi.errors;
    let read_number = |function: &Option<String>| match function {
        Some(function) => format!("native.{function}()"),
        None => "0".to_owned(),
    };
    let detail = match &errors.detail {
        Some(function) => format!("runtime.read_text(native.{function}())"),
        None => "None".to_owned(),
    };
    open_function(
        code,
        "def check(status: int) -> None:",
        "Raises the error of a call, if it failed.",
    );
    code.open("if status != 0:");
    code.open(&format!("raise {}(", get_error_class(abi).1));
    code.line(&format!("{}(status),", get_type_name(abi, &abi.status)));
    code.line(&format!(
        "runtime.read_text(native.{}()) or \"\",",
        errors.message
    ));
    code.line(&format!("{},", read_number(&errors.line)));
    code.line(&format!("{},", read_number(&errors.column)));
    code.line(&format!("{detail},"));
    code.close(")");
    code.close_block();
    code.close_block();
}

fn write_take_text(code: &mut Code, abi: &Abi) {
    let Some(free_text) = &abi.free_text else {
        return;
    };
    open_function(
        code,
        "def take_text(address: int | None) -> str:",
        "Reads a text the library gave away, and frees it.",
    );
    code.open("if address is None:");
    code.line("raise RuntimeError(\"the library gave no text\")");
    code.close("try:");
    code.open_block();
    code.line("return ctypes.string_at(address).decode()");
    code.close("finally:");
    code.open_block();
    code.line(&format!("native.{free_text}(address)"));
    code.close_block();
    code.close_block();
}

fn write_function(code: &mut Code, abi: &Abi, function: &Function) -> Result<()> {
    let plan = get_plan(function);
    if plan.results.len() > 1 {
        check_record_name(abi, function)?;
        write_record(code, abi, function, &plan);
    }
    let mut parameters = Vec::new();
    for input in &plan.inputs {
        let kind = get_input_type(abi, &input.value, &input.pass);
        parameters.push(format!("{}: {kind}", get_local_name(&input.name)));
    }
    open_function(
        code,
        &format!(
            "def {}({}) -> {}:",
            get_function_name(abi, &function.name),
            parameters.join(", "),
            get_return_type(abi, function, &plan)
        ),
        &function.docs,
    );
    let handles = get_handles_taken(function);
    if !handles.is_empty() {
        code.open(&write_use_of_handles(abi, &handles));
    }
    for parameter in &function.parameters {
        write_argument_setup(code, abi, function, parameter);
    }
    write_call(code, abi, function);
    write_result(code, abi, function, &plan);
    if !handles.is_empty() {
        code.close_block();
    }
    code.close_block();
    Ok(())
}

/// Refuses a function whose record would have the name of a class of the ABI.
fn check_record_name(abi: &Abi, function: &Function) -> Result<()> {
    let record = get_record_name(abi, &function.name);
    let enums = abi.enums.iter().map(|item| &item.name);
    let handles = abi.handles.iter().map(|item| &item.name);
    let structs = abi.structs.iter().map(|item| &item.name);
    for name in enums.chain(handles).chain(structs) {
        if get_type_name(abi, name) == record {
            let message = format!(
                "`{name}` and what `{}` gives would both be the class `{record}` in Python: rename \
                 one of them",
                function.name
            );
            return Err(Error { message });
        }
    }
    Ok(())
}

/// Writes the class of what a function with several results gives.
fn write_record(code: &mut Code, abi: &Abi, function: &Function, plan: &Plan) {
    let name = get_record_name(abi, &function.name);
    let docs = format!("What `{}` gives.", get_function_name(abi, &function.name));
    open_class(code, &format!("class {name}(NamedTuple):"), &docs);
    for result in &plan.results {
        let kind = get_result_type(abi, &result.value, &result.pass);
        code.line(&format!("{}: {kind}", get_result_name(&result.name)));
    }
    code.close_block();
}

fn get_return_type(abi: &Abi, function: &Function, plan: &Plan) -> String {
    if let Returns::Value(value) = &function.returns {
        return get_result_type(abi, value, &Pass::Value);
    }
    match plan.results.as_slice() {
        [] => "None".to_owned(),
        [only] => get_result_type(abi, &only.value, &only.pass),
        _ => get_record_name(abi, &function.name),
    }
}

/// The line that takes the handles of a call, and has the addresses of them.
fn write_use_of_handles(abi: &Abi, handles: &[&Parameter]) -> String {
    let mut given = Vec::new();
    let mut addresses = String::new();
    for parameter in handles {
        if let ValueType::Handle(class) = &parameter.value {
            let class = get_type_name(abi, class);
            given.push(format!("({}, {class})", get_local_name(&parameter.name)));
            addresses.push_str(&format!("{}, ", get_native_local_name(&parameter.name)));
        }
    }
    let addresses = addresses.trim_end();
    format!(
        "with runtime.use_handles({}) as ({addresses}):",
        given.join(", ")
    )
}

/// Writes what must be in place before the call for one parameter: what C reads, or where it writes a result.
fn write_argument_setup(code: &mut Code, abi: &Abi, function: &Function, parameter: &Parameter) {
    let name = &parameter.name;
    let source = get_local_name(name);
    let kind = get_native_type(&parameter.value);
    let get_list = |source: &str| get_all_to_native(abi, &parameter.value, source, name, SCOPE);
    let given = match &parameter.pass {
        Pass::Value if matches!(parameter.value, ValueType::Handle(_)) => return,
        Pass::Value => get_to_native(abi, &parameter.value, &source, name, SCOPE),
        Pass::Optional => {
            let values = get_list(&format!("runtime.list_optional({source})"));
            format!("runtime.copy_array({kind}, {values})")
        }
        Pass::Required => {
            let values = get_list(&format!("[{source}]"));
            format!("runtime.copy_array({kind}, {values})")
        }
        Pass::Array { .. } => format!("runtime.copy_array({kind}, {})", get_list(&source)),
        Pass::FixedArray { size, .. } => {
            let values = get_list(&source);
            format!("runtime.copy_in_place({kind}, {size}, {values}, \"{name}\", is_whole=True)")
        }
        Pass::Length => {
            let arrays: Vec<String> = (get_arrays_counted_by(function, name).iter())
                .map(|array| get_local_name(array))
                .collect();
            format!("runtime.get_length(\"{name}\", {})", arrays.join(", "))
        }
        Pass::Out | Pass::OutLength => format!("{kind}()"),
        Pass::OutArray { .. } => format!("ctypes.POINTER({kind})()"),
    };
    code.line(&format!("{} = {given}", get_native_local_name(name)));
}

/// Writes the call, and the check of the status it returns.
fn write_call(code: &mut Code, abi: &Abi, function: &Function) {
    let mut arguments = Vec::new();
    for parameter in &function.parameters {
        let local = get_native_local_name(&parameter.name);
        arguments.push(match &parameter.pass {
            Pass::Out | Pass::OutArray { .. } | Pass::OutLength => format!("ctypes.byref({local})"),
            _ => local,
        });
    }
    let call = format!("native.{}({})", function.name, arguments.join(", "));
    match &function.returns {
        Returns::Status => code.line(&format!("check({call})")),
        Returns::Nothing => code.line(&call),
        Returns::Value(value) => {
            // `ctypes` has no type for what a call gives, so the type is said here.
            let kind = get_result_type(abi, value, &Pass::Value);
            let result = get_from_native(abi, value, &call, SCOPE);
            code.line(&format!("result: {kind} = {result}"));
            code.line("return result");
        }
    }
}

/// Writes what the function gives: nothing, one result, or a record of several.
fn write_result(code: &mut Code, abi: &Abi, function: &Function, plan: &Plan) {
    match plan.results.as_slice() {
        [] => {}
        [only] => code.line(&format!("return {}", get_result(abi, only))),
        several => {
            code.open(&format!("return {}(", get_record_name(abi, &function.name)));
            for result in several {
                let name = get_result_name(&result.name);
                code.line(&format!("{name}={},", get_result(abi, result)));
            }
            code.close(")");
        }
    }
}

/// The expression of one result, read from where C wrote it.
fn get_result(abi: &Abi, result: &Parameter) -> String {
    let local = get_native_local_name(&result.name);
    if let Pass::OutArray { length } = &result.pass {
        let count = format!("{}.value", get_native_local_name(length));
        if result.value == ValueType::F64 {
            return format!("runtime.read_numbers({local}, {count})");
        }
        return match get_reader(abi, &result.value, SCOPE) {
            Some(reader) => format!("runtime.read_array({local}, {count}, {reader})"),
            None => format!("runtime.read_array({local}, {count})"),
        };
    }
    let source = match &result.value {
        ValueType::Struct(_) => local,
        _ => format!("{local}.value"),
    };
    get_from_native(abi, &result.value, &source, SCOPE)
}
