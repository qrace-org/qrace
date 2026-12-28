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

//! The types of C++ that carry the values of the ABI, and the names they have there.

use crate::abi::{Abi, Pass, ValueType};
use crate::languages::names::{escape_name, get_constant_words, get_function_words};
use crate::languages::names::{get_prefix_words, split_words, to_pascal_case};

/// The types the layer has of its own.
const OWN_TYPES: [&str; 4] = ["Arena", "Convert", "Error", "Native"];
/// The functions the layer has of its own, and the locals of a generated function.
const OWN_NAMES: [&str; 15] = [
    "arena",
    "check",
    "copy_array",
    "copy_in_place",
    "copy_optional",
    "copy_value",
    "from_native",
    "get_length",
    "read_array",
    "read_in_place",
    "read_optional",
    "returned",
    "take_text",
    "to_native",
    "version",
];
/// The words C++ keeps for itself, up to C++20, any of which a parameter of the ABI may be named.
const KEYWORDS: [&str; 92] = [
    "alignas",
    "alignof",
    "and",
    "and_eq",
    "asm",
    "auto",
    "bitand",
    "bitor",
    "bool",
    "break",
    "case",
    "catch",
    "char",
    "char16_t",
    "char32_t",
    "char8_t",
    "class",
    "co_await",
    "co_return",
    "co_yield",
    "compl",
    "concept",
    "const",
    "const_cast",
    "consteval",
    "constexpr",
    "constinit",
    "continue",
    "decltype",
    "default",
    "delete",
    "do",
    "double",
    "dynamic_cast",
    "else",
    "enum",
    "explicit",
    "export",
    "extern",
    "false",
    "float",
    "for",
    "friend",
    "goto",
    "if",
    "inline",
    "int",
    "long",
    "mutable",
    "namespace",
    "new",
    "noexcept",
    "not",
    "not_eq",
    "nullptr",
    "operator",
    "or",
    "or_eq",
    "private",
    "protected",
    "public",
    "register",
    "reinterpret_cast",
    "requires",
    "return",
    "short",
    "signed",
    "sizeof",
    "static",
    "static_assert",
    "static_cast",
    "struct",
    "switch",
    "template",
    "this",
    "thread_local",
    "throw",
    "true",
    "try",
    "typedef",
    "typeid",
    "typename",
    "union",
    "unsigned",
    "using",
    "virtual",
    "void",
    "volatile",
    "wchar_t",
    "while",
    "xor",
    "xor_eq",
];

/// The type one value has for a user of the layer.
pub fn get_type(abi: &Abi, value: &ValueType) -> String {
    match value {
        ValueType::Bool => "bool".to_owned(),
        ValueType::U8 => "std::uint8_t".to_owned(),
        ValueType::U16 => "std::uint16_t".to_owned(),
        ValueType::U32 => "std::uint32_t".to_owned(),
        ValueType::I32 => "std::int32_t".to_owned(),
        ValueType::I64 => "std::int64_t".to_owned(),
        ValueType::U64 => "std::uint64_t".to_owned(),
        ValueType::Usize => "std::size_t".to_owned(),
        ValueType::F64 => "double".to_owned(),
        ValueType::Text | ValueType::OwnedText => "std::optional<std::string>".to_owned(),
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
        Pass::Optional => format!("std::optional<{one}>"),
        Pass::FixedArray { size, length: None } => format!("std::array<{one}, {size}>"),
        Pass::Array { .. } | Pass::FixedArray { .. } | Pass::OutArray { .. } => {
            format!("std::vector<{one}>")
        }
    }
}

/// The type a function takes a parameter as: a reference to all but a number, a `bool` or an
/// enum.
pub fn get_parameter_type(abi: &Abi, value: &ValueType, pass: &Pass) -> String {
    let member = get_member_type(abi, value, pass);
    let is_reference = match value {
        ValueType::Text | ValueType::Struct(_) | ValueType::Handle(_) => true,
        _ => *pass != Pass::Value,
    };
    if is_reference {
        return format!("const {member}&");
    }
    member
}

/// The name of a type without the prefix, which the namespace stands for: `Line` for `AbcLine`.
pub fn get_type_name(abi: &Abi, name: &str) -> String {
    let prefix = to_pascal_case(&get_prefix_words(abi));
    let short = match name.strip_prefix(&prefix) {
        Some(rest) if rest.starts_with(|letter: char| letter.is_ascii_uppercase()) => rest,
        _ => name,
    };
    escape_name(short.to_owned(), &[&OWN_TYPES])
}

/// The name of a function: `get_line` for `abc_get_line`, and `new_` for `abc_new`.
pub fn get_function_name(abi: &Abi, name: &str) -> String {
    get_name(&get_function_words(abi, name))
}

/// The name of a constant: `max_tags` for `ABC_MAX_TAGS`.
pub fn get_constant_name(abi: &Abi, name: &str) -> String {
    get_name(&get_constant_words(abi, name))
}

/// The name of a parameter or a field: `register_` for `register`.
pub fn get_local_name(name: &str) -> String {
    get_name(&split_words(name))
}

/// The name of an enum's variant: `invalid_input`, and `float_` for `float`.
pub fn get_variant_name(words: &[String]) -> String {
    escape_name(words.join("_"), &[&KEYWORDS])
}

/// The name of the local that holds what C reads or writes for a parameter.
pub fn get_native_local_name(name: &str) -> String {
    format!("{}_native", split_words(name).join("_"))
}

fn get_name(words: &[String]) -> String {
    escape_name(words.join("_"), &[&KEYWORDS, &OWN_NAMES])
}
