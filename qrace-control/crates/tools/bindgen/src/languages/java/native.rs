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

//! `Native`: the library, and a method for each of its functions that calls it as C does.

use super::types::{get_layout, get_local_name, get_native_type};
use super::{Context, start_file};
use crate::abi::{Function, Parameter, Pass, Returns};
use crate::languages::code::Code;

/// The file of the class that finds the functions in the library and calls them as C
/// declares them.
pub fn write_native(context: &Context) -> String {
    let abi = context.abi;
    let mut code = start_file(context);
    code.line("/** The functions of the library, as C declares them. */");
    code.line("@SuppressWarnings(\"restricted\")");
    code.open("final class Native {");
    code.line("private static final Linker LINKER = Linker.nativeLinker();");
    code.line("");
    code.line("/**");
    code.line(&format!(
        " * The library: the file the system property `{}` names, or else the one of the",
        context.library_property
    ));
    code.line(" * library's name that the system finds.");
    code.line(" */");
    code.line("private static final SymbolLookup LIBRARY = SymbolLookup.libraryLookup(");
    code.line(&format!(
        "    System.getProperty(\"{}\", System.mapLibraryName(\"{}\")), Arena.global());",
        context.library_property, abi.library
    ));
    code.line("");
    code.open("private Native() {");
    code.close("}");
    code.line("");
    code.open("private static MethodHandle find(String name, FunctionDescriptor descriptor) {");
    code.line("return LINKER.downcallHandle(LIBRARY.find(name).orElseThrow(), descriptor);");
    code.close("}");
    for function in &abi.functions {
        code.line("");
        write_function(&mut code, function);
    }
    code.close("}");
    code.finish()
}

/// The handle of a function, and the method that calls it. A call through a handle may
/// throw anything, as far as Java can tell, so the method says it throws nothing checked.
fn write_function(code: &mut Code, function: &Function) {
    let name = &function.name;
    let layouts: Vec<String> = function
        .parameters
        .iter()
        .map(get_parameter_layout)
        .collect();
    let descriptor = match &function.returns {
        Returns::Status => format!("FunctionDescriptor.of({})", join_with("JAVA_INT", &layouts)),
        Returns::Nothing => format!("FunctionDescriptor.ofVoid({})", layouts.join(", ")),
        Returns::Value(value) => format!(
            "FunctionDescriptor.of({})",
            join_with(&get_layout(value), &layouts)
        ),
    };
    code.line(&format!(
        "private static final MethodHandle {name}_handle = find(\"{name}\", {descriptor});"
    ));
    code.line("");

    let returned = match &function.returns {
        Returns::Status => "int",
        Returns::Nothing => "void",
        Returns::Value(value) => get_native_type(value),
    };
    let parameters: Vec<String> = (function.parameters.iter())
        .map(|parameter| {
            let name = get_local_name(&parameter.name);
            format!("{} {name}", get_parameter_type(parameter))
        })
        .collect();
    let arguments: Vec<String> = (function.parameters.iter())
        .map(|parameter| get_local_name(&parameter.name))
        .collect();
    let call = format!("{name}_handle.invokeExact({})", arguments.join(", "));
    code.open(&format!(
        "static {returned} {name}({}) {{",
        parameters.join(", ")
    ));
    code.open("try {");
    if returned == "void" {
        code.line(&format!("{call};"));
    } else {
        code.line(&format!("return ({returned}) {call};"));
    }
    code.close("} catch (RuntimeException | Error error) {");
    code.line("    throw error;");
    code.line("} catch (Throwable error) {");
    code.line("    throw new IllegalStateException(error);");
    code.line("}");
    code.close("}");
}

fn get_parameter_layout(parameter: &Parameter) -> String {
    match parameter.pass {
        Pass::Value | Pass::Length => get_layout(&parameter.value),
        _ => "ADDRESS".to_owned(),
    }
}

fn get_parameter_type(parameter: &Parameter) -> &'static str {
    match parameter.pass {
        Pass::Value | Pass::Length => get_native_type(&parameter.value),
        _ => "MemorySegment",
    }
}

fn join_with(first: &str, rest: &[String]) -> String {
    let mut all = vec![first.to_owned()];
    all.extend(rest.iter().cloned());
    all.join(", ")
}
