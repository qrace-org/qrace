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

//! The file of the structs: a struct for each struct of the ABI, and how it crosses to C and back.

use super::types::{get_all_from_native, get_all_to_native, get_from_native, get_local_name};
use super::types::{get_member_type, get_to_native, get_type_name, get_variant_name};
use super::{finish_file, get_c_type, start_file, write_docs};
use crate::abi::{Abi, Enum, Field, Pass, Struct, ValueType};
use crate::languages::code::Code;
use crate::languages::names::get_variant_words;
use crate::languages::plan::get_fields_counted_by;

/// The file of the structs of the ABI.
pub fn write_structs(abi: &Abi) -> String {
    let mut code = start_file(abi);
    for item in &abi.structs {
        write_struct(&mut code, abi, item);
    }
    finish_file(code)
}

fn write_struct(code: &mut Code, abi: &Abi, item: &Struct) {
    write_docs(code, &item.docs);
    code.open(&format!(
        "struct {}: Equatable {{",
        get_type_name(abi, &item.name)
    ));
    write_fields(code, abi, item);
    if item.is_input {
        code.line("");
        write_make_native(code, abi, item);
    }
    if item.is_output {
        code.line("");
        write_read(code, abi, item);
    }
    code.close("}");
    code.line("");
}

/// Writes a field for each but the lengths, which the arrays themselves carry.
fn write_fields(code: &mut Code, abi: &Abi, item: &Struct) {
    for field in &item.fields {
        if field.pass == Pass::Length {
            continue;
        }
        write_docs(code, &field.docs);
        code.line(&format!(
            "var {}: {} = {}",
            get_local_name(&field.name),
            get_member_type(abi, &field.value, &field.pass),
            get_default(abi, field)
        ));
    }
}

/// What a field is if it is left out: 0 in C.
fn get_default(abi: &Abi, field: &Field) -> String {
    let one = get_default_value(abi, &field.value);
    match &field.pass {
        Pass::Optional => "nil".to_owned(),
        Pass::Array { .. }
        | Pass::FixedArray {
            length: Some(_), ..
        } => "[]".to_owned(),
        Pass::FixedArray { size, length: None } => {
            format!("Array(repeating: {one}, count: {size})")
        }
        _ => one,
    }
}

fn get_default_value(abi: &Abi, value: &ValueType) -> String {
    match value {
        ValueType::Bool => "false".to_owned(),
        ValueType::Text | ValueType::OwnedText | ValueType::Handle(_) => "nil".to_owned(),
        ValueType::Struct(name) => format!("{}()", get_type_name(abi, name)),
        ValueType::Enum(name) => {
            let found = abi.enums.iter().find(|item| item.name == *name);
            format!(
                ".{}",
                found.map_or_else(String::new, |item| get_first_variant(abi, item))
            )
        }
        _ => "0".to_owned(),
    }
}

fn get_first_variant(abi: &Abi, item: &Enum) -> String {
    let variants = get_variant_words(abi, item);
    variants
        .first()
        .map_or_else(String::new, |words| get_variant_name(words))
}

fn write_make_native(code: &mut Code, abi: &Abi, item: &Struct) {
    let native = get_c_type(abi, &item.name);
    code.open(&format!(
        "func makeNative(_ arena: Arena) throws -> {native} {{"
    ));
    code.line(&format!("var native = {native}()"));
    for field in &item.fields {
        write_field_copy(code, item, field);
    }
    code.line("return native");
    code.close("}");
}

fn write_field_copy(code: &mut Code, item: &Struct, field: &Field) {
    let source = get_local_name(&field.name);
    let target = format!("native.{}", field.name);
    let all = get_all_to_native(&field.value, &source);
    code.line(&match &field.pass {
        Pass::Optional => format!("{target} = arena.copyOptional({all})"),
        Pass::Array { .. } => format!("{target} = arena.copyArray({all})"),
        Pass::FixedArray { length: None, .. } => {
            format!("try copyInPlace({all}, to: &{target}, isWhole: true)")
        }
        Pass::FixedArray { .. } => format!("try copyInPlace({all}, to: &{target}, isWhole: false)"),
        Pass::Length => {
            let lengths: Vec<String> = (get_fields_counted_by(&item.fields, &field.name).iter())
                .map(|array| format!("{}.count", get_local_name(array)))
                .collect();
            format!(
                "{target} = try getLength(\"{}\", [{}])",
                field.name,
                lengths.join(", ")
            )
        }
        _ => format!("{target} = {}", get_to_native(&field.value, &source)),
    });
}

fn write_read(code: &mut Code, abi: &Abi, item: &Struct) {
    let name = get_type_name(abi, &item.name);
    code.open(&format!(
        "static func read(_ native: {}) -> {name} {{",
        get_c_type(abi, &item.name)
    ));
    code.line(&format!("var value = {name}()"));
    for field in &item.fields {
        if field.pass != Pass::Length {
            let read = get_field_read(abi, field);
            code.line(&format!("value.{} = {read}", get_local_name(&field.name)));
        }
    }
    code.line("return value");
    code.close("}");
}

/// The expression of a field's value, read from the local `native`.
fn get_field_read(abi: &Abi, field: &Field) -> String {
    let source = format!("native.{}", field.name);
    let values = match &field.pass {
        Pass::Array { length } => format!("readArray({source}, native.{length})"),
        Pass::FixedArray { length: None, .. } => format!("readInPlace({source})"),
        Pass::FixedArray {
            length: Some(length),
            ..
        } => format!("Array(readInPlace({source}).prefix(Int(native.{length})))"),
        Pass::Optional => {
            let one = get_from_native(abi, &field.value, "$0.pointee");
            return format!("{source}.map {{ {one} }}");
        }
        _ => return get_from_native(abi, &field.value, &source),
    };
    get_all_from_native(abi, &field.value, &values)
}
