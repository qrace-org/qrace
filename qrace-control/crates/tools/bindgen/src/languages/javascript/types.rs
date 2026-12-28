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

//! The type of each value of the ABI in the three places the layer has it: where C reads it,
//! in the addon where JavaScript's values arrive, and in TypeScript.

use crate::abi::{Abi, Pass, ValueType};
use crate::error::{Error, Result};
use crate::languages::names::{escape_name, get_constant_words, get_function_words};
use crate::languages::names::{split_words, to_camel_case, to_upper_snake_case};

/// What `index.js` has at its top and uses from there: no function of the ABI may take its
/// place.
const MODULE_NAMES: [&str; 10] = [
    "addon",
    "convert",
    "exports",
    "join",
    "loadAddon",
    "module",
    "process",
    "require",
    "undefined",
    "unwrap",
];
const MODULE_CONSTANTS: [&str; 3] = ["ERROR_MARK", "JSON", "NATIVE"];
/// What a function of `index.js` uses, which no parameter of its own may hide.
const FUNCTION_NAMES: [&str; 3] = ["addon", "convert", "unwrap"];
/// The locals of a function of the addon, and the functions it calls.
const ADDON_NAMES: [&str; 21] = [
    "arena",
    "check",
    "check_enum",
    "env",
    "from_usize",
    "get_length",
    "handles",
    "holds",
    "is_waiting",
    "make_handle",
    "read_array",
    "read_text",
    "share",
    "take_text",
    "to_i32",
    "to_i64",
    "to_u16",
    "to_u32",
    "to_u64",
    "to_u8",
    "to_usize",
];
/// The words JavaScript keeps for itself in a module, any of which a name of the ABI may be.
const KEYWORDS: [&str; 48] = [
    "arguments",
    "await",
    "break",
    "case",
    "catch",
    "class",
    "const",
    "continue",
    "debugger",
    "default",
    "delete",
    "do",
    "else",
    "enum",
    "eval",
    "export",
    "extends",
    "false",
    "finally",
    "for",
    "function",
    "if",
    "implements",
    "import",
    "in",
    "instanceof",
    "interface",
    "let",
    "new",
    "null",
    "package",
    "private",
    "protected",
    "public",
    "return",
    "static",
    "super",
    "switch",
    "this",
    "throw",
    "true",
    "try",
    "typeof",
    "var",
    "void",
    "while",
    "with",
    "yield",
];

/// What marks the reading of something the library wrote.
pub const READ_SAFETY: &str =
    "// SAFETY: the library wrote this, so its pointers are null or to what it says they are.";

/// The type of one value where C reads it, in Rust.
pub fn get_c_type(value: &ValueType) -> String {
    match value {
        ValueType::Bool => "bool".to_owned(),
        ValueType::U8 => "u8".to_owned(),
        ValueType::U16 => "u16".to_owned(),
        ValueType::U32 => "u32".to_owned(),
        ValueType::I32 | ValueType::Enum(_) => "i32".to_owned(),
        ValueType::I64 => "i64".to_owned(),
        ValueType::U64 => "u64".to_owned(),
        ValueType::Usize => "usize".to_owned(),
        ValueType::F64 => "f64".to_owned(),
        ValueType::Text => "*const c_char".to_owned(),
        ValueType::OwnedText => "*mut c_char".to_owned(),
        ValueType::Struct(name) => format!("{name}Native"),
        ValueType::Handle(_) => "*mut c_void".to_owned(),
    }
}

/// The type of a parameter or a field where C reads it, by how it carries its values.
pub fn get_c_member_type(value: &ValueType, pass: &Pass) -> String {
    let one = get_c_type(value);
    match pass {
        Pass::Value | Pass::Length => one,
        Pass::Optional | Pass::Required | Pass::Array { .. } => format!("*const {one}"),
        Pass::FixedArray { size, .. } => format!("[{one}; {size}]"),
        Pass::Out => format!("*mut {one}"),
        Pass::OutArray { .. } => format!("*mut *const {one}"),
        Pass::OutLength => "*mut usize".to_owned(),
    }
}

/// The value a result has before the library writes it.
pub fn get_c_zero(value: &ValueType) -> String {
    match value {
        ValueType::Bool => "false".to_owned(),
        ValueType::F64 => "0.0".to_owned(),
        ValueType::Text => "ptr::null()".to_owned(),
        ValueType::OwnedText | ValueType::Handle(_) => "ptr::null_mut()".to_owned(),
        ValueType::Struct(name) => format!("{name}Native::zeroed()"),
        _ => "0".to_owned(),
    }
}

/// The type one value arrives from JavaScript as, and leaves for it as, in the addon.
/// JavaScript's numbers hold whole numbers up to 2^53, so 64 bits are a `BigInt`. Every
/// other number is taken as the `f64` JavaScript has: taken as a `u32`, -1 and 1.5 would
/// arrive as 4294967295 and 1, with no error.
pub fn get_addon_type(value: &ValueType) -> String {
    match value {
        ValueType::Bool => "bool".to_owned(),
        ValueType::U8 | ValueType::U16 | ValueType::U32 => "f64".to_owned(),
        ValueType::I32 | ValueType::Enum(_) => "f64".to_owned(),
        ValueType::I64 | ValueType::U64 => "BigInt".to_owned(),
        ValueType::Usize | ValueType::F64 => "f64".to_owned(),
        ValueType::Text | ValueType::OwnedText => "Option<String>".to_owned(),
        ValueType::Struct(name) => name.clone(),
        ValueType::Handle(_) => "NativeHandle".to_owned(),
    }
}

/// Whether a result is an array of `double`s, which JavaScript has an array of its own for: a
/// common array would take each of them on Node's heap.
pub fn is_float_array(value: &ValueType, pass: &Pass) -> bool {
    *value == ValueType::F64 && matches!(pass, Pass::OutArray { .. })
}

/// The addon's type of a parameter, a result or a field, by how it carries its values.
pub fn get_addon_member_type(value: &ValueType, pass: &Pass) -> String {
    if is_float_array(value, pass) {
        return "Floats".to_owned();
    }
    let one = get_addon_type(value);
    match pass {
        Pass::Value | Pass::Required | Pass::Out | Pass::Length | Pass::OutLength => one,
        Pass::Optional => format!("Option<{one}>"),
        Pass::Array { .. } | Pass::FixedArray { .. } | Pass::OutArray { .. } => {
            format!("Vec<{one}>")
        }
    }
}

/// The expression that turns what JavaScript gave into what C reads. `given` is the value,
/// or a reference to it if `is_reference`; `name` is what an error calls it. What C is to
/// point to is kept by the local `arena`.
pub fn to_native(value: &ValueType, given: &str, is_reference: bool, name: &str) -> Result<String> {
    let copied = if is_reference {
        format!("*{given}")
    } else {
        given.to_owned()
    };
    let borrowed = if is_reference {
        given.to_owned()
    } else {
        format!("&{given}")
    };
    Ok(match value {
        ValueType::U8 => format!("to_u8(\"{name}\", {copied})?"),
        ValueType::U16 => format!("to_u16(\"{name}\", {copied})?"),
        ValueType::U32 => format!("to_u32(\"{name}\", {copied})?"),
        ValueType::I32 => format!("to_i32(\"{name}\", {copied})?"),
        ValueType::Usize => format!("to_usize(\"{name}\", {copied})?"),
        ValueType::I64 => format!("to_i64(\"{name}\", {borrowed})?"),
        ValueType::U64 => format!("to_u64(\"{name}\", {borrowed})?"),
        ValueType::Text => format!("arena.text({borrowed})?"),
        ValueType::Enum(enum_name) => {
            let values = get_values_name(enum_name);
            format!("check_enum(\"{enum_name}\", &{values}, {copied})?")
        }
        ValueType::Struct(_) => format!("{given}.to_native(arena)?"),
        ValueType::OwnedText | ValueType::Handle(_) => return Err(get_unwritten_error(value)),
        ValueType::Bool | ValueType::F64 => copied,
    })
}

/// The expression that turns what C wrote into what JavaScript gets, and whether it reads
/// through a pointer and so is unsafe. `native` is the value, or a reference to it.
pub fn from_native(
    abi: &Abi,
    value: &ValueType,
    native: &str,
    is_reference: bool,
) -> Result<(String, bool)> {
    let copied = if is_reference {
        format!("*{native}")
    } else {
        native.to_owned()
    };
    Ok(match value {
        ValueType::U8 | ValueType::U16 | ValueType::U32 | ValueType::I32 | ValueType::Enum(_) => {
            (format!("f64::from({copied})"), false)
        }
        ValueType::Usize => (format!("from_usize({copied})"), false),
        ValueType::I64 | ValueType::U64 => (format!("BigInt::from({copied})"), false),
        ValueType::Text => (format!("read_text({copied})"), true),
        ValueType::OwnedText => (format!("take_text({copied})"), true),
        ValueType::Struct(name) if is_reference => {
            (format!("{name}::from_native({native})?"), true)
        }
        ValueType::Struct(name) => (format!("{name}::from_native(&{native})?"), true),
        ValueType::Handle(name) => {
            let handle = abi.handles.iter().find(|handle| &handle.name == name);
            let Some(handle) = handle else {
                return Err(Error::new(format!(
                    "the ABI names the handle {name}, and has none"
                )));
            };
            let free = &handle.free;
            let is_shared = handle.is_shared;
            let memory = match &handle.memory {
                Some(function) => format!("Some(library::{function})"),
                None => "None".to_owned(),
            };
            let made = format!(
                "make_handle({copied}, library::{free}, \"{name}\", {is_shared}, {memory})"
            );
            (made, false)
        }
        ValueType::Bool | ValueType::F64 => (copied, false),
    })
}

/// The name of the table of the values an enum has.
pub fn get_values_name(enum_name: &str) -> String {
    let mut words = Vec::new();
    let mut word = String::new();
    for letter in enum_name.chars() {
        if letter.is_uppercase() && !word.is_empty() {
            words.push(std::mem::take(&mut word));
        }
        word.push(letter);
    }
    words.push(word);
    format!("{}_VALUES", to_upper_snake_case(&words))
}

/// The type one value has in TypeScript.
pub fn get_script_type(value: &ValueType) -> String {
    match value {
        ValueType::Bool => "boolean".to_owned(),
        ValueType::I64 | ValueType::U64 => "bigint".to_owned(),
        ValueType::Text | ValueType::OwnedText => "string".to_owned(),
        ValueType::Enum(name) | ValueType::Struct(name) | ValueType::Handle(name) => name.clone(),
        _ => "number".to_owned(),
    }
}

/// The TypeScript type of a parameter or a result, by how it carries its values. Text, a
/// handle that is passed and a value that may be left out may be null.
pub fn get_script_member_type(value: &ValueType, pass: &Pass) -> String {
    if is_float_array(value, pass) {
        return "Float64Array".to_owned();
    }
    let one = get_script_type(value);
    let is_text = matches!(value, ValueType::Text | ValueType::OwnedText);
    let is_handle = matches!(value, ValueType::Handle(_));
    match pass {
        Pass::Value if is_text || is_handle => format!("{one} | null"),
        Pass::Out if is_text => format!("{one} | null"),
        Pass::Value | Pass::Required | Pass::Out | Pass::Length | Pass::OutLength => one,
        Pass::Optional => format!("{one} | null"),
        Pass::Array { .. } | Pass::FixedArray { .. } | Pass::OutArray { .. } if is_text => {
            format!("({one} | null)[]")
        }
        Pass::Array { .. } | Pass::FixedArray { .. } | Pass::OutArray { .. } => format!("{one}[]"),
    }
}

/// A field of an object, in TypeScript. A text, or a value that may be left out, is a field
/// that may be left out: the addon does not take null for one, and gives none.
pub fn get_script_field(name: &str, value: &ValueType, pass: &Pass) -> String {
    let script_name = get_script_name(name);
    let is_text = matches!(value, ValueType::Text | ValueType::OwnedText);
    let is_one = matches!(pass, Pass::Value | Pass::Out);
    if *pass == Pass::Optional || (is_one && is_text) {
        return format!("{script_name}?: {}", get_script_type(value));
    }
    format!("{script_name}: {}", get_script_member_type(value, pass))
}

/// The name of a parameter or of a field of an object: `relTime` for `rel_time`.
pub fn get_script_name(name: &str) -> String {
    to_camel_case(&split_words(name))
}

/// The name of a parameter of a function: `new_` for `new`.
pub fn get_parameter_name(name: &str) -> String {
    escape_name(get_script_name(name), &[&KEYWORDS, &FUNCTION_NAMES])
}

/// The name of a function of `index.js`: `getLine` for `abc_get_line`, and `delete_` for
/// `abc_delete`.
pub fn get_function_name(abi: &Abi, name: &str) -> String {
    let function_name = to_camel_case(&get_function_words(abi, name));
    escape_name(function_name, &[&KEYWORDS, &MODULE_NAMES])
}

/// The name of a constant: `MAX_TAGS` for `ABC_MAX_TAGS`.
pub fn get_constant_name(abi: &Abi, name: &str) -> String {
    let constant_name = to_upper_snake_case(&get_constant_words(abi, name));
    escape_name(constant_name, &[&MODULE_CONSTANTS])
}

/// The name of a parameter in the Rust of the addon: C's own, or `arena_` for `arena`.
pub fn get_addon_name(name: &str) -> String {
    escape_name(name.to_owned(), &[&ADDON_NAMES])
}

fn get_unwritten_error(value: &ValueType) -> Error {
    Error::new(format!(
        "JavaScript: {value:?} inside a struct or an array is not written yet"
    ))
}
