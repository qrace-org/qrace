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

//! The types of Go and of cgo that carry the values of the ABI, and the names they have there.

use crate::abi::{Abi, Pass, ValueType};
use crate::languages::names::{escape_name, get_constant_words, get_function_words};
use crate::languages::names::{get_prefix_words, split_words, to_camel_case, to_pascal_case};

/// The names the layer has of its own that start with a capital, and the package of cgo.
const OWN_TYPES: [&str; 3] = ["C", "Error", "Version"];
/// The names that a generated function uses besides those of its parameters.
const OWN_NAMES: [&str; 33] = [
    "bool",
    "call",
    "checkEnum",
    "copyAll",
    "copyAtMost",
    "copyOptional",
    "enum",
    "err",
    "error",
    "failure",
    "false",
    "float64",
    "getLastError",
    "handle",
    "index",
    "int",
    "int32",
    "int64",
    "item",
    "len",
    "newCall",
    "nil",
    "readAll",
    "readOptional",
    "readText",
    "string",
    "takeText",
    "true",
    "uint16",
    "uint32",
    "uint64",
    "uint8",
    "unsafe",
];
/// The words Go keeps for itself, any of which a parameter of the ABI may be named.
const KEYWORDS: [&str; 25] = [
    "break",
    "case",
    "chan",
    "const",
    "continue",
    "default",
    "defer",
    "else",
    "fallthrough",
    "for",
    "func",
    "go",
    "goto",
    "if",
    "import",
    "interface",
    "map",
    "package",
    "range",
    "return",
    "select",
    "struct",
    "switch",
    "type",
    "var",
];

/// The type one value has for a user of the layer.
pub fn get_type(abi: &Abi, value: &ValueType) -> String {
    match value {
        ValueType::Bool => "bool".to_owned(),
        ValueType::U8 => "uint8".to_owned(),
        ValueType::U16 => "uint16".to_owned(),
        ValueType::U32 => "uint32".to_owned(),
        ValueType::I32 => "int32".to_owned(),
        ValueType::I64 => "int64".to_owned(),
        ValueType::U64 => "uint64".to_owned(),
        ValueType::Usize => "int".to_owned(),
        ValueType::F64 => "float64".to_owned(),
        // One that may be left out: Go has no text that is none.
        ValueType::Text => "*string".to_owned(),
        ValueType::OwnedText => "string".to_owned(),
        ValueType::Enum(name) | ValueType::Struct(name) => get_type_name(abi, name),
        ValueType::Handle(name) => format!("*{}", get_type_name(abi, name)),
    }
}

/// The type of one value among several, where a text is never left out.
pub fn get_item_type(abi: &Abi, value: &ValueType) -> String {
    match value {
        ValueType::Text => "string".to_owned(),
        _ => get_type(abi, value),
    }
}

/// The type of a parameter, a result or a field, by how it carries its values.
pub fn get_member_type(abi: &Abi, value: &ValueType, pass: &Pass) -> String {
    let item = get_item_type(abi, value);
    match pass {
        Pass::Value | Pass::Out | Pass::Length | Pass::OutLength => get_type(abi, value),
        Pass::Optional => format!("*{item}"),
        Pass::Required => item,
        Pass::FixedArray { size, length: None } => format!("[{size}]{item}"),
        Pass::Array { .. } | Pass::FixedArray { .. } | Pass::OutArray { .. } => format!("[]{item}"),
    }
}

/// The type cgo has one value as.
pub fn get_c_type(value: &ValueType) -> String {
    match value {
        ValueType::Bool => "C.bool".to_owned(),
        ValueType::U8 => "C.uint8_t".to_owned(),
        ValueType::U16 => "C.uint16_t".to_owned(),
        ValueType::U32 => "C.uint32_t".to_owned(),
        ValueType::I32 => "C.int32_t".to_owned(),
        ValueType::I64 => "C.int64_t".to_owned(),
        ValueType::U64 => "C.uint64_t".to_owned(),
        ValueType::Usize => "C.size_t".to_owned(),
        ValueType::F64 => "C.double".to_owned(),
        ValueType::Text | ValueType::OwnedText => "*C.char".to_owned(),
        ValueType::Enum(name) => format!("C.enum_{name}"),
        ValueType::Struct(name) => format!("C.{name}"),
        ValueType::Handle(name) => format!("*C.{name}"),
    }
}

/// How one value is given to C, from the expression that has it. `name` is what the C ABI calls it,
/// which the error of a value that is refused says.
pub fn get_to_native(value: &ValueType, name: &str, source: &str) -> String {
    match value {
        ValueType::Text | ValueType::OwnedText => format!("call.text(\"{name}\", {source})"),
        ValueType::Usize => format!("call.size(\"{name}\", {source})"),
        ValueType::Struct(_) => format!("{source}.toNative(call)"),
        ValueType::Enum(_) => format!(
            "{}(checkEnum(call, \"{name}\", {source}))",
            get_c_type(value)
        ),
        ValueType::Handle(_) => format!("{source}.native()"),
        _ => format!("{}({source})", get_c_type(value)),
    }
}

/// The function that gives one value of several to C.
pub fn get_item_to_native(abi: &Abi, value: &ValueType, name: &str) -> String {
    let source = match value {
        ValueType::Text => "&item",
        _ => "item",
    };
    format!(
        "func(item {}) {} {{ return {} }}",
        get_item_type(abi, value),
        get_c_type(value),
        get_to_native(value, name, source)
    )
}

/// How one value that C gave is read, from the expression that has it.
pub fn get_from_native(abi: &Abi, value: &ValueType, source: &str) -> String {
    match value {
        ValueType::Text => format!("readText({source})"),
        ValueType::OwnedText => format!("takeText({source})"),
        ValueType::Struct(name) => format!("read{}({source})", get_type_name(abi, name)),
        ValueType::Handle(name) => format!("new{}({source})", get_type_name(abi, name)),
        _ => format!("{}({source})", get_type(abi, value)),
    }
}

/// The function that reads one value of several that C gave.
pub fn get_item_from_native(abi: &Abi, value: &ValueType) -> String {
    let read = match value {
        ValueType::Text => "C.GoString(item)".to_owned(),
        _ => get_from_native(abi, value, "item"),
    };
    format!(
        "func(item {}) {} {{ return {read} }}",
        get_c_type(value),
        get_item_type(abi, value)
    )
}

/// The name of a type without the prefix, which the package stands for: `Line` for `AbcLine`.
pub fn get_type_name(abi: &Abi, name: &str) -> String {
    let prefix = to_pascal_case(&get_prefix_words(abi));
    let short = match name.strip_prefix(&prefix) {
        Some(rest) if rest.starts_with(|letter: char| letter.is_ascii_uppercase()) => rest,
        _ => name,
    };
    escape_name(short.to_owned(), &[&OWN_TYPES])
}

/// The name of a function: `GetLine` for `abc_get_line`.
pub fn get_function_name(abi: &Abi, name: &str) -> String {
    escape_name(
        to_pascal_case(&get_function_words(abi, name)),
        &[&OWN_TYPES],
    )
}

/// The name of a constant: `MaxTags` for `ABC_MAX_TAGS`.
pub fn get_constant_name(abi: &Abi, name: &str) -> String {
    to_pascal_case(&get_constant_words(abi, name))
}

/// The name of an enum's variant, which starts with that of the enum: `StatusInvalidInput`.
pub fn get_variant_name(enum_name: &str, words: &[String]) -> String {
    format!("{enum_name}{}", to_pascal_case(words))
}

/// The name of a field: `IsClosed`.
pub fn get_field_name(name: &str) -> String {
    to_pascal_case(&split_words(name))
}

/// The name cgo has a field of C by: one that Go could not have has a `_` before it.
pub fn get_c_field_name(name: &str) -> String {
    if KEYWORDS.contains(&name) {
        return format!("_{name}");
    }
    name.to_owned()
}

/// The name of a parameter: `range_` for `range`.
pub fn get_local_name(name: &str) -> String {
    escape_name(to_camel_case(&split_words(name)), &[&KEYWORDS, &OWN_NAMES])
}

/// The name of the local that holds what C reads or writes for a parameter.
pub fn get_native_local_name(name: &str) -> String {
    format!("{}Native", to_camel_case(&split_words(name)))
}
