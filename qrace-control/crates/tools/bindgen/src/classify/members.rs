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

//! Says how each parameter of a function, or each field of a struct, carries its values.
//!
//! The conventions of the ABI decide it: a `const char *` is text, a pointer to a struct that
//! is not `#[repr(C)]` is a handle, a pointer that a `size_t` beside it counts is an array, any
//! other pointer to a constant value is a value that may be left out, and a pointer to a value
//! that may be written is a result.

use std::collections::BTreeMap;

use super::types::{CHAR_NAME, Types, get_array_size, get_value_type};
use crate::abi::{Pass, ValueType};
use crate::error::{Error, Result};
use crate::source::{CType, Member};

/// What the name of a length ends with, after the name of its array or of one of its values.
const LENGTH_ENDINGS: [&str; 2] = ["_count", "_length"];
const LENGTH_TYPE: &str = "usize";
/// How an integer that counts something is named: by one of these words alone, or with one of
/// them at its end or its start.
const COUNT_NAMES: [&str; 6] = ["count", "length", "len", "size", "num", "n"];
const COUNT_ENDINGS: [&str; 4] = ["_count", "_length", "_len", "_size"];
const COUNT_STARTS: [&str; 2] = ["num_", "n_"];
const INTEGER_NAMES: [&str; 7] = ["u8", "u16", "u32", "i32", "i64", "u64", "usize"];

/// Whether the members are the parameters of a function, which also take handles and give
/// results, or the fields of a struct, which also hold arrays in place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Parameters,
    Fields,
}

/// Classifies the members, in their order. What `bindings.toml` says of them is
/// `stated_lengths`, the length of each array whose name does not give it away, and
/// `stated_values`, the members that are one value each though they read as an array or as
/// its length.
///
/// An error starts with the name of the member it is about.
pub fn classify_members(
    members: &[Member],
    stated_lengths: Option<&BTreeMap<String, String>>,
    stated_values: &[String],
    types: &Types,
    place: Place,
) -> Result<Vec<(ValueType, Pass)>> {
    check_stated_values_exist(members, stated_values)?;
    let lengths = find_lengths(members, stated_lengths, types)?;
    let mut classified = Vec::new();
    for member in members {
        let (value, pass) = classify_member(member, &lengths, types, place)
            .map_err(|error| Error::new(format!("`{}`: {}", member.name, error.message)))?;
        classified.push((value, pass));
    }
    check_no_array_is_taken_for_a_value(members, &classified, &lengths, stated_values)?;
    check_no_bytes_are_taken_for_a_value(members, &classified, stated_values)?;
    check_no_text_is_counted(members, &classified, &lengths, stated_values)?;
    Ok(classified)
}

fn check_stated_values_exist(members: &[Member], stated_values: &[String]) -> Result<()> {
    for name in stated_values {
        if find_member(members, name).is_none() {
            return Err(Error::new(format!(
                "`{name}`: bindings.toml lists it under [values], and there is no `{name}`"
            )));
        }
    }
    Ok(())
}

/// The length of each array, by the array's name: the one stated, else the one its name
/// gives away.
fn find_lengths(
    members: &[Member],
    stated_lengths: Option<&BTreeMap<String, String>>,
    types: &Types,
) -> Result<BTreeMap<String, String>> {
    let mut lengths = BTreeMap::new();
    if let Some(stated_lengths) = stated_lengths {
        for (array, length) in stated_lengths {
            check_stated_length(members, array, length, types)?;
            lengths.insert(array.clone(), length.clone());
        }
    }
    for member in members {
        if lengths.contains_key(&member.name) || !can_be_array(&member.ctype, types) {
            continue;
        }
        if let Some(length) = infer_length(member, members) {
            lengths.insert(member.name.clone(), length);
        }
    }
    Ok(lengths)
}

fn check_stated_length(members: &[Member], array: &str, length: &str, types: &Types) -> Result<()> {
    let Some(array_member) = find_member(members, array) else {
        return Err(Error::new(format!(
            "`{array}`: bindings.toml gives it a length, and there is no `{array}`"
        )));
    };
    let Some(length_member) = find_member(members, length) else {
        return Err(Error::new(format!(
            "`{array}`: bindings.toml gives it the length `{length}`, and there is no `{length}`"
        )));
    };
    if !can_be_array(&array_member.ctype, types) {
        return Err(Error::new(format!(
            "`{array}`: bindings.toml gives it a length, and it is no array"
        )));
    }
    if !is_length_of(&length_member.ctype, &array_member.ctype) {
        return Err(Error::new(format!(
            "`{array}`: bindings.toml gives it the length `{length}`, which is no `{LENGTH_TYPE}`"
        )));
    }
    Ok(())
}

/// Whether a member may hold several values: a pointer to values that are not text or a
/// handle, an array in place, or a pointer the function writes a pointer to values to.
fn can_be_array(ctype: &CType, types: &Types) -> bool {
    match ctype {
        CType::Named(_) => false,
        CType::Array { .. } => true,
        CType::Pointer { is_const: true, to } => match to.as_ref() {
            CType::Named(name) => name != CHAR_NAME && !types.handles.contains(name),
            CType::Pointer { is_const, to } => *is_const && is_char(to),
            CType::Array { .. } => false,
        },
        CType::Pointer {
            is_const: false,
            to,
        } => is_out_array_target(to),
    }
}

/// `const T *`, with `T` no `char`: what a function writes to give an array it keeps.
fn is_out_array_target(target: &CType) -> bool {
    match target {
        CType::Pointer { is_const: true, to } => {
            matches!(to.as_ref(), CType::Named(_)) && !is_char(to)
        }
        _ => false,
    }
}

fn is_char(ctype: &CType) -> bool {
    matches!(ctype, CType::Named(name) if name == CHAR_NAME)
}

/// A length is a `size_t`; that of an array the function gives is a `size_t` it writes.
fn is_length_of(length: &CType, array: &CType) -> bool {
    let is_out_array = matches!(
        array,
        CType::Pointer {
            is_const: false,
            ..
        }
    );
    match length {
        CType::Named(name) => !is_out_array && name == LENGTH_TYPE,
        CType::Pointer {
            is_const: false,
            to,
        } => is_out_array && matches!(to.as_ref(), CType::Named(name) if name == LENGTH_TYPE),
        _ => false,
    }
}

/// The member that is the array's length by its name: `values_count` or `values_length` for
/// `values`, or the same after `value`; `fluxes` is counted by `flux_count` too.
fn infer_length(array: &Member, members: &[Member]) -> Option<String> {
    let name = array.name.as_str();
    let without_s = name.strip_suffix('s').unwrap_or(name);
    let without_es = name.strip_suffix("es").unwrap_or(name);
    for stem in [name, without_s, without_es] {
        for ending in LENGTH_ENDINGS {
            let candidate = format!("{stem}{ending}");
            let is_length = find_member(members, &candidate)
                .is_some_and(|member| is_length_of(&member.ctype, &array.ctype));
            if is_length {
                return Some(candidate);
            }
        }
    }
    None
}

fn find_member<'a>(members: &'a [Member], name: &str) -> Option<&'a Member> {
    members.iter().find(|member| member.name == name)
}

fn classify_member(
    member: &Member,
    lengths: &BTreeMap<String, String>,
    types: &Types,
    place: Place,
) -> Result<(ValueType, Pass)> {
    let length = lengths.get(&member.name).cloned();
    let is_length = lengths.values().any(|name| *name == member.name);
    match &member.ctype {
        CType::Named(_) if is_length => Ok((ValueType::Usize, Pass::Length)),
        CType::Named(name) => Ok((get_value_type(name, types)?, Pass::Value)),
        CType::Array { of, size } => classify_fixed_array(of, size, length, types, place),
        CType::Pointer { is_const: true, to } => classify_input_pointer(to, length, types, place),
        CType::Pointer {
            is_const: false,
            to: _,
        } if is_length => Ok((ValueType::Usize, Pass::OutLength)),
        CType::Pointer {
            is_const: false,
            to,
        } => classify_output_pointer(to, length, types, place),
    }
}

fn classify_fixed_array(
    of: &CType,
    size: &str,
    length: Option<String>,
    types: &Types,
    place: Place,
) -> Result<(ValueType, Pass)> {
    if place == Place::Parameters {
        return Err(Error::new(
            "an array in place is a pointer when it is a parameter: write it as one",
        ));
    }
    let value = match of {
        CType::Named(name) => get_value_type(name, types)?,
        CType::Pointer { is_const: true, to } if is_char(to) => ValueType::Text,
        _ => {
            return Err(Error::new(
                "an array in place holds numbers, enums, structs or texts, and nothing else",
            ));
        }
    };
    let size = get_array_size(size, types)?;
    Ok((value, Pass::FixedArray { size, length }))
}

/// `const T *`: text, a handle, an array if something counts it, else a value that may be
/// left out.
fn classify_input_pointer(
    target: &CType,
    length: Option<String>,
    types: &Types,
    place: Place,
) -> Result<(ValueType, Pass)> {
    match target {
        CType::Named(name) if name == CHAR_NAME => Ok((ValueType::Text, Pass::Value)),
        CType::Named(name) if types.handles.contains(name) => classify_handle(name, place),
        CType::Named(name) => {
            let value = get_value_type(name, types)?;
            match length {
                Some(length) => Ok((value, Pass::Array { length })),
                None => Ok((value, Pass::Optional)),
            }
        }
        CType::Pointer { is_const: true, to } if is_char(to) => match length {
            Some(length) => Ok((ValueType::Text, Pass::Array { length })),
            None => Err(Error::new(
                "it is an array of texts, and nothing says how many: name its length \
                 `<name>_count`, or state it under [arrays] in bindings.toml",
            )),
        },
        _ => Err(Error::new(
            "it is a pointer to what is no value, text or handle",
        )),
    }
}

/// `T *`: a handle the function may change, or a place the function writes a result to.
fn classify_output_pointer(
    target: &CType,
    length: Option<String>,
    types: &Types,
    place: Place,
) -> Result<(ValueType, Pass)> {
    if let CType::Named(name) = target
        && types.handles.contains(name)
    {
        return classify_handle(name, place);
    }
    if place == Place::Fields {
        return Err(Error::new(
            "a field is a pointer to what may be written, which only a parameter can be",
        ));
    }
    match target {
        CType::Named(name) if name == CHAR_NAME => Ok((ValueType::OwnedText, Pass::Value)),
        CType::Named(name) => Ok((get_value_type(name, types)?, Pass::Out)),
        CType::Pointer {
            is_const: false,
            to,
        } => match to.as_ref() {
            CType::Named(name) if name == CHAR_NAME => Ok((ValueType::OwnedText, Pass::Out)),
            CType::Named(name) if types.handles.contains(name) => {
                Ok((ValueType::Handle(name.clone()), Pass::Out))
            }
            _ => Err(Error::new(
                "it gives a pointer that may be written to what is no text or handle",
            )),
        },
        CType::Pointer { is_const: true, to } => match (to.as_ref(), length) {
            (CType::Named(name), None) if name == CHAR_NAME => Ok((ValueType::Text, Pass::Out)),
            (CType::Named(name), Some(length)) => {
                Ok((get_value_type(name, types)?, Pass::OutArray { length }))
            }
            _ => Err(Error::new(
                "it gives an array, and nothing says how long: name its length \
                 `<name>_count`, or state it under [arrays] in bindings.toml",
            )),
        },
        CType::Array { .. } => Err(Error::new("it gives an array in place")),
    }
}

fn classify_handle(name: &str, place: Place) -> Result<(ValueType, Pass)> {
    if place == Place::Fields {
        return Err(Error::new(
            "a field is a handle, which only a parameter can be",
        ));
    }
    Ok((ValueType::Handle(name.to_owned()), Pass::Value))
}

/// An array and its length, under names the generator does not know, are read as a value
/// that may be left out, or a result, and a number beside it. A wrapper would then pass one
/// value where the library reads many: better to stop, until `bindings.toml` says which it is.
fn check_no_array_is_taken_for_a_value(
    members: &[Member],
    classified: &[(ValueType, Pass)],
    lengths: &BTreeMap<String, String>,
    stated_values: &[String],
) -> Result<()> {
    let mut count = None;
    let mut pointer = None;
    for (member, (value, pass)) in members.iter().zip(classified) {
        if stated_values.contains(&member.name) {
            continue;
        }
        let is_length = lengths.values().any(|name| *name == member.name);
        if reads_as_count(member) && !is_length {
            count = count.or(Some(&member.name));
        } else if is_one_pointed_value(value, pass) {
            pointer = pointer.or(Some(&member.name));
        }
    }
    let (Some(count), Some(pointer)) = (count, pointer) else {
        return Ok(());
    };
    Err(Error::new(format!(
        "`{pointer}`: it is taken for one value, and `{count}` beside it reads as the length \
         of an array. If `{pointer}` is an array, name its length `{pointer}_count`, a \
         `{LENGTH_TYPE}`, or state it under [arrays] in bindings.toml; if it is one value, list \
         it under [values] there"
    )))
}

/// A pointer to bytes that nothing counts is more often a text or a buffer than one byte
/// that may be left out.
fn check_no_bytes_are_taken_for_a_value(
    members: &[Member],
    classified: &[(ValueType, Pass)],
    stated_values: &[String],
) -> Result<()> {
    for (member, (value, pass)) in members.iter().zip(classified) {
        let is_one_byte = *value == ValueType::U8 && is_one_pointed_value(value, pass);
        if is_one_byte && !stated_values.contains(&member.name) {
            return Err(Error::new(format!(
                "`{}`: it points to bytes, and nothing says how many. A text is a pointer to \
                 `{CHAR_NAME}`; an array has its length stated under [arrays] in bindings.toml; \
                 one byte is listed under [values] there",
                member.name
            )));
        }
    }
    Ok(())
}

/// Text ends with a zero, so an ABI that says how long one is may not end it so, and a
/// wrapper would pass the length as a number its caller makes up.
fn check_no_text_is_counted(
    members: &[Member],
    classified: &[(ValueType, Pass)],
    lengths: &BTreeMap<String, String>,
    stated_values: &[String],
) -> Result<()> {
    for (member, (value, pass)) in members.iter().zip(classified) {
        let is_one = matches!(pass, Pass::Value | Pass::Out);
        if !is_one || !matches!(value, ValueType::Text | ValueType::OwnedText) {
            continue;
        }
        for ending in COUNT_ENDINGS {
            let count = format!("{}{ending}", member.name);
            let is_integer = find_member(members, &count).is_some_and(reads_as_count);
            let is_length = lengths.values().any(|name| *name == count);
            if is_integer && !is_length && !stated_values.contains(&count) {
                return Err(Error::new(format!(
                    "`{count}`: it reads as the length of the text `{}`, which ends with a \
                     zero and is passed with no length. If it counts something else, list it \
                     under [values] in bindings.toml",
                    member.name
                )));
            }
        }
    }
    Ok(())
}

/// Whether a member is an integer, or one the function writes, named as what counts
/// something: `n`, `len`, `values_count`, `num_bins`.
fn reads_as_count(member: &Member) -> bool {
    let integer = match &member.ctype {
        CType::Named(name) => name,
        CType::Pointer {
            is_const: false,
            to,
        } => match to.as_ref() {
            CType::Named(name) => name,
            _ => return false,
        },
        _ => return false,
    };
    let name = member.name.as_str();
    let is_named_as_count = COUNT_NAMES.contains(&name)
        || COUNT_ENDINGS.iter().any(|ending| name.ends_with(ending))
        || COUNT_STARTS.iter().any(|start| name.starts_with(start));
    INTEGER_NAMES.contains(&integer.as_str()) && is_named_as_count
}

/// Whether a member was classified as a pointer to one number, enum or struct: a value that
/// may be left out, or a result. Texts and handles are pointers of other kinds.
fn is_one_pointed_value(value: &ValueType, pass: &Pass) -> bool {
    let is_plain = !matches!(
        value,
        ValueType::Text | ValueType::OwnedText | ValueType::Handle(_)
    );
    matches!(pass, Pass::Optional) || (*pass == Pass::Out && is_plain)
}
