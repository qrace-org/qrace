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

//! A type as C sees it, read from a type written in Rust.

use syn::{Expr, Lit, Type};

use crate::error::{Error, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CType {
    /// A number, `bool`, `c_char`, or a struct or an enum of the crate, by its name.
    Named(String),
    Pointer {
        is_const: bool,
        to: Box<CType>,
    },
    /// `size` is a number, or the name of a constant that holds it.
    Array {
        of: Box<CType>,
        size: String,
    },
}

/// Reads a name, a pointer or an array; anything else, such as a reference or a function
/// pointer, has no place in a C ABI the generator can wrap.
pub fn read_type(written: &Type) -> Result<CType> {
    match written {
        Type::Path(path) => read_name(&path.path).map(CType::Named),
        Type::Ptr(pointer) => Ok(CType::Pointer {
            is_const: pointer.const_token.is_some(),
            to: Box::new(read_type(&pointer.elem)?),
        }),
        Type::Array(array) => Ok(CType::Array {
            of: Box::new(read_type(&array.elem)?),
            size: read_size(&array.len)?,
        }),
        Type::Paren(inner) => read_type(&inner.elem),
        Type::Group(inner) => read_type(&inner.elem),
        _ => Err(Error::new("its type is no name, pointer or array")),
    }
}

/// The last part of a path, so that `std::ffi::c_char` and `c_char` read alike.
fn read_name(path: &syn::Path) -> Result<String> {
    let Some(last) = path.segments.last() else {
        return Err(Error::new("its type has no name"));
    };
    if !last.arguments.is_empty() {
        return Err(Error::new(format!(
            "its type `{}` takes type arguments, which C has none of",
            last.ident
        )));
    }
    Ok(last.ident.to_string())
}

fn read_size(size: &Expr) -> Result<String> {
    match size {
        Expr::Lit(literal) => match &literal.lit {
            Lit::Int(number) => Ok(number.base10_digits().to_owned()),
            _ => Err(Error::new("the size of its array is no whole number")),
        },
        Expr::Path(constant) => read_name(&constant.path),
        _ => Err(Error::new(
            "the size of its array is neither a number nor a constant",
        )),
    }
}
