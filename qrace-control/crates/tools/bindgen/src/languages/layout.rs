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

//! Where C puts the fields of a struct, for a language that reads memory by offset. Every
//! machine a wrapper runs on has pointers and `size_t` of 8 bytes, and aligns a value to its
//! own size.

use crate::abi::{Abi, Field, Pass, Struct, ValueType, get_struct};
use crate::error::Result;

/// The bytes a pointer or a `size_t` takes.
const POINTER_SIZE: u64 = 8;

/// How many bytes something takes, and the multiple of bytes it starts at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub bytes: u64,
    pub alignment: u64,
}

/// Where the fields of a struct are, in the order the struct has them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructLayout {
    pub offsets: Vec<u64>,
    /// The unused bytes after each field, before the next or the end.
    pub paddings: Vec<u64>,
    pub size: Size,
}

/// The size of one value.
pub fn get_value_size(abi: &Abi, value: &ValueType) -> Result<Size> {
    let bytes = match value {
        ValueType::Bool | ValueType::U8 => 1,
        ValueType::U16 => 2,
        ValueType::U32 | ValueType::I32 | ValueType::Enum(_) => 4,
        ValueType::I64 | ValueType::U64 | ValueType::F64 => 8,
        ValueType::Usize | ValueType::Text | ValueType::OwnedText | ValueType::Handle(_) => {
            POINTER_SIZE
        }
        ValueType::Struct(name) => return Ok(get_struct_layout(abi, get_struct(abi, name)?)?.size),
    };
    Ok(Size {
        bytes,
        alignment: bytes,
    })
}

/// Where C puts each field of a struct, and how large the struct is.
pub fn get_struct_layout(abi: &Abi, item: &Struct) -> Result<StructLayout> {
    let mut offsets = Vec::new();
    let mut ends = Vec::new();
    let mut alignment = 1;
    let mut end = 0;
    for field in &item.fields {
        let size = get_field_size(abi, field)?;
        let offset = round_up(end, size.alignment);
        end = offset + size.bytes;
        alignment = alignment.max(size.alignment);
        offsets.push(offset);
        ends.push(end);
    }
    let bytes = round_up(end, alignment);
    let mut paddings = Vec::new();
    for (index, end) in ends.iter().enumerate() {
        let next = offsets.get(index + 1).copied().unwrap_or(bytes);
        paddings.push(next - end);
    }
    Ok(StructLayout {
        offsets,
        paddings,
        size: Size { bytes, alignment },
    })
}

/// The offset of the field with a name, which the struct has.
pub fn get_field_offset(item: &Struct, layout: &StructLayout, name: &str) -> u64 {
    let index = item.fields.iter().position(|field| field.name == name);
    layout.offsets[index.expect("a length names a field of its struct")]
}

fn get_field_size(abi: &Abi, field: &Field) -> Result<Size> {
    let value = get_value_size(abi, &field.value)?;
    Ok(match &field.pass {
        Pass::Value | Pass::Length => value,
        Pass::FixedArray { size, .. } => Size {
            bytes: value.bytes * size,
            alignment: value.alignment,
        },
        Pass::Optional | Pass::Required | Pass::Array { .. } | Pass::Out => Size {
            bytes: POINTER_SIZE,
            alignment: POINTER_SIZE,
        },
        Pass::OutArray { .. } | Pass::OutLength => Size {
            bytes: POINTER_SIZE,
            alignment: POINTER_SIZE,
        },
    })
}

fn round_up(offset: u64, alignment: u64) -> u64 {
    offset.div_ceil(alignment) * alignment
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::languages::tests::get_small_abi;

    #[test]
    fn fields_are_aligned_to_their_own_size() {
        let abi = get_small_abi();

        let point = get_struct_layout(&abi, get_struct(&abi, "AbcPoint").unwrap()).unwrap();
        let line = get_struct_layout(&abi, get_struct(&abi, "AbcLine").unwrap()).unwrap();

        assert_eq!(point.offsets, [0, 8, 16]);
        assert_eq!((point.size.bytes, point.size.alignment), (24, 8));
        // points, point_count, color, tags, is_closed
        assert_eq!(line.offsets, [0, 8, 16, 20, 22]);
        assert_eq!(line.paddings, [0, 0, 0, 0, 1]);
        assert_eq!((line.size.bytes, line.size.alignment), (24, 8));
    }
}
