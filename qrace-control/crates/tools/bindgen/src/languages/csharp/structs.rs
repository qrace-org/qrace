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

//! `Structs.cs`: a record for each struct, which copies itself to what C reads and is
//! read from what C wrote.

use super::arrays::{write_array_from_native, write_array_to_native, write_loop};
use super::types::{from_native, get_managed_member_type, get_managed_type, get_native_local_name};
use super::types::{get_native_field_name, get_property_name, to_native};
use super::{Context, start_file, write_docs};
use crate::abi::{Field, Pass, Struct, ValueType};
use crate::error::Result;
use crate::languages::code::Code;
use crate::languages::plan::get_fields_counted_by;

/// The file of the records, one for each struct of the ABI.
pub fn write_structs(context: &Context) -> Result<String> {
    let mut code = start_file(context);
    for item in &context.abi.structs {
        write_docs(&mut code, &item.docs);
        code.line(&format!("public sealed record {}", item.name));
        code.open("{");
        for field in &item.fields {
            write_property(&mut code, field);
        }
        if item.is_input {
            write_to_native(&mut code, item)?;
        }
        if item.is_output {
            write_from_native(&mut code, item)?;
        }
        code.close("}");
        code.line("");
    }
    Ok(code.finish())
}

/// A property for each field but the lengths, which the arrays themselves carry.
fn write_property(code: &mut Code, field: &Field) {
    if field.pass == Pass::Length {
        return;
    }
    write_docs(code, &field.docs);
    let managed = get_managed_member_type(&field.value, &field.pass);
    let name = get_property_name(&field.name);
    let default = match (&field.pass, &field.value) {
        (Pass::Array { .. } | Pass::FixedArray { .. }, _) => " = [];",
        (Pass::Value, ValueType::Struct(_)) => " = new();",
        _ => "",
    };
    code.line(&format!(
        "public {managed} {name} {{ get; init; }}{default}"
    ));
    code.line("");
}

fn write_to_native(code: &mut Code, item: &Struct) -> Result<()> {
    let native_name = format!("{}Native", item.name);
    code.line(&format!(
        "internal unsafe {native_name} ToNative(Arena arena)"
    ));
    code.open("{");
    code.line(&format!("var native = new {native_name}();"));
    for field in &item.fields {
        write_field_to_native(code, item, field)?;
    }
    code.line("return native;");
    code.close("}");
    code.line("");
    Ok(())
}

fn write_field_to_native(code: &mut Code, item: &Struct, field: &Field) -> Result<()> {
    let property = get_property_name(&field.name);
    let target = format!("native.{}", get_native_field_name(&field.name));
    let local = get_native_local_name(&field.name);
    match &field.pass {
        Pass::Value => {
            code.line(&format!(
                "{target} = {};",
                to_native(&field.value, &property)
            ));
        }
        Pass::Optional => {
            let given = format!("{local}Given");
            let copied = to_native(&field.value, &given);
            code.line(&format!(
                "{target} = {property} is {{ }} {given} ? arena.Value({copied}) : null;"
            ));
        }
        Pass::Array { .. } => {
            write_array_to_native(code, &field.value, &property, &local)?;
            code.line(&format!("{target} = {local};"));
        }
        Pass::FixedArray { size, length } => {
            let is_exact = length.is_none();
            code.line(&format!(
                "Arena.CheckSize(\"{}\", {property}.Length, {size}, isExact: {is_exact});",
                field.name
            ));
            // The fields of an array in place follow one another, so the first is the array.
            code.line(&format!("var {local} = &{target}_0;"));
            write_loop(code, &format!("{property}.Length"));
            let element = to_native(&field.value, &format!("{property}[i]"));
            code.line(&format!("{local}[i] = {element};"));
            code.close("}");
        }
        Pass::Length => {
            let arrays = get_fields_counted_by(&item.fields, &field.name);
            let lengths: Vec<String> = (arrays.iter())
                .map(|array| format!("{}.Length", get_property_name(array)))
                .collect();
            code.line(&format!(
                "{target} = Arena.Length(\"{}\", {});",
                field.name,
                lengths.join(", ")
            ));
        }
        Pass::Required | Pass::Out | Pass::OutArray { .. } | Pass::OutLength => {}
    }
    Ok(())
}

fn write_from_native(code: &mut Code, item: &Struct) -> Result<()> {
    let native_name = format!("{}Native", item.name);
    code.line(&format!(
        "internal static unsafe {} FromNative({native_name} native)",
        item.name
    ));
    code.open("{");
    let mut properties = Vec::new();
    for field in &item.fields {
        if field.pass == Pass::Length {
            continue;
        }
        let local = get_native_local_name(&field.name);
        let read = format!("{local}Read");
        write_field_from_native(code, field, &read)?;
        properties.push(format!("{} = {read},", get_property_name(&field.name)));
    }
    code.line(&format!("return new {}", item.name));
    code.open("{");
    for property in properties {
        code.line(&property);
    }
    code.close("};");
    code.close("}");
    Ok(())
}

/// Reads a field of the local `native` into a new local `read`.
fn write_field_from_native(code: &mut Code, field: &Field, read: &str) -> Result<()> {
    let source = format!("native.{}", get_native_field_name(&field.name));
    match &field.pass {
        Pass::Value => {
            code.line(&format!(
                "var {read} = {};",
                from_native(&field.value, &source)
            ));
        }
        Pass::Optional => {
            let managed = get_managed_member_type(&field.value, &field.pass);
            let value = from_native(&field.value, &format!("*{source}"));
            code.line(&format!(
                "{managed} {read} = {source} == null ? null : {value};"
            ));
        }
        Pass::Array { length } => {
            let count = format!("native.{}", get_native_field_name(length));
            write_array_from_native(code, &field.value, &source, &count, read)?;
        }
        Pass::FixedArray { size, length } => {
            let count = match length {
                Some(length) => {
                    let length = get_native_field_name(length);
                    format!("(int)Math.Min(native.{length}, {size})")
                }
                None => size.to_string(),
            };
            let first = format!("{read}First");
            code.line(&format!("var {first} = &{source}_0;"));
            code.line(&format!(
                "var {read} = new {}[{count}];",
                get_managed_type(&field.value)
            ));
            write_loop(code, &format!("{read}.Length"));
            let element = from_native(&field.value, &format!("{first}[i]"));
            code.line(&format!("{read}[i] = {element};"));
            code.close("}");
        }
        Pass::Required | Pass::Length | Pass::Out | Pass::OutArray { .. } | Pass::OutLength => {}
    }
    Ok(())
}
