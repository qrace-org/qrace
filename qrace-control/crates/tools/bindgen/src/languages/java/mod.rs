// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! The low layer for Java 22 or later: the functions called through the foreign function
//! and memory API, and over them records, handles that are `AutoCloseable`, and a class of
//! static methods that throw the ABI's exception.

mod arrays;
mod functions;
mod native;
mod nested;
mod structs;
mod types;

use super::code::{Code, get_file_header, get_template_body};
use super::names::{check_own_names, get_prefix_words, get_variant_words, split_words};
use super::names::{to_pascal_case, to_upper_snake_case};
use crate::abi::{Abi, Enum, Handle, InternalLayer};
use crate::error::{Error, Result};
use crate::files::GeneratedFile;

const MEMORY: &str = include_str!("Memory.java");
const HANDLE: &str = include_str!("Handle.java");
const EXCEPTION: &str = include_str!("Exception.java");
const INDENT: &str = "    ";

/// The names every file of the layer uses, with the ABI they are written from: `'a` is how
/// long the ABI is there, which is longer than this.
pub struct Context<'a> {
    pub abi: &'a Abi,
    /// The package of the layer: `qrace.control.generated`, or that of the wrapper if only it may use
    /// the layer.
    pub package: String,
    /// The class every other is nested in, if only the wrapper may use the layer: `QraceControlLayer`.
    pub layer_class: Option<String>,
    /// What the layer's own types start with: `QraceControl`.
    pub prefix: String,
    /// The class of the functions: `QraceControlApi`.
    pub class_name: String,
    /// The system property that names the library's file: `qrace.control.library`.
    pub library_property: String,
    /// What a failure is thrown as: `QraceControlException`, or the class of the wrapper.
    pub exception: String,
}

/// A class of the layer: its name, and its file from the line of its package on.
pub struct Class {
    pub name: String,
    pub text: String,
}

/// The files of the layer for Java: one for each class, or one for them all if only the wrapper
/// may use the layer.
pub fn generate(abi: &Abi) -> Result<Vec<GeneratedFile>> {
    let context = get_context(abi)?;
    let classes = write_classes(&context)?;
    if let Some(layer_class) = &context.layer_class {
        let text = nested::write_nested_classes(&context, layer_class, &classes);
        return Ok(vec![get_file(&context, layer_class, &text)]);
    }
    let mut files = Vec::new();
    for class in &classes {
        files.push(get_file(&context, &class.name, &class.text));
    }
    Ok(files)
}

fn get_context(abi: &Abi) -> Result<Context<'_>> {
    let prefix = to_pascal_case(&get_prefix_words(abi));
    let words = split_words(&abi.name);
    let name = words.join(".");
    let is_internal = abi.internal.contains(&InternalLayer::Java);
    Ok(Context {
        abi,
        package: if is_internal {
            get_wrapper_package(abi)?
        } else {
            format!("{name}.generated")
        },
        layer_class: is_internal.then(|| format!("{}Layer", to_pascal_case(&words))),
        class_name: format!("{prefix}Api"),
        exception: match &abi.error_classes.java {
            Some(class_name) => class_name.clone(),
            None => format!("{prefix}Exception"),
        },
        prefix,
        library_property: format!("{name}.library"),
    })
}

/// The package of the wrapper, which is that of the class it throws: only classes of one
/// package can be kept from every other.
fn get_wrapper_package(abi: &Abi) -> Result<String> {
    let class = abi.error_classes.java.as_deref().unwrap_or_default();
    match class.rsplit_once('.') {
        Some((package, _)) => Ok(package.to_owned()),
        None => Err(Error::new(format!(
            "the layer of Java is internal, so the class a failure is thrown as, `{class}`, must \
             be in a package: the layer is written into it"
        ))),
    }
}

/// Every class of the layer, those every ABI has first.
fn write_classes(context: &Context) -> Result<Vec<Class>> {
    let exception_name = format!("{}Exception", context.prefix);
    let handle_name = format!("{}Handle", context.prefix);
    check_names_are_free(context, &exception_name, &handle_name)?;

    let mut classes = vec![
        get_class("Memory", fill_template(context, MEMORY)),
        get_class(&handle_name, fill_template(context, HANDLE)),
        get_class("Native", native::write_native(context)),
        get_class(&context.class_name, functions::write_functions(context)?),
    ];
    if context.abi.error_classes.java.is_none() {
        let text = fill_template(context, EXCEPTION);
        classes.push(get_class(&exception_name, text));
    }
    for item in &context.abi.enums {
        classes.push(get_class(&item.name, write_enum(context, item)));
    }
    for handle in &context.abi.handles {
        classes.push(get_class(&handle.name, write_handle(context, handle)));
    }
    for item in &context.abi.structs {
        let text = structs::write_struct(context, item)?;
        classes.push(get_class(&item.name, text));
    }
    Ok(classes)
}

/// Refuses an ABI one of whose types is named as a class of the layer's own.
fn check_names_are_free(context: &Context, exception_name: &str, handle_name: &str) -> Result<()> {
    let mut own_names = vec![
        context.class_name.clone(),
        exception_name.to_owned(),
        handle_name.to_owned(),
        "Native".to_owned(),
        "Memory".to_owned(),
    ];
    own_names.extend(context.layer_class.clone());
    check_own_names(context.abi, &own_names)
}

fn get_class(name: &str, text: String) -> Class {
    Class {
        name: name.to_owned(),
        text,
    }
}

/// Starts a file of the layer: its package, and what it uses of Java's.
pub fn start_file(context: &Context) -> Code {
    let mut code = Code::new(INDENT);
    code.line(&format!("package {};", context.package));
    code.line("");
    code.line("import static java.lang.foreign.ValueLayout.ADDRESS;");
    code.line("import static java.lang.foreign.ValueLayout.JAVA_BOOLEAN;");
    code.line("import static java.lang.foreign.ValueLayout.JAVA_BYTE;");
    code.line("import static java.lang.foreign.ValueLayout.JAVA_DOUBLE;");
    code.line("import static java.lang.foreign.ValueLayout.JAVA_INT;");
    code.line("import static java.lang.foreign.ValueLayout.JAVA_LONG;");
    code.line("import static java.lang.foreign.ValueLayout.JAVA_SHORT;");
    code.line("");
    code.line("import java.lang.foreign.Arena;");
    code.line("import java.lang.foreign.FunctionDescriptor;");
    code.line("import java.lang.foreign.Linker;");
    code.line("import java.lang.foreign.MemoryLayout;");
    code.line("import java.lang.foreign.MemorySegment;");
    code.line("import java.lang.foreign.SymbolLookup;");
    code.line("import java.lang.invoke.MethodHandle;");
    code.line("");
    code
}

/// Writes a doc comment, if there is anything to say.
pub fn write_docs(code: &mut Code, docs: &str) {
    if docs.is_empty() {
        return;
    }
    code.line("/**");
    for line in docs.lines() {
        // A doc comment is HTML, and ends at the first `*/`.
        let escaped = line
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace("*/", "*&#47;");
        let escaped = match escaped.strip_prefix("@param ") {
            Some(parameter) => format!("@param {}", parameter.replace('@', "&#64;")),
            None => escaped.replace('@', "&#64;"),
        };
        code.line(format!(" * {escaped}").trim_end());
    }
    code.line(" */");
}

/// A file of the layer, in the folder of its package.
fn get_file(context: &Context, class_name: &str, text: &str) -> GeneratedFile {
    let header = get_file_header(&context.abi.header, &context.abi.name, "//");
    let folder = context.package.replace('.', "/");
    GeneratedFile {
        path: format!("{folder}/{class_name}.java"),
        text: format!("{header}\n{text}"),
    }
}

fn fill_template(context: &Context, template: &str) -> String {
    get_template_body(template)
        .replace("__PACKAGE__", &context.package)
        .replace("__PREFIX__", &context.prefix)
        .replace("__STATUS__", &context.abi.status)
}

/// An enum whose variants know the number C has for them, and are found by it.
fn write_enum(context: &Context, item: &Enum) -> String {
    let mut code = start_file(context);
    write_docs(&mut code, &item.docs);
    code.open(&format!("public enum {} {{", item.name));
    let names = get_variant_words(context.abi, item);
    let last = item.variants.len() - 1;
    for (index, (variant, words)) in item.variants.iter().zip(names).enumerate() {
        write_docs(&mut code, &variant.docs);
        let end = if index == last { ";" } else { "," };
        let name = to_upper_snake_case(&words);
        code.line(&format!("{name}({}){end}", variant.value));
    }
    code.line("");
    code.line("/** The number C has for it. */");
    code.line("public final int value;");
    code.line("");
    code.open(&format!("{}(int value) {{", item.name));
    code.line("this.value = value;");
    code.close("}");
    code.line("");
    code.line("/** The variant C has a number for. */");
    code.open(&format!("public static {} of(int value) {{", item.name));
    code.open(&format!("for ({} variant : values()) {{", item.name));
    code.open("if (variant.value == value) {");
    code.line("return variant;");
    code.close("}");
    code.close("}");
    code.line(&format!(
        "throw new IllegalArgumentException(\"{} has no variant \" + value);",
        item.name
    ));
    code.close("}");
    code.close("}");
    code.finish()
}

/// A class for a handle, which frees it with the function the ABI has for that.
fn write_handle(context: &Context, handle: &Handle) -> String {
    let mut code = start_file(context);
    write_docs(&mut code, &handle.docs);
    code.open(&format!(
        "public final class {} extends {}Handle {{",
        handle.name, context.prefix
    ));
    code.open(&format!("{}(MemorySegment pointer) {{", handle.name));
    code.line(&format!(
        "super(pointer, Native::{}, {});",
        handle.free, handle.is_shared
    ));
    code.close("}");
    code.close("}");
    code.finish()
}

#[cfg(test)]
mod tests;
