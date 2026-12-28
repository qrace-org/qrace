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

//! The types of C# that carry the values of the ABI, and the expressions that turn one
//! into the other.

use crate::abi::{Abi, Pass, ValueType};
use crate::languages::names::{escape_name, get_constant_words, get_function_words};
use crate::languages::names::{split_words, to_camel_case, to_pascal_case};

/// What every class of C# has, which no member of ours may be named as.
const OBJECT_MEMBERS: [&str; 7] = [
    "Equals",
    "Finalize",
    "GetHashCode",
    "GetType",
    "MemberwiseClone",
    "ReferenceEquals",
    "ToString",
];
/// What the class of the functions has of its own, and the classes it uses.
const API_MEMBERS: [&str; 5] = ["Arena", "Check", "Native", "TakeText", "Version"];
/// What every record has, and what ours have of their own or use.
const RECORD_MEMBERS: [&str; 6] = [
    "Arena",
    "Clone",
    "EqualityContract",
    "FromNative",
    "PrintMembers",
    "ToNative",
];
/// The locals of a generated function.
const LOCALS: [&str; 4] = ["arena", "i", "returned", "uses"];
/// The words C# keeps for itself, any of which a parameter of the ABI may be named.
const KEYWORDS: [&str; 77] = [
    "abstract",
    "as",
    "base",
    "bool",
    "break",
    "byte",
    "case",
    "catch",
    "char",
    "checked",
    "class",
    "const",
    "continue",
    "decimal",
    "default",
    "delegate",
    "do",
    "double",
    "else",
    "enum",
    "event",
    "explicit",
    "extern",
    "false",
    "finally",
    "fixed",
    "float",
    "for",
    "foreach",
    "goto",
    "if",
    "implicit",
    "in",
    "int",
    "interface",
    "internal",
    "is",
    "lock",
    "long",
    "namespace",
    "new",
    "null",
    "object",
    "operator",
    "out",
    "override",
    "params",
    "private",
    "protected",
    "public",
    "readonly",
    "ref",
    "return",
    "sbyte",
    "sealed",
    "short",
    "sizeof",
    "stackalloc",
    "static",
    "string",
    "struct",
    "switch",
    "this",
    "throw",
    "true",
    "try",
    "typeof",
    "uint",
    "ulong",
    "unchecked",
    "unsafe",
    "ushort",
    "using",
    "virtual",
    "void",
    "volatile",
    "while",
];

/// The type a value has where C reads it: in a native struct, or passed to a function.
pub fn get_native_type(value: &ValueType) -> String {
    match value {
        ValueType::Bool | ValueType::U8 => "byte".to_owned(),
        ValueType::U16 => "ushort".to_owned(),
        ValueType::U32 => "uint".to_owned(),
        ValueType::I32 | ValueType::Enum(_) => "int".to_owned(),
        ValueType::I64 => "long".to_owned(),
        ValueType::U64 => "ulong".to_owned(),
        ValueType::Usize => "nuint".to_owned(),
        ValueType::F64 => "double".to_owned(),
        ValueType::Text | ValueType::OwnedText => "byte*".to_owned(),
        ValueType::Struct(name) => format!("{name}Native"),
        ValueType::Handle(_) => "nint".to_owned(),
    }
}

/// The native type of a parameter or a field, by how it carries its values.
pub fn get_native_member_type(value: &ValueType, pass: &Pass) -> String {
    let native = get_native_type(value);
    match pass {
        Pass::Value | Pass::FixedArray { .. } => native,
        Pass::Optional | Pass::Required | Pass::Array { .. } | Pass::Out => format!("{native}*"),
        Pass::OutArray { .. } => format!("{native}**"),
        Pass::Length => "nuint".to_owned(),
        Pass::OutLength => "nuint*".to_owned(),
    }
}

/// The type a value has for a user of the wrapper.
pub fn get_managed_type(value: &ValueType) -> String {
    match value {
        ValueType::Bool => "bool".to_owned(),
        ValueType::Text | ValueType::OwnedText => "string?".to_owned(),
        ValueType::Enum(name) | ValueType::Struct(name) | ValueType::Handle(name) => name.clone(),
        _ => get_native_type(value),
    }
}

/// The type of a parameter, a result or a property, by how it carries its values.
pub fn get_managed_member_type(value: &ValueType, pass: &Pass) -> String {
    let managed = get_managed_type(value);
    match pass {
        // A handle that is passed may be null, and one that is given is not.
        Pass::Value if matches!(value, ValueType::Handle(_)) => format!("{managed}?"),
        Pass::Value | Pass::Required | Pass::Out | Pass::Length | Pass::OutLength => managed,
        Pass::Optional => format!("{}?", managed.trim_end_matches('?')),
        Pass::Array { .. } | Pass::FixedArray { .. } | Pass::OutArray { .. } => {
            format!("{managed}[]")
        }
    }
}

/// The expression that turns one managed value into what C reads. Memory it needs is taken
/// from the local `arena`.
pub fn to_native(value: &ValueType, managed: &str) -> String {
    match value {
        ValueType::Bool => format!("(byte)({managed} ? 1 : 0)"),
        ValueType::Text | ValueType::OwnedText => format!("arena.Text({managed})"),
        // A cast makes an enum of any number, and the library must be given one it has.
        ValueType::Enum(_) => format!("(int)Arena.Checked({managed})"),
        ValueType::Struct(_) => format!("{managed}.ToNative(arena)"),
        _ => managed.to_owned(),
    }
}

/// The expression that turns one value C wrote into a managed one.
pub fn from_native(value: &ValueType, native: &str) -> String {
    match value {
        ValueType::Bool => format!("{native} != 0"),
        ValueType::Text => format!("Arena.ReadText({native})"),
        ValueType::OwnedText => format!("TakeText({native})"),
        ValueType::Enum(name) => format!("({name}){native}"),
        ValueType::Struct(name) => format!("{name}.FromNative({native})"),
        ValueType::Handle(name) => format!("new {name}({native})"),
        _ => native.to_owned(),
    }
}

/// The name of a function: `GetLine` for `abc_get_line`, and `Check_` for `abc_check`.
pub fn get_function_name(abi: &Abi, name: &str) -> String {
    let function_name = to_pascal_case(&get_function_words(abi, name));
    escape_name(function_name, &[&OBJECT_MEMBERS, &API_MEMBERS])
}

/// The name of a constant: `MaxTags` for `ABC_MAX_TAGS`.
pub fn get_constant_name(abi: &Abi, name: &str) -> String {
    let constant_name = to_pascal_case(&get_constant_words(abi, name));
    escape_name(constant_name, &[&OBJECT_MEMBERS, &API_MEMBERS])
}

/// The name of a property: `RelTime` for `rel_time`, and `Clone_` for `clone`.
pub fn get_property_name(name: &str) -> String {
    let property_name = to_pascal_case(&split_words(name));
    escape_name(property_name, &[&OBJECT_MEMBERS, &RECORD_MEMBERS])
}

/// The name of a field of a native struct: C's own, or `@event` for `event`.
pub fn get_native_field_name(name: &str) -> String {
    if KEYWORDS.contains(&name) {
        return format!("@{name}");
    }
    name.to_owned()
}

/// The name of a parameter or a local: `relTime` for `rel_time`, `@operator` for
/// `operator_`, and `arena_` for `arena`.
pub fn get_local_name(name: &str) -> String {
    let local = to_camel_case(&split_words(name));
    if KEYWORDS.contains(&local.as_str()) {
        return format!("@{local}");
    }
    escape_name(local, &[&LOCALS])
}

/// The name of the local that holds what C reads or writes for a parameter or a field.
pub fn get_native_local_name(name: &str) -> String {
    format!("{}Native", to_camel_case(&split_words(name)))
}
