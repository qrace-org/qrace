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

//! Arrays, copied one value at a time between a Java array and the memory C reads.

use super::types::{get_alignment, get_managed_type, get_size, read_value, write_value};
use crate::abi::ValueType;
use crate::error::Result;
use crate::languages::code::Code;

/// Copies the array `managed` to the arena, and leaves a pointer to the copy, or null for
/// an empty array, in a new local `target`.
pub fn write_array_to_native(
    code: &mut Code,
    value: &ValueType,
    managed: &str,
    target: &str,
) -> Result<()> {
    let size = get_size(value);
    let alignment = get_alignment(value);
    code.line(&format!(
        "MemorySegment {target} = Memory.allocate(arena, {size}, {alignment}, {managed}.length);"
    ));
    write_loop(code, &format!("{managed}.length"));
    let element = format!("{managed}[i]");
    code.line(&write_value(
        value,
        target,
        &format!("i * {size}"),
        &element,
    )?);
    code.close("}");
    Ok(())
}

/// Reads the `count` values C keeps at `pointer` into a new array `target`. A null pointer
/// is an empty array, whatever the count.
pub fn write_array_from_native(
    code: &mut Code,
    value: &ValueType,
    pointer: &str,
    count: &str,
    target: &str,
) -> Result<()> {
    let size = get_size(value);
    let managed = get_managed_type(value);
    let view = format!("{target}View");
    code.line(&format!(
        "{managed}[] {target} = new {managed}[Memory.count({pointer}, {count})];"
    ));
    code.line(&format!(
        "MemorySegment {view} = Memory.view({pointer}, {target}.length * {size});"
    ));
    write_loop(code, &format!("{target}.length"));
    let element = read_value(value, &view, &format!("i * {size}"))?;
    code.line(&format!("{target}[i] = {element};"));
    code.close("}");
    Ok(())
}

/// Opens a loop over `count` values, with the index `i`.
pub fn write_loop(code: &mut Code, count: &str) {
    code.open(&format!("for (int i = 0; i < {count}; i++) {{"));
}
