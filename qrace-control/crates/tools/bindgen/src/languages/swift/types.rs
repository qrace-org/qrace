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

//! The types of Swift that carry the values of the ABI, and the names they have there.

use crate::abi::{Abi, Pass, ValueType};
use crate::languages::names::{escape_name, get_constant_words, get_function_words};
use crate::languages::names::{get_prefix_words, split_words, to_camel_case, to_pascal_case};

/// The types the layer has of its own, and those of Swift it is written with.
const OWN_TYPES: [&str; 22] = [
    "Any",
    "Arena",
    "Array",
    "Bool",
    "CChar",
    "Double",
    "Equatable",
    "Error",
    "Failure",
    "Int",
    "Int32",
    "Int64",
    "MemoryLayout",
    "OpaquePointer",
    "Optional",
    "Self",
    "String",
    "Type",
    "UInt16",
    "UInt32",
    "UInt64",
    "UInt8",
];
/// The functions the layer has of its own, and the locals of a generated function.
const OWN_NAMES: [&str; 12] = [
    "arena",
    "check",
    "copyInPlace",
    "getLength",
    "makeNative",
    "native",
    "pointer",
    "readArray",
    "readInPlace",
    "readText",
    "takeText",
    "version",
];
/// The words Swift keeps for itself, any of which a parameter of the ABI may be named.
const KEYWORDS: [&str; 51] = [
    "as",
    "associatedtype",
    "await",
    "break",
    "case",
    "catch",
    "class",
    "continue",
    "default",
    "defer",
    "deinit",
    "do",
    "else",
    "enum",
    "extension",
    "fallthrough",
    "false",
    "fileprivate",
    "for",
    "func",
    "guard",
    "if",
    "import",
    "in",
    "init",
    "inout",
    "internal",
    "is",
    "let",
    "nil",
    "operator",
    "precedencegroup",
    "private",
    "protocol",
    "public",
    "repeat",
    "rethrows",
    "return",
    "self",
    "static",
    "struct",
    "subscript",
    "super",
    "switch",
    "throw",
    "throws",
    "true",
    "try",
    "typealias",
    "var",
    "while",
];

/// The type one value has for a user of the layer.
pub fn get_type(abi: &Abi, value: &ValueType) -> String {
    match value {
        ValueType::Bool => "Bool".to_owned(),
        ValueType::U8 => "UInt8".to_owned(),
        ValueType::U16 => "UInt16".to_owned(),
        ValueType::U32 => "UInt32".to_owned(),
        ValueType::I32 => "Int32".to_owned(),
        ValueType::I64 => "Int64".to_owned(),
        ValueType::U64 => "UInt64".to_owned(),
        // Swift has the `size_t` of C as an `Int`.
        ValueType::Usize => "Int".to_owned(),
        ValueType::F64 => "Double".to_owned(),
        ValueType::Text | ValueType::OwnedText => "String?".to_owned(),
        ValueType::Enum(name) | ValueType::Struct(name) | ValueType::Handle(name) => {
            get_type_name(abi, name)
        }
    }
}

/// The type of a parameter, a result or a field, by how it carries its values.
pub fn get_member_type(abi: &Abi, value: &ValueType, pass: &Pass) -> String {
    let one = get_type(abi, value);
    match pass {
        Pass::Value | Pass::Required | Pass::Out | Pass::Length | Pass::OutLength => one,
        Pass::Optional => format!("{one}?"),
        Pass::Array { .. } | Pass::FixedArray { .. } | Pass::OutArray { .. } => {
            format!("[{one}]")
        }
    }
}

/// The type a function takes a parameter as. A handle may be left out: whether it must be given
/// is for the library to say.
pub fn get_parameter_type(abi: &Abi, value: &ValueType, pass: &Pass) -> String {
    let member = get_member_type(abi, value, pass);
    match value {
        ValueType::Handle(_) => format!("{member}?"),
        _ => member,
    }
}

/// How one value is given to C, from the expression that has it.
pub fn get_to_native(value: &ValueType, source: &str) -> String {
    match value {
        ValueType::Text => format!("try arena.copyText({source})"),
        ValueType::Struct(_) => format!("try {source}.makeNative(arena)"),
        ValueType::Enum(_) => format!("{source}.native"),
        ValueType::Handle(_) => format!("{source}?.pointer"),
        _ => source.to_owned(),
    }
}

/// How the values of an array, or one that may be left out, are given to C.
pub fn get_all_to_native(value: &ValueType, source: &str) -> String {
    match value {
        ValueType::Text => format!("try {source}.map {{ try arena.copyText($0) }}"),
        ValueType::Struct(_) => format!("try {source}.map {{ try $0.makeNative(arena) }}"),
        ValueType::Enum(_) => format!("{source}.map {{ $0.native }}"),
        _ => source.to_owned(),
    }
}

/// How one value that C gave is read, from the expression that has it.
pub fn get_from_native(abi: &Abi, value: &ValueType, source: &str) -> String {
    match value {
        ValueType::Text => format!("readText({source})"),
        ValueType::OwnedText => format!("takeText({source})"),
        ValueType::Struct(name) | ValueType::Enum(name) => {
            format!("{}.read({source})", get_type_name(abi, name))
        }
        ValueType::Handle(name) => format!("{}({source})", get_type_name(abi, name)),
        _ => source.to_owned(),
    }
}

/// How the values of an array that C gave are read.
pub fn get_all_from_native(abi: &Abi, value: &ValueType, source: &str) -> String {
    match value {
        ValueType::Text | ValueType::Struct(_) | ValueType::Enum(_) => {
            format!("{source}.map {{ {} }}", get_from_native(abi, value, "$0"))
        }
        _ => source.to_owned(),
    }
}

/// The name of a type without the prefix, which the enum of the layer stands for: `Line` for
/// `AbcLine`.
pub fn get_type_name(abi: &Abi, name: &str) -> String {
    let prefix = to_pascal_case(&get_prefix_words(abi));
    let short = match name.strip_prefix(&prefix) {
        Some(rest) if rest.starts_with(|letter: char| letter.is_ascii_uppercase()) => rest,
        _ => name,
    };
    escape_name(short.to_owned(), &[&OWN_TYPES])
}

/// The name of a function: `getLine` for `abc_get_line`.
pub fn get_function_name(abi: &Abi, name: &str) -> String {
    get_name(&get_function_words(abi, name))
}

/// The name of a constant: `maxTags` for `ABC_MAX_TAGS`.
pub fn get_constant_name(abi: &Abi, name: &str) -> String {
    get_name(&get_constant_words(abi, name))
}

/// The name of a parameter or a field: `repeat_` for `repeat`.
pub fn get_local_name(name: &str) -> String {
    get_name(&split_words(name))
}

/// The name of an enum's variant: `invalidInput`.
pub fn get_variant_name(words: &[String]) -> String {
    get_name(words)
}

/// The name of the local that holds what C reads or writes for a parameter.
pub fn get_native_local_name(name: &str) -> String {
    format!("{}Native", to_camel_case(&split_words(name)))
}

fn get_name(words: &[String]) -> String {
    escape_name(to_camel_case(words), &[&KEYWORDS, &OWN_NAMES])
}
