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

//! The file of the functions: one for each function of the ABI, which calls C, throws if the call
//! failed, and returns what the function gives.

use super::types::{get_all_from_native, get_all_to_native, get_constant_name, get_from_native};
use super::types::{get_function_name, get_local_name, get_member_type, get_native_local_name};
use super::types::{get_parameter_type, get_to_native, get_type};
use super::{finish_file, get_c_type, get_error_type, start_file, write_docs};
use crate::abi::{Abi, Function, Parameter, Pass, Returns, ValueType, is_called_by_users};
use crate::languages::code::Code;
use crate::languages::plan::{Plan, get_arrays_counted_by, get_handles_taken, get_plan};

/// The file of the functions of the ABI.
pub fn write_functions(abi: &Abi) -> String {
    let mut code = start_file(abi);
    write_constants(&mut code, abi);
    write_check(&mut code, abi);
    write_take_text(&mut code, abi);
    for function in &abi.functions {
        if is_called_by_users(abi, function) {
            write_function(&mut code, abi, function);
        }
    }
    finish_file(code)
}

fn write_constants(code: &mut Code, abi: &Abi) {
    code.line("/// The version of the library this was generated from.");
    code.line(&format!("static let version = \"{}\"", abi.version));
    code.line("");
    for constant in &abi.constants {
        write_docs(code, &constant.docs);
        let name = get_constant_name(abi, &constant.name);
        code.line(&format!("static let {name} = {}", constant.value));
        code.line("");
    }
}

/// `check` throws the error of a call that failed. It reads the message on the thread that made
/// the call, which is where the library keeps it.
fn write_check(code: &mut Code, abi: &Abi) {
    let errors = &abi.errors;
    let read_number = |function: &Option<String>| match function {
        Some(function) => format!("{function}()"),
        None => "0".to_owned(),
    };
    let detail = match &errors.detail {
        Some(function) => format!("readText({function}())"),
        None => "nil".to_owned(),
    };
    code.open("static func check(_ status: Int32) throws {");
    code.open("if status == 0 {");
    code.line("return");
    code.close("}");
    code.open(&format!("throw {}.make(", get_error_type(abi)));
    code.line("status: Status.read(status),");
    code.line(&format!("message: readText({}()) ?? \"\",", errors.message));
    code.line(&format!("line: {},", read_number(&errors.line)));
    code.line(&format!("column: {},", read_number(&errors.column)));
    code.line(&format!("detail: {detail}"));
    code.close(")");
    code.close("}");
    code.line("");
}

/// `takeText` reads a text the library gave away, and frees it.
fn write_take_text(code: &mut Code, abi: &Abi) {
    let Some(free_text) = &abi.free_text else {
        return;
    };
    code.open("static func takeText(_ text: UnsafeMutablePointer<CChar>?) -> String? {");
    code.line(&format!("defer {{ {free_text}(text) }}"));
    code.line("return readText(text)");
    code.close("}");
    code.line("");
}

fn write_function(code: &mut Code, abi: &Abi, function: &Function) {
    let plan = get_plan(function);
    write_docs(code, &function.docs);
    write_signature(code, abi, function, &plan);
    if needs_arena(&plan) {
        code.line("let arena = Arena()");
        code.line("defer { arena.free() }");
    }
    // Swift may free a handle after its last use, which the call would else not count as.
    for handle in get_handles_taken(function) {
        let local = get_local_name(&handle.name);
        code.line(&format!("defer {{ withExtendedLifetime({local}) {{}} }}"));
    }
    for parameter in &function.parameters {
        write_argument_setup(code, abi, function, parameter);
    }
    write_call(code, function);
    write_return(code, abi, function, &plan);
    code.close("}");
    code.line("");
}

/// Opens a function, on one line if it fits and with a line for each parameter if not.
fn write_signature(code: &mut Code, abi: &Abi, function: &Function, plan: &Plan) {
    const MAX_WIDTH: usize = 116;
    let name = get_function_name(abi, &function.name);
    let parameters: Vec<String> = (plan.inputs.iter())
        .map(|input| {
            let taken = get_parameter_type(abi, &input.value, &input.pass);
            format!("{}: {taken}", get_local_name(&input.name))
        })
        .collect();
    let throws = if function.returns == Returns::Status || needs_arena(plan) {
        " throws"
    } else {
        ""
    };
    let returned = match get_return_type(abi, function, plan) {
        Some(returned) => format!(" -> {returned}"),
        None => String::new(),
    };
    let line = format!(
        "static func {name}({}){throws}{returned} {{",
        parameters.join(", ")
    );
    if line.len() <= MAX_WIDTH {
        code.open(&line);
        return;
    }
    code.open(&format!("static func {name}("));
    if let Some((last, others)) = parameters.split_last() {
        for parameter in others {
            code.line(&format!("{parameter},"));
        }
        code.line(last);
    }
    code.close(&format!("){throws}{returned} {{"));
    code.open_block();
}

/// The type of what a function gives: none, one result, or a tuple of several.
fn get_return_type(abi: &Abi, function: &Function, plan: &Plan) -> Option<String> {
    if let Returns::Value(value) = &function.returns {
        return Some(get_type(abi, value));
    }
    match plan.results.as_slice() {
        [] => None,
        [only] => Some(get_member_type(abi, &only.value, &only.pass)),
        several => {
            let members: Vec<String> = (several.iter())
                .map(|result| {
                    let member = get_member_type(abi, &result.value, &result.pass);
                    format!("{}: {member}", get_local_name(&result.name))
                })
                .collect();
            Some(format!("({})", members.join(", ")))
        }
    }
}

/// Whether any input is copied for C to read. A number, an enum and a handle are given as they are.
fn needs_arena(plan: &Plan) -> bool {
    plan.inputs.iter().any(|input| {
        let is_copied = matches!(input.value, ValueType::Text | ValueType::Struct(_));
        input.pass != Pass::Value || is_copied
    })
}

/// Writes what must be in place before the call for one parameter: the copy C reads, or the
/// local a result is written to.
fn write_argument_setup(code: &mut Code, abi: &Abi, function: &Function, parameter: &Parameter) {
    let local = get_local_name(&parameter.name);
    let native_local = get_native_local_name(&parameter.name);
    let one = get_type(abi, &parameter.value);
    let all = get_all_to_native(&parameter.value, &local);
    code.line(&match (&parameter.pass, &parameter.value) {
        (Pass::Value, value) => format!("let {native_local} = {}", get_to_native(value, &local)),
        (Pass::Optional, _) => format!("let {native_local} = arena.copyOptional({all})"),
        (Pass::Required, value) => {
            let given = get_all_to_native(value, &format!("Optional({local})"));
            format!("let {native_local} = arena.copyOptional({given})")
        }
        (Pass::Array { .. } | Pass::FixedArray { .. }, _) => {
            format!("let {native_local} = arena.copyArray({all})")
        }
        (Pass::Length, _) => {
            let lengths: Vec<String> = (get_arrays_counted_by(function, &parameter.name).iter())
                .map(|array| format!("{}.count", get_local_name(array)))
                .collect();
            format!(
                "let {native_local} = try getLength(\"{}\", [{}])",
                parameter.name,
                lengths.join(", ")
            )
        }
        (Pass::Out, ValueType::Handle(_)) => format!("var {native_local}: OpaquePointer?"),
        (Pass::Out, ValueType::OwnedText) => {
            format!("var {native_local}: UnsafeMutablePointer<CChar>?")
        }
        (Pass::Out, ValueType::Text) => format!("var {native_local}: UnsafePointer<CChar>?"),
        (Pass::Out, ValueType::Struct(name)) => {
            format!("var {native_local} = {}()", get_c_type(abi, name))
        }
        (Pass::Out, ValueType::Enum(name)) => {
            format!(
                "var {native_local} = {}(rawValue: 0)",
                get_c_type(abi, name)
            )
        }
        (Pass::Out, _) => format!("var {native_local} = {one}()"),
        (Pass::OutArray { .. }, ValueType::Struct(name) | ValueType::Enum(name)) => {
            format!(
                "var {native_local}: UnsafePointer<{}>?",
                get_c_type(abi, name)
            )
        }
        (Pass::OutArray { .. }, ValueType::Text) => {
            format!("var {native_local}: UnsafePointer<UnsafePointer<CChar>?>?")
        }
        (Pass::OutArray { .. }, _) => format!("var {native_local}: UnsafePointer<{one}>?"),
        (Pass::OutLength, _) => format!("var {native_local} = 0"),
    });
}

/// Writes the call, and the check of the status it returns.
fn write_call(code: &mut Code, function: &Function) {
    let arguments: Vec<String> = (function.parameters.iter())
        .map(|parameter| {
            let native_local = get_native_local_name(&parameter.name);
            match parameter.pass {
                Pass::Out | Pass::OutArray { .. } | Pass::OutLength => format!("&{native_local}"),
                _ => native_local,
            }
        })
        .collect();
    let call = format!("{}({})", function.name, arguments.join(", "));
    code.line(&match &function.returns {
        Returns::Status => format!("try check({call})"),
        Returns::Nothing => call,
        Returns::Value(_) => format!("let returnedNative = {call}"),
    });
}

fn write_return(code: &mut Code, abi: &Abi, function: &Function, plan: &Plan) {
    if let Returns::Value(value) = &function.returns {
        let returned = get_from_native(abi, value, "returnedNative");
        code.line(&format!("return {returned}"));
        return;
    }
    let results: Vec<String> = (plan.results.iter())
        .map(|result| get_result(abi, result))
        .collect();
    match results.as_slice() {
        [] => {}
        [only] => code.line(&format!("return {only}")),
        several => code.line(&format!("return ({})", several.join(", "))),
    }
}

/// The expression of one result, read from the local C wrote it to.
fn get_result(abi: &Abi, result: &Parameter) -> String {
    let native_local = get_native_local_name(&result.name);
    match &result.pass {
        Pass::OutArray { length } => {
            let count = get_native_local_name(length);
            let values = format!("readArray({native_local}, {count})");
            get_all_from_native(abi, &result.value, &values)
        }
        _ => get_from_native(abi, &result.value, &native_local),
    }
}
