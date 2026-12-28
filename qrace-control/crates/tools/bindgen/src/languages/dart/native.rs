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

//! The file of what C has: each struct as it lies in memory, and each function as the library has it.

use super::types::{
    get_c_type, get_carrier_type, get_function_name, get_local_name, get_type_name,
};
use super::{INDENT, write_docs};
use crate::abi::{Abi, Field, Function, Pass, Returns, Struct, ValueType};
use crate::languages::code::Code;

/// The file of the structs and the functions of C.
pub fn write_native(abi: &Abi) -> String {
    let mut code = Code::new(INDENT);
    write_docs(&mut code, "What the library has, as C sees it.");
    code.line("library;");
    code.line("");
    code.line("import 'dart:ffi';");
    code.line("");
    code.line("import 'runtime.dart' show library;");
    code.line("");
    for item in &abi.structs {
        write_struct(&mut code, abi, item);
    }
    for function in &abi.functions {
        write_function(&mut code, abi, function);
    }
    code.finish()
}

fn write_struct(code: &mut Code, abi: &Abi, item: &Struct) {
    code.open(&format!(
        "final class {} extends Struct {{",
        get_type_name(abi, &item.name)
    ));
    for field in &item.fields {
        write_field(code, abi, field);
    }
    code.close("}");
    code.line("");
}

fn write_field(code: &mut Code, abi: &Abi, field: &Field) {
    let name = get_local_name(&field.name);
    let c_type = get_c_type(abi, &field.value);
    match &field.pass {
        Pass::Optional | Pass::Array { .. } => {
            code.line(&format!("external Pointer<{c_type}> {name};"));
        }
        Pass::FixedArray { size, .. } => {
            code.line(&format!("@Array({size})"));
            code.line(&format!("external Array<{c_type}> {name};"));
        }
        _ => {
            // A pointer and a struct say themselves what C has.
            let is_number = !matches!(
                field.value,
                ValueType::Text
                    | ValueType::OwnedText
                    | ValueType::Handle(_)
                    | ValueType::Struct(_)
            );
            if is_number {
                code.line(&format!("@{c_type}()"));
            }
            code.line(&format!("external {} {name};", get_carrier_type(&c_type)));
        }
    }
}

fn write_function(code: &mut Code, abi: &Abi, function: &Function) {
    let returned = match &function.returns {
        Returns::Status => "Int32".to_owned(),
        Returns::Nothing => "Void".to_owned(),
        Returns::Value(value) => get_c_type(abi, value),
    };
    let taken: Vec<String> = (function.parameters.iter())
        .map(|parameter| get_parameter_type(abi, &parameter.value, &parameter.pass))
        .collect();
    let carried: Vec<String> = taken
        .iter()
        .map(|c_type| get_carrier_type(c_type))
        .collect();
    code.line(&format!(
        "final {} = library.lookupFunction<",
        get_function_name(abi, &function.name)
    ));
    code.open_block();
    code.line(&format!("{returned} Function({}),", taken.join(", ")));
    code.line(&format!(
        "{} Function({})",
        get_carrier_type(&returned),
        carried.join(", ")
    ));
    code.close(&format!(">('{}');", function.name));
    code.line("");
}

fn get_parameter_type(abi: &Abi, value: &ValueType, pass: &Pass) -> String {
    let c_type = get_c_type(abi, value);
    match pass {
        Pass::Value | Pass::Length => c_type,
        Pass::OutArray { .. } => format!("Pointer<Pointer<{c_type}>>"),
        _ => format!("Pointer<{c_type}>"),
    }
}
