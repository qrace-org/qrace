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

//! The functions of C that R calls: one for each function of the ABI, and the table R finds them in.

use super::conversions::{get_array_make, get_optional_read, write_length};
use super::types::{get_c_type, get_make, get_read_only, get_short_name, get_value_name};
use crate::abi::{Abi, Function, Parameter, Pass, Returns, ValueType, is_called_by_users};
use crate::languages::code::Code;
use crate::languages::plan::{Plan, get_arrays_counted_by, get_plan};

/// The functions of the ABI as R calls them, and the table of them.
pub fn write_functions(abi: &Abi) -> String {
    let mut code = Code::new("    ");
    write_failure(&mut code, abi);
    write_free_text(&mut code, abi);
    write_handles(&mut code, abi);
    for function in &abi.functions {
        if is_called_by_users(abi, function) {
            write_function(&mut code, abi, function);
        }
    }
    write_table(&mut code, abi);
    code.finish()
}

/// What a function of C is called in R, where the function of the ABI has its own name.
pub fn get_stub_name(name: &str) -> String {
    format!("C_{name}")
}

/// The class of what a call gives that failed: `check` in the file of R stops with it.
pub fn get_failure_class(abi: &Abi) -> String {
    format!("{}_failure", abi.name)
}

/// `make_failure` says what failed. It copies all of it before it calls R, which may free handles
/// then: each such call to the library may change what it says of the last failure.
fn write_failure(code: &mut Code, abi: &Abi) {
    let errors = &abi.errors;
    let read_number = |function: &Option<String>| match function {
        Some(function) => format!("{function}()"),
        None => "0".to_owned(),
    };
    let detail = match &errors.detail {
        Some(function) => format!("copy_text({function}())"),
        None => "NULL".to_owned(),
    };
    code.open(&format!(
        "static SEXP make_failure({} status) {{",
        abi.status
    ));
    code.line(&format!("char *message = copy_text({}());", errors.message));
    code.line(&format!("char *detail = {detail};"));
    code.line(&format!("double line = {};", read_number(&errors.line)));
    code.line(&format!("double column = {};", read_number(&errors.column)));
    code.line(
        "const char *names[] = {\"status\", \"message\", \"line\", \"column\", \"detail\", \"\"};",
    );
    code.line("SEXP failure = PROTECT(Rf_mkNamed(VECSXP, names));");
    let status = format!("make_text(get_{}_name(status))", abi.status);
    let members = [
        status.as_str(),
        "make_text(message)",
        "Rf_ScalarReal(line)",
        "Rf_ScalarReal(column)",
        "make_text(detail)",
    ];
    for (index, member) in members.iter().enumerate() {
        code.line(&format!("SET_VECTOR_ELT(failure, {index}, {member});"));
    }
    code.line("free(message);");
    code.line("free(detail);");
    code.line(&format!(
        "Rf_setAttrib(failure, R_ClassSymbol, PROTECT(Rf_mkString(\"{}\")));",
        get_failure_class(abi)
    ));
    code.line("UNPROTECT(2);");
    code.line("return failure;");
    code.close("}");
    code.line("");
}

/// `free_text` frees a text the library gave away, in the object of R that owns it.
fn write_free_text(code: &mut Code, abi: &Abi) {
    if let Some(function) = &abi.free_text {
        write_free(code, "text", "char", function);
    }
}

/// Writes for each handle how it is freed: by R once nothing holds it, or early.
fn write_handles(code: &mut Code, abi: &Abi) {
    for handle in &abi.handles {
        write_free(code, &handle.name, &handle.name, &handle.free);
        let stub = get_stub_name(&handle.free);
        code.open(&format!("static SEXP {stub}(SEXP handle) {{"));
        code.open(&format!(
            "if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install(\"{}\")) {{",
            handle.name
        ));
        code.line(&format!(
            "Rf_error(\"it must be a handle of the type {}\");",
            handle.name
        ));
        code.close("}");
        code.line(&format!("free_{}(handle);", handle.name));
        code.line("return R_NilValue;");
        code.close("}");
        code.line("");
    }
}

fn write_free(code: &mut Code, name: &str, c_type: &str, function: &str) {
    code.open(&format!("static void free_{name}(SEXP owner) {{"));
    code.line(&format!(
        "{c_type} *content = ({c_type} *)R_ExternalPtrAddr(owner);"
    ));
    code.line("R_ClearExternalPtr(owner);");
    code.line(&format!("{function}(content);"));
    code.close("}");
    code.line("");
}

fn write_function(code: &mut Code, abi: &Abi, function: &Function) {
    let plan = get_plan(function);
    let taken: Vec<String> = (plan.inputs.iter())
        .map(|input| format!("SEXP {}", get_value_name(&input.name)))
        .collect();
    let taken = if taken.is_empty() {
        "void".to_owned()
    } else {
        taken.join(", ")
    };
    code.open(&format!(
        "static SEXP {}({taken}) {{",
        get_stub_name(&function.name)
    ));
    for parameter in &function.parameters {
        write_argument_setup(code, function, parameter);
    }
    let owner_count = write_owners(code, &plan);
    write_call(code, abi, function, owner_count);
    write_return(code, function, &plan, owner_count);
    code.close("}");
    code.line("");
}

/// Writes what must be in place before the call for one parameter: what C reads, or the local a
/// result is written to.
fn write_argument_setup(code: &mut Code, function: &Function, parameter: &Parameter) {
    let source = &get_value_name(&parameter.name);
    let name = format!("\"{}\"", parameter.name);
    let local = get_native_name(&parameter.name);
    let c_type = get_c_type(&parameter.value);
    let pointer = format!("const {}", c_type.trim_start_matches("const "));
    let pointer = pointer.replace("char *", "char *const");
    match &parameter.pass {
        Pass::Value => {
            let read = get_read_only(&parameter.value, source, &name);
            code.line(&format!("{} = {read};", declare(&c_type, &local)));
        }
        Pass::Optional | Pass::Required => {
            let read = get_optional_read(&parameter.value, source, &name);
            code.line(&format!("{pointer} *{local} = {read};"));
        }
        Pass::Array { .. } | Pass::FixedArray { .. } => {
            if let Pass::FixedArray { size, .. } = &parameter.pass {
                code.line(&format!("check_count({source}, {size}, {name});"));
            }
            code.line(&format!(
                "{pointer} *{local} = read_{}_array({source}, {name});",
                get_short_name(&parameter.value)
            ));
        }
        Pass::Length => {
            code.line(&format!("size_t {local} = 0;"));
            write_length(
                code,
                &local,
                &parameter.name,
                &get_arrays_counted_by(function, &parameter.name),
            );
        }
        Pass::Out => code.line(&match &parameter.value {
            ValueType::Struct(_) => {
                format!("{c_type} {local};\n    memset(&{local}, 0, sizeof({local}));")
            }
            ValueType::Enum(_) => format!("{c_type} {local} = ({c_type})0;"),
            ValueType::Text | ValueType::OwnedText | ValueType::Handle(_) => {
                format!("{} = NULL;", declare(&c_type, &local))
            }
            _ => format!("{c_type} {local} = 0;"),
        }),
        Pass::OutArray { .. } => code.line(&format!("{pointer} *{local} = NULL;")),
        Pass::OutLength => code.line(&format!("size_t {local} = 0;")),
    }
}

/// Writes an object of R for each result that must be freed, before the library gives it: making
/// one may end the function.
fn write_owners(code: &mut Code, plan: &Plan) -> usize {
    let mut count = 0;
    for result in &plan.results {
        let (type_name, free) = match &result.value {
            ValueType::Handle(name) => (name.as_str(), name.as_str()),
            ValueType::OwnedText => ("text", "text"),
            _ => continue,
        };
        code.line(&format!(
            "SEXP {} = PROTECT(make_owner(\"{type_name}\", free_{free}));",
            get_owner_name(&result.name)
        ));
        count += 1;
    }
    count
}

/// Writes the call, and what it gives if it failed. What it gave away has its owner at once.
fn write_call(code: &mut Code, abi: &Abi, function: &Function, owner_count: usize) {
    let arguments: Vec<String> = (function.parameters.iter())
        .map(|parameter| {
            let local = get_native_name(&parameter.name);
            match parameter.pass {
                Pass::Out | Pass::OutArray { .. } | Pass::OutLength => format!("&{local}"),
                _ => local,
            }
        })
        .collect();
    let call = format!("{}({})", function.name, arguments.join(", "));
    match &function.returns {
        Returns::Nothing => code.line(&format!("{call};")),
        Returns::Value(value) => {
            code.line(&format!(
                "{} = {call};",
                declare(&get_c_type(value), "returned")
            ));
        }
        Returns::Status => code.line(&format!("{} status = {call};", abi.status)),
    }
    for result in &function.parameters {
        let is_owned = matches!(result.value, ValueType::Handle(_) | ValueType::OwnedText);
        if result.pass == Pass::Out && is_owned {
            code.line(&format!(
                "R_SetExternalPtrAddr({}, {});",
                get_owner_name(&result.name),
                get_native_name(&result.name)
            ));
        }
    }
    if function.returns == Returns::Status {
        code.open("if (status != 0) {");
        write_unprotect(code, owner_count);
        code.line("return make_failure(status);");
        code.close("}");
    }
}

/// Writes what R gets: nothing, the one result, or a named list of several.
fn write_return(code: &mut Code, function: &Function, plan: &Plan, owner_count: usize) {
    if let Returns::Value(value) = &function.returns {
        code.line(&format!("return {};", get_make(value, "returned")));
        return;
    }
    match plan.results.as_slice() {
        [] => code.line("return R_NilValue;"),
        [only] => {
            code.line(&format!("SEXP result = PROTECT({});", get_result(only)));
            write_free_texts(code, plan);
            write_unprotect(code, owner_count + 1);
            code.line("return result;");
        }
        several => {
            let names: Vec<String> = (several.iter())
                .map(|result| format!("\"{}\"", result.name))
                .collect();
            code.line(&format!(
                "const char *names[] = {{{}, \"\"}};",
                names.join(", ")
            ));
            code.line("SEXP result = PROTECT(Rf_mkNamed(VECSXP, names));");
            for (index, item) in several.iter().enumerate() {
                code.line(&format!(
                    "SET_VECTOR_ELT(result, {index}, {});",
                    get_result(item)
                ));
            }
            write_free_texts(code, plan);
            write_unprotect(code, owner_count + 1);
            code.line("return result;");
        }
    }
}

/// The expression of one result, made from the local C wrote it to.
fn get_result(result: &Parameter) -> String {
    let local = get_native_name(&result.name);
    match (&result.pass, &result.value) {
        (Pass::OutArray { length }, value) => {
            get_array_make(value, &local, &get_native_name(length))
        }
        (_, ValueType::Handle(_)) => get_owner_name(&result.name),
        (_, value) => get_make(value, &local),
    }
}

/// Writes that each text the library gave away is freed, now that R has a copy.
fn write_free_texts(code: &mut Code, plan: &Plan) {
    for result in &plan.results {
        if result.value == ValueType::OwnedText {
            code.line(&format!("free_text({});", get_owner_name(&result.name)));
        }
    }
}

fn write_unprotect(code: &mut Code, count: usize) {
    if count > 0 {
        code.line(&format!("UNPROTECT({count});"));
    }
}

/// Writes the table by which the package tells R which functions there are.
fn write_table(code: &mut Code, abi: &Abi) {
    code.open(&format!(
        "const R_CallMethodDef {}_functions[] = {{",
        abi.name
    ));
    for handle in &abi.handles {
        write_table_line(code, &handle.free, 1);
    }
    for function in &abi.functions {
        if is_called_by_users(abi, function) {
            write_table_line(code, &function.name, get_plan(function).inputs.len());
        }
    }
    code.line("{NULL, NULL, 0},");
    code.close("};");
}

fn write_table_line(code: &mut Code, function: &str, argument_count: usize) {
    let stub = get_stub_name(function);
    code.line(&format!(
        "{{\"{stub}\", (DL_FUNC)&{stub}, {argument_count}}},"
    ));
}

/// `double x`, and `char *x` with no space after the star.
fn declare(c_type: &str, name: &str) -> String {
    if c_type.ends_with('*') {
        format!("{c_type}{name}")
    } else {
        format!("{c_type} {name}")
    }
}

/// The name of the local that C reads, or writes a result to.
fn get_native_name(name: &str) -> String {
    format!("{}_native", name.trim_end_matches('_'))
}

fn get_owner_name(name: &str) -> String {
    format!("{}_owner", name.trim_end_matches('_'))
}
