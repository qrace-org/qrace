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

//! How the values of the ABI cross between Ruby and C, and the names they have in Ruby.

use crate::abi::{Abi, ValueType};
use crate::error::Result;
use crate::languages::layout::get_value_size;
use crate::languages::names::{escape_name, get_constant_words, get_function_words};
use crate::languages::names::{get_prefix_words, split_words, to_pascal_case, to_upper_snake_case};

/// The classes the layer has of its own, and those of Ruby it is written with.
const OWN_TYPES: [&str; 26] = [
    "ArgumentError",
    "Arena",
    "Array",
    "Encoding",
    "FalseClass",
    "Failure",
    "Fiddle",
    "Float",
    "Hash",
    "IOError",
    "Integer",
    "Module",
    "Native",
    "NativeHandle",
    "Object",
    "ObjectSpace",
    "Proc",
    "Process",
    "Range",
    "RangeError",
    "String",
    "Struct",
    "Symbol",
    "Thread",
    "TrueClass",
    "TypeError",
];
/// The functions the layer has of its own, those a module of Ruby has, and the locals of a generated
/// function.
const OWN_NAMES: [&str; 31] = [
    "allocate",
    "arena",
    "bytes",
    "call",
    "check",
    "check_handle",
    "check_range",
    "class",
    "freeze",
    "get_choice",
    "get_length",
    "get_number",
    "hash",
    "include",
    "initialize",
    "item",
    "method",
    "methods",
    "name",
    "new",
    "pack_in_place",
    "raise",
    "read_bytes",
    "read_numbers",
    "read_structs",
    "read_text",
    "send",
    "take_text",
    "public",
    "private",
    "value",
];
/// The words Ruby keeps for itself, any of which a parameter of the ABI may be named.
const KEYWORDS: [&str; 39] = [
    "alias", "and", "begin", "break", "case", "class", "def", "defined", "do", "else", "elsif",
    "end", "ensure", "false", "for", "if", "in", "module", "next", "nil", "not", "or", "redo",
    "rescue", "retry", "return", "self", "super", "then", "true", "undef", "unless", "until",
    "when", "while", "yield", "BEGIN", "END", "it",
];

/// The letter that `pack` has for a number, a pointer or an enum. A struct has none.
pub fn get_format(value: &ValueType) -> &'static str {
    match value {
        ValueType::Bool | ValueType::U8 => "C",
        ValueType::U16 => "S",
        ValueType::U32 => "L",
        ValueType::I32 | ValueType::Enum(_) => "l",
        ValueType::I64 => "q",
        ValueType::U64 => "Q",
        ValueType::F64 => "d",
        // A pointer is the number of its address, and `size_t` as wide.
        _ => "J",
    }
}

/// What `pack` and `unpack` are told of one value of an array in place: its letter, or the bytes of a struct.
pub fn get_element_format(abi: &Abi, value: &ValueType) -> Result<String> {
    Ok(match value {
        ValueType::Struct(_) => format!("a{}", get_byte_count(abi, value)?),
        _ => get_format(value).to_owned(),
    })
}

/// The bytes one value takes in C.
pub fn get_byte_count(abi: &Abi, value: &ValueType) -> Result<u64> {
    Ok(get_value_size(abi, value)?.bytes)
}

/// How one value becomes the number C has for it, or the bytes of a struct. `name` is what an error
/// calls it.
pub fn get_to_native(abi: &Abi, value: &ValueType, source: &str, name: &str) -> String {
    let check =
        |least: &str, most: &str| format!("check_range({source}, {least}, {most}, '{name}')");
    match value {
        ValueType::Bool => format!("({source} ? 1 : 0)"),
        ValueType::U8 => check("0", "0xFF"),
        ValueType::U16 => check("0", "0xFFFF"),
        ValueType::U32 => check("0", "0xFFFF_FFFF"),
        ValueType::I32 => check("-0x8000_0000", "0x7FFF_FFFF"),
        ValueType::I64 => check("-0x8000_0000_0000_0000", "0x7FFF_FFFF_FFFF_FFFF"),
        ValueType::U64 | ValueType::Usize => check("0", "0xFFFF_FFFF_FFFF_FFFF"),
        ValueType::F64 => format!("check_number({source}, '{name}')"),
        ValueType::Text | ValueType::OwnedText => format!("arena.copy_text({source})"),
        ValueType::Enum(item) => {
            format!(
                "get_number({}, {source}, '{name}')",
                get_enum_name(abi, item)
            )
        }
        ValueType::Struct(item) => format!("{}({source}, arena)", get_pack_name(abi, item)),
        ValueType::Handle(_) => format!("({source}&.address || 0)"),
    }
}

/// How the values of an array are copied for C to read, as the address of the copy.
pub fn get_copy(abi: &Abi, value: &ValueType, source: &str, name: &str) -> String {
    let convert = get_to_native(abi, value, "value", name);
    match value {
        ValueType::Struct(_) => {
            format!("arena.copy_structs({source}) {{ |value| {convert} }}")
        }
        _ => format!(
            "arena.copy_numbers({source}, '{}') {{ |value| {convert} }}",
            get_format(value)
        ),
    }
}

/// How one value is read from the number C has for it, or from the bytes of a struct.
pub fn get_from_native(abi: &Abi, value: &ValueType, source: &str) -> String {
    match value {
        ValueType::Bool => format!("({source} != 0)"),
        ValueType::Text => format!("read_text({source})"),
        ValueType::OwnedText => format!("take_text({source})"),
        ValueType::Enum(name) => format!("get_choice({}, {source})", get_enum_name(abi, name)),
        ValueType::Struct(name) => format!("{}({source})", get_read_name(abi, name)),
        ValueType::Handle(name) => format!("{}.new({source})", get_type_name(abi, name)),
        _ => source.to_owned(),
    }
}

/// How the values that C points to are read: as many as `count`, an expression.
pub fn get_read_all(abi: &Abi, value: &ValueType, source: &str, count: &str) -> Result<String> {
    let size = get_byte_count(abi, value)?;
    let read = get_from_native(abi, value, "value");
    Ok(match value {
        ValueType::Struct(_) => {
            format!("read_structs({source}, {count}, {size}).map {{ |value| {read} }}")
        }
        _ => {
            let numbers = format!(
                "read_numbers({source}, {count}, {size}, '{}')",
                get_format(value)
            );
            if read == "value" {
                numbers
            } else {
                format!("{numbers}.map {{ |value| {read} }}")
            }
        }
    })
}

/// The name of a class without the prefix, which the module of the layer stands for: `Line` for
/// `AbcLine`.
pub fn get_type_name(abi: &Abi, name: &str) -> String {
    escape_name(get_short_name(abi, name), &[&OWN_TYPES])
}

/// The name of the constant that has the values of an enum: `RUN_STATE` for `AbcRunState`.
pub fn get_enum_name(abi: &Abi, name: &str) -> String {
    to_upper_snake_case(&split_type_name(&get_short_name(abi, name)))
}

/// The function that packs a struct: `pack_line`.
pub fn get_pack_name(abi: &Abi, name: &str) -> String {
    format!(
        "pack_{}",
        split_type_name(&get_short_name(abi, name)).join("_")
    )
}

/// The function that reads a struct from its bytes: `read_line`.
pub fn get_read_name(abi: &Abi, name: &str) -> String {
    format!(
        "read_{}",
        split_type_name(&get_short_name(abi, name)).join("_")
    )
}

/// The name of a function: `drawing_get_line` for `abc_drawing_get_line`.
pub fn get_function_name(abi: &Abi, name: &str) -> String {
    escape_name(
        get_function_words(abi, name).join("_"),
        &[&KEYWORDS, &OWN_NAMES],
    )
}

/// The constant that has a function of C: `Native::DRAWING_GET_LINE`.
pub fn get_native_name(abi: &Abi, name: &str) -> String {
    format!(
        "Native::{}",
        to_upper_snake_case(&get_function_words(abi, name))
    )
}

/// The name of a constant: `MAX_TAGS` for `ABC_MAX_TAGS`.
pub fn get_constant_name(abi: &Abi, name: &str) -> String {
    to_upper_snake_case(&get_constant_words(abi, name))
}

/// The name of a parameter: `end_` for `end`.
pub fn get_local_name(name: &str) -> String {
    escape_name(split_words(name).join("_"), &[&KEYWORDS, &OWN_NAMES])
}

/// The name of the local that holds what C reads or writes for a parameter.
pub fn get_native_local_name(name: &str) -> String {
    format!("{}_native", split_words(name).join("_"))
}

fn get_short_name(abi: &Abi, name: &str) -> String {
    let prefix = to_pascal_case(&get_prefix_words(abi));
    match name.strip_prefix(&prefix) {
        Some(rest) if rest.starts_with(|letter: char| letter.is_ascii_uppercase()) => {
            rest.to_owned()
        }
        _ => name.to_owned(),
    }
}

/// The words of a name in Pascal case, in lower case: `run` and `state` of `RunState`.
fn split_type_name(name: &str) -> Vec<String> {
    let mut spaced = String::new();
    for letter in name.chars() {
        if letter.is_ascii_uppercase() {
            spaced.push('_');
        }
        spaced.push(letter);
    }
    split_words(&spaced)
}
