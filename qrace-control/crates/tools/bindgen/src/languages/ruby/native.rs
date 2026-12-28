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

//! The file of the functions of C, each with what it takes and returns.

use super::types::get_native_name;
use super::{INDENT, finish_module, open_module};
use crate::abi::{Abi, Function, Parameter, Pass, Returns, ValueType, get_struct};
use crate::error::{Error, Result};
use crate::languages::code::Code;

/// How many numbers of floating point the processors pass in registers.
const MAX_REGISTERS: usize = 8;

/// The file of the functions of C.
pub fn write_native(abi: &Abi) -> Result<String> {
    let mut code = Code::new(INDENT);
    code.line("require 'fiddle'");
    code.line("");
    open_module(&mut code, abi);
    code.line("# The functions of the shared library, which the wrapper over the layer finds.");
    code.open("module Native");
    code.line("LIBRARY = Fiddle.dlopen(LIBRARY_PATH)");
    for function in &abi.functions {
        code.line("");
        write_function(&mut code, abi, function)?;
    }
    code.close("end");
    Ok(finish_module(code))
}

/// The names of the fields of a struct that a function takes by value. `fiddle` passes no struct, but one
/// of one or two `double`s is passed as these would be, on the processors the library is built for, while
/// there are registers for them.
pub fn get_fields_by_value<'a>(
    abi: &'a Abi,
    function: &Function,
    name: &str,
) -> Result<Vec<&'a str>> {
    let fields = &get_struct(abi, name)?.fields;
    let is_doubles =
        (fields.iter()).all(|field| field.value == ValueType::F64 && field.pass == Pass::Value);
    if !is_doubles || fields.len() > 2 || count_registers(abi, function)? > MAX_REGISTERS {
        return Err(Error::new(format!(
            "{}: a `{name}` passed by value is not written for Ruby: only a struct of one or two doubles is",
            function.name
        )));
    }
    Ok(fields.iter().map(|field| field.name.as_str()).collect())
}

/// The registers that the doubles of a function take, alone or as the fields of a struct.
fn count_registers(abi: &Abi, function: &Function) -> Result<usize> {
    let mut count = 0;
    for parameter in &function.parameters {
        count += match (&parameter.pass, &parameter.value) {
            (Pass::Value, ValueType::F64) => 1,
            (Pass::Value, ValueType::Struct(name)) => get_struct(abi, name)?.fields.len(),
            _ => 0,
        };
    }
    Ok(count)
}

fn write_function(code: &mut Code, abi: &Abi, function: &Function) -> Result<()> {
    let mut taken = Vec::new();
    for parameter in &function.parameters {
        taken.extend(get_parameter_types(abi, function, parameter)?);
    }
    let returned = match &function.returns {
        Returns::Status => "Fiddle::TYPE_INT",
        Returns::Nothing => "Fiddle::TYPE_VOID",
        Returns::Value(value) => get_c_type(value),
    };
    let name = get_native_name(abi, &function.name);
    code.open(&format!(
        "{} = Fiddle::Function.new(",
        name.trim_start_matches("Native::")
    ));
    code.line(&format!("LIBRARY['{}'],", function.name));
    code.line(&format!("[{}],", taken.join(", ")));
    code.line(returned);
    code.close(")");
    Ok(())
}

fn get_parameter_types(
    abi: &Abi,
    function: &Function,
    parameter: &Parameter,
) -> Result<Vec<&'static str>> {
    Ok(match (&parameter.pass, &parameter.value) {
        (Pass::Value, ValueType::Struct(name)) => {
            let fields = get_fields_by_value(abi, function, name)?;
            vec!["Fiddle::TYPE_DOUBLE"; fields.len()]
        }
        (Pass::Value | Pass::Length, value) => vec![get_c_type(value)],
        _ => vec!["Fiddle::TYPE_VOIDP"],
    })
}

/// The type `fiddle` has for one value, where less than 0 is unsigned.
fn get_c_type(value: &ValueType) -> &'static str {
    match value {
        ValueType::Bool | ValueType::U8 => "-Fiddle::TYPE_CHAR",
        ValueType::U16 => "-Fiddle::TYPE_SHORT",
        ValueType::U32 => "-Fiddle::TYPE_INT",
        ValueType::I32 | ValueType::Enum(_) => "Fiddle::TYPE_INT",
        ValueType::I64 => "Fiddle::TYPE_LONG_LONG",
        ValueType::U64 => "-Fiddle::TYPE_LONG_LONG",
        ValueType::Usize => "Fiddle::TYPE_SIZE_T",
        ValueType::F64 => "Fiddle::TYPE_DOUBLE",
        _ => "Fiddle::TYPE_VOIDP",
    }
}
