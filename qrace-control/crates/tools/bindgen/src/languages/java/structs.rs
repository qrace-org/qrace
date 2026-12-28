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

//! A record for each struct, which writes itself to the memory C reads and is read from the
//! memory C wrote, field by field at the offsets C has them at.

use super::arrays::{write_array_from_native, write_array_to_native, write_loop};
use super::types::{get_alignment, get_layout, get_local_name, get_managed_member_type};
use super::types::{get_managed_type, get_native_local_name, get_size, read_value, write_value};
use super::{Context, start_file, write_docs};
use crate::abi::{Field, Pass, Struct};
use crate::error::Result;
use crate::languages::code::Code;
use crate::languages::layout::{StructLayout, get_field_offset, get_struct_layout};
use crate::languages::plan::get_fields_counted_by;

/// The file of a struct's record.
pub fn write_struct(context: &Context, item: &Struct) -> Result<String> {
    let layout = get_struct_layout(context.abi, item)?;
    let mut code = start_file(context);
    write_docs(&mut code, &get_record_docs(item));
    let fields: Vec<String> = (item.fields.iter())
        .filter(|field| field.pass != Pass::Length)
        .map(|field| {
            let managed = get_managed_member_type(&field.value, &field.pass);
            format!("{managed} {}", get_local_name(&field.name))
        })
        .collect();
    code.open(&format!(
        "public record {}({}) {{",
        item.name,
        fields.join(", ")
    ));
    write_layout(&mut code, item, &layout);
    if item.is_input {
        write_to_native(&mut code, item, &layout)?;
    }
    if item.is_output {
        write_from_native(&mut code, item, &layout)?;
    }
    code.close("}");
    Ok(code.finish())
}

/// The docs of the struct, then of each field as a parameter of the record.
fn get_record_docs(item: &Struct) -> String {
    let mut docs = item.docs.clone();
    for field in &item.fields {
        if field.pass == Pass::Length || field.docs.is_empty() {
            continue;
        }
        let name = get_local_name(&field.name);
        let text = field.docs.replace('\n', " ");
        docs.push_str(&format!("\n@param {name} {text}"));
    }
    docs.trim().to_owned()
}

/// The struct as C lays it out, which a function that takes one by value is declared with.
fn write_layout(code: &mut Code, item: &Struct, layout: &StructLayout) {
    let mut members = Vec::new();
    for (field, padding) in item.fields.iter().zip(&layout.paddings) {
        members.push(match &field.pass {
            Pass::Value => get_layout(&field.value),
            Pass::FixedArray { size, .. } => {
                let element = get_layout(&field.value);
                format!("MemoryLayout.sequenceLayout({size}, {element})")
            }
            Pass::Length => "JAVA_LONG".to_owned(),
            _ => "ADDRESS".to_owned(),
        });
        if *padding > 0 {
            members.push(format!("MemoryLayout.paddingLayout({padding})"));
        }
    }
    code.line("static final MemoryLayout LAYOUT = MemoryLayout.structLayout(");
    code.line(&format!("    {});", members.join(",\n        ")));
    code.line("static final long SIZE = LAYOUT.byteSize();");
    code.line("static final long ALIGNMENT = LAYOUT.byteAlignment();");
}

fn write_to_native(code: &mut Code, item: &Struct, layout: &StructLayout) -> Result<()> {
    code.line("");
    code.line("/** Writes this where C reads it. What it points to lives as long as the arena. */");
    code.open("void write(MemorySegment memory, long offset, Arena arena) {");
    for (field, field_offset) in item.fields.iter().zip(&layout.offsets) {
        let place = format!("offset + {field_offset}");
        write_field_to_native(code, item, field, &place)?;
    }
    code.close("}");
    Ok(())
}

fn write_field_to_native(code: &mut Code, item: &Struct, field: &Field, place: &str) -> Result<()> {
    // With `this`, a field named as a parameter or a local of `write`, as `offset` is, is
    // still the field.
    let name = format!("this.{}", get_local_name(&field.name));
    let local = get_native_local_name(&field.name);
    match &field.pass {
        Pass::Value => code.line(&write_value(&field.value, "memory", place, &name)?),
        Pass::Optional => {
            let size = get_size(&field.value);
            let alignment = get_alignment(&field.value);
            code.line(&format!("MemorySegment {local} = MemorySegment.NULL;"));
            code.open(&format!("if ({name} != null) {{"));
            code.line(&format!("{local} = arena.allocate({size}, {alignment});"));
            code.line(&write_value(&field.value, &local, "0", &name)?);
            code.close("}");
            code.line(&format!("memory.set(ADDRESS, {place}, {local});"));
        }
        Pass::Array { .. } => {
            write_array_to_native(code, &field.value, &name, &local)?;
            code.line(&format!("memory.set(ADDRESS, {place}, {local});"));
        }
        Pass::FixedArray { size, length } => {
            let is_exact = length.is_none();
            code.line(&format!(
                "Memory.checkSize(\"{}\", {name}.length, {size}, {is_exact});",
                field.name
            ));
            write_loop(code, &format!("{name}.length"));
            let element_place = format!("{place} + i * {}", get_size(&field.value));
            let element = format!("{name}[i]");
            code.line(&write_value(
                &field.value,
                "memory",
                &element_place,
                &element,
            )?);
            code.close("}");
        }
        Pass::Length => {
            let arrays = get_fields_counted_by(&item.fields, &field.name);
            let lengths: Vec<String> = (arrays.iter())
                .map(|array| format!("{}.length", get_local_name(array)))
                .collect();
            code.line(&format!(
                "memory.set(JAVA_LONG, {place}, Memory.length(\"{}\", {}));",
                field.name,
                lengths.join(", ")
            ));
        }
        Pass::Required | Pass::Out | Pass::OutArray { .. } | Pass::OutLength => {}
    }
    Ok(())
}

fn write_from_native(code: &mut Code, item: &Struct, layout: &StructLayout) -> Result<()> {
    code.line("");
    code.line("/** Reads one from where C wrote it, with a copy of all it points to. */");
    code.open(&format!(
        "static {} read(MemorySegment memory, long offset) {{",
        item.name
    ));
    let mut values = Vec::new();
    for (field, field_offset) in item.fields.iter().zip(&layout.offsets) {
        if field.pass == Pass::Length {
            continue;
        }
        let read = format!("{}Read", get_native_local_name(&field.name));
        let place = format!("offset + {field_offset}");
        write_field_from_native(code, item, layout, field, &place, &read)?;
        values.push(read);
    }
    code.line(&format!("return new {}({});", item.name, values.join(", ")));
    code.close("}");
    Ok(())
}

/// Reads the field at `place` into a new local `read`.
fn write_field_from_native(
    code: &mut Code,
    item: &Struct,
    layout: &StructLayout,
    field: &Field,
    place: &str,
    read: &str,
) -> Result<()> {
    let managed = get_managed_member_type(&field.value, &field.pass);
    let get_length = |length: &str| {
        let length_offset = get_field_offset(item, layout, length);
        format!("memory.get(JAVA_LONG, offset + {length_offset})")
    };
    match &field.pass {
        Pass::Value => {
            let value = read_value(&field.value, "memory", place)?;
            code.line(&format!("{managed} {read} = {value};"));
        }
        Pass::Optional => {
            let pointer = format!("{read}Pointer");
            let view = format!("Memory.view({pointer}, {})", get_size(&field.value));
            let value = read_value(&field.value, &view, "0")?;
            code.line(&format!(
                "MemorySegment {pointer} = memory.get(ADDRESS, {place});"
            ));
            code.line(&format!(
                "{managed} {read} = Memory.isNull({pointer}) ? null : {value};"
            ));
        }
        Pass::Array { length } => {
            let pointer = format!("memory.get(ADDRESS, {place})");
            write_array_from_native(code, &field.value, &pointer, &get_length(length), read)?;
        }
        Pass::FixedArray { size, length } => {
            let count = match length {
                Some(length) => format!("(int) Math.min({}, {size})", get_length(length)),
                None => size.to_string(),
            };
            let element_type = get_managed_type(&field.value);
            code.line(&format!("{managed} {read} = new {element_type}[{count}];"));
            write_loop(code, &format!("{read}.length"));
            let element_place = format!("{place} + i * {}", get_size(&field.value));
            let element = read_value(&field.value, "memory", &element_place)?;
            code.line(&format!("{read}[i] = {element};"));
            code.close("}");
        }
        Pass::Required | Pass::Length | Pass::Out | Pass::OutArray { .. } | Pass::OutLength => {}
    }
    Ok(())
}
