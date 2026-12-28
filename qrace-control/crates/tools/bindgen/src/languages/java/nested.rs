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

//! The layer for Java as one file: every class of it nested in one that only its package sees.
//! Java keeps a class from other packages only if it is not `public`, and a wrapper is in one
//! package, which several layers may share: nested, their classes of one name do not meet.

use std::collections::BTreeSet;

use super::{Class, Context, INDENT};
use crate::languages::code::Code;

/// The file of `layer_class`, with the classes nested in it in the order they are given.
pub fn write_nested_classes(context: &Context, layer_class: &str, classes: &[Class]) -> String {
    let mut code = Code::new(INDENT);
    code.line(&format!("package {};", context.package));
    code.line("");
    write_imports(&mut code, classes);
    code.line(&format!(
        "/** The generated layer of {}, which only this package sees. */",
        context.abi.name
    ));
    code.open(&format!("final class {layer_class} {{"));
    code.line(&format!("private {layer_class}() {{}}"));
    for class in classes {
        code.line("");
        for line in get_body_lines(&class.text) {
            code.line(&make_class_static(line));
        }
    }
    code.close("}");
    code.finish()
}

/// Writes what the classes import, once each: the static ones first, as a file of one class has
/// them.
fn write_imports(code: &mut Code, classes: &[Class]) {
    let mut static_imports = BTreeSet::new();
    let mut imports = BTreeSet::new();
    for class in classes {
        for line in class.text.lines() {
            if line.starts_with("import static ") {
                static_imports.insert(line);
            } else if line.starts_with("import ") {
                imports.insert(line);
            }
        }
    }
    for group in [static_imports, imports] {
        for line in &group {
            code.line(line);
        }
        if !group.is_empty() {
            code.line("");
        }
    }
}

/// The lines of a class after its package and its imports.
fn get_body_lines(text: &str) -> Vec<&str> {
    let mut lines = Vec::new();
    for line in text.lines() {
        let is_body =
            !line.is_empty() && !line.starts_with("package ") && !line.starts_with("import ");
        if is_body || !lines.is_empty() {
            lines.push(line);
        }
    }
    lines
}

/// The first line of a class with `static`, without which a nested class is part of an object
/// of the one around it. An enum and a record are never that, and any other line is as it was.
fn make_class_static(line: &str) -> String {
    let nested_starts = [
        ("public final class ", "public static final class "),
        ("public abstract class ", "public abstract static class "),
        ("final class ", "static final class "),
    ];
    for (start, nested_start) in nested_starts {
        if let Some(rest) = line.strip_prefix(start) {
            return format!("{nested_start}{rest}");
        }
    }
    line.to_owned()
}
