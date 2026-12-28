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

//! The functions of C that read an enum, a struct or an array from a value of R, and make one of R
//! from what C has.

use super::types::{get_c_type, get_choices, get_make, get_read, get_read_only};
use super::types::{get_short_name, get_store, get_value_name, get_vector_type};
use crate::abi::{Abi, Enum, Field, Pass, Struct, ValueType, get_struct};
use crate::error::Result;
use crate::languages::code::Code;
use crate::languages::plan::get_fields_counted_by;

const INDENT: &str = "    ";

/// The types that cross in arrays, each once.
struct ArrayTypes {
    read: Vec<ValueType>,
    made: Vec<ValueType>,
}

/// The functions that convert the types of the ABI.
pub fn write_conversions(abi: &Abi) -> Result<String> {
    let mut code = Code::new(INDENT);
    for item in &abi.enums {
        write_enum(&mut code, abi, item);
    }
    let arrays = get_array_types(abi);
    write_declarations(&mut code, abi, &arrays);
    for value in &arrays.read {
        write_read_array(&mut code, value);
    }
    for value in &arrays.made {
        write_make_array(&mut code, value);
    }
    for name in get_optional_structs(abi) {
        write_read_optional(&mut code, get_struct(abi, &name)?);
    }
    for item in &abi.structs {
        if item.is_input {
            write_read_struct(&mut code, item);
        }
        if item.is_output {
            write_make_struct(&mut code, item);
        }
    }
    Ok(code.finish())
}

/// Writes the strings of an enum, and how one is read and given.
fn write_enum(code: &mut Code, abi: &Abi, item: &Enum) {
    let name = &item.name;
    let is_status = *name == abi.status;
    let choices = get_choices(abi, item);
    let variants: Vec<&str> = (item.variants.iter())
        .map(|variant| variant.name.as_str())
        .collect();
    if !is_status {
        code.open(&format!(
            "static inline {name} read_{name}(SEXP value, R_xlen_t index, const char *name) {{"
        ));
        code.line(&format!(
            "static const char *const choices[] = {{\"{}\"}};",
            choices.join("\", \"")
        ));
        code.line(&format!(
            "static const {name} variants[] = {{{}}};",
            variants.join(", ")
        ));
        code.line(&format!(
            "return variants[read_choice(value, index, name, choices, {})];",
            choices.len()
        ));
        code.close("}");
        code.line("");
    }
    code.open(&format!(
        "static inline const char *get_{name}_name({name} variant) {{"
    ));
    code.line("switch (variant) {");
    for (variant, choice) in variants.iter().zip(&choices) {
        code.line(&format!("case {variant}: return \"{choice}\";"));
    }
    code.line("}");
    code.line(&format!(
        "Rf_error(\"the library gave %d, which is no {name}: it is of another version\", (int)variant);"
    ));
    code.close("}");
    code.line("");
}

/// Writes the first line of every function below, so that they may call one another in any order.
fn write_declarations(code: &mut Code, abi: &Abi, arrays: &ArrayTypes) {
    for value in &arrays.read {
        code.line(&format!("{};", get_read_array_line(value)));
    }
    for value in &arrays.made {
        code.line(&format!("{};", get_make_array_line(value)));
    }
    for item in &abi.structs {
        if item.is_input {
            code.line(&format!("{};", get_read_struct_line(item)));
        }
        if item.is_output {
            code.line(&format!("{};", get_make_struct_line(item)));
        }
    }
    code.line("");
}

fn write_read_array(code: &mut Code, value: &ValueType) {
    let c_type = get_c_type(value);
    code.open(&format!("{} {{", get_read_array_line(value)));
    code.open("if (Rf_xlength(array) == 0) {");
    code.line("return NULL;");
    code.close("}");
    if matches!(value, ValueType::Struct(_)) {
        code.line("read_list(array, name);");
    }
    code.line(&format!(
        "{c_type} *values = ({c_type} *)R_alloc((size_t)Rf_xlength(array), sizeof({c_type}));"
    ));
    code.open("for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {");
    code.line(&format!(
        "values[index] = {};",
        get_read(value, "array", "index", "name")
    ));
    code.close("}");
    code.line("return values;");
    code.close("}");
    code.line("");
}

fn write_make_array(code: &mut Code, value: &ValueType) {
    code.open(&format!("{} {{", get_make_array_line(value)));
    code.open("if (values == NULL) {");
    code.line("count = 0;");
    code.close("}");
    code.line(&format!(
        "SEXP array = PROTECT(Rf_allocVector({}, (R_xlen_t)count));",
        get_vector_type(value)
    ));
    code.open("for (R_xlen_t index = 0; index < (R_xlen_t)count; index++) {");
    code.line(&get_store(value, "array", "index", "values[index]"));
    code.close("}");
    code.line("UNPROTECT(1);");
    code.line("return array;");
    code.close("}");
    code.line("");
}

/// Writes how a struct that may be left out is read, to a copy of its own.
fn write_read_optional(code: &mut Code, item: &Struct) {
    let name = &item.name;
    code.open(&format!(
        "static inline const {name} *read_{name}_or_null(SEXP value, const char *name) {{"
    ));
    code.open("if (Rf_isNull(value)) {");
    code.line("return NULL;");
    code.close("}");
    code.line(&format!(
        "{name} *copy = ({name} *)R_alloc(1, sizeof({name}));"
    ));
    code.line(&format!("*copy = read_{name}(value, name);"));
    code.line("return copy;");
    code.close("}");
    code.line("");
}

/// Writes how a struct is read from a named list. What the list does not have is 0 in C.
fn write_read_struct(code: &mut Code, item: &Struct) {
    code.open(&format!("{} {{", get_read_struct_line(item)));
    code.line("read_list(list, name);");
    code.line(&format!("{} native;", item.name));
    code.line("memset(&native, 0, sizeof(native));");
    for field in &item.fields {
        if field.pass != Pass::Length {
            code.line(&format!(
                "SEXP {} = get_member(list, \"{}\");",
                get_value_name(&field.name),
                field.name
            ));
        }
    }
    for field in &item.fields {
        write_field_read(code, item, field);
    }
    code.line("return native;");
    code.close("}");
    code.line("");
}

fn write_field_read(code: &mut Code, item: &Struct, field: &Field) {
    let source = &get_value_name(&field.name);
    let target = format!("native.{}", field.name);
    let name = format!("\"{}\"", field.name);
    match &field.pass {
        Pass::Array { .. } => {
            code.line(&format!(
                "{target} = read_{}_array({source}, {name});",
                get_short_name(&field.value)
            ));
        }
        Pass::Optional => code.line(&format!(
            "{target} = {};",
            get_optional_read(&field.value, source, &name)
        )),
        Pass::FixedArray { size, length } => {
            code.open(&format!("if (!Rf_isNull({source})) {{"));
            code.line(&match length {
                Some(_) => format!("check_most({source}, {size}, {name});"),
                None => format!("check_count({source}, {size}, {name});"),
            });
            code.open(&format!(
                "for (R_xlen_t index = 0; index < Rf_xlength({source}); index++) {{"
            ));
            let read = get_read(&field.value, source, "index", &name);
            code.line(&format!("{target}[index] = {read};"));
            code.close("}");
            code.close("}");
        }
        Pass::Length => write_length(
            code,
            &target,
            &field.name,
            &get_fields_counted_by(&item.fields, &field.name),
        ),
        _ => {
            code.open(&format!("if (!Rf_isNull({source})) {{"));
            let read = get_read_only(&field.value, source, &name);
            code.line(&format!("{target} = {read};"));
            code.close("}");
        }
    }
}

/// Writes how many values the arrays have that go with a length: the same number, but for empty ones.
pub fn write_length(code: &mut Code, target: &str, name: &str, arrays: &[&str]) {
    if let Some((first, others)) = arrays.split_first() {
        code.line(&format!(
            "{target} = (size_t)Rf_xlength({});",
            get_value_name(first)
        ));
        for other in others {
            let other = get_value_name(other);
            code.line(&format!(
                "{target} = share_length({target}, {other}, \"{name}\");"
            ));
        }
    }
}

/// How a value that may be left out is read: its address, or null.
pub fn get_optional_read(value: &ValueType, source: &str, name: &str) -> String {
    match value {
        ValueType::Struct(item) => format!("read_{item}_or_null({source}, {name})"),
        _ => format!(
            "read_{}_array(get_only_or_null({source}, {name}), {name})",
            get_short_name(value)
        ),
    }
}

/// Writes how a struct is made into a named list, without the lengths, which the arrays carry.
fn write_make_struct(code: &mut Code, item: &Struct) {
    let members: Vec<&Field> = (item.fields.iter())
        .filter(|field| field.pass != Pass::Length)
        .collect();
    let names: Vec<String> = (members.iter())
        .map(|field| format!("\"{}\"", field.name))
        .collect();
    code.open(&format!("{} {{", get_make_struct_line(item)));
    code.line(&format!(
        "const char *names[] = {{{}, \"\"}};",
        names.join(", ")
    ));
    code.line("SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));");
    for (index, field) in members.iter().enumerate() {
        code.line(&format!(
            "SET_VECTOR_ELT(list, {index}, {});",
            get_field_make(field)
        ));
    }
    code.line("UNPROTECT(1);");
    code.line("return list;");
    code.close("}");
    code.line("");
}

fn get_field_make(field: &Field) -> String {
    let source = format!("native->{}", field.name);
    match &field.pass {
        Pass::Array { length } => {
            get_array_make(&field.value, &source, &format!("native->{length}"))
        }
        Pass::FixedArray { size, length } => {
            let count = match length {
                Some(length) => format!("native->{length}"),
                None => size.to_string(),
            };
            get_array_make(&field.value, &source, &count)
        }
        Pass::Optional => format!(
            "{source} == NULL ? R_NilValue : {}",
            get_make(&field.value, &format!("(*{source})"))
        ),
        _ => get_make(&field.value, &source),
    }
}

/// How an array of C is made into a vector of R.
pub fn get_array_make(value: &ValueType, source: &str, count: &str) -> String {
    format!("make_{}_array({source}, {count})", get_short_name(value))
}

fn get_read_array_line(value: &ValueType) -> String {
    format!(
        "static inline const {} *read_{}_array(SEXP array, const char *name)",
        get_c_type(value).trim_start_matches("const "),
        get_short_name(value)
    )
    .replace("char * *", "char *const *")
}

fn get_make_array_line(value: &ValueType) -> String {
    format!(
        "static inline SEXP make_{}_array(const {} *values, size_t count)",
        get_short_name(value),
        get_c_type(value).trim_start_matches("const ")
    )
    .replace("char * *", "char *const *")
}

fn get_read_struct_line(item: &Struct) -> String {
    format!(
        "static inline {0} read_{0}(SEXP list, const char *name)",
        item.name
    )
}

fn get_make_struct_line(item: &Struct) -> String {
    format!("static inline SEXP make_{0}(const {0} *native)", item.name)
}

/// The types that are read from vectors of R, or made into them, by a function or a struct.
fn get_array_types(abi: &Abi) -> ArrayTypes {
    let mut types = ArrayTypes {
        read: Vec::new(),
        made: Vec::new(),
    };
    for function in &abi.functions {
        for parameter in &function.parameters {
            match parameter.pass {
                Pass::OutArray { .. } => add_once(&mut types.made, &parameter.value),
                _ => add_if_read_as_array(&mut types.read, &parameter.value, &parameter.pass),
            }
        }
    }
    for item in &abi.structs {
        for field in &item.fields {
            let is_array = matches!(field.pass, Pass::Array { .. } | Pass::FixedArray { .. });
            if item.is_input && !matches!(field.pass, Pass::FixedArray { .. }) {
                add_if_read_as_array(&mut types.read, &field.value, &field.pass);
            }
            if item.is_output && is_array {
                add_once(&mut types.made, &field.value);
            }
        }
    }
    types
}

/// A value that may be left out, but for a struct, is read as an array of at most one.
fn add_if_read_as_array(types: &mut Vec<ValueType>, value: &ValueType, pass: &Pass) {
    let is_read = match pass {
        Pass::Array { .. } | Pass::FixedArray { .. } => true,
        Pass::Optional | Pass::Required => !matches!(value, ValueType::Struct(_)),
        _ => false,
    };
    if is_read {
        add_once(types, value);
    }
}

fn add_once(types: &mut Vec<ValueType>, value: &ValueType) {
    if !types.contains(value) {
        types.push(value.clone());
    }
}

/// The names of the structs that a caller may leave out.
fn get_optional_structs(abi: &Abi) -> Vec<String> {
    let parameters = abi
        .functions
        .iter()
        .flat_map(|function| &function.parameters);
    let mut found = Vec::new();
    for parameter in parameters {
        if let (ValueType::Struct(name), Pass::Optional | Pass::Required) =
            (&parameter.value, &parameter.pass)
            && !found.contains(name)
        {
            found.push(name.clone());
        }
    }
    found
}
