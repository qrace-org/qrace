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
//! The file of the structs: a class for each struct of the ABI, and how it crosses to C and back.

use super::types::{get_all_to_native, get_from_native, get_input_type, get_local_name};
use super::types::{get_native_type, get_pack_name, get_read_name, get_reader};
use super::types::{get_to_native, get_type_name};
use super::{INDENT, open_function, write_comment, write_docstring};
use crate::abi::{Abi, Field, Pass, Struct, ValueType};
use crate::languages::code::Code;
use crate::languages::names::{get_variant_words, to_upper_snake_case};
use crate::languages::plan::get_fields_counted_by;

/// What the functions of this file are called through in this file.
const SCOPE: &str = "";

/// The file of the structs of the ABI.
pub fn write_structs(abi: &Abi) -> String {
    let mut code = Code::new(INDENT);
    write_docstring(&mut code, "The structs of the C ABI.");
    code.line("");
    code.line("from __future__ import annotations");
    code.line("");
    code.line("import ctypes");
    code.line("import dataclasses");
    code.line("from collections.abc import Sequence");
    code.line("");
    code.line("from . import native, runtime");
    for item in &abi.enums {
        code.line(&format!(
            "from .enums import {}",
            get_type_name(abi, &item.name)
        ));
    }
    for item in &abi.structs {
        write_struct(&mut code, abi, item);
        if item.is_input {
            write_pack(&mut code, abi, item);
        }
        if item.is_output {
            write_read(&mut code, abi, item);
        }
    }
    code.finish()
}

/// Writes the class, with a field for each but the lengths, which the arrays themselves carry.
fn write_struct(code: &mut Code, abi: &Abi, item: &Struct) {
    let name = get_type_name(abi, &item.name);
    code.line("");
    code.line("");
    code.line("@dataclasses.dataclass");
    code.open(&format!("class {name}:"));
    write_docstring(code, &item.docs);
    if !item.docs.is_empty() {
        code.line("");
    }
    for field in &item.fields {
        if field.pass != Pass::Length {
            write_comment(code, &field.docs);
            code.line(&format!(
                "{}: {} = {}",
                get_local_name(&field.name),
                get_input_type(abi, &field.value, &field.pass),
                get_default(abi, field)
            ));
        }
    }
    code.close_block();
}

/// What a field is if it is left out: what is 0 in C.
fn get_default(abi: &Abi, field: &Field) -> String {
    match (&field.pass, &field.value) {
        (Pass::Array { .. } | Pass::FixedArray { .. }, _) => "()".to_owned(),
        (Pass::Optional, _) => "None".to_owned(),
        (_, ValueType::Bool) => "False".to_owned(),
        (_, ValueType::F64) => "0.0".to_owned(),
        (_, ValueType::Enum(name)) => get_first_variant(abi, name),
        (_, ValueType::Struct(name)) => {
            let class = get_type_name(abi, name);
            // The class may be written further down.
            format!("dataclasses.field(default_factory=lambda: {class}())")
        }
        (_, ValueType::Text | ValueType::OwnedText | ValueType::Handle(_)) => "None".to_owned(),
        _ => "0".to_owned(),
    }
}

fn get_first_variant(abi: &Abi, name: &str) -> String {
    let item = abi.enums.iter().find(|item| item.name == name);
    let variants = item.map(|item| get_variant_words(abi, item));
    match variants.as_deref() {
        Some([first, ..]) => {
            let class = get_type_name(abi, name);
            format!("{class}.{}", to_upper_snake_case(first))
        }
        _ => "None".to_owned(),
    }
}

fn write_pack(code: &mut Code, abi: &Abi, item: &Struct) {
    let class = get_type_name(abi, &item.name);
    let name = get_pack_name(abi, &item.name);
    open_function(
        code,
        &format!("def {name}(item: {class}) -> native.{}:", item.name),
        "",
    );
    code.line(&format!("runtime.check_type(item, {class})"));
    code.open(&format!("return native.{}(", item.name));
    for field in &item.fields {
        code.line(&format!(
            "{}={},",
            get_local_name(&field.name),
            get_field_to_native(abi, item, field)
        ));
    }
    code.close(")");
    code.close_block();
}

fn get_field_to_native(abi: &Abi, item: &Struct, field: &Field) -> String {
    let get_member = |name: &str| format!("item.{}", get_local_name(name));
    let source = get_member(&field.name);
    let name = &field.name;
    let kind = get_native_type(&field.value);
    let get_list = |source: &str| get_all_to_native(abi, &field.value, source, name, SCOPE);
    match &field.pass {
        Pass::Optional => {
            let values = get_list(&format!("runtime.list_optional({source})"));
            format!("runtime.copy_array({kind}, {values})")
        }
        Pass::Array { .. } => format!("runtime.copy_array({kind}, {})", get_list(&source)),
        Pass::FixedArray { size, length } => {
            let is_whole = if length.is_none() { "True" } else { "False" };
            let values = get_list(&source);
            format!(
                "runtime.copy_in_place({kind}, {size}, {values}, \"{name}\", is_whole={is_whole})"
            )
        }
        Pass::Length => {
            let arrays = get_fields_counted_by(&item.fields, name);
            let arrays: Vec<String> = arrays.iter().map(|array| get_member(array)).collect();
            format!("runtime.get_length(\"{name}\", {})", arrays.join(", "))
        }
        _ => get_to_native(abi, &field.value, &source, name, SCOPE),
    }
}

fn write_read(code: &mut Code, abi: &Abi, item: &Struct) {
    let class = get_type_name(abi, &item.name);
    let name = get_read_name(abi, &item.name);
    open_function(
        code,
        &format!("def {name}(item: native.{}) -> {class}:", item.name),
        "",
    );
    code.open(&format!("return {class}("));
    for field in &item.fields {
        if field.pass != Pass::Length {
            let read = get_field_from_native(abi, field);
            code.line(&format!("{}={read},", get_local_name(&field.name)));
        }
    }
    code.close(")");
    code.close_block();
}

fn get_field_from_native(abi: &Abi, field: &Field) -> String {
    let source = format!("item.{}", get_local_name(&field.name));
    let reader = get_reader(abi, &field.value, SCOPE);
    let convert = match &reader {
        Some(reader) => format!(", {reader}"),
        None => String::new(),
    };
    match &field.pass {
        Pass::Optional => format!("runtime.read_optional({source}{convert})"),
        Pass::Array { length } => {
            let length = get_local_name(length);
            format!("runtime.read_array({source}, item.{length}{convert})")
        }
        Pass::FixedArray { size, length } => {
            let count = match length {
                Some(length) => format!("item.{}", get_local_name(length)),
                None => size.to_string(),
            };
            format!("runtime.read_array({source}, {count}{convert})")
        }
        _ => get_from_native(abi, &field.value, &source, SCOPE),
    }
}
