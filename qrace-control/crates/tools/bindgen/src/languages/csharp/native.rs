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

//! `Native.cs`: the functions and structs as C declares them.

use super::types::{get_native_field_name, get_native_member_type, get_native_type};
use super::{Context, start_file};
use crate::abi::{Pass, Returns, Struct};
use crate::languages::code::Code;

/// The file that declares the functions and the structs as C has them.
pub fn write_native(context: &Context) -> String {
    let mut code = start_file(context);
    code.line("internal static unsafe class Native");
    code.open("{");
    code.line(&format!(
        "private const string Library = \"{}\";",
        context.abi.library
    ));
    for function in &context.abi.functions {
        let returned = match &function.returns {
            Returns::Status => "int".to_owned(),
            Returns::Nothing => "void".to_owned(),
            Returns::Value(value) => get_native_type(value),
        };
        let parameters: Vec<String> = (function.parameters.iter())
            .map(|parameter| {
                let native = get_native_member_type(&parameter.value, &parameter.pass);
                format!("{native} {}", get_parameter_name(&parameter.name))
            })
            .collect();
        code.line("");
        code.line("[DllImport(Library, ExactSpelling = true)]");
        code.line(&format!(
            "internal static extern {returned} {}({});",
            function.name,
            parameters.join(", ")
        ));
    }
    code.close("}");
    for item in &context.abi.structs {
        code.line("");
        write_native_struct(&mut code, item);
    }
    code.finish()
}

/// A struct laid out as C lays it out. An array in place is as many fields, one after
/// the other, since C# has no array in place of pointers or structs.
fn write_native_struct(code: &mut Code, item: &Struct) {
    code.line("[StructLayout(LayoutKind.Sequential)]");
    code.line(&format!("internal unsafe struct {}Native", item.name));
    code.open("{");
    for field in &item.fields {
        let native = get_native_member_type(&field.value, &field.pass);
        match &field.pass {
            Pass::FixedArray { size, .. } => {
                for index in 0..*size {
                    code.line(&format!("public {native} {}_{index};", field.name));
                }
            }
            _ => {
                let name = get_native_field_name(&field.name);
                code.line(&format!("public {native} {name};"));
            }
        }
    }
    code.close("}");
}

/// C's own name, which only the declaration shows: `@` keeps one that C# has a use for.
fn get_parameter_name(name: &str) -> String {
    format!("@{name}")
}
