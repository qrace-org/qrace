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

//! How C has the values of the ABI, and how each is read from a value of R and made into one.

use crate::abi::{Abi, Enum, ValueType};
use crate::languages::names::{escape_name, get_variant_words};

/// The words R keeps for itself, any of which a parameter of the ABI may be named.
const KEYWORDS: [&str; 12] = [
    "break", "else", "for", "function", "if", "in", "next", "repeat", "return", "while", "TRUE",
    "FALSE",
];

/// The type of one value in C.
pub fn get_c_type(value: &ValueType) -> String {
    match value {
        ValueType::Bool => "bool".to_owned(),
        ValueType::U8 => "uint8_t".to_owned(),
        ValueType::U16 => "uint16_t".to_owned(),
        ValueType::U32 => "uint32_t".to_owned(),
        ValueType::I32 => "int32_t".to_owned(),
        ValueType::I64 => "int64_t".to_owned(),
        ValueType::U64 => "uint64_t".to_owned(),
        ValueType::Usize => "size_t".to_owned(),
        ValueType::F64 => "double".to_owned(),
        ValueType::Text => "const char *".to_owned(),
        ValueType::OwnedText => "char *".to_owned(),
        ValueType::Enum(name) | ValueType::Struct(name) => name.clone(),
        ValueType::Handle(name) => format!("{name} *"),
    }
}

/// What the functions of a type are named after: `uint32` in `read_uint32_array`.
pub fn get_short_name(value: &ValueType) -> String {
    match value {
        ValueType::Text | ValueType::OwnedText => "text".to_owned(),
        ValueType::Handle(name) => name.clone(),
        _ => get_c_type(value).trim_end_matches("_t").to_owned(),
    }
}

/// How the value at an index of a vector of R is read. `name` is what an error calls it.
pub fn get_read(value: &ValueType, source: &str, index: &str, name: &str) -> String {
    let c_type = get_c_type(value);
    match value {
        ValueType::Bool => format!("read_flag({source}, {index}, {name})"),
        ValueType::F64 => format!("read_number({source}, {index}, {name})"),
        ValueType::Text | ValueType::OwnedText => format!("read_text({source}, {index}, {name})"),
        ValueType::Enum(item) => format!("read_{item}({source}, {index}, {name})"),
        ValueType::Struct(item) => {
            format!("read_{item}(VECTOR_ELT({source}, {index}), {name})")
        }
        ValueType::Handle(item) => format!("read_handle({source}, {name}, \"{item}\")"),
        _ => {
            let (min, max) = get_range(value);
            format!("({c_type})read_whole({source}, {index}, {name}, {min}, {max})")
        }
    }
}

/// How one value of R, which is not in an array, is read.
pub fn get_read_only(value: &ValueType, source: &str, name: &str) -> String {
    match value {
        ValueType::Text | ValueType::OwnedText => format!("read_text_or_null({source}, {name})"),
        ValueType::Struct(item) => format!("read_{item}({source}, {name})"),
        ValueType::Handle(_) => get_read(value, source, "0", name),
        _ => get_read(value, &format!("get_only({source}, {name})"), "0", name),
    }
}

/// How one value of C is made into one of R.
pub fn get_make(value: &ValueType, source: &str) -> String {
    match value {
        ValueType::Bool => format!("Rf_ScalarLogical({source})"),
        ValueType::Text | ValueType::OwnedText => format!("make_text({source})"),
        ValueType::Enum(item) => format!("make_text(get_{item}_name({source}))"),
        ValueType::Struct(item) => format!("make_{item}(&{source})"),
        _ => format!("Rf_ScalarReal({})", get_number(value, source)),
    }
}

/// The statement that puts one value of C at an index of a vector of R.
pub fn get_store(value: &ValueType, target: &str, index: &str, source: &str) -> String {
    match value {
        ValueType::Bool => format!("LOGICAL({target})[{index}] = {source};"),
        ValueType::Text | ValueType::OwnedText => {
            format!("SET_STRING_ELT({target}, {index}, make_string({source}));")
        }
        ValueType::Enum(item) => {
            format!("SET_STRING_ELT({target}, {index}, make_string(get_{item}_name({source})));")
        }
        ValueType::Struct(item) => {
            format!("SET_VECTOR_ELT({target}, {index}, make_{item}(&{source}));")
        }
        _ => format!("REAL({target})[{index}] = {};", get_number(value, source)),
    }
}

/// The type of the vector of R that has values of this type.
pub fn get_vector_type(value: &ValueType) -> &'static str {
    match value {
        ValueType::Bool => "LGLSXP",
        ValueType::Text | ValueType::OwnedText | ValueType::Enum(_) => "STRSXP",
        ValueType::Struct(_) | ValueType::Handle(_) => "VECSXP",
        _ => "REALSXP",
    }
}

/// The strings that R has the variants of an enum as, in the order of the variants.
pub fn get_choices(abi: &Abi, item: &Enum) -> Vec<String> {
    let variants = get_variant_words(abi, item);
    variants.iter().map(|words| words.join("_")).collect()
}

/// The name in C of the value of R that a parameter or a field is read from.
pub fn get_value_name(name: &str) -> String {
    format!("{}_value", name.trim_end_matches('_'))
}

/// The name of a parameter or a field in R: `repeat_` for `repeat`.
pub fn get_local_name(name: &str) -> String {
    escape_name(name.trim_end_matches('_').to_owned(), &[&KEYWORDS])
}

fn get_number(value: &ValueType, source: &str) -> String {
    match value {
        ValueType::I64 | ValueType::U64 | ValueType::Usize => {
            format!("get_exact((double){source})")
        }
        _ => source.to_owned(),
    }
}

/// The least and the greatest whole number of a type that a double has exactly.
fn get_range(value: &ValueType) -> (&'static str, &'static str) {
    match value {
        ValueType::U8 => ("0", "UINT8_MAX"),
        ValueType::U16 => ("0", "UINT16_MAX"),
        ValueType::U32 => ("0", "UINT32_MAX"),
        ValueType::I32 => ("INT32_MIN", "INT32_MAX"),
        ValueType::I64 => ("-MAX_WHOLE", "MAX_WHOLE"),
        _ => ("0", "MAX_WHOLE"),
    }
}
