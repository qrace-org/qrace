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

//! The file of the functions: one for each function of the ABI, which calls C, and returns what the
//! function gives, or the error of a call that failed.

use super::types::{get_c_type, get_constant_name, get_from_native, get_function_name};
use super::types::{get_item_from_native, get_item_to_native, get_local_name, get_member_type};
use super::types::{get_native_local_name, get_to_native, get_type};
use super::{start_file, write_docs};
use crate::abi::{Abi, Function, Parameter, Pass, Returns, is_called_by_users};
use crate::languages::code::Code;
use crate::languages::plan::{Plan, get_arrays_counted_by, get_handles_taken, get_plan};

/// The file of the functions of the ABI.
pub fn write_functions(abi: &Abi) -> String {
    let mut code = start_file(abi);
    write_constants(&mut code, abi);
    write_get_last_error(&mut code, abi);
    write_take_text(&mut code, abi);
    for function in &abi.functions {
        if is_called_by_users(abi, function) {
            write_function(&mut code, abi, function);
        }
    }
    code.finish()
}

fn write_constants(code: &mut Code, abi: &Abi) {
    code.line("// Version is that of the library this was generated from.");
    code.line(&format!("const Version = \"{}\"", abi.version));
    code.line("");
    for constant in &abi.constants {
        write_docs(code, &constant.docs);
        let name = get_constant_name(abi, &constant.name);
        code.line(&format!("const {name} = {}", constant.value));
        code.line("");
    }
}

/// `getLastError` must be called on the thread whose call failed, which is where the library keeps
/// what it says of it.
fn write_get_last_error(code: &mut Code, abi: &Abi) {
    let errors = &abi.errors;
    let read_number = |function: &Option<String>| match function {
        Some(function) => format!("uint32(C.{function}())"),
        None => "0".to_owned(),
    };
    let detail = match &errors.detail {
        Some(function) => format!("readText(C.{function}())"),
        None => "nil".to_owned(),
    };
    code.line("// getLastError is the error of the last call on this thread, which failed.");
    code.open("func getLastError(status Status) error {");
    code.line(&format!("message := C.GoString(C.{}())", errors.message));
    code.line(&format!(
        "return makeError(status, message, {}, {}, {detail})",
        read_number(&errors.line),
        read_number(&errors.column)
    ));
    code.close("}");
    code.line("");
}

fn write_take_text(code: &mut Code, abi: &Abi) {
    let Some(free_text) = &abi.free_text else {
        return;
    };
    code.line("// takeText reads a text that the library gave away, and frees it.");
    code.open("func takeText(text *C.char) string {");
    code.line(&format!("defer C.{free_text}(text)"));
    code.line("return C.GoString(text)");
    code.close("}");
    code.line("");
}

fn write_function(code: &mut Code, abi: &Abi, function: &Function) {
    let plan = get_plan(function);
    write_docs(code, &function.docs);
    code.open(&get_signature(abi, function, &plan));
    let handles: Vec<String> = (get_handles_taken(function).iter())
        .map(|handle| format!("(*handle)({})", get_local_name(&handle.name)))
        .collect();
    code.line(&format!("call := newCall({})", handles.join(", ")));
    code.line("defer call.end()");
    for parameter in &function.parameters {
        write_argument_setup(code, abi, function, parameter);
    }
    write_call(code, function);
    write_return(code, abi, function, &plan);
    code.close("}");
    code.line("");
}

/// The line that opens a function. Its results have names, which say what each is.
fn get_signature(abi: &Abi, function: &Function, plan: &Plan) -> String {
    let parameters: Vec<String> = (plan.inputs.iter())
        .map(|input| get_declaration(abi, input))
        .collect();
    let mut results: Vec<String> = (plan.results.iter())
        .map(|result| get_declaration(abi, result))
        .collect();
    if let Returns::Value(value) = &function.returns {
        results.push(format!("returned {}", get_type(abi, value)));
    }
    results.push("err error".to_owned());
    format!(
        "func {}({}) ({}) {{",
        get_function_name(abi, &function.name),
        parameters.join(", "),
        results.join(", ")
    )
}

fn get_declaration(abi: &Abi, parameter: &Parameter) -> String {
    format!(
        "{} {}",
        get_local_name(&parameter.name),
        get_member_type(abi, &parameter.value, &parameter.pass)
    )
}

/// Writes what must be in place before the call for one parameter: the copy C reads, or the local a
/// result is written to.
fn write_argument_setup(code: &mut Code, abi: &Abi, function: &Function, parameter: &Parameter) {
    let name = &parameter.name;
    let local = get_local_name(name);
    let native_local = get_native_local_name(name);
    let c_type = get_c_type(&parameter.value);
    let convert = get_item_to_native(abi, &parameter.value, name);
    code.line(&match &parameter.pass {
        Pass::Value => {
            format!(
                "{native_local} := {}",
                get_to_native(&parameter.value, name, &local)
            )
        }
        Pass::Optional => format!("{native_local} := copyOptional(call, {local}, {convert})"),
        Pass::Required => format!("{native_local} := copyOptional(call, &{local}, {convert})"),
        Pass::Array { .. }
        | Pass::FixedArray {
            length: Some(_), ..
        } => {
            format!("{native_local} := copyAll(call, {local}, {convert})")
        }
        Pass::FixedArray { length: None, .. } => {
            format!("{native_local} := copyAll(call, {local}[:], {convert})")
        }
        Pass::Length => {
            let lengths: Vec<String> = (get_arrays_counted_by(function, name).iter())
                .map(|array| format!("len({})", get_local_name(array)))
                .collect();
            format!(
                "{native_local} := call.length(\"{name}\", {})",
                lengths.join(", ")
            )
        }
        Pass::Out | Pass::OutLength => format!("var {native_local} {c_type}"),
        Pass::OutArray { .. } => format!("var {native_local} *{c_type}"),
    });
}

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
    let c_call = format!("C.{}({})", function.name, arguments.join(", "));
    if let Returns::Value(value) = &function.returns {
        code.line(&format!("var returnedNative {}", get_c_type(value)));
    }
    code.open("err = call.run(func() int32 {");
    match &function.returns {
        Returns::Status => code.line(&format!("return int32({c_call})")),
        Returns::Nothing => {
            code.line(&c_call);
            code.line("return 0");
        }
        Returns::Value(_) => {
            code.line(&format!("returnedNative = {c_call}"));
            code.line("return 0");
        }
    }
    code.close("})");
}

fn write_return(code: &mut Code, abi: &Abi, function: &Function, plan: &Plan) {
    let mut results: Vec<String> = (plan.results.iter())
        .map(|result| get_result(abi, result))
        .collect();
    if let Returns::Value(value) = &function.returns {
        results.push(get_from_native(abi, value, "returnedNative"));
    }
    if results.is_empty() {
        code.line("return err");
        return;
    }
    code.open("if err != nil {");
    code.line("return");
    code.close("}");
    code.line(&format!("return {}, nil", results.join(", ")));
}

/// The expression of one result, read from the local C wrote it to.
fn get_result(abi: &Abi, result: &Parameter) -> String {
    let native_local = get_native_local_name(&result.name);
    match &result.pass {
        Pass::OutArray { length } => format!(
            "readAll({native_local}, {}, {})",
            get_native_local_name(length),
            get_item_from_native(abi, &result.value)
        ),
        _ => get_from_native(abi, &result.value, &native_local),
    }
}
