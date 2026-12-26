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

//! The statements that copy an array between C# and C, for a field or a parameter alike.

use super::types::{from_native, get_managed_type, get_native_type, to_native};
use crate::abi::ValueType;
use crate::error::{Error, Result};
use crate::languages::code::Code;

/// Copies the managed array `managed` to the arena, and leaves a pointer to the copy in a
/// new local `target`.
pub fn write_array_to_native(
    code: &mut Code,
    value: &ValueType,
    managed: &str,
    target: &str,
) -> Result<()> {
    match value {
        ValueType::Bool => code.line(&format!("var {target} = arena.Bools({managed});")),
        ValueType::Text => code.line(&format!("var {target} = arena.Texts({managed});")),
        ValueType::Struct(_) => {
            let native = get_native_type(value);
            code.line(&format!(
                "var {target} = arena.Allocate<{native}>({managed}.Length);"
            ));
            write_loop(code, &format!("{managed}.Length"));
            let element = to_native(value, &format!("{managed}[i]"));
            code.line(&format!("{target}[i] = {element};"));
            code.close("}");
        }
        ValueType::Enum(_) | ValueType::Handle(_) | ValueType::OwnedText => {
            return Err(Error::new(format!(
                "C#: an array of {value:?} is not written yet"
            )));
        }
        _ => code.line(&format!("var {target} = arena.Copy({managed});")),
    }
    Ok(())
}

/// Reads the `count` values C keeps at `pointer` into a new managed array `target`. A null
/// pointer is an empty array, whatever the count.
pub fn write_array_from_native(
    code: &mut Code,
    value: &ValueType,
    pointer: &str,
    count: &str,
    target: &str,
) -> Result<()> {
    match value {
        ValueType::Bool => code.line(&format!(
            "var {target} = Arena.ReadBools({pointer}, {count});"
        )),
        ValueType::Text => code.line(&format!(
            "var {target} = Arena.ReadTexts({pointer}, {count});"
        )),
        ValueType::Struct(_) => {
            let managed = get_managed_type(value);
            code.line(&format!(
                "var {target} = new {managed}[{pointer} == null ? 0 : checked((int){count})];"
            ));
            write_loop(code, &format!("{target}.Length"));
            let element = from_native(value, &format!("{pointer}[i]"));
            code.line(&format!("{target}[i] = {element};"));
            code.close("}");
        }
        ValueType::Enum(_) | ValueType::Handle(_) | ValueType::OwnedText => {
            return Err(Error::new(format!(
                "C#: an array of {value:?} is not written yet"
            )));
        }
        _ => code.line(&format!(
            "var {target} = Arena.ReadArray({pointer}, {count});"
        )),
    }
    Ok(())
}

/// Opens a loop over `count` values, with the index `i`.
pub fn write_loop(code: &mut Code, count: &str) {
    code.line(&format!("for (var i = 0; i < {count}; i++)"));
    code.open("{");
}
