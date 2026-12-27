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

//! The file of the structs: a class for each struct of the ABI, and how it becomes the bytes C has for it
//! and is read from them.

use super::types::get_type_name;
use super::types::{get_byte_count, get_copy, get_element_format, get_from_native};
use super::types::{get_local_name, get_pack_name, get_read_all, get_read_name, get_to_native};
use super::{INDENT, finish_module, open_module, write_docs};
use crate::abi::{Abi, Field, Pass, Struct, ValueType};
use crate::error::Result;
use crate::languages::code::Code;
use crate::languages::layout::get_struct_layout;
use crate::languages::names::get_variant_words;
use crate::languages::plan::get_fields_counted_by;

/// The file of the structs of the ABI.
pub fn write_structs(abi: &Abi) -> Result<String> {
    let mut code = Code::new(INDENT);
    code.line("require_relative 'enums'");
    code.line("require_relative 'runtime'");
    code.line("");
    open_module(&mut code, abi);
    for item in &abi.structs {
        write_struct(&mut code, abi, item);
        if item.is_input {
            write_pack(&mut code, abi, item)?;
        }
        if item.is_output {
            write_read(&mut code, abi, item)?;
        }
    }
    Ok(finish_module(code))
}

/// Writes the class. What is left out of one is nil, which is 0 in C.
fn write_struct(code: &mut Code, abi: &Abi, item: &Struct) {
    write_docs(code, &item.docs);
    code.open(&format!("{} = Struct.new(", get_type_name(abi, &item.name)));
    for field in &item.fields {
        if field.pass != Pass::Length {
            write_docs(code, &field.docs);
            code.line(&format!(":{},", field.name.trim_end_matches('_')));
        }
    }
    code.line("keyword_init: true");
    code.close(")");
    code.line("");
}

/// What `pack` and `unpack` are told of the fields: a letter for each, and the bytes between them.
fn get_struct_format(abi: &Abi, item: &Struct) -> Result<String> {
    let layout = get_struct_layout(abi, item)?;
    let mut format = String::new();
    for (field, padding) in item.fields.iter().zip(layout.paddings) {
        format.push_str(&match (&field.pass, &field.value) {
            (Pass::FixedArray { size, .. }, value) => {
                format!("a{}", size * get_byte_count(abi, value)?)
            }
            (Pass::Value | Pass::Length, value) => get_element_format(abi, value)?,
            _ => "J".to_owned(),
        });
        if padding > 0 {
            format.push_str(&format!("x{padding}"));
        }
    }
    Ok(format)
}

fn write_pack(code: &mut Code, abi: &Abi, item: &Struct) -> Result<()> {
    let name = get_type_name(abi, &item.name);
    code.line(&format!("# What C has for {name}, as bytes."));
    code.open(&format!(
        "def self.{}(item, arena)",
        get_pack_name(abi, &item.name)
    ));
    code.line(&format!("item ||= {name}.new"));
    code.line(&format!(
        "raise TypeError, \"expected {name}, not #{{item.class}}\" unless item.is_a?({name})"
    ));
    code.line("");
    code.open("[");
    for field in &item.fields {
        code.line(&format!("{},", get_field_to_native(abi, item, field)?));
    }
    code.close(&format!("].pack('{}')", get_struct_format(abi, item)?));
    code.close("end");
    code.line("");
    Ok(())
}

fn get_field_to_native(abi: &Abi, item: &Struct, field: &Field) -> Result<String> {
    let get_member = |name: &str| format!("item.{}", name.trim_end_matches('_'));
    let source = get_member(&field.name);
    let name = &field.name;
    Ok(match &field.pass {
        Pass::Optional => get_copy(abi, &field.value, &format!("[{source}].compact"), name),
        Pass::Array { .. } => get_copy(abi, &field.value, &format!("({source} || [])"), name),
        Pass::FixedArray { size, length } => format!(
            "pack_in_place({source}, {size}, '{}', '{name}', is_whole: {}) {{ |value| {} }}",
            get_element_format(abi, &field.value)?,
            length.is_none(),
            get_to_native(abi, &field.value, "value", name)
        ),
        Pass::Length => {
            let arrays = get_fields_counted_by(&item.fields, name);
            let arrays: Vec<String> = arrays.iter().map(|array| get_member(array)).collect();
            format!("get_length('{name}', {})", arrays.join(", "))
        }
        _ => {
            let given = match get_zero(abi, &field.value) {
                Some(zero) => format!("({source} || {zero})"),
                None => source,
            };
            get_to_native(abi, &field.value, &given, name)
        }
    })
}

/// What a value is if it is left out, unless nil says it already.
fn get_zero(abi: &Abi, value: &ValueType) -> Option<String> {
    match value {
        ValueType::Bool
        | ValueType::Text
        | ValueType::OwnedText
        | ValueType::Struct(_)
        | ValueType::Handle(_) => None,
        ValueType::Enum(name) => {
            let item = abi.enums.iter().find(|item| item.name == *name)?;
            let first = get_variant_words(abi, item).into_iter().next()?;
            Some(format!(":{}", first.join("_")))
        }
        _ => Some("0".to_owned()),
    }
}

fn write_read(code: &mut Code, abi: &Abi, item: &Struct) -> Result<()> {
    let name = get_type_name(abi, &item.name);
    let locals: Vec<String> = (item.fields.iter())
        .map(|field| get_local_name(&field.name))
        .collect();
    code.line(&format!("# Makes {name} of the bytes C has for it."));
    code.open(&format!(
        "def self.{}(bytes)",
        get_read_name(abi, &item.name)
    ));
    code.line(&format!(
        "{} = bytes.unpack('{}')",
        // A name alone would take the list itself.
        if locals.len() == 1 {
            format!("{},", locals[0])
        } else {
            locals.join(", ")
        },
        get_struct_format(abi, item)?
    ));
    code.open(&format!("{name}.new("));
    for field in &item.fields {
        if field.pass != Pass::Length {
            let read = get_field_from_native(abi, field)?;
            code.line(&format!("{}: {read},", field.name.trim_end_matches('_')));
        }
    }
    code.close(")");
    code.close("end");
    code.line("");
    Ok(())
}

fn get_field_from_native(abi: &Abi, field: &Field) -> Result<String> {
    let source = get_local_name(&field.name);
    Ok(match &field.pass {
        Pass::Optional => format!("{}.first", get_read_all(abi, &field.value, &source, "1")?),
        Pass::Array { length } => {
            get_read_all(abi, &field.value, &source, &get_local_name(length))?
        }
        Pass::FixedArray { size, length } => {
            let first = match length {
                Some(length) => format!(".first({})", get_local_name(length)),
                None => String::new(),
            };
            let read = get_from_native(abi, &field.value, "value");
            format!(
                "{source}.unpack('{}' * {size}){first}.map {{ |value| {read} }}",
                get_element_format(abi, &field.value)?
            )
        }
        _ => get_from_native(abi, &field.value, &source),
    })
}
