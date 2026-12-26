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

//! Picks what C sees out of the items of a Rust file.

use syn::punctuated::Punctuated;
use syn::{Attribute, Expr, Fields, FnArg, Item, ItemConst, ItemEnum, ItemFn, ItemStruct, Lit};
use syn::{Meta, Pat, ReturnType, Token, UnOp, Visibility};

use super::types::read_type;
use super::{Member, Source, SourceEnum, SourceFunction, SourceStruct};
use crate::abi::{Constant, Variant};
use crate::error::{Error, Result};

/// The representations that make an enum the size of a C `int` on the platforms we build for.
const INT_SIZED_REPRESENTATIONS: [&str; 3] = ["C", "i32", "u32"];
/// The one representation of a struct whose layout the generator works out.
const C_REPRESENTATION: &str = "C";
/// The heading that ends what a doc comment says to a caller of a wrapper: the rest is what
/// a caller in C must keep to, which the wrapper does for them.
const SAFETY_HEADING: &str = "# Safety";

/// Adds the exported functions, the public structs, the C enums and the whole-number
/// constants among `items`, and those of the modules written inside them.
pub fn add_items(source: &mut Source, file_name: &str, items: &[Item]) -> Result<()> {
    for item in items {
        match item {
            Item::Fn(function) if is_exported(file_name, function)? => {
                source.functions.push(read_function(file_name, function)?);
            }
            Item::Struct(item) if is_public(&item.vis) => {
                check_type_is_new(source, file_name, &item.ident.to_string())?;
                source.structs.push(read_struct(file_name, item)?);
            }
            Item::Enum(item) if is_public(&item.vis) && is_int_sized(file_name, item)? => {
                check_type_is_new(source, file_name, &item.ident.to_string())?;
                source.enums.push(read_enum(file_name, item)?);
            }
            Item::Const(item) if is_public(&item.vis) => {
                if let Some(constant) = read_constant(item) {
                    source.constants.push(constant);
                }
            }
            Item::Mod(module) if !is_for_tests(&module.attrs) => {
                if let Some((_, inner_items)) = &module.content {
                    add_items(source, file_name, inner_items)?;
                }
            }
            _ => {}
        }
    }
    Ok(())
}

/// Whether a function is `extern "C"` and keeps its name in the library. One that C can
/// call in a way the generator does not read is refused, not left out of the wrappers.
fn is_exported(file_name: &str, function: &ItemFn) -> Result<bool> {
    let name = &function.sig.ident;
    if function.attrs.iter().any(is_export_name) {
        return Err(Error::new(format!(
            "{file_name}: {name}: it is exported under another name with `export_name`, which the generator \
             does not read: name the function as C calls it, with `no_mangle`"
        )));
    }
    let Some(abi) = &function.sig.abi else {
        return Ok(false);
    };
    if !function.attrs.iter().any(is_no_mangle) {
        return Ok(false);
    }
    match &abi.name {
        Some(abi_name) => Ok(abi_name.value() == "C"),
        None => Err(Error::new(format!(
            "{file_name}: {name}: it is `extern` with no name of an ABI: write `extern \"C\"`"
        ))),
    }
}

/// `#[no_mangle]`, or `#[unsafe(no_mangle)]` as the 2024 edition writes it.
fn is_no_mangle(attribute: &Attribute) -> bool {
    get_attribute_name(attribute).is_some_and(|name| name == "no_mangle")
}

/// `#[export_name = "..."]`, or the same inside `unsafe(...)`.
fn is_export_name(attribute: &Attribute) -> bool {
    get_attribute_name(attribute).is_some_and(|name| name == "export_name")
}

/// The name of an attribute, read through the `unsafe(...)` the 2024 edition puts around
/// those that change what a library exports.
fn get_attribute_name(attribute: &Attribute) -> Option<String> {
    if !attribute.path().is_ident("unsafe") {
        return attribute.path().get_ident().map(ToString::to_string);
    }
    let inner = attribute.parse_args::<Meta>().ok()?;
    inner.path().get_ident().map(ToString::to_string)
}

/// Two public types of one name, in different modules, are one type to C and to the
/// generator, which would take the fields of one for the other's.
fn check_type_is_new(source: &Source, file_name: &str, name: &str) -> Result<()> {
    let is_struct = source.structs.iter().any(|item| item.name == name);
    let is_enum = source.enums.iter().any(|item| item.name == name);
    if is_struct || is_enum {
        return Err(Error::new(format!(
            "{file_name}: {name}: there are two public types of this name in the crate"
        )));
    }
    Ok(())
}

fn is_conditional(attributes: &[Attribute]) -> bool {
    attributes
        .iter()
        .any(|attribute| attribute.path().is_ident("cfg"))
}

fn is_public(visibility: &Visibility) -> bool {
    matches!(visibility, Visibility::Public(_))
}

fn is_int_sized(file_name: &str, item: &ItemEnum) -> Result<bool> {
    let representations = get_representations(file_name, &item.attrs)?;
    Ok((representations.iter()).any(|name| INT_SIZED_REPRESENTATIONS.contains(&name.as_str())))
}

/// `#[repr(C, packed)]` and `#[repr(align(8))]` change where C finds the fields, and the
/// generator works the places out for plain `#[repr(C)]`.
fn check_layout_is_plain(file_name: &str, name: &str, representations: &[String]) -> Result<()> {
    if representations.len() > 1 {
        return Err(Error::new(format!(
            "{file_name}: {name}: it is `#[repr({})]`, and the generator knows the layout of \
             one representation alone",
            representations.join(", ")
        )));
    }
    Ok(())
}

fn is_for_tests(attributes: &[Attribute]) -> bool {
    attributes.iter().any(|attribute| {
        attribute.path().is_ident("cfg")
            && matches!(attribute.parse_args::<syn::Path>(), Ok(path) if path.is_ident("test"))
    })
}

fn read_function(file_name: &str, function: &ItemFn) -> Result<SourceFunction> {
    let name = function.sig.ident.to_string();
    let mut parameters = Vec::new();
    for input in &function.sig.inputs {
        let parameter = read_parameter(input)
            .map_err(|error| Error::new(format!("{file_name}: {name}: {}", error.message)))?;
        parameters.push(parameter);
    }
    let returns = match &function.sig.output {
        ReturnType::Default => None,
        ReturnType::Type(_, returned) => Some(read_type(returned).map_err(|error| {
            Error::new(format!(
                "{file_name}: {name}: what it returns: {}",
                error.message
            ))
        })?),
    };
    Ok(SourceFunction {
        docs: read_docs(&function.attrs),
        file: file_name.to_owned(),
        name,
        parameters,
        returns,
    })
}

fn read_parameter(input: &FnArg) -> Result<Member> {
    let FnArg::Typed(typed) = input else {
        return Err(Error::new("it takes `self`, which C has none of"));
    };
    let Pat::Ident(pattern) = typed.pat.as_ref() else {
        return Err(Error::new("a parameter is a pattern, not a name"));
    };
    let name = pattern.ident.to_string();
    let ctype = read_type(&typed.ty)
        .map_err(|error| Error::new(format!("parameter `{name}`: {}", error.message)))?;
    Ok(Member {
        name,
        docs: String::new(),
        ctype,
    })
}

fn read_struct(file_name: &str, item: &ItemStruct) -> Result<SourceStruct> {
    let name = item.ident.to_string();
    let representations = get_representations(file_name, &item.attrs)?;
    let is_repr_c = representations.contains(&C_REPRESENTATION.to_owned());
    let mut fields = Vec::new();
    if is_repr_c {
        check_layout_is_plain(file_name, &name, &representations)?;
        let Fields::Named(named) = &item.fields else {
            return Err(Error::new(format!(
                "{file_name}: {name}: a `#[repr(C)]` struct needs fields with names"
            )));
        };
        for field in &named.named {
            let field_name = field.ident.as_ref().map(ToString::to_string);
            let field_name = field_name.unwrap_or_default();
            if is_conditional(&field.attrs) {
                return Err(Error::new(format!(
                    "{file_name}: {name}: field `{field_name}`: it is there only under a \
                     `cfg`, and a wrapper has one layout for every build"
                )));
            }
            let ctype = read_type(&field.ty).map_err(|error| {
                Error::new(format!(
                    "{file_name}: {name}: field `{field_name}`: {}",
                    error.message
                ))
            })?;
            fields.push(Member {
                name: field_name,
                docs: read_docs(&field.attrs),
                ctype,
            });
        }
    }
    Ok(SourceStruct {
        docs: read_docs(&item.attrs),
        name,
        is_repr_c,
        fields,
    })
}

/// Reads the variants with their values: one without a value is one more than the one before.
fn read_enum(file_name: &str, item: &ItemEnum) -> Result<SourceEnum> {
    let name = item.ident.to_string();
    let representations = get_representations(file_name, &item.attrs)?;
    check_layout_is_plain(file_name, &name, &representations)?;
    let mut variants = Vec::new();
    let mut next_value = 0;
    for variant in &item.variants {
        if is_conditional(&variant.attrs) {
            return Err(Error::new(format!(
                "{file_name}: {name}: `{}` is there only under a `cfg`, and a wrapper has the \
                 same variants for every build",
                variant.ident
            )));
        }
        let value = match &variant.discriminant {
            Some((_, written)) => read_whole_number(written).ok_or_else(|| {
                Error::new(format!(
                    "{file_name}: {name}: the value of `{}` is no whole number",
                    variant.ident
                ))
            })?,
            None => next_value,
        };
        if i32::try_from(value).is_err() {
            return Err(Error::new(format!(
                "{file_name}: {name}: the value of `{}` does not fit an `int`, which wrappers \
                 take an enum for",
                variant.ident
            )));
        }
        next_value = value + 1;
        variants.push(Variant {
            name: variant.ident.to_string(),
            docs: read_docs(&variant.attrs),
            value,
        });
    }
    Ok(SourceEnum {
        docs: read_docs(&item.attrs),
        name,
        variants,
    })
}

/// A constant that is a whole number not below 0; one of any other kind is not for C.
fn read_constant(item: &ItemConst) -> Option<Constant> {
    let value = read_whole_number(&item.expr)?;
    Some(Constant {
        name: item.ident.to_string(),
        docs: read_docs(&item.attrs),
        value: u64::try_from(value).ok()?,
    })
}

fn read_whole_number(written: &Expr) -> Option<i64> {
    match written {
        Expr::Lit(literal) => match &literal.lit {
            Lit::Int(number) => number.base10_parse().ok(),
            _ => None,
        },
        Expr::Unary(unary) if matches!(unary.op, UnOp::Neg(_)) => {
            read_whole_number(&unary.expr).map(|value| -value)
        }
        _ => None,
    }
}

/// The names in the `#[repr(...)]` attributes: `C`, `i32`, `packed`, `align` and the like,
/// without what some have in brackets, as `align(8)` does.
fn get_representations(file_name: &str, attributes: &[Attribute]) -> Result<Vec<String>> {
    let mut names = Vec::new();
    for attribute in attributes {
        if !attribute.path().is_ident("repr") {
            continue;
        }
        let representations = attribute
            .parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)
            .map_err(|error| Error::new(format!("{file_name}: a `repr` is not read: {error}")))?;
        for representation in representations {
            if let Some(name) = representation.path().get_ident() {
                names.push(name.to_string());
            }
        }
    }
    Ok(names)
}

/// The doc comment, up to its `# Safety` section, without the space after each `///`.
fn read_docs(attributes: &[Attribute]) -> String {
    let mut lines = Vec::new();
    for attribute in attributes {
        let Meta::NameValue(pair) = &attribute.meta else {
            continue;
        };
        if !pair.path.is_ident("doc") {
            continue;
        }
        let Expr::Lit(literal) = &pair.value else {
            continue;
        };
        let Lit::Str(text) = &literal.lit else {
            continue;
        };
        let line = text.value();
        let line = line
            .strip_prefix(' ')
            .unwrap_or(&line)
            .trim_end()
            .to_owned();
        if line == SAFETY_HEADING {
            break;
        }
        lines.push(line);
    }
    lines.join("\n").trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::{CType, add_source_text};

    fn read_text(text: &str) -> Source {
        let mut source = Source::default();
        add_source_text(&mut source, "src/lib.rs", text).unwrap();
        source
    }

    #[test]
    fn only_functions_that_c_can_call_by_name_are_read() {
        let source = read_text(
            r#"
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn abc_new() {}
            #[no_mangle]
            pub extern "C" fn abc_old() {}
            #[unsafe(no_mangle)]
            pub extern "system" fn abc_system() {}
            pub extern "C" fn abc_mangled() {}
            #[unsafe(no_mangle)]
            pub fn abc_rust() {}
            fn helper() {}
            "#,
        );

        let names: Vec<&str> = (source.functions.iter())
            .map(|function| function.name.as_str())
            .collect();
        assert_eq!(names, ["abc_new", "abc_old"]);
    }

    fn get_message(text: &str) -> String {
        let mut source = Source::default();
        let outcome = add_source_text(&mut source, "src/lib.rs", text);
        outcome.unwrap_err().message
    }

    #[test]
    fn a_function_c_can_call_in_a_way_that_is_not_read_is_refused() {
        let implicit = get_message("#[unsafe(no_mangle)] pub extern fn abc_implicit() {}");
        let renamed =
            get_message(r#"#[unsafe(export_name = "abc_other")] pub extern "C" fn other() {}"#);
        let renamed_old =
            get_message(r#"#[export_name = "abc_other"] pub extern "C" fn other() {}"#);

        assert!(
            implicit.starts_with("src/lib.rs: abc_implicit: it is `extern` with no name"),
            "{implicit}"
        );
        assert!(
            renamed.starts_with("src/lib.rs: other: it is exported under another name"),
            "{renamed}"
        );
        assert_eq!(renamed, renamed_old);
    }

    #[test]
    fn a_layout_that_is_not_plain_c_is_refused() {
        let packed =
            get_message("#[repr(C, packed)] pub struct AbcPacked { pub a: u8, pub b: u64 }");
        let aligned =
            get_message("#[repr(C)] #[repr(align(16))] pub struct AbcAligned { pub a: u8 }");
        let aligned_first =
            get_message("#[repr(align(16), C)] pub struct AbcAligned { pub a: u8 }");
        let gated = get_message(
            r#"#[repr(C)] pub struct AbcGated { pub a: u8, #[cfg(feature = "x")] pub b: u64 }"#,
        );
        let small = get_message("#[repr(C, u8)] pub enum AbcSmall { ABC_S }");

        assert!(
            packed.starts_with("src/lib.rs: AbcPacked: it is `#[repr(C, packed)]`"),
            "{packed}"
        );
        assert!(
            aligned.starts_with("src/lib.rs: AbcAligned: it is `#[repr(C, align)]`"),
            "{aligned}"
        );
        assert!(
            aligned_first.starts_with("src/lib.rs: AbcAligned: it is `#[repr(align, C)]`"),
            "{aligned_first}"
        );
        assert!(
            gated.starts_with("src/lib.rs: AbcGated: field `b`: it is there only under a `cfg`"),
            "{gated}"
        );
        assert!(
            small.starts_with("src/lib.rs: AbcSmall: it is `#[repr(C, u8)]`"),
            "{small}"
        );
    }

    #[test]
    fn a_variant_that_does_not_fit_an_int_or_is_not_always_there_is_refused() {
        let big = get_message("#[repr(u32)] pub enum AbcBig { ABC_A = 0, ABC_B = 0xFFFF_FFFF }");
        let gated = get_message(r#"#[repr(C)] pub enum AbcKind { ABC_A, #[cfg(unix)] ABC_B }"#);

        assert!(
            big.starts_with("src/lib.rs: AbcBig: the value of `ABC_B` does not fit"),
            "{big}"
        );
        assert!(
            gated.starts_with("src/lib.rs: AbcKind: `ABC_B` is there only under a `cfg`"),
            "{gated}"
        );
    }

    #[test]
    fn two_public_types_of_one_name_are_refused() {
        let message = get_message(
            r#"
            #[repr(C)]
            pub struct AbcPoint { pub x: f64 }
            mod inner { pub struct AbcPoint { x: Vec<f64> } }
            "#,
        );

        assert_eq!(
            message,
            "src/lib.rs: AbcPoint: there are two public types of this name in the crate"
        );
    }

    #[test]
    fn functions_are_found_in_modules_but_not_in_those_for_tests() {
        let source = read_text(
            r#"
            mod inner {
                #[unsafe(no_mangle)]
                pub extern "C" fn abc_inner() {}
            }
            #[cfg(test)]
            mod tests {
                #[unsafe(no_mangle)]
                pub extern "C" fn abc_in_a_test() {}
            }
            "#,
        );

        assert_eq!(source.functions.len(), 1);
        assert_eq!(source.functions[0].name, "abc_inner");
    }

    #[test]
    fn the_types_of_a_function_are_read_as_c_sees_them() {
        let source = read_text(
            r#"
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn abc_get(
                name: *const std::ffi::c_char,
                values: *mut *const u64,
            ) -> u32 { 0 }
            "#,
        );

        let function = &source.functions[0];
        let char_type = Box::new(CType::Named("c_char".to_owned()));
        let number_pointer = CType::Pointer {
            is_const: true,
            to: Box::new(CType::Named("u64".to_owned())),
        };
        assert_eq!(
            function.parameters[0].ctype,
            CType::Pointer {
                is_const: true,
                to: char_type
            }
        );
        assert_eq!(
            function.parameters[1].ctype,
            CType::Pointer {
                is_const: false,
                to: Box::new(number_pointer)
            }
        );
        assert_eq!(function.returns, Some(CType::Named("u32".to_owned())));
    }

    #[test]
    fn the_docs_stop_at_the_safety_section() {
        let source = read_text(
            r#"
            /// Frees a thing.
            ///
            /// Passing null does nothing.
            ///
            /// # Safety
            ///
            /// `thing` must not be freed before.
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn abc_free(thing: *mut u8) {}
            "#,
        );

        assert_eq!(
            source.functions[0].docs,
            "Frees a thing.\n\nPassing null does nothing."
        );
    }

    #[test]
    fn a_variant_without_a_value_is_one_more_than_the_one_before() {
        let source = read_text(
            r#"
            #[repr(C)]
            pub enum AbcKind { ABC_A = 2, ABC_B, ABC_C = -1, ABC_D }
            #[repr(u8)]
            pub enum AbcSmall { ABC_S }
            pub enum AbcRust { One }
            "#,
        );

        assert_eq!(source.enums.len(), 1);
        let values: Vec<i64> = (source.enums[0].variants.iter())
            .map(|variant| variant.value)
            .collect();
        assert_eq!(values, [2, 3, -1, 0]);
    }

    #[test]
    fn only_a_repr_c_struct_has_fields_and_only_whole_numbers_are_constants() {
        let source = read_text(
            r#"
            pub const ABC_SIZE: usize = 4;
            pub const ABC_NAME: &str = "abc";
            const ABC_PRIVATE: usize = 1;
            #[repr(C)]
            pub struct AbcPoint { pub x: f64, pub tags: [u8; ABC_SIZE] }
            pub struct AbcHandle { inner: Vec<u8> }
            struct Private;
            "#,
        );

        assert_eq!(source.constants.len(), 1);
        assert_eq!(source.constants[0].value, 4);
        assert_eq!(source.structs.len(), 2);
        assert!(source.structs[0].is_repr_c);
        assert_eq!(source.structs[0].fields.len(), 2);
        assert_eq!(
            source.structs[0].fields[1].ctype,
            CType::Array {
                of: Box::new(CType::Named("u8".to_owned())),
                size: "ABC_SIZE".to_owned()
            }
        );
        assert!(!source.structs[1].is_repr_c);
        assert!(source.structs[1].fields.is_empty());
    }

    #[test]
    fn text_that_is_not_rust_is_an_error_that_names_the_file() {
        let mut source = Source::default();
        let outcome = add_source_text(&mut source, "src/broken.rs", "fn (");
        assert!(outcome.unwrap_err().message.starts_with("src/broken.rs: "));
    }
}
