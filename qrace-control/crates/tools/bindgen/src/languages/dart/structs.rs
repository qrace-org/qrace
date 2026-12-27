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

use super::types::{get_copy, get_from_native, get_local_name, get_member_type, get_read_all};
use super::types::{get_to_native, get_type_name, get_variant_name};
use super::{INDENT, write_docs};
use crate::abi::{Abi, Field, Pass, Struct, ValueType};
use crate::languages::code::Code;
use crate::languages::names::get_variant_words;
use crate::languages::plan::get_fields_counted_by;

/// The file of the structs of the ABI.
pub fn write_structs(abi: &Abi) -> String {
    let mut code = Code::new(INDENT);
    code.line("import 'dart:ffi';");
    code.line("");
    if has_enum(abi) {
        code.line("import 'enums.dart';");
    }
    code.line("import 'native.dart' as native;");
    code.line("import 'runtime.dart';");
    code.line("");
    for item in &abi.structs {
        write_struct(&mut code, abi, item);
    }
    code.finish()
}

/// Whether a struct has an enum in it. Dart warns of a file that is imported for nothing.
fn has_enum(abi: &Abi) -> bool {
    let mut fields = abi.structs.iter().flat_map(|item| &item.fields);
    fields.any(|field| matches!(field.value, ValueType::Enum(_)))
}

fn write_struct(code: &mut Code, abi: &Abi, item: &Struct) {
    let name = get_type_name(abi, &item.name);
    write_docs(code, &item.docs);
    code.open(&format!("final class {name} {{"));
    write_constructor(code, abi, item, &name);
    write_fields(code, abi, item);
    if item.is_input {
        write_copies(code, abi, item, &name);
    }
    if item.is_output {
        write_read(code, abi, item, &name);
    }
    code.close("}");
    code.line("");
}

fn write_constructor(code: &mut Code, abi: &Abi, item: &Struct, name: &str) {
    code.open(&format!("const {name}({{"));
    for field in get_given_fields(item) {
        let field_name = get_local_name(&field.name);
        code.line(&match get_default(abi, field) {
            Some(default) => format!("this.{field_name} = {default},"),
            None => format!("this.{field_name},"),
        });
    }
    code.close("});");
    code.line("");
}

fn write_fields(code: &mut Code, abi: &Abi, item: &Struct) {
    for field in get_given_fields(item) {
        write_docs(code, &field.docs);
        let field_type = get_member_type(abi, &field.value, &field.pass);
        code.line(&format!(
            "final {field_type} {};",
            get_local_name(&field.name)
        ));
    }
    code.line("");
}

/// The fields but for the lengths, which the lists themselves carry.
fn get_given_fields(item: &Struct) -> impl Iterator<Item = &Field> {
    item.fields
        .iter()
        .filter(|field| field.pass != Pass::Length)
}

/// What a field is if it is left out: 0 in C. None is Dart's own `null`.
fn get_default(abi: &Abi, field: &Field) -> Option<String> {
    let one = get_default_value(abi, &field.value);
    match &field.pass {
        Pass::Optional => None,
        Pass::Array { .. }
        | Pass::FixedArray {
            length: Some(_), ..
        } => Some("const []".to_owned()),
        Pass::FixedArray { size, length: None } => {
            let zero = one.unwrap_or_else(|| "null".to_owned());
            let zeros = vec![zero; usize::try_from(*size).unwrap_or(0)];
            Some(format!("const [{}]", zeros.join(", ")))
        }
        _ => one,
    }
}

fn get_default_value(abi: &Abi, value: &ValueType) -> Option<String> {
    match value {
        ValueType::Bool => Some("false".to_owned()),
        ValueType::Text | ValueType::OwnedText | ValueType::Handle(_) => None,
        ValueType::Struct(name) => Some(format!("const {}()", get_type_name(abi, name))),
        ValueType::Enum(name) => {
            let item = abi.enums.iter().find(|item| item.name == *name)?;
            let first = get_variant_words(abi, item).into_iter().next()?;
            Some(format!(
                "{}.{}",
                get_type_name(abi, name),
                get_variant_name(&first)
            ))
        }
        _ => Some("0".to_owned()),
    }
}

/// Writes how one is copied into a struct of C, and how a list of them is copied for C to read.
fn write_copies(code: &mut Code, abi: &Abi, item: &Struct, name: &str) {
    code.open(&format!(
        "void copyTo(native.{name} target, Arena arena) {{"
    ));
    for field in &item.fields {
        write_field_copy(code, abi, item, field);
    }
    code.close("}");
    code.line("");
    code.open(&format!(
        "static Pointer<native.{name}> copyAll(List<{name}> items, Arena arena) {{"
    ));
    code.open("if (items.isEmpty) {");
    code.line("return nullptr;");
    code.close("}");
    code.line(&format!("final copy = arena<native.{name}>(items.length);"));
    code.open("for (final (index, item) in items.indexed) {");
    code.line("item.copyTo((copy + index).ref, arena);");
    code.close("}");
    code.line("return copy;");
    code.close("}");
    code.line("");
}

fn write_field_copy(code: &mut Code, abi: &Abi, item: &Struct, field: &Field) {
    let local = get_local_name(&field.name);
    let source = format!("this.{local}");
    let target = format!("target.{local}");
    let name = &field.name;
    match (&field.pass, &field.value) {
        (Pass::Optional, value) => {
            let copy = get_copy(abi, value, &format!("[?{source}]"), name);
            code.line(&format!("{target} = {copy};"));
        }
        (Pass::Array { .. }, value) => {
            code.line(&format!(
                "{target} = {};",
                get_copy(abi, value, &source, name)
            ));
        }
        (Pass::FixedArray { size, length }, value) => {
            code.line(&format!(
                "checkFits({source}.length, {size}, '{name}', isWhole: {});",
                length.is_none()
            ));
            code.open(&format!("for (final (index, item) in {source}.indexed) {{"));
            code.line(&match value {
                ValueType::Struct(_) => format!("item.copyTo({target}[index], arena);"),
                _ => format!(
                    "{target}[index] = {};",
                    get_to_native(abi, value, "item", name)
                ),
            });
            code.close("}");
        }
        (Pass::Length, _) => {
            let lengths: Vec<String> = (get_fields_counted_by(&item.fields, name).iter())
                .map(|array| format!("this.{}.length", get_local_name(array)))
                .collect();
            let lengths = lengths.join(", ");
            code.line(&format!("{target} = getLength('{name}', [{lengths}]);"));
        }
        (_, ValueType::Struct(_)) => code.line(&format!("{source}.copyTo({target}, arena);")),
        (_, value) => {
            code.line(&format!(
                "{target} = {};",
                get_to_native(abi, value, &source, name)
            ));
        }
    }
}

fn write_read(code: &mut Code, abi: &Abi, item: &Struct, name: &str) {
    code.open(&format!("static {name} read(native.{name} source) {{"));
    code.open(&format!("return {name}("));
    for field in get_given_fields(item) {
        let read = get_field_read(abi, field);
        code.line(&format!("{}: {read},", get_local_name(&field.name)));
    }
    code.close(");");
    code.close("}");
}

fn get_field_read(abi: &Abi, field: &Field) -> String {
    let source = format!("source.{}", get_local_name(&field.name));
    let get_count = |length: &str| format!("source.{}", get_local_name(length));
    match &field.pass {
        Pass::Optional => {
            let one = match field.value {
                ValueType::Struct(_) => format!("{source}.ref"),
                _ => format!("{source}[0]"),
            };
            let read = get_from_native(abi, &field.value, &one);
            format!("{source} == nullptr ? null : {read}")
        }
        Pass::Array { length } => get_read_all(abi, &field.value, &source, &get_count(length)),
        Pass::FixedArray { size, length } => {
            let count = length
                .as_ref()
                .map_or(size.to_string(), |length| get_count(length));
            let read = get_from_native(abi, &field.value, &format!("{source}[index]"));
            format!("List.generate({count}, (index) => {read})")
        }
        _ => get_from_native(abi, &field.value, &source),
    }
}
