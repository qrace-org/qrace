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
//! How the values of the ABI cross between Python and C, and the names they have in Python.

use crate::abi::{Abi, Pass, ValueType};
use crate::languages::names::{escape_name, get_constant_words, get_function_words};
use crate::languages::names::{get_prefix_words, split_words, to_pascal_case, to_upper_snake_case};

/// The classes the layer has of its own, and those of Python it is written with.
const OWN_TYPES: [&str; 7] = [
    "Failure",
    "False",
    "NamedTuple",
    "NativeHandle",
    "None",
    "Sequence",
    "True",
];
/// The modules and functions that a generated function uses.
const OWN_NAMES: [&str; 7] = [
    "array",
    "check",
    "ctypes",
    "native",
    "runtime",
    "structs",
    "take_text",
];
const TUPLE_METHODS: [&str; 2] = ["count", "index"];
/// The words Python keeps for itself, any of which a parameter of the ABI may be named.
const KEYWORDS: [&str; 32] = [
    "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del", "elif",
    "else", "except", "finally", "for", "from", "global", "if", "import", "in", "is", "lambda",
    "nonlocal", "not", "or", "pass", "raise", "return", "try", "while", "with", "yield",
];

/// The type `ctypes` has for one value, as `native.py` names it.
pub fn get_c_type(value: &ValueType) -> String {
    let name = match value {
        ValueType::Bool => "c_bool",
        ValueType::U8 => "c_uint8",
        ValueType::U16 => "c_uint16",
        ValueType::U32 => "c_uint32",
        ValueType::I32 | ValueType::Enum(_) => "c_int32",
        ValueType::I64 => "c_int64",
        ValueType::U64 => "c_uint64",
        ValueType::Usize => "c_size_t",
        ValueType::F64 => "c_double",
        ValueType::Text => "c_char_p",
        // `ctypes` would read a text at once, and lose the address to free.
        ValueType::OwnedText | ValueType::Handle(_) => "c_void_p",
        ValueType::Struct(name) => return name.clone(),
    };
    format!("ctypes.{name}")
}

/// The type `ctypes` has for one value, as another module than `native.py` names it.
pub fn get_native_type(value: &ValueType) -> String {
    match value {
        ValueType::Struct(name) => format!("native.{name}"),
        _ => get_c_type(value),
    }
}

/// The type one value has for a user of the layer.
fn get_type(abi: &Abi, value: &ValueType) -> String {
    let name = match value {
        ValueType::Bool => "bool",
        ValueType::U8 | ValueType::U16 | ValueType::U32 | ValueType::Usize => "int",
        ValueType::I32 | ValueType::I64 | ValueType::U64 => "int",
        ValueType::F64 => "float",
        ValueType::Text => "str | None",
        ValueType::OwnedText => "str",
        ValueType::Enum(name) | ValueType::Struct(name) | ValueType::Handle(name) => {
            return get_type_name(abi, name);
        }
    };
    name.to_owned()
}

/// The type of a parameter or a field, by how it carries its values.
pub fn get_input_type(abi: &Abi, value: &ValueType, pass: &Pass) -> String {
    let one = get_type(abi, value);
    match pass {
        Pass::Array { .. } | Pass::FixedArray { .. } => format!("Sequence[{one}]"),
        Pass::Optional => format!("{one} | None"),
        // Whether a handle must be given is for the library to say.
        _ if matches!(value, ValueType::Handle(_)) => format!("{one} | None"),
        _ => one,
    }
}

/// The type of what a function gives, by how it carries its values.
pub fn get_result_type(abi: &Abi, value: &ValueType, pass: &Pass) -> String {
    let one = get_type(abi, value);
    match pass {
        Pass::OutArray { .. } if *value == ValueType::F64 => "array.array[float]".to_owned(),
        Pass::OutArray { .. } => format!("list[{one}]"),
        _ => one,
    }
}

/// How one value becomes what `ctypes` gives to C. `name` is what an error calls it, and `scope` what the
/// functions of `structs.py` are called through.
pub fn get_to_native(
    abi: &Abi,
    value: &ValueType,
    source: &str,
    name: &str,
    scope: &str,
) -> String {
    let check = |least: &str, most: &str| {
        format!("runtime.check_integer({source}, {least}, {most}, \"{name}\")")
    };
    match value {
        ValueType::Bool => format!("runtime.check_flag({source}, \"{name}\")"),
        ValueType::U8 => check("0", "0xFF"),
        ValueType::U16 => check("0", "0xFFFF"),
        ValueType::U32 => check("0", "0xFFFF_FFFF"),
        ValueType::I32 => check("-0x8000_0000", "0x7FFF_FFFF"),
        ValueType::I64 => check("-0x8000_0000_0000_0000", "0x7FFF_FFFF_FFFF_FFFF"),
        ValueType::U64 | ValueType::Usize => check("0", "0xFFFF_FFFF_FFFF_FFFF"),
        ValueType::F64 => format!("runtime.check_number({source}, \"{name}\")"),
        ValueType::Text | ValueType::OwnedText => {
            format!("runtime.encode_text({source}, \"{name}\")")
        }
        ValueType::Enum(item) => format!(
            "runtime.get_number({source}, {}, \"{name}\")",
            get_type_name(abi, item)
        ),
        ValueType::Struct(item) => format!("{scope}{}({source})", get_pack_name(abi, item)),
        // The call has the address already.
        ValueType::Handle(_) => source.to_owned(),
    }
}

/// How the values of an array become a list of what `ctypes` gives to C.
pub fn get_all_to_native(
    abi: &Abi,
    value: &ValueType,
    source: &str,
    name: &str,
    scope: &str,
) -> String {
    let convert = get_to_native(abi, value, "value", name, scope);
    format!("[{convert} for value in runtime.check_array({source}, \"{name}\")]")
}

/// The function that makes a value of what `ctypes` read, or none if that is the value.
pub fn get_reader(abi: &Abi, value: &ValueType, scope: &str) -> Option<String> {
    match value {
        ValueType::Text => Some("runtime.read_text".to_owned()),
        ValueType::OwnedText => Some("take_text".to_owned()),
        ValueType::Enum(name) | ValueType::Handle(name) => Some(get_type_name(abi, name)),
        ValueType::Struct(name) => Some(format!("{scope}{}", get_read_name(abi, name))),
        _ => None,
    }
}

/// How one value is made of what `ctypes` read.
pub fn get_from_native(abi: &Abi, value: &ValueType, source: &str, scope: &str) -> String {
    match get_reader(abi, value, scope) {
        Some(reader) => format!("{reader}({source})"),
        None => source.to_owned(),
    }
}

/// The name of a class without the prefix, which the package of the layer stands for: `Line` for
/// `AbcLine`.
pub fn get_type_name(abi: &Abi, name: &str) -> String {
    escape_name(get_short_name(abi, name), &[&OWN_TYPES])
}

/// The function that makes what C has for a struct: `pack_line`.
pub fn get_pack_name(abi: &Abi, name: &str) -> String {
    format!("pack_{}", get_snake_name(abi, name))
}

/// The function that reads a struct from what C has for it: `read_line`.
pub fn get_read_name(abi: &Abi, name: &str) -> String {
    format!("read_{}", get_snake_name(abi, name))
}

/// The name of a function: `drawing_get_line` for `abc_drawing_get_line`.
pub fn get_function_name(abi: &Abi, name: &str) -> String {
    escape_name(
        get_function_words(abi, name).join("_"),
        &[&KEYWORDS, &OWN_NAMES],
    )
}

/// The name of the record of what a function with several results gives: `DrawingGetSizeResult`.
pub fn get_record_name(abi: &Abi, name: &str) -> String {
    format!("{}Result", to_pascal_case(&get_function_words(abi, name)))
}

/// The name of a constant: `MAX_TAGS` for `ABC_MAX_TAGS`.
pub fn get_constant_name(abi: &Abi, name: &str) -> String {
    to_upper_snake_case(&get_constant_words(abi, name))
}

/// The name of a parameter or a field: `lambda_` for `lambda`.
pub fn get_local_name(name: &str) -> String {
    escape_name(split_words(name).join("_"), &[&KEYWORDS, &OWN_NAMES])
}

/// The name of one of the results in a record of several: `count_` for `count`, which a tuple has a method of.
pub fn get_result_name(name: &str) -> String {
    escape_name(get_local_name(name), &[&TUPLE_METHODS])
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

/// A name in Pascal case without the prefix, in snake case: `run_state` for `AbcRunState`.
fn get_snake_name(abi: &Abi, name: &str) -> String {
    let mut spaced = String::new();
    for letter in get_short_name(abi, name).chars() {
        if letter.is_ascii_uppercase() {
            spaced.push('_');
        }
        spaced.push(letter);
    }
    split_words(&spaced).join("_")
}
