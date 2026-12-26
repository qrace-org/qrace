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

//! The low layer for Java 22 or later: the functions called through the foreign function
//! and memory API, and over them records, handles that are `AutoCloseable`, and a class of
//! static methods that throw the ABI's exception.

mod arrays;
mod functions;
mod native;
mod structs;
mod types;

use super::code::{Code, get_file_header};
use super::names::{check_own_names, get_prefix_words, get_variant_words, split_words};
use super::names::{to_pascal_case, to_upper_snake_case};
use crate::abi::{Abi, Enum, Handle};
use crate::error::Result;
use crate::files::GeneratedFile;

const MEMORY: &str = include_str!("Memory.java");
const HANDLE: &str = include_str!("Handle.java");
const EXCEPTION: &str = include_str!("Exception.java");
const INDENT: &str = "    ";

/// The names every file of the layer uses.
pub struct Context<'a> {
    pub abi: &'a Abi,
    /// The package of the layer: `rfqontrol.generated`.
    pub package: String,
    /// What the layer's own types start with: `Rfq`.
    pub prefix: String,
    /// The class of the functions: `RfqApi`.
    pub class_name: String,
    /// The system property that names the library's file: `rfqontrol.library`.
    pub library_property: String,
}

pub fn generate(abi: &Abi) -> Result<Vec<GeneratedFile>> {
    let prefix = to_pascal_case(&get_prefix_words(abi));
    let name = split_words(&abi.name).join(".");
    let context = Context {
        abi,
        package: format!("{name}.generated"),
        prefix: prefix.clone(),
        class_name: format!("{prefix}Api"),
        library_property: format!("{name}.library"),
    };
    let exception_name = format!("{prefix}Exception");
    let handle_name = format!("{prefix}Handle");
    let own_names = [
        context.class_name.clone(),
        exception_name.clone(),
        handle_name.clone(),
        "Native".to_owned(),
        "Memory".to_owned(),
    ];
    check_own_names(abi, &own_names)?;

    let mut files = vec![
        get_file(&context, "Memory", fill_template(&context, MEMORY)),
        get_file(&context, &handle_name, fill_template(&context, HANDLE)),
        get_file(
            &context,
            &exception_name,
            fill_template(&context, EXCEPTION),
        ),
        get_file(&context, "Native", native::write_native(&context)),
        get_file(
            &context,
            &context.class_name,
            functions::write_functions(&context)?,
        ),
    ];
    for item in &abi.enums {
        files.push(get_file(&context, &item.name, write_enum(&context, item)));
    }
    for handle in &abi.handles {
        let text = write_handle(&context, handle);
        files.push(get_file(&context, &handle.name, text));
    }
    for item in &abi.structs {
        let text = structs::write_struct(&context, item)?;
        files.push(get_file(&context, &item.name, text));
    }
    Ok(files)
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
fn get_file(context: &Context, class_name: &str, text: String) -> GeneratedFile {
    let header = get_file_header(&context.abi.header, &context.abi.name, "//");
    let folder = context.package.replace('.', "/");
    GeneratedFile {
        path: format!("{folder}/{class_name}.java"),
        text: format!("{header}\n{text}"),
    }
}

fn fill_template(context: &Context, template: &str) -> String {
    template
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
    code.line(&format!("super(pointer, Native::{});", handle.free));
    code.close("}");
    code.close("}");
    code.finish()
}

#[cfg(test)]
mod tests;
