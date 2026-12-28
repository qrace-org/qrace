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

//! The Rust of the Node-API addon: the library's functions as C declares them, an object
//! for each struct that JavaScript's values arrive in, and a function for each function of
//! the ABI, which runs off the event loop if it may take long.

use super::Context;
use super::types::{READ_SAFETY, from_native, get_addon_member_type, get_addon_type};
use super::types::{get_addon_name, is_float_array, to_native};
use super::types::{get_c_member_type, get_c_type, get_c_zero, get_script_name, get_values_name};
use crate::abi::is_called_by_users;
use crate::abi::{Abi, Field, Function, Parameter, Pass, Returns, Struct, ValueType};
use crate::error::Result;
use crate::languages::code::{Code, get_template_body};
use crate::languages::names::{check_own_names, split_words, to_pascal_case};
use crate::languages::plan::{Plan, get_arrays_counted_by, get_fields_counted_by};
use crate::languages::plan::{get_handles_taken, get_plan};

const RUNTIME: &str = include_str!("runtime.rs.in");
const INDENT: &str = "    ";
const CALL_SAFETY: &str =
    "// SAFETY: each pointer is null or to what lives until the call returns, as the library asks.";

/// The module that holds all of the addon.
pub fn write_addon(context: &Context) -> Result<String> {
    let abi = context.abi;
    let mut code = Code::new(INDENT);
    code.line("//! The functions of the library for JavaScript, over Node-API.");
    code.line("");
    code.line("// What is shared by every ABI is here whole, whether this one uses it or not.");
    code.line("#![allow(dead_code, unused_imports)]");
    code.line("#![allow(clippy::too_many_arguments)]");
    code.line("");
    let runtime = get_template_body(RUNTIME)
        .replace("__LIBRARY__", &abi.library)
        .replace("__NAME__", &abi.name);
    for line in runtime.lines() {
        code.line(line);
    }
    write_library(&mut code, abi);
    write_enum_values(&mut code, abi);
    for item in &abi.structs {
        write_native_struct(&mut code, item);
        write_object(&mut code, item);
        write_conversions(&mut code, abi, item)?;
    }
    write_check(&mut code, abi);
    write_take_text(&mut code, abi);
    for function in &abi.functions {
        if is_called_by_users(abi, function) {
            write_function(&mut code, abi, function)?;
        }
    }
    Ok(code.finish())
}

/// The functions of the library, as C declares them. They are in a module of their own, as
/// the functions JavaScript calls have their names.
fn write_library(code: &mut Code, abi: &Abi) {
    code.line("");
    code.open("mod library {");
    code.line("use std::ffi::{c_char, c_void};");
    code.line("");
    code.line("use super::*;");
    code.line("");
    code.open("unsafe extern \"C\" {");
    for function in &abi.functions {
        let parameters: Vec<String> = (function.parameters.iter())
            .map(|parameter| {
                let c_type = get_c_member_type(&parameter.value, &parameter.pass);
                format!("{}: {c_type}", parameter.name)
            })
            .collect();
        let returned = match &function.returns {
            Returns::Status => " -> i32".to_owned(),
            Returns::Nothing => String::new(),
            Returns::Value(value) => format!(" -> {}", get_c_type(value)),
        };
        code.line(&format!(
            "pub fn {}({}){returned};",
            function.name,
            parameters.join(", ")
        ));
    }
    code.close("}");
    code.close("}");
}

/// The values each enum has: the library is given no other.
fn write_enum_values(code: &mut Code, abi: &Abi) {
    for item in &abi.enums {
        let values: Vec<String> = (item.variants.iter())
            .map(|variant| variant.value.to_string())
            .collect();
        code.line("");
        code.line(&format!(
            "const {}: [i32; {}] = [{}];",
            get_values_name(&item.name),
            values.len(),
            values.join(", ")
        ));
    }
}

/// The struct as C lays it out.
fn write_native_struct(code: &mut Code, item: &Struct) {
    code.line("");
    code.line("#[repr(C)]");
    code.line("#[derive(Clone, Copy)]");
    code.open(&format!("pub struct {}Native {{", item.name));
    for field in &item.fields {
        let c_type = get_c_member_type(&field.value, &field.pass);
        code.line(&format!("{}: {c_type},", field.name));
    }
    code.close("}");
    code.line("");
    code.open(&format!("impl {}Native {{", item.name));
    code.open("fn zeroed() -> Self {");
    code.line(
        "// SAFETY: every field is a number, a bool or a pointer, and all zeros is one of each.",
    );
    code.line("unsafe { std::mem::zeroed() }");
    code.close("}");
    code.close("}");
}

/// The struct as JavaScript has it: an object, with no lengths, as its arrays carry them.
fn write_object(code: &mut Code, item: &Struct) {
    code.line("");
    code.line("#[napi(object)]");
    code.open(&format!("pub struct {} {{", item.name));
    for field in &item.fields {
        if field.pass == Pass::Length {
            continue;
        }
        let addon_type = get_object_field_type(field);
        code.line(&format!(
            "#[napi(js_name = \"{}\")]",
            get_script_name(&field.name)
        ));
        code.line(&format!("pub {}: {addon_type},", field.name));
    }
    code.close("}");
}

/// The type of a field of an object. Text may already be left out, so text that may be
/// left out is no different.
fn get_object_field_type(field: &Field) -> String {
    get_addon_member_type(&field.value, &field.pass)
}

fn write_conversions(code: &mut Code, abi: &Abi, item: &Struct) -> Result<()> {
    if !item.is_input && !item.is_output {
        return Ok(());
    }
    code.line("");
    code.open(&format!("impl {} {{", item.name));
    if item.is_input {
        write_to_native(code, item)?;
    }
    if item.is_input && item.is_output {
        code.line("");
    }
    if item.is_output {
        write_from_native(code, abi, item)?;
    }
    code.close("}");
    Ok(())
}

fn write_to_native(code: &mut Code, item: &Struct) -> Result<()> {
    let mut is_arena_used = false;
    for field in &item.fields {
        if is_kept_by_arena(&field.value, &field.pass) {
            is_arena_used = true;
        }
    }
    // A struct that points to nothing keeps nothing in the arena.
    let arena = if is_arena_used { "arena" } else { "_arena" };
    code.line("/// The struct for C to read. What it points to is kept by the arena.");
    code.open(&format!(
        "fn to_native(&self, {arena}: &mut Arena) -> Result<{}Native> {{",
        item.name
    ));
    for field in &item.fields {
        write_field_to_native(code, item, field)?;
    }
    code.open(&format!("Ok({}Native {{", item.name));
    for field in &item.fields {
        code.line(&format!("{}: {}_native,", field.name, field.name));
    }
    code.close("})");
    code.close("}");
    Ok(())
}

fn write_field_to_native(code: &mut Code, item: &Struct, field: &Field) -> Result<()> {
    let name = &field.name;
    let given = format!("self.{name}");
    let local = format!("{name}_native");
    match &field.pass {
        Pass::Value => {
            let native = to_native(&field.value, &given, false, name)?;
            code.line(&format!("let {local} = {native};"));
        }
        Pass::Optional => write_optional_to_native(code, &field.value, &given, &local, name)?,
        Pass::Array { .. } => write_array_to_native(code, &field.value, &given, &local, name)?,
        Pass::FixedArray { size, length } => {
            let is_exact = length.is_none();
            code.line(&format!(
                "check_size(\"{name}\", {given}.len(), {size}, {is_exact})?;"
            ));
            let zero = get_c_zero(&field.value);
            code.line(&format!("let mut {local} = [{zero}; {size}];"));
            code.open(&format!(
                "for (index, item) in {given}.iter().enumerate() {{"
            ));
            let native = to_native(&field.value, "item", true, name)?;
            code.line(&format!("{local}[index] = {native};"));
            code.close("}");
        }
        Pass::Length => {
            let arrays = get_fields_counted_by(&item.fields, name);
            let lengths: Vec<String> = (arrays.iter())
                .map(|array| format!("self.{array}.len()"))
                .collect();
            code.line(&format!(
                "let {local} = get_length(\"{name}\", &[{}])?;",
                lengths.join(", ")
            ));
        }
        Pass::Required | Pass::Out | Pass::OutArray { .. } | Pass::OutLength => {}
    }
    Ok(())
}

/// Leaves in a new local `local` a pointer to a copy of the value `given` may hold, or
/// null.
fn write_optional_to_native(
    code: &mut Code,
    value: &ValueType,
    given: &str,
    local: &str,
    name: &str,
) -> Result<()> {
    let native = to_native(value, "given", true, name)?;
    code.open(&format!("let {local} = match &{given} {{"));
    code.open("Some(given) => {");
    code.line(&format!("let value = {native};"));
    code.line("arena.value(value)");
    code.close("}");
    code.line("None => ptr::null(),");
    code.close("};");
    Ok(())
}

/// Leaves in a new local `local` a pointer to a copy of the values of `given`, or null if
/// there are none.
fn write_array_to_native(
    code: &mut Code,
    value: &ValueType,
    given: &str,
    local: &str,
    name: &str,
) -> Result<()> {
    let native = to_native(value, "item", true, name)?;
    code.line(&format!("let mut {local} = Vec::new();"));
    code.open(&format!("for item in &{given} {{"));
    code.line(&format!("{local}.push({native});"));
    code.close("}");
    code.line(&format!("let {local} = arena.array({local});"));
    Ok(())
}

fn write_from_native(code: &mut Code, abi: &Abi, item: &Struct) -> Result<()> {
    code.line("/// A copy of the struct C wrote, and of all it points to.");
    code.line("///");
    code.line("/// # Safety");
    code.line("///");
    code.line("/// The library wrote the struct, and what it points to is still there.");
    code.open(&format!(
        "unsafe fn from_native(native: &{}Native) -> Result<Self> {{",
        item.name
    ));
    let mut fields = Vec::new();
    for field in &item.fields {
        if field.pass == Pass::Length {
            continue;
        }
        write_field_from_native(code, abi, field)?;
        fields.push(format!("{}: {}_read,", field.name, field.name));
    }
    code.open("Ok(Self {");
    for field in fields {
        code.line(&field);
    }
    code.close("})");
    code.close("}");
    Ok(())
}

/// Reads a field of the local `native` into a new local.
fn write_field_from_native(code: &mut Code, abi: &Abi, field: &Field) -> Result<()> {
    let name = &field.name;
    let source = format!("native.{name}");
    let read = format!("{name}_read");
    match &field.pass {
        Pass::Value => write_read(code, &read, from_native(abi, &field.value, &source, false)?),
        Pass::Optional => {
            code.line(&format!("let mut {read} = None;"));
            code.line(READ_SAFETY);
            code.open(&format!(
                "if let Some(given) = unsafe {{ {source}.as_ref() }} {{"
            ));
            write_read(code, "read", from_native(abi, &field.value, "given", true)?);
            code.line(&format!("{read} = Some(read);"));
            code.close("}");
        }
        Pass::Array { length } => {
            let count = format!("native.{length}");
            write_array_from_native(code, abi, &field.value, &source, &count, &read)?;
        }
        Pass::FixedArray { size, length } => {
            let count = match length {
                Some(length) => format!("native.{length}.min({size})"),
                None => size.to_string(),
            };
            code.line(&format!("let mut {read} = Vec::new();"));
            code.open(&format!("for item in &{source}[..{count}] {{"));
            write_read(code, "read", from_native(abi, &field.value, "item", true)?);
            code.line(&format!("{read}.push(read);"));
            code.close("}");
        }
        Pass::Required | Pass::Length | Pass::Out | Pass::OutArray { .. } | Pass::OutLength => {}
    }
    Ok(())
}

/// Reads the `count` values C keeps at `pointer` into a new local `read`.
fn write_array_from_native(
    code: &mut Code,
    abi: &Abi,
    value: &ValueType,
    pointer: &str,
    count: &str,
    read: &str,
) -> Result<()> {
    let copy = format!("{read}_native");
    code.line(READ_SAFETY);
    code.line(&format!(
        "let {copy} = unsafe {{ read_array({pointer}, {count}) }};"
    ));
    code.line(&format!("let mut {read} = Vec::new();"));
    code.open(&format!("for item in &{copy} {{"));
    write_read(code, "read", from_native(abi, value, "item", true)?);
    code.line(&format!("{read}.push(read);"));
    code.close("}");
    Ok(())
}

/// Writes `let local = value;`, marked as unsafe if the value reads through a pointer.
fn write_read(code: &mut Code, local: &str, (value, is_unsafe): (String, bool)) {
    if is_unsafe {
        code.line(READ_SAFETY);
        code.line(&format!("let {local} = unsafe {{ {value} }};"));
    } else {
        code.line(&format!("let {local} = {value};"));
    }
}

/// `check` makes the error of a status that is not success, from what the library says of
/// the failure on this thread.
fn write_check(code: &mut Code, abi: &Abi) {
    let errors = &abi.errors;
    code.line("");
    code.open("fn check(status: i32) -> Result<()> {");
    code.open("if status == 0 {");
    code.line("return Ok(());");
    code.close("}");
    code.line("// SAFETY: the functions take nothing, and the text they give is the library's and");
    code.line("// stays until this thread calls it again.");
    code.open("unsafe {");
    code.line(&format!(
        "let message = read_text(library::{}());",
        errors.message
    ));
    let read_number = |function: &Option<String>| match function {
        Some(function) => format!("library::{function}()"),
        None => "0".to_owned(),
    };
    code.line(&format!("let line = {};", read_number(&errors.line)));
    code.line(&format!("let column = {};", read_number(&errors.column)));
    match &errors.detail {
        Some(function) => code.line(&format!("let detail = read_text(library::{function}());")),
        None => code.line("let detail = None;"),
    }
    code.line("Err(get_library_error(status, message, line, column, detail))");
    code.close("}");
    code.close("}");
}

/// `take_text` reads a text the library gave away, and frees it.
fn write_take_text(code: &mut Code, abi: &Abi) {
    let Some(free_text) = &abi.free_text else {
        return;
    };
    code.line("");
    code.line("/// A copy of a text the library gave away, which is then freed.");
    code.line("///");
    code.line("/// # Safety");
    code.line("///");
    code.line("/// The pointer is null or to a text the library gave away, not yet freed.");
    code.open("unsafe fn take_text(pointer: *mut c_char) -> Option<String> {");
    code.open("if pointer.is_null() {");
    code.line("return None;");
    code.close("}");
    code.line("// SAFETY: the pointer is to a text of the library's, as the caller promises.");
    code.line("let text = unsafe { read_text(pointer) };");
    code.line("// SAFETY: the text is the caller's to free, and is not read after.");
    code.line(&format!("unsafe {{ library::{free_text}(pointer) }};"));
    code.line("text");
    code.close("}");
}

/// The function JavaScript calls, and under it the one that makes the call: on the event
/// loop, or off it for a function that may take long.
fn write_function(code: &mut Code, abi: &Abi, function: &Function) -> Result<()> {
    let plan = get_plan(function);
    let result_name = format!("{}Result", to_pascal_case(&split_words(&function.name)));
    if plan.results.len() > 1 {
        check_own_names(abi, std::slice::from_ref(&result_name))?;
        write_result_object(code, &result_name, &plan);
    }
    let returned = get_return_type(function, &result_name, &plan);
    write_exported_function(code, function, &plan, &returned);
    write_calling_function(code, abi, function, &plan, &result_name, &returned)
}

/// The function JavaScript calls. It shares each handle it is given with the call, which
/// it makes there and then, or starts off the event loop.
fn write_exported_function(code: &mut Code, function: &Function, plan: &Plan, returned: &str) {
    let name = &function.name;
    let mut parameters = Vec::new();
    let mut arguments = Vec::new();
    for input in &plan.inputs {
        let input_name = get_addon_name(&input.name);
        if is_handle(input) {
            parameters.push(format!("{input_name}: Option<&NativeHandle>"));
        } else {
            let addon_type = get_addon_member_type(&input.value, &input.pass);
            parameters.push(format!("{input_name}: {addon_type}"));
        }
        arguments.push(input_name);
    }
    if has_handles(plan) {
        // Whether the call waits for a handle another call is using: a long one does.
        arguments.push(function.is_long.to_string());
    }
    // A long call gives a promise, which lives as long as Node-API's `env` does (`'env`).
    let (lifetime, export_returned) = if function.is_long {
        parameters.insert(0, "env: &'env Env".to_owned());
        ("<'env>", "Result<Object<'env>>".to_owned())
    } else {
        ("", format!("Result<{returned}>"))
    };

    code.line("");
    code.line(&format!("#[napi(js_name = \"{}\")]", get_script_name(name)));
    code.open(&format!(
        "pub fn {name}{lifetime}({}) -> {export_returned} {{",
        parameters.join(", ")
    ));
    for input in &plan.inputs {
        if is_handle(input) {
            let handle = get_addon_name(&input.name);
            code.line(&format!("let {handle} = share({handle});"));
        }
    }
    let call = format!("call_{name}({})", arguments.join(", "));
    if function.is_long {
        let handles: Vec<String> = (plan.inputs.iter())
            .filter(|input| is_handle(input))
            .map(|input| format!("{}.clone()", get_addon_name(&input.name)))
            .collect();
        code.line(&format!("let handles = vec![{}];", handles.join(", ")));
        code.line(&format!("LongCall::start(env, handles, move || {call})"));
    } else {
        code.line(&call);
    }
    code.close("}");
}

/// The function that makes the call: it turns what it is given into what C reads, calls
/// the library, and reads what the library wrote.
fn write_calling_function(
    code: &mut Code,
    abi: &Abi,
    function: &Function,
    plan: &Plan,
    result_name: &str,
    returned: &str,
) -> Result<()> {
    let mut parameters = Vec::new();
    let mut is_arena_used = false;
    for input in &plan.inputs {
        let input_name = get_addon_name(&input.name);
        if is_handle(input) {
            parameters.push(format!("{input_name}: Option<Arc<Handle>>"));
        } else {
            let addon_type = get_addon_member_type(&input.value, &input.pass);
            parameters.push(format!("{input_name}: {addon_type}"));
        }
        if is_kept_by_arena(&input.value, &input.pass) {
            is_arena_used = true;
        }
    }
    if has_handles(plan) {
        parameters.push("is_waiting: bool".to_owned());
    }

    code.line("");
    code.open(&format!(
        "fn call_{}({}) -> Result<{returned}> {{",
        function.name,
        parameters.join(", ")
    ));
    if is_arena_used {
        code.line("let arena = &mut Arena::default();");
    }
    let handles = get_handles_taken(function);
    if !handles.is_empty() {
        write_holds(code, &handles);
    }
    for parameter in &function.parameters {
        write_argument_setup(code, function, parameter)?;
    }
    write_call(code, function)?;
    write_return(code, abi, function, result_name, plan)?;
    code.close("}");
    Ok(())
}

/// Whether what C reads of a parameter or a field points to something, which the arena
/// then keeps: a value that may be left out, an array, a text, or a struct that may itself
/// point to something.
fn is_kept_by_arena(value: &ValueType, pass: &Pass) -> bool {
    match pass {
        Pass::Optional | Pass::Required | Pass::Array { .. } => true,
        Pass::Value | Pass::FixedArray { .. } => {
            matches!(value, ValueType::Text | ValueType::Struct(_))
        }
        Pass::Length | Pass::Out | Pass::OutArray { .. } | Pass::OutLength => false,
    }
}

/// Writes the taking of the handles, all at once, before anything is copied for the call.
fn write_holds(code: &mut Code, handles: &[&Parameter]) {
    let mut given = Vec::new();
    for handle in handles {
        if let ValueType::Handle(type_name) = &handle.value {
            given.push(format!(
                "(&{}, \"{type_name}\")",
                get_addon_name(&handle.name)
            ));
        }
    }
    code.line(&format!(
        "let holds = Holds::new(&[{}], is_waiting)?;",
        given.join(", ")
    ));
}

fn has_handles(plan: &Plan) -> bool {
    plan.inputs.iter().any(|input| is_handle(input))
}

fn is_handle(parameter: &Parameter) -> bool {
    parameter.pass == Pass::Value && matches!(parameter.value, ValueType::Handle(_))
}

/// The object a function with several results returns them in.
fn write_result_object(code: &mut Code, result_name: &str, plan: &Plan) {
    code.line("");
    code.line("#[napi(object, object_from_js = false)]");
    code.open(&format!("pub struct {result_name} {{"));
    for result in &plan.results {
        let addon_type = get_addon_member_type(&result.value, &result.pass);
        code.line(&format!(
            "#[napi(js_name = \"{}\")]",
            get_script_name(&result.name)
        ));
        code.line(&format!("pub {}: {addon_type},", result.name));
    }
    code.close("}");
}

fn get_return_type(function: &Function, result_name: &str, plan: &Plan) -> String {
    match (&function.returns, plan.results.as_slice()) {
        (Returns::Value(value), _) => get_addon_type(value),
        (_, []) => "()".to_owned(),
        (_, [only]) => get_addon_member_type(&only.value, &only.pass),
        (_, _) => result_name.to_owned(),
    }
}

/// Writes what must be in place before the call for one parameter, in a local named for
/// it: what C reads of an argument, or the place a result is written to.
fn write_argument_setup(code: &mut Code, function: &Function, parameter: &Parameter) -> Result<()> {
    let name = &parameter.name;
    let given = &get_addon_name(name);
    let local = format!("{name}_native");
    let c_type = get_c_type(&parameter.value);
    match (&parameter.pass, &parameter.value) {
        (Pass::Value, ValueType::Handle(_)) => {
            code.line(&format!("let {local} = holds.get_pointer(&{given});"));
        }
        (Pass::Value, value) => {
            let native = to_native(value, given, false, name)?;
            code.line(&format!("let {local} = {native};"));
        }
        (Pass::Optional, value) => write_optional_to_native(code, value, given, &local, name)?,
        (Pass::Required, value) => {
            let native = to_native(value, given, false, name)?;
            code.line(&format!("let {local} = {native};"));
            code.line(&format!("let {local} = arena.value({local});"));
        }
        (Pass::Array { .. }, value) => write_array_to_native(code, value, given, &local, name)?,
        (Pass::Length, _) => {
            let arrays = get_arrays_counted_by(function, name);
            let lengths: Vec<String> = (arrays.iter())
                .map(|array| format!("{}.len()", get_addon_name(array)))
                .collect();
            code.line(&format!(
                "let {local} = get_length(\"{name}\", &[{}])?;",
                lengths.join(", ")
            ));
        }
        (Pass::Out, value) => {
            let zero = get_c_zero(value);
            code.line(&format!("let mut {local}: {c_type} = {zero};"));
        }
        (Pass::OutArray { .. }, _) => {
            code.line(&format!("let mut {local}: *const {c_type} = ptr::null();"));
        }
        (Pass::OutLength, _) => code.line(&format!("let mut {local}: usize = 0;")),
        (Pass::FixedArray { .. }, _) => {}
    }
    Ok(())
}

/// Writes the call, and the check of the status it returns.
fn write_call(code: &mut Code, function: &Function) -> Result<()> {
    let arguments: Vec<String> = (function.parameters.iter())
        .map(|parameter| match parameter.pass {
            Pass::Out | Pass::OutArray { .. } | Pass::OutLength => {
                format!("&mut {}_native", parameter.name)
            }
            _ => format!("{}_native", parameter.name),
        })
        .collect();
    let call = format!("library::{}({})", function.name, arguments.join(", "));
    code.line(CALL_SAFETY);
    match &function.returns {
        Returns::Status => {
            code.line(&format!("let status = unsafe {{ {call} }};"));
            code.line("check(status)?;");
        }
        Returns::Nothing => code.line(&format!("unsafe {{ {call} }};")),
        Returns::Value(_) => code.line(&format!("let returned = unsafe {{ {call} }};")),
    }
    Ok(())
}

/// Writes the reading of the results, and the return of them.
fn write_return(
    code: &mut Code,
    abi: &Abi,
    function: &Function,
    result_name: &str,
    plan: &Plan,
) -> Result<()> {
    if let Returns::Value(value) = &function.returns {
        write_read(code, "read", from_native(abi, value, "returned", false)?);
        code.line("Ok(read)");
        return Ok(());
    }
    for result in &plan.results {
        let native = format!("{}_native", result.name);
        let read = format!("{}_read", result.name);
        match &result.pass {
            Pass::OutArray { length } => {
                let count = format!("{length}_native");
                if is_float_array(&result.value, &result.pass) {
                    code.line(READ_SAFETY);
                    code.line(&format!(
                        "let {read} = Floats(unsafe {{ read_array({native}, {count}) }});"
                    ));
                    continue;
                }
                write_array_from_native(code, abi, &result.value, &native, &count, &read)?;
            }
            _ => write_read(
                code,
                &read,
                from_native(abi, &result.value, &native, false)?,
            ),
        }
    }
    match plan.results.as_slice() {
        [] => code.line("Ok(())"),
        [only] => code.line(&format!("Ok({}_read)", only.name)),
        several => {
            code.open(&format!("Ok({result_name} {{"));
            for result in several {
                code.line(&format!("{}: {}_read,", result.name, result.name));
            }
            code.close("})");
        }
    }
    Ok(())
}
