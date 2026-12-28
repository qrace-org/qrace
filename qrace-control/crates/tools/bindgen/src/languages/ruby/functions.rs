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

use super::native::get_fields_by_value;
use super::types::{
    get_byte_count, get_constant_name, get_copy, get_element_format, get_format, get_from_native,
};
use super::types::{get_function_name, get_local_name, get_native_local_name, get_native_name};
use super::types::{get_read_all, get_to_native, get_type_name};
use super::{INDENT, finish_module, get_error_class, open_module, write_docs};
use crate::abi::{Abi, Function, Parameter, Pass, Returns, ValueType, is_called_by_users};
use crate::error::Result;
use crate::languages::code::Code;
use crate::languages::plan::{Plan, get_arrays_counted_by, get_handles_taken, get_plan};

/// The bytes a pointer or a `size_t` takes.
const POINTER_SIZE: u64 = 8;

/// The file of the functions of the ABI.
pub fn write_functions(abi: &Abi) -> Result<String> {
    let mut code = Code::new(INDENT);
    for file in ["enums", "handles", "native", "runtime", "structs"] {
        code.line(&format!("require_relative '{file}'"));
    }
    if abi.error_classes.ruby.is_none() {
        code.line("require_relative 'failure'");
    }
    code.line("");
    open_module(&mut code, abi);
    write_constants(&mut code, abi);
    write_check(&mut code, abi);
    write_take_text(&mut code, abi);
    for function in &abi.functions {
        if is_called_by_users(abi, function) {
            write_function(&mut code, abi, function)?;
        }
    }
    Ok(finish_module(code))
}

fn write_constants(code: &mut Code, abi: &Abi) {
    code.line("# The version of the library this was generated from.");
    code.line(&format!("VERSION = '{}'", abi.version));
    code.line("");
    for constant in &abi.constants {
        write_docs(code, &constant.docs);
        let name = get_constant_name(abi, &constant.name);
        code.line(&format!("{name} = {}", constant.value));
        code.line("");
    }
}

/// `check` raises the error of a call that failed. It reads the message on the thread that made the call,
/// which is where the library keeps it.
fn write_check(code: &mut Code, abi: &Abi) {
    let errors = &abi.errors;
    let call = |function: &str| format!("{}.call", get_native_name(abi, function));
    let read_number = |function: &Option<String>| match function {
        Some(function) => call(function),
        None => "0".to_owned(),
    };
    let read_text = |function: &str| format!("read_text({}.to_i)", call(function));
    let detail = match &errors.detail {
        Some(function) => read_text(function),
        None => "nil".to_owned(),
    };
    code.line("# Raises the error of a call, if it failed.");
    code.open("def self.check(status)");
    code.line("return if status.zero?");
    code.line("");
    code.open(&format!("raise {}.new(", get_error_class(abi)));
    code.line("get_choice(STATUS, status),");
    code.line(&format!("{},", read_text(&errors.message)));
    code.line(&format!("{},", read_number(&errors.line)));
    code.line(&format!("{},", read_number(&errors.column)));
    code.line(&detail);
    code.close(")");
    code.close("end");
    code.line("");
}

fn write_take_text(code: &mut Code, abi: &Abi) {
    let Some(free_text) = &abi.free_text else {
        return;
    };
    code.line("# Reads a text the library gave away, and frees it.");
    code.open("def self.take_text(address)");
    code.line("read_text(address)");
    code.close("ensure");
    code.open_block();
    code.line(&format!(
        "{}.call(address)",
        get_native_name(abi, free_text)
    ));
    code.close("end");
    code.line("");
}

fn write_function(code: &mut Code, abi: &Abi, function: &Function) -> Result<()> {
    let plan = get_plan(function);
    let name = get_function_name(abi, &function.name);
    let parameters: Vec<String> = (plan.inputs.iter())
        .map(|input| get_local_name(&input.name))
        .collect();
    write_docs(code, &function.docs);
    if parameters.is_empty() {
        code.open(&format!("def self.{name}"));
    } else {
        code.open(&format!("def self.{name}({})", parameters.join(", ")));
    }
    let handles = get_handles(abi, function).join(", ");
    let block = if needs_arena(&plan) { " |arena|" } else { "" };
    code.open(&format!("call([{handles}]) do{block}"));
    for parameter in &function.parameters {
        write_argument_setup(code, abi, function, parameter)?;
    }
    write_call(code, abi, function)?;
    write_result(code, abi, function, &plan)?;
    code.close("end");
    code.close("end");
    code.line("");
    Ok(())
}

/// The handles a function takes, each checked to be one of its class.
fn get_handles(abi: &Abi, function: &Function) -> Vec<String> {
    let mut handles = Vec::new();
    for parameter in get_handles_taken(function) {
        if let ValueType::Handle(class) = &parameter.value {
            handles.push(format!(
                "check_handle({}, {})",
                get_local_name(&parameter.name),
                get_type_name(abi, class)
            ));
        }
    }
    handles
}

/// Whether a call needs memory: for a copy that C reads, or for a result that it writes.
fn needs_arena(plan: &Plan) -> bool {
    let copies_any = plan
        .inputs
        .iter()
        .any(|input| input.pass != Pass::Value || input.value == ValueType::Text);
    copies_any || !plan.results.is_empty()
}

/// Writes what must be in place before the call for one parameter: the number or the copy C reads, or the
/// memory a result is written to.
fn write_argument_setup(
    code: &mut Code,
    abi: &Abi,
    function: &Function,
    parameter: &Parameter,
) -> Result<()> {
    let name = &parameter.name;
    let source = get_local_name(name);
    let given = match &parameter.pass {
        Pass::Value if matches!(parameter.value, ValueType::Struct(_)) => return Ok(()),
        Pass::Value => get_to_native(abi, &parameter.value, &source, name),
        Pass::Optional | Pass::Required => {
            get_copy(abi, &parameter.value, &format!("[{source}].compact"), name)
        }
        Pass::Array { .. } => get_copy(abi, &parameter.value, &source, name),
        Pass::FixedArray { size, .. } => format!(
            "arena.copy(pack_in_place({source}, {size}, '{}', '{name}', is_whole: true) {{ |value| {} }})",
            get_element_format(abi, &parameter.value)?,
            get_to_native(abi, &parameter.value, "value", name)
        ),
        Pass::Length => {
            let arrays: Vec<String> = (get_arrays_counted_by(function, name).iter())
                .map(|array| get_local_name(array))
                .collect();
            format!("get_length('{name}', {})", arrays.join(", "))
        }
        Pass::Out => format!("arena.allocate({})", get_byte_count(abi, &parameter.value)?),
        Pass::OutArray { .. } | Pass::OutLength => format!("arena.allocate({POINTER_SIZE})"),
    };
    code.line(&format!("{} = {given}", get_native_local_name(name)));
    Ok(())
}

/// Writes the call, and the check of the status it returns.
fn write_call(code: &mut Code, abi: &Abi, function: &Function) -> Result<()> {
    let mut arguments = Vec::new();
    for parameter in &function.parameters {
        match (&parameter.pass, &parameter.value) {
            (Pass::Value, ValueType::Struct(name)) => {
                for field in get_fields_by_value(abi, function, name)? {
                    let source = get_local_name(&parameter.name);
                    arguments.push(format!("check_number({source}.{field}, '{field}')"));
                }
            }
            _ => arguments.push(get_native_local_name(&parameter.name)),
        }
    }
    let native = get_native_name(abi, &function.name);
    let call = if arguments.is_empty() {
        format!("{native}.call")
    } else {
        format!("{native}.call({})", arguments.join(", "))
    };
    code.line(&match &function.returns {
        Returns::Status => format!("check({call})"),
        Returns::Nothing => call,
        // A pointer is an object of `fiddle`.
        Returns::Value(value @ (ValueType::Text | ValueType::OwnedText | ValueType::Handle(_))) => {
            get_from_native(abi, value, &format!("{call}.to_i"))
        }
        Returns::Value(value) => get_from_native(abi, value, &call),
    });
    Ok(())
}

/// Writes what the function gives: nil, one result, or a hash of several.
fn write_result(code: &mut Code, abi: &Abi, function: &Function, plan: &Plan) -> Result<()> {
    if let Returns::Value(_) = &function.returns {
        return Ok(());
    }
    match plan.results.as_slice() {
        [] => code.line("nil"),
        [only] => code.line(&get_result(abi, only)?),
        several => {
            code.open("{");
            for result in several {
                code.line(&format!("{}: {},", result.name, get_result(abi, result)?));
            }
            code.close("}");
        }
    }
    Ok(())
}

/// The expression of one result, read from the memory C wrote it to.
fn get_result(abi: &Abi, result: &Parameter) -> Result<String> {
    let native_local = get_native_local_name(&result.name);
    if let Pass::OutArray { length } = &result.pass {
        let read_pointer =
            |local: &str| format!("read_numbers({local}, 1, {POINTER_SIZE}, 'J').first");
        let count = read_pointer(&get_native_local_name(length));
        return get_read_all(abi, &result.value, &read_pointer(&native_local), &count);
    }
    let size = get_byte_count(abi, &result.value)?;
    let one = match &result.value {
        ValueType::Struct(_) => format!("read_bytes({native_local}, {size})"),
        value => format!(
            "read_numbers({native_local}, 1, {size}, '{}').first",
            get_format(value)
        ),
    };
    Ok(get_from_native(abi, &result.value, &one))
}
