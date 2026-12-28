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

//! `api.hpp`: a function for each function of the ABI, which calls C, throws if the call failed,
//! and returns what the function gives.

use super::types::{get_constant_name, get_function_name, get_local_name, get_member_type};
use super::types::{get_native_local_name, get_parameter_type, get_type};
use super::{finish_file, get_c_header, start_file, write_docs};
use crate::abi::{Abi, Function, Parameter, Pass, Returns, ValueType, is_called_by_users};
use crate::error::Result;
use crate::languages::code::Code;
use crate::languages::names::{split_words, to_pascal_case};
use crate::languages::plan::{Plan, get_arrays_counted_by, get_plan};

/// The file of the functions of the ABI.
pub fn write_functions(abi: &Abi) -> Result<String> {
    let c_header = get_c_header(abi);
    let (error_header, error_class) = get_error(abi);
    let includes = [
        "<cstddef>",
        "<cstdint>",
        "<memory>",
        "<optional>",
        "<string>",
        "<vector>",
        "",
        &c_header,
        &error_header,
        "",
        "\"enums.hpp\"",
        "\"handles.hpp\"",
        "\"runtime.hpp\"",
        "\"structs.hpp\"",
    ];
    let mut code = start_file(abi, &includes);
    write_constants(&mut code, abi);
    write_check(&mut code, abi, &error_class);
    write_take_text(&mut code, abi);
    for function in &abi.functions {
        if is_called_by_users(abi, function) {
            write_function(&mut code, abi, function);
        }
    }
    Ok(finish_file(abi, code))
}

/// The header and the class of what a failure is thrown as: the wrapper's, or the layer's own.
fn get_error(abi: &Abi) -> (String, String) {
    match abi
        .error_classes
        .cpp
        .as_deref()
        .and_then(|error| error.split_once('#'))
    {
        Some((header, class)) => (format!("<{header}>"), format!("::{class}")),
        None => ("\"error.hpp\"".to_owned(), "Error".to_owned()),
    }
}

fn write_constants(code: &mut Code, abi: &Abi) {
    code.line("/// The version of the library this was generated from.");
    code.line(&format!(
        "inline constexpr const char* version = \"{}\";",
        abi.version
    ));
    code.line("");
    for constant in &abi.constants {
        write_docs(code, &constant.docs);
        let name = get_constant_name(abi, &constant.name);
        code.line(&format!(
            "inline constexpr std::size_t {name} = {};",
            constant.value
        ));
        code.line("");
    }
}

/// `check` throws the error of a call that failed. It reads the message on the thread that made
/// the call, which is where the library keeps it.
fn write_check(code: &mut Code, abi: &Abi, error_class: &str) {
    let errors = &abi.errors;
    let read_number = |function: &Option<String>| match function {
        Some(function) => format!("::{function}()"),
        None => "0".to_owned(),
    };
    let read_text =
        |function: &str| format!("from_native<std::optional<std::string>>(::{function}())");
    let detail = match &errors.detail {
        Some(function) => read_text(function),
        None => "std::nullopt".to_owned(),
    };
    code.open(&format!("inline void check(::{} status) {{", abi.status));
    code.line("if (status == 0) {");
    code.line("    return;");
    code.line("}");
    code.line(&format!(
        "const std::string message = {}.value_or(\"\");",
        read_text(&errors.message)
    ));
    code.open(&format!("throw {error_class}("));
    code.line("static_cast<std::int32_t>(status),");
    code.line("message,");
    code.line(&format!("{},", read_number(&errors.line)));
    code.line(&format!("{},", read_number(&errors.column)));
    code.line(&detail);
    code.close(");");
    code.close("}");
    code.line("");
}

/// `take_text` reads a text the library gave away, and frees it.
fn write_take_text(code: &mut Code, abi: &Abi) {
    let Some(free_text) = &abi.free_text else {
        return;
    };
    code.open("inline std::optional<std::string> take_text(char* text) {");
    code.line(&format!(
        "const std::unique_ptr<char, void (*)(char*)> owner(text, ::{free_text});"
    ));
    code.line("return from_native<std::optional<std::string>>(text);");
    code.close("}");
    code.line("");
}

fn write_function(code: &mut Code, abi: &Abi, function: &Function) {
    let plan = get_plan(function);
    let name = get_function_name(abi, &function.name);
    let returned = get_return_type(abi, function, &plan);
    if plan.results.len() > 1 {
        write_result_struct(code, abi, &returned, &name, &plan);
    }
    write_docs(code, &function.docs);
    let parameters: Vec<String> = (plan.inputs.iter())
        .map(|input| {
            let taken = get_parameter_type(abi, &input.value, &input.pass);
            format!("{taken} {}", get_local_name(&input.name))
        })
        .collect();
    write_signature(code, &returned, &name, &parameters);
    if needs_arena(&plan) {
        code.line("Arena arena;");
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
fn write_signature(code: &mut Code, returned: &str, name: &str, parameters: &[String]) {
    const MAX_WIDTH: usize = 120;
    let line = format!("inline {returned} {name}({}) {{", parameters.join(", "));
    if line.len() <= MAX_WIDTH {
        code.open(&line);
        return;
    }
    code.open(&format!("inline {returned} {name}("));
    if let Some((last, others)) = parameters.split_last() {
        for parameter in others {
            code.line(&format!("{parameter},"));
        }
        code.line(last);
    }
    code.close(") {");
    code.open_block();
}

/// The struct a function with several results returns them in.
fn write_result_struct(
    code: &mut Code,
    abi: &Abi,
    result_name: &str,
    function_name: &str,
    plan: &Plan,
) {
    code.line(&format!("/// What `{function_name}` returns."));
    code.open(&format!("struct {result_name} {{"));
    for result in &plan.results {
        let member = get_member_type(abi, &result.value, &result.pass);
        code.line(&format!("{member} {}{{}};", get_local_name(&result.name)));
    }
    code.close("};");
    code.line("");
}

fn get_return_type(abi: &Abi, function: &Function, plan: &Plan) -> String {
    match (&function.returns, plan.results.as_slice()) {
        (Returns::Value(value), _) => get_type(abi, value),
        (_, []) => "void".to_owned(),
        (_, [only]) => get_member_type(abi, &only.value, &only.pass),
        (_, _) => {
            let words = split_words(&get_function_name(abi, &function.name));
            format!("{}Result", to_pascal_case(&words))
        }
    }
}

/// Whether any input is converted: a handle is only pointed to.
fn needs_arena(plan: &Plan) -> bool {
    let is_handle = |input: &&Parameter| matches!(input.value, ValueType::Handle(_));
    !plan.inputs.iter().all(is_handle)
}

/// Writes what must be in place before the call for one parameter: the copy C reads, or the
/// local a result is written to.
fn write_argument_setup(code: &mut Code, abi: &Abi, function: &Function, parameter: &Parameter) {
    let local = get_local_name(&parameter.name);
    let native_local = get_native_local_name(&parameter.name);
    let copy = match (&parameter.pass, &parameter.value) {
        (Pass::Value, ValueType::Handle(_)) => format!("auto* {native_local} = {local}.get();"),
        (Pass::Value | Pass::FixedArray { .. }, _) => {
            format!("const auto {native_local} = to_native({local}, arena);")
        }
        (Pass::Optional, _) => {
            format!("const auto* {native_local} = copy_optional({local}, arena);")
        }
        (Pass::Required, _) => {
            format!(
                "const auto* {native_local} = copy_optional(std::make_optional({local}), arena);"
            )
        }
        (Pass::Array { .. }, _) => {
            format!("const auto* {native_local} = copy_array({local}, arena);")
        }
        (Pass::Length, _) => {
            let lengths: Vec<String> = (get_arrays_counted_by(function, &parameter.name).iter())
                .map(|array| format!("{}.size()", get_local_name(array)))
                .collect();
            format!(
                "const std::size_t {native_local} = get_length(\"{}\", {{{}}});",
                parameter.name,
                lengths.join(", ")
            )
        }
        (Pass::Out, ValueType::Handle(name)) => format!("::{name}* {native_local} = nullptr;"),
        (Pass::Out, ValueType::OwnedText) => format!("char* {native_local} = nullptr;"),
        (Pass::Out, value) => format!("Native<{}> {native_local}{{}};", get_type(abi, value)),
        (Pass::OutArray { .. }, value) => {
            format!(
                "const Native<{}>* {native_local} = nullptr;",
                get_type(abi, value)
            )
        }
        (Pass::OutLength, _) => format!("std::size_t {native_local} = 0;"),
    };
    code.line(&copy);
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
    let call = format!("::{}({})", function.name, arguments.join(", "));
    code.line(&match &function.returns {
        Returns::Status => format!("check({call});"),
        Returns::Nothing => format!("{call};"),
        Returns::Value(_) => format!("const auto returned = {call};"),
    });
}

fn write_return(code: &mut Code, abi: &Abi, function: &Function, plan: &Plan) {
    if let Returns::Value(value) = &function.returns {
        code.line(&format!(
            "return from_native<{}>(returned);",
            get_type(abi, value)
        ));
        return;
    }
    let results: Vec<String> = (plan.results.iter())
        .map(|result| get_result(abi, result))
        .collect();
    match results.as_slice() {
        [] => {}
        [only] => code.line(&format!("return {only};")),
        several => code.line(&format!("return {{{}}};", several.join(", "))),
    }
}

/// The expression of one result, read from the local C wrote it to.
fn get_result(abi: &Abi, result: &Parameter) -> String {
    let native_local = get_native_local_name(&result.name);
    let one = get_type(abi, &result.value);
    match (&result.pass, &result.value) {
        (Pass::OutArray { length }, _) => {
            let count = get_native_local_name(length);
            format!("read_array<{one}>({native_local}, {count})")
        }
        (_, ValueType::Handle(_)) => format!("{one}({native_local})"),
        (_, ValueType::OwnedText) => format!("take_text({native_local})"),
        _ => format!("from_native<{one}>({native_local})"),
    }
}
