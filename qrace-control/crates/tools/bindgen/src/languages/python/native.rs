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
//! The file of what C has: its structs, and its functions with what each takes and returns.

use super::types::{get_c_type, get_local_name};
use super::{INDENT, open_class, write_docstring};
use crate::abi::{Abi, Field, Function, Parameter, Pass, Returns, Struct};
use crate::error::Result;
use crate::languages::code::Code;
use crate::languages::plan::sort_by_use;

/// The file of the structs and functions of C.
pub fn write_native(abi: &Abi) -> Result<String> {
    let mut code = Code::new(INDENT);
    write_docstring(
        &mut code,
        "The structs and functions of C, as `ctypes` has them.",
    );
    code.line("");
    code.line("import ctypes");
    code.line("");
    code.line("from .._library import open_library");
    for item in sort_by_use(&abi.structs)? {
        write_struct(&mut code, item);
    }
    code.line("");
    code.line("");
    code.line(&format!("LIBRARY = open_library(\"{}\")", abi.library));
    for function in &abi.functions {
        write_function(&mut code, function);
    }
    Ok(code.finish())
}

fn write_struct(code: &mut Code, item: &Struct) {
    open_class(code, &format!("class {}(ctypes.Structure):", item.name), "");
    code.open("_fields_ = [");
    for field in &item.fields {
        let name = get_local_name(&field.name);
        code.line(&format!("(\"{name}\", {}),", get_field_type(field)));
    }
    code.close("]");
    code.close_block();
}

fn get_field_type(field: &Field) -> String {
    let one = get_c_type(&field.value);
    match &field.pass {
        Pass::Value | Pass::Length => one,
        Pass::FixedArray { size, .. } => format!("{one} * {size}"),
        _ => format!("ctypes.POINTER({one})"),
    }
}

fn write_function(code: &mut Code, function: &Function) {
    let name = &function.name;
    let taken: Vec<String> = function.parameters.iter().map(get_parameter_type).collect();
    let returned = match &function.returns {
        Returns::Status => "ctypes.c_int32".to_owned(),
        Returns::Nothing => "None".to_owned(),
        Returns::Value(value) => get_c_type(value),
    };
    code.line("");
    code.line(&format!("{name} = LIBRARY.{name}"));
    code.line(&format!("{name}.argtypes = [{}]", taken.join(", ")));
    code.line(&format!("{name}.restype = {returned}"));
}

fn get_parameter_type(parameter: &Parameter) -> String {
    let one = get_c_type(&parameter.value);
    match &parameter.pass {
        Pass::Value | Pass::Length => one,
        Pass::OutArray { .. } => format!("ctypes.POINTER(ctypes.POINTER({one}))"),
        _ => format!("ctypes.POINTER({one})"),
    }
}
