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

use super::types::{get_c_field_name, get_field_name, get_from_native, get_item_from_native};
use super::types::{get_item_to_native, get_member_type, get_to_native, get_type_name};
use super::{Member, start_file, write_docs, write_members};
use crate::abi::{Abi, Field, Pass, Struct};
use crate::languages::code::Code;
use crate::languages::plan::get_fields_counted_by;

/// The file of the structs of the ABI.
pub fn write_structs(abi: &Abi) -> String {
    let mut code = start_file(abi);
    for item in &abi.structs {
        write_struct(&mut code, abi, item);
        if item.is_input {
            write_to_native(&mut code, abi, item);
        }
        if item.is_output {
            write_read(&mut code, abi, item);
        }
    }
    code.finish()
}

/// Writes a struct with a field for each but the lengths, which the arrays themselves carry.
fn write_struct(code: &mut Code, abi: &Abi, item: &Struct) {
    let mut members = Vec::new();
    for field in &item.fields {
        if field.pass != Pass::Length {
            members.push(Member {
                docs: field.docs.clone(),
                name: get_field_name(&field.name),
                rest: get_member_type(abi, &field.value, &field.pass),
            });
        }
    }
    write_docs(code, &item.docs);
    code.open(&format!(
        "type {} struct {{",
        get_type_name(abi, &item.name)
    ));
    write_members(code, &members);
    code.close("}");
    code.line("");
}

fn write_to_native(code: &mut Code, abi: &Abi, item: &Struct) {
    code.open(&format!(
        "func (value {}) toNative(call *call) C.{} {{",
        get_type_name(abi, &item.name),
        item.name
    ));
    code.line(&format!("var native C.{}", item.name));
    for field in &item.fields {
        write_field_copy(code, abi, item, field);
    }
    code.line("return native");
    code.close("}");
    code.line("");
}

fn write_field_copy(code: &mut Code, abi: &Abi, item: &Struct, field: &Field) {
    let name = &field.name;
    let source = format!("value.{}", get_field_name(name));
    let target = format!("native.{}", get_c_field_name(name));
    let convert = get_item_to_native(abi, &field.value, name);
    code.line(&match &field.pass {
        Pass::Optional => format!("{target} = copyOptional(call, {source}, {convert})"),
        Pass::Array { .. } => format!("{target} = copyAll(call, {source}, {convert})"),
        Pass::FixedArray { length: None, .. } => {
            format!("copyInto({target}[:], {source}[:], {convert})")
        }
        Pass::FixedArray { .. } => {
            format!("copyAtMost(call, \"{name}\", {target}[:], {source}, {convert})")
        }
        Pass::Length => {
            let lengths: Vec<String> = (get_fields_counted_by(&item.fields, name).iter())
                .map(|array| format!("len(value.{})", get_field_name(array)))
                .collect();
            format!("{target} = call.length(\"{name}\", {})", lengths.join(", "))
        }
        _ => format!("{target} = {}", get_to_native(&field.value, name, &source)),
    });
}

fn write_read(code: &mut Code, abi: &Abi, item: &Struct) {
    let name = get_type_name(abi, &item.name);
    code.open(&format!(
        "func read{name}(native C.{}) {name} {{",
        item.name
    ));
    code.line(&format!("var value {name}"));
    for field in &item.fields {
        if field.pass != Pass::Length {
            write_field_read(code, abi, field);
        }
    }
    code.line("return value");
    code.close("}");
    code.line("");
}

fn write_field_read(code: &mut Code, abi: &Abi, field: &Field) {
    let source = format!("native.{}", get_c_field_name(&field.name));
    let target = format!("value.{}", get_field_name(&field.name));
    let convert = get_item_from_native(abi, &field.value);
    code.line(&match &field.pass {
        Pass::Optional => format!("{target} = readOptional({source}, {convert})"),
        Pass::Array { length } => {
            let count = get_c_field_name(length);
            format!("{target} = readAll({source}, native.{count}, {convert})")
        }
        Pass::FixedArray { length: None, .. } => {
            format!("copyInto({target}[:], {source}[:], {convert})")
        }
        Pass::FixedArray {
            length: Some(length),
            ..
        } => {
            let count = get_c_field_name(length);
            format!("{target} = readAll(&{source}[0], native.{count}, {convert})")
        }
        _ => format!("{target} = {}", get_from_native(abi, &field.value, &source)),
    });
}
