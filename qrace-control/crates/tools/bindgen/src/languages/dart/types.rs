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

//! The types of Dart that carry the values of the ABI, and the names they have there.

use crate::abi::{Abi, Pass, ValueType};
use crate::languages::names::{escape_name, get_constant_words, get_function_words};
use crate::languages::names::{get_prefix_words, split_words, to_camel_case, to_pascal_case};

/// The types the layer has of its own, and those of Dart it is written with.
const OWN_TYPES: [&str; 34] = [
    "Allocator",
    "Arena",
    "Array",
    "Bool",
    "Char",
    "Completer",
    "Double",
    "Enum",
    "Exception",
    "Finalizable",
    "Function",
    "Future",
    "Handle",
    "Int32",
    "Int64",
    "Isolate",
    "List",
    "NativeFinalizer",
    "NativeHandle",
    "Object",
    "Opaque",
    "Packed",
    "Pointer",
    "Result",
    "Set",
    "Size",
    "String",
    "Struct",
    "Uint16",
    "Uint32",
    "Uint64",
    "Uint8",
    "Union",
    "Void",
];
/// The functions the layer has of its own, and the locals of a generated function.
const OWN_NAMES: [&str; 22] = [
    "arena",
    "check",
    "checkFits",
    "checkRange",
    "copyAll",
    "copyTo",
    "getAddress",
    "getLength",
    "hashCode",
    "index",
    "library",
    "maxSize",
    "native",
    "nullptr",
    "read",
    "readAll",
    "readArray",
    "readText",
    "runApart",
    "runNow",
    "takeText",
    "version",
];
/// The words Dart keeps for itself, any of which a parameter of the ABI may be named.
const KEYWORDS: [&str; 42] = [
    "assert", "await", "bool", "break", "case", "catch", "class", "const", "continue", "default",
    "do", "double", "else", "enum", "extends", "false", "final", "finally", "for", "if", "in",
    "int", "is", "late", "new", "null", "rethrow", "return", "super", "switch", "this", "throw",
    "true", "try", "var", "void", "when", "while", "with", "yield", "required", "external",
];

/// The type one value has for a user of the layer.
pub fn get_type(abi: &Abi, value: &ValueType) -> String {
    match value {
        ValueType::Bool => "bool".to_owned(),
        ValueType::F64 => "double".to_owned(),
        ValueType::Text | ValueType::OwnedText => "String?".to_owned(),
        ValueType::Enum(name) | ValueType::Struct(name) | ValueType::Handle(name) => {
            get_type_name(abi, name)
        }
        _ => "int".to_owned(),
    }
}

/// The type of a parameter, a result or a field, by how it carries its values.
pub fn get_member_type(abi: &Abi, value: &ValueType, pass: &Pass) -> String {
    let one = get_type(abi, value);
    match pass {
        Pass::Value | Pass::Required | Pass::Out | Pass::Length | Pass::OutLength => one,
        Pass::Optional => format!("{}?", one.trim_end_matches('?')),
        Pass::Array { .. } | Pass::FixedArray { .. } | Pass::OutArray { .. } => {
            format!("List<{one}>")
        }
    }
}

/// The type `dart:ffi` has for one value in C.
pub fn get_c_type(abi: &Abi, value: &ValueType) -> String {
    match value {
        ValueType::Bool => "Bool".to_owned(),
        ValueType::U8 => "Uint8".to_owned(),
        ValueType::U16 => "Uint16".to_owned(),
        ValueType::U32 => "Uint32".to_owned(),
        ValueType::I32 | ValueType::Enum(_) => "Int32".to_owned(),
        ValueType::I64 => "Int64".to_owned(),
        ValueType::U64 => "Uint64".to_owned(),
        ValueType::Usize => "Size".to_owned(),
        ValueType::F64 => "Double".to_owned(),
        ValueType::Text | ValueType::OwnedText => "Pointer<Char>".to_owned(),
        ValueType::Struct(name) => get_type_name(abi, name),
        ValueType::Handle(_) => "Pointer<Void>".to_owned(),
    }
}

/// The type Dart has for a value of one of the types of C.
pub fn get_carrier_type(c_type: &str) -> String {
    match c_type {
        "Bool" => "bool".to_owned(),
        "Double" => "double".to_owned(),
        "Uint8" | "Uint16" | "Uint32" | "Int32" | "Int64" | "Uint64" | "Size" => "int".to_owned(),
        "Void" => "void".to_owned(),
        _ => c_type.to_owned(),
    }
}

/// How one value is given to C, from the expression that has it. `name` is what an error calls it.
pub fn get_to_native(abi: &Abi, value: &ValueType, source: &str, name: &str) -> String {
    let check =
        |least: &str, most: &str| format!("checkRange({source}, {least}, {most}, '{name}')");
    match value {
        ValueType::U8 => check("0", "0xFF"),
        ValueType::U16 => check("0", "0xFFFF"),
        ValueType::U32 => check("0", "0xFFFFFFFF"),
        ValueType::I32 => check("-0x80000000", "0x7FFFFFFF"),
        ValueType::Usize => check("0", "maxSize"),
        ValueType::Text => format!("arena.copyText({source})"),
        ValueType::Enum(_) => format!("{source}.value"),
        ValueType::Handle(_) => format!("Pointer.fromAddress({source})"),
        ValueType::Struct(name) => {
            format!(
                "{}.copyAll([{source}], arena).ref",
                get_type_name(abi, name)
            )
        }
        _ => source.to_owned(),
    }
}

/// How the values of a list are copied for C to read.
pub fn get_copy(abi: &Abi, value: &ValueType, source: &str, name: &str) -> String {
    match value {
        ValueType::Bool => format!("arena.copyBools({source})"),
        ValueType::F64 => format!("arena.copyDoubles({source})"),
        ValueType::I64 => format!("arena.copyInt64s({source})"),
        ValueType::U64 => format!("arena.copyUint64s({source})"),
        ValueType::Text | ValueType::OwnedText => format!("arena.copyTexts({source})"),
        ValueType::Struct(item) => {
            format!("{}.copyAll({source}, arena)", get_type_name(abi, item))
        }
        ValueType::Enum(_) => {
            format!("arena.copyInt32s([for (final item in {source}) item.value], '{name}')")
        }
        // What is left is numbers of a range narrower than Dart's.
        _ => format!("arena.copy{}s({source}, '{name}')", get_c_type(abi, value)),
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
        ValueType::Handle(_) => format!("{source}.address"),
        _ => source.to_owned(),
    }
}

/// How the values that C points to are read.
pub fn get_read_all(abi: &Abi, value: &ValueType, source: &str, count: &str) -> String {
    let item = match value {
        ValueType::Struct(_) => format!("({source} + index).ref"),
        _ => format!("{source}[index]"),
    };
    let read = get_from_native(abi, value, &item);
    format!("readArray({source}, {count}, (index) => {read})")
}

/// The name of a type without the prefix, which the file of the layer stands for: `Line` for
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

/// The name of a parameter or a field: `default_` for `default`.
pub fn get_local_name(name: &str) -> String {
    get_name(&split_words(name))
}

/// The name of an enum's variant: `invalidInput`.
pub fn get_variant_name(words: &[String]) -> String {
    escape_name(get_name(words), &[&["value", "values"]])
}

/// The name of the local that holds what C reads or writes for a parameter.
pub fn get_native_local_name(name: &str) -> String {
    format!("{}Native", to_camel_case(&split_words(name)))
}

fn get_name(words: &[String]) -> String {
    escape_name(to_camel_case(words), &[&KEYWORDS, &OWN_NAMES])
}
