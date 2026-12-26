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

//! The Java type of each value of the ABI, where C reads it and where a user does, and the
//! code that reads and writes one in memory.

use crate::abi::{Pass, ValueType};
use crate::error::{Error, Result};
use crate::languages::names::{split_words, to_camel_case};

/// The words Java keeps for itself, and the locals the generated code has, any of which a
/// parameter of the ABI may be named.
const TAKEN_NAMES: [&str; 56] = [
    "abstract",
    "arena",
    "assert",
    "boolean",
    "break",
    "byte",
    "case",
    "catch",
    "char",
    "class",
    "const",
    "continue",
    "default",
    "do",
    "double",
    "else",
    "enum",
    "extends",
    "false",
    "final",
    "finally",
    "float",
    "for",
    "goto",
    "i",
    "if",
    "implements",
    "import",
    "instanceof",
    "int",
    "interface",
    "long",
    "native",
    "new",
    "null",
    "package",
    "private",
    "protected",
    "public",
    "return",
    "short",
    "static",
    "strictfp",
    "super",
    "switch",
    "synchronized",
    "this",
    "throw",
    "throws",
    "transient",
    "true",
    "try",
    "uses",
    "void",
    "volatile",
    "while",
];

/// The type a value has where it is passed to C by value, or returned by it.
pub fn get_native_type(value: &ValueType) -> &'static str {
    match value {
        ValueType::Bool => "boolean",
        ValueType::U8 => "byte",
        ValueType::U16 => "short",
        ValueType::U32 | ValueType::I32 | ValueType::Enum(_) => "int",
        ValueType::I64 | ValueType::U64 | ValueType::Usize => "long",
        ValueType::F64 => "double",
        ValueType::Text | ValueType::OwnedText | ValueType::Handle(_) | ValueType::Struct(_) => {
            "MemorySegment"
        }
    }
}

/// The layout a value has in memory, as Java names it. A struct has its own: `get_layout`
/// is for what `get` and `set` take.
pub fn get_layout(value: &ValueType) -> String {
    match value {
        ValueType::Bool => "JAVA_BOOLEAN".to_owned(),
        ValueType::U8 => "JAVA_BYTE".to_owned(),
        ValueType::U16 => "JAVA_SHORT".to_owned(),
        ValueType::U32 | ValueType::I32 | ValueType::Enum(_) => "JAVA_INT".to_owned(),
        ValueType::I64 | ValueType::U64 | ValueType::Usize => "JAVA_LONG".to_owned(),
        ValueType::F64 => "JAVA_DOUBLE".to_owned(),
        ValueType::Text | ValueType::OwnedText | ValueType::Handle(_) => "ADDRESS".to_owned(),
        ValueType::Struct(name) => format!("{name}.LAYOUT"),
    }
}

/// The bytes one value takes, as a Java expression.
pub fn get_size(value: &ValueType) -> String {
    match value {
        ValueType::Bool | ValueType::U8 => "1L".to_owned(),
        ValueType::U16 => "2L".to_owned(),
        ValueType::U32 | ValueType::I32 | ValueType::Enum(_) => "4L".to_owned(),
        ValueType::Struct(name) => format!("{name}.SIZE"),
        _ => "8L".to_owned(),
    }
}

/// The multiple of bytes one value starts at, as a Java expression.
pub fn get_alignment(value: &ValueType) -> String {
    match value {
        ValueType::Struct(name) => format!("{name}.ALIGNMENT"),
        _ => get_size(value),
    }
}

/// The type a value has for a user of the wrapper. Java has no unsigned numbers, so one
/// that may not fit the signed type of its size takes the next.
pub fn get_managed_type(value: &ValueType) -> String {
    match value {
        ValueType::Bool => "boolean".to_owned(),
        ValueType::U8 | ValueType::U16 | ValueType::I32 => "int".to_owned(),
        ValueType::U32 | ValueType::I64 | ValueType::U64 | ValueType::Usize => "long".to_owned(),
        ValueType::F64 => "double".to_owned(),
        ValueType::Text | ValueType::OwnedText => "String".to_owned(),
        ValueType::Enum(name) | ValueType::Struct(name) | ValueType::Handle(name) => name.clone(),
    }
}

/// The type of a parameter, a result or a field of a record, by how it carries its values.
/// A value that may be left out is an object, which may be null.
pub fn get_managed_member_type(value: &ValueType, pass: &Pass) -> String {
    let managed = get_managed_type(value);
    match pass {
        Pass::Value | Pass::Out | Pass::Length | Pass::OutLength => managed,
        Pass::Optional => match managed.as_str() {
            "boolean" => "Boolean".to_owned(),
            "int" => "Integer".to_owned(),
            "long" => "Long".to_owned(),
            "double" => "Double".to_owned(),
            _ => managed,
        },
        Pass::Array { .. } | Pass::FixedArray { .. } | Pass::OutArray { .. } => {
            format!("{managed}[]")
        }
    }
}

/// The expression that turns a user's value into what C takes by value. Memory it needs is
/// taken from the local `arena`.
pub fn to_native(value: &ValueType, managed: &str) -> Result<String> {
    Ok(match value {
        ValueType::U8 => format!("Memory.toU8({managed})"),
        ValueType::U16 => format!("Memory.toU16({managed})"),
        ValueType::U32 => format!("Memory.toU32({managed})"),
        ValueType::Text | ValueType::OwnedText => format!("Memory.text(arena, {managed})"),
        ValueType::Enum(_) => format!("{managed}.value"),
        ValueType::Struct(_) | ValueType::Handle(_) => return Err(get_unwritten_error(value)),
        _ => managed.to_owned(),
    })
}

/// The expression that turns what C returned or wrote into a user's value.
pub fn from_native(value: &ValueType, native: &str) -> Result<String> {
    Ok(match value {
        ValueType::U8 => format!("Byte.toUnsignedInt({native})"),
        ValueType::U16 => format!("Short.toUnsignedInt({native})"),
        ValueType::U32 => format!("Integer.toUnsignedLong({native})"),
        ValueType::Text => format!("Memory.readText({native})"),
        ValueType::OwnedText => format!("takeText({native})"),
        ValueType::Enum(name) => format!("{name}.of({native})"),
        ValueType::Handle(name) => format!("new {name}({native})"),
        ValueType::Struct(_) => return Err(get_unwritten_error(value)),
        _ => native.to_owned(),
    })
}

/// The statement that writes a user's value to `memory` at `offset`.
pub fn write_value(value: &ValueType, memory: &str, offset: &str, managed: &str) -> Result<String> {
    if let ValueType::Struct(_) = value {
        return Ok(format!("{managed}.write({memory}, {offset}, arena);"));
    }
    let native = to_native(value, managed)?;
    let layout = get_layout(value);
    Ok(format!("{memory}.set({layout}, {offset}, {native});"))
}

/// The expression that reads a user's value from `memory` at `offset`.
pub fn read_value(value: &ValueType, memory: &str, offset: &str) -> Result<String> {
    if let ValueType::Struct(name) = value {
        return Ok(format!("{name}.read({memory}, {offset})"));
    }
    let layout = get_layout(value);
    from_native(value, &format!("{memory}.get({layout}, {offset})"))
}

/// The name of a parameter, a field of a record or a local: `relTime` for `rel_time`, and
/// `default_` for `default`.
pub fn get_local_name(name: &str) -> String {
    let local = to_camel_case(&split_words(name));
    if TAKEN_NAMES.contains(&local.as_str()) {
        return format!("{local}_");
    }
    local
}

/// The name of the local that holds what C reads or writes for a parameter or a field.
pub fn get_native_local_name(name: &str) -> String {
    format!("{}Native", to_camel_case(&split_words(name)))
}

fn get_unwritten_error(value: &ValueType) -> Error {
    Error::new(format!(
        "Java: {value:?} inside a struct or an array, or returned by value, is not written yet"
    ))
}
