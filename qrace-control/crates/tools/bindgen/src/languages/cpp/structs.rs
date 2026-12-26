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

//! `structs.hpp`: a struct for each struct of the ABI, and how it crosses to C and back.

use super::types::{get_local_name, get_member_type, get_type, get_type_name};
use super::{finish_file, get_c_header, start_file, write_docs};
use crate::abi::{Abi, Field, Pass, Struct, ValueType};
use crate::error::{Error, Result};
use crate::languages::code::Code;
use crate::languages::plan::get_fields_counted_by;

/// The file of the structs of the ABI.
pub fn write_structs(abi: &Abi) -> Result<String> {
    let c_header = get_c_header(abi);
    let includes = [
        "<algorithm>",
        "<array>",
        "<cstddef>",
        "<cstdint>",
        "<optional>",
        "<string>",
        "<vector>",
        "",
        &c_header,
        "",
        "\"enums.hpp\"",
        "\"runtime.hpp\"",
    ];
    let mut code = start_file(abi, &includes);
    for item in sort_by_use(&abi.structs)? {
        write_struct(&mut code, abi, item);
        write_conversion(&mut code, abi, item);
    }
    Ok(finish_file(abi, code))
}

/// The structs with each after those its fields are of, as C++ must have seen them.
fn sort_by_use(structs: &[Struct]) -> Result<Vec<&Struct>> {
    let mut sorted: Vec<&Struct> = Vec::new();
    while sorted.len() < structs.len() {
        let next = structs.iter().find(|item| {
            let is_written = sorted.iter().any(|earlier| earlier.name == item.name);
            !is_written && has_all_fields(item, &sorted)
        });
        match next {
            Some(item) => sorted.push(item),
            None => {
                return Err(Error::new(
                    "C++: a struct is in itself, which is not written yet",
                ));
            }
        }
    }
    Ok(sorted)
}

/// Whether every struct that a field is of is among the ones known.
fn has_all_fields(item: &Struct, known: &[&Struct]) -> bool {
    item.fields.iter().all(|field| match &field.value {
        ValueType::Struct(name) => known.iter().any(|earlier| earlier.name == *name),
        _ => true,
    })
}

/// Writes the struct, with a field for each but the lengths, which the arrays themselves carry.
fn write_struct(code: &mut Code, abi: &Abi, item: &Struct) {
    write_docs(code, &item.docs);
    code.open(&format!("struct {} {{", get_type_name(abi, &item.name)));
    for field in &item.fields {
        if field.pass == Pass::Length {
            continue;
        }
        write_docs(code, &field.docs);
        let member = get_member_type(abi, &field.value, &field.pass);
        code.line(&format!("{member} {}{{}};", get_local_name(&field.name)));
    }
    code.close("};");
    code.line("");
}

fn write_conversion(code: &mut Code, abi: &Abi, item: &Struct) {
    code.line("template <>");
    code.open(&format!(
        "struct Convert<{}> {{",
        get_type_name(abi, &item.name)
    ));
    code.line(&format!("using Native = ::{};", item.name));
    if item.is_input {
        code.line("");
        write_to_native(code, abi, item);
    }
    if item.is_output {
        code.line("");
        write_from_native(code, abi, item);
    }
    code.close("};");
    code.line("");
}

fn write_to_native(code: &mut Code, abi: &Abi, item: &Struct) {
    code.open(&format!(
        "static Native to_native(const {}& value, Arena& arena) {{",
        get_type_name(abi, &item.name)
    ));
    code.line("Native native{};");
    for field in &item.fields {
        let source = format!("value.{}", get_local_name(&field.name));
        let target = format!("native.{}", field.name);
        code.line(&match &field.pass {
            Pass::Optional => format!("{target} = copy_optional({source}, arena);"),
            Pass::Array { .. } => format!("{target} = copy_array({source}, arena);"),
            Pass::FixedArray { .. } => format!("copy_in_place({source}, {target}, arena);"),
            Pass::Length => {
                let lengths = get_lengths(item, &field.name);
                format!("{target} = get_length(\"{}\", {{{lengths}}});", field.name)
            }
            _ => format!("{target} = generated::to_native({source}, arena);"),
        });
    }
    code.line("return native;");
    code.close("}");
}

fn get_lengths(item: &Struct, length: &str) -> String {
    let arrays = get_fields_counted_by(&item.fields, length);
    let lengths: Vec<String> = (arrays.iter())
        .map(|array| format!("value.{}.size()", get_local_name(array)))
        .collect();
    lengths.join(", ")
}

fn write_from_native(code: &mut Code, abi: &Abi, item: &Struct) {
    let name = get_type_name(abi, &item.name);
    code.open(&format!(
        "static {name} from_native(const Native& native) {{"
    ));
    code.line(&format!("{name} value;"));
    for field in &item.fields {
        if field.pass != Pass::Length {
            let read = get_field_read(abi, field);
            code.line(&format!("value.{} = {read};", get_local_name(&field.name)));
        }
    }
    code.line("return value;");
    code.close("}");
}

/// The expression of a field's value, read from the local `native`.
fn get_field_read(abi: &Abi, field: &Field) -> String {
    let one = get_type(abi, &field.value);
    let source = format!("native.{}", field.name);
    match &field.pass {
        Pass::Optional => format!("read_optional<{one}>({source})"),
        Pass::Array { length } => format!("read_array<{one}>({source}, native.{length})"),
        Pass::FixedArray { length: None, .. } => format!("read_in_place<{one}>({source})"),
        Pass::FixedArray {
            size,
            length: Some(length),
        } => format!("read_array<{one}>({source}, std::min<std::size_t>(native.{length}, {size}))"),
        _ => format!("generated::from_native<{one}>({source})"),
    }
}
