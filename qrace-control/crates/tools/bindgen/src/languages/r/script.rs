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

//! The file of R: the constants, a function that makes each struct a caller gives, and a function for
//! each function of the ABI.

use super::functions::{get_failure_class, get_stub_name};
use super::types::get_local_name;
use crate::abi::{Abi, Function, Pass, Struct, is_called_by_users};
use crate::languages::code::Code;
use crate::languages::names::get_prefix_words;
use crate::languages::plan::get_plan;

/// The longest line of R that is written on one line.
const MAX_WIDTH: usize = 110;

/// The file of R of the layer.
pub fn write_script(abi: &Abi) -> String {
    let mut code = Code::new("  ");
    write_constants(&mut code, abi);
    write_check(&mut code, abi);
    for item in &abi.structs {
        if item.is_input {
            write_struct(&mut code, item);
        }
    }
    for handle in &abi.handles {
        write_docs(
            &mut code,
            "Frees it now, and not once R finds that nothing holds it. A second time does nothing.",
        );
        write_call(&mut code, &handle.free, &["handle".to_owned()], "");
    }
    for function in &abi.functions {
        if is_called_by_users(abi, function) {
            write_function(&mut code, abi, function);
        }
    }
    code.finish()
}

/// The name of the function that stops if a call failed: `abc_check`.
fn get_check_name(abi: &Abi) -> String {
    format!("{}_check", get_prefix_words(abi).join("_"))
}

fn write_constants(code: &mut Code, abi: &Abi) {
    let prefix = get_prefix_words(abi).join("_").to_uppercase();
    code.line("# The version of the library this was generated from.");
    code.line(&format!("{prefix}_VERSION <- \"{}\"", abi.version));
    code.line("");
    for constant in &abi.constants {
        write_docs(code, &constant.docs);
        code.line(&format!("{} <- {}", constant.name, constant.value));
        code.line("");
    }
}

fn write_check(code: &mut Code, abi: &Abi) {
    let class = get_failure_class(abi);
    code.line("# Gives back what a call gave, or stops if it failed.");
    code.open(&format!("{} <- function(result) {{", get_check_name(abi)));
    code.open(&format!("if (inherits(result, \"{class}\")) {{"));
    match &abi.error_classes.r {
        Some(make) => {
            code.line(&format!(
                "stop({make}(result$status, result$message, result$line, result$column, result$detail))"
            ));
        }
        None => {
            code.line(&format!(
                "stop(structure(c(unclass(result), list(call = NULL)), class = c(\"{class}\", \"error\", \"condition\")))"
            ));
        }
    }
    code.close("}");
    code.line("result");
    code.close("}");
    code.line("");
}

/// Writes a function that makes the named list of a struct. What is left out is 0 in C.
fn write_struct(code: &mut Code, item: &Struct) {
    write_docs(code, &item.docs);
    let mut parameters = Vec::new();
    let mut members = Vec::new();
    for field in &item.fields {
        if field.pass == Pass::Length {
            continue;
        }
        let local = get_local_name(&field.name);
        if !field.docs.is_empty() {
            code.line(&format!("# {local}: {}", field.docs.replace('\n', " ")));
        }
        parameters.push(format!("{local} = NULL"));
        members.push(if local == field.name {
            format!("{local} = {local}")
        } else {
            format!("`{}` = {local}", field.name)
        });
    }
    let line = format!("{} <- function({}) {{", item.name, parameters.join(", "));
    if line.len() <= MAX_WIDTH {
        code.open(&line);
    } else {
        code.open(&format!("{} <- function(", item.name));
        write_list(code, &parameters);
        code.close(") {");
        code.open_block();
    }
    let line = format!("list({})", members.join(", "));
    if line.len() <= MAX_WIDTH {
        code.line(&line);
    } else {
        code.open("list(");
        write_list(code, &members);
        code.close(")");
    }
    code.close("}");
    code.line("");
}

fn write_function(code: &mut Code, abi: &Abi, function: &Function) {
    let plan = get_plan(function);
    let parameters: Vec<String> = (plan.inputs.iter())
        .map(|input| get_local_name(&input.name))
        .collect();
    write_docs(code, &function.docs);
    write_call(code, &function.name, &parameters, &get_check_name(abi));
}

/// Writes a function that calls one of C, and `check` with what it gives, if there is one.
fn write_call(code: &mut Code, function: &str, parameters: &[String], check: &str) {
    let mut arguments = vec![get_stub_name(function)];
    arguments.extend(parameters.iter().cloned());
    let line = format!("{function} <- function({}) {{", parameters.join(", "));
    if line.len() <= MAX_WIDTH {
        code.open(&line);
    } else {
        code.open(&format!("{function} <- function("));
        write_list(code, parameters);
        code.close(") {");
        code.open_block();
    }
    let (start, end) = if check.is_empty() {
        ("invisible(.Call(".to_owned(), "))")
    } else {
        (format!("{check}(.Call("), "))")
    };
    let line = format!("{start}{}{end}", arguments.join(", "));
    if line.len() <= MAX_WIDTH {
        code.line(&line);
    } else {
        code.open(&start);
        write_list(code, &arguments);
        code.close(end);
    }
    code.close("}");
    code.line("");
}

/// Writes one item a line, with a comma after each but the last, which R does not take.
fn write_list(code: &mut Code, items: &[String]) {
    if let Some((last, others)) = items.split_last() {
        for item in others {
            code.line(&format!("{item},"));
        }
        code.line(last);
    }
}

fn write_docs(code: &mut Code, docs: &str) {
    for line in docs.lines() {
        code.line(format!("# {line}").trim_end());
    }
}
