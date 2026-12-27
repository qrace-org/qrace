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

//! The types a crate declares, by what C can do with each.

use std::collections::{BTreeMap, BTreeSet};

use crate::abi::ValueType;
use crate::error::{Error, Result};
use crate::source::Source;

/// The name C's `char` has in Rust: a pointer to it is text.
pub const CHAR_NAME: &str = "c_char";

#[derive(Debug, Clone, Default)]
pub struct Types {
    pub enums: BTreeSet<String>,
    /// The `#[repr(C)]` structs, whose fields C reads.
    pub structs: BTreeSet<String>,
    /// The other structs, which C only holds pointers to.
    pub handles: BTreeSet<String>,
    pub constants: BTreeMap<String, u64>,
}

/// The names of the types a crate declares for C, by kind.
pub fn get_types(source: &Source) -> Types {
    let mut types = Types::default();
    for item in &source.enums {
        types.enums.insert(item.name.clone());
    }
    for item in &source.structs {
        if item.is_repr_c {
            types.structs.insert(item.name.clone());
        } else {
            types.handles.insert(item.name.clone());
        }
    }
    for constant in &source.constants {
        types
            .constants
            .insert(constant.name.clone(), constant.value);
    }
    types
}

/// What a value of the type `name` is: a number, an enum or a struct. Text and handles are
/// pointers, and are told apart where pointers are.
pub fn get_value_type(name: &str, types: &Types) -> Result<ValueType> {
    let value = match name {
        "bool" => ValueType::Bool,
        "u8" => ValueType::U8,
        "u16" => ValueType::U16,
        "u32" => ValueType::U32,
        "i32" => ValueType::I32,
        "i64" => ValueType::I64,
        "u64" => ValueType::U64,
        "usize" => ValueType::Usize,
        "f64" => ValueType::F64,
        _ if types.enums.contains(name) => ValueType::Enum(name.to_owned()),
        _ if types.structs.contains(name) => ValueType::Struct(name.to_owned()),
        _ if types.handles.contains(name) => {
            return Err(Error::new(format!(
                "`{name}` is not `#[repr(C)]`, so it can be pointed to and not passed"
            )));
        }
        _ => {
            return Err(Error::new(format!(
                "`{name}` is no type the generator knows: it knows bool, u8, u16, u32, i32, i64, \
                 u64, usize, f64, and the public structs and int-sized enums of the crate that \
                 `skip` in bindings.toml does not name"
            )));
        }
    };
    Ok(value)
}

/// The size of a fixed array, written as a number or as the name of a constant.
pub fn get_array_size(size: &str, types: &Types) -> Result<u64> {
    if let Ok(number) = size.parse() {
        return Ok(number);
    }
    types.constants.get(size).copied().ok_or_else(|| {
        Error::new(format!(
            "the size `{size}` of its array is no public constant that is a whole number"
        ))
    })
}
