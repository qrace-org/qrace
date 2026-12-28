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

//! A C ABI as wrappers need to know it: what `abi.json` holds.

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

/// The functions and types of one C ABI, each sorted by name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Abi {
    /// What a wrapper is named after: the library's name without its `_ffi`.
    pub name: String,
    /// The shared library's name, without `lib` and its extension.
    pub library: String,
    /// The Cargo package that builds the library.
    pub package: String,
    /// The version of the package the ABI was read from.
    pub version: String,
    /// What the name of every function starts with.
    pub prefix: String,
    /// What every generated file starts with, such as a licence notice, without comment marks.
    pub header: String,
    /// The enum a function that can fail returns; its variant of value 0 is success.
    pub status: String,
    pub errors: ErrorFunctions,
    pub error_classes: ErrorClasses,
    /// The languages whose layer only the wrapper it is part of can use.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub internal: Vec<InternalLayer>,
    /// The function that frees a text the library gave away, if it gives any.
    pub free_text: Option<String>,
    pub constants: Vec<Constant>,
    pub enums: Vec<Enum>,
    pub structs: Vec<Struct>,
    pub handles: Vec<Handle>,
    pub functions: Vec<Function>,
}

/// The functions that describe the last failure on the calling thread.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ErrorFunctions {
    pub message: String,
    /// What a program is refused for, as JSON text or null.
    pub detail: Option<String>,
    /// The line and the column of a program's text the failure is at, from 1, or 0.
    pub line: Option<String>,
    pub column: Option<String>,
}

/// A language whose layer can be kept from the users of a wrapper.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InternalLayer {
    Csharp,
    Java,
}

/// By language: the class of the wrapper over the layer that a failure is thrown as, or none if
/// the layer has its own. It is made of the status, the message, the line, the column and the
/// detail, in this order.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ErrorClasses {
    /// The header that has the class, a `#`, and the class: `abc/error.hpp#abc::Error`. It is made
    /// of the status as an `int32_t`.
    pub cpp: Option<String>,
    /// The class with its namespace, such as `Abc.AbcException`.
    pub csharp: Option<String>,
    /// The file that the layer imports, a `#`, and the class or the function that makes what is
    /// thrown: `../../errors.dart#AbcException`.
    pub dart: Option<String>,
    /// The path of a package with `Make` and `MakeInvalidArgument`, which make the error:
    /// `example.org/abc/internal/failure`.
    pub go: Option<String>,
    /// The class with its package, such as `abc.AbcException`.
    pub java: Option<String>,
    /// The module that `index.js` loads, a `#`, and the class: `../errors.js#AbcError`.
    pub javascript: Option<String>,
    /// The module that `api.py` imports, a `#`, and the class or the function that makes what is
    /// raised: `..errors#AbcError`.
    pub python: Option<String>,
    /// The function of R that makes the condition a call stops with: `library_failure`.
    pub r: Option<String>,
    /// The class with its module, such as `Abc::LibraryError`.
    pub ruby: Option<String>,
    /// The type that makes what is thrown, with `make` and `makeInvalidArgument`: `AbcFailure`.
    pub swift: Option<String>,
}

/// A whole number with a name, such as the size of an array.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Constant {
    pub name: String,
    pub docs: String,
    pub value: u64,
}

/// An enum of the size of a C `int`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Enum {
    pub name: String,
    pub docs: String,
    pub variants: Vec<Variant>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Variant {
    pub name: String,
    pub docs: String,
    pub value: i64,
}

/// A struct both sides know the fields of.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Struct {
    pub name: String,
    pub docs: String,
    /// Whether a caller gives one to the library, alone or inside another.
    pub is_input: bool,
    /// Whether the library gives one to a caller, alone or inside another.
    pub is_output: bool,
    pub fields: Vec<Field>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Field {
    pub name: String,
    pub docs: String,
    #[serde(rename = "type")]
    pub value: ValueType,
    pub pass: Pass,
}

/// A type only the library knows the inside of. A caller holds a pointer to one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Handle {
    pub name: String,
    pub docs: String,
    /// The function that frees it.
    pub free: String,
    /// Whether several threads may read one at the same time.
    #[serde(default)]
    pub is_shared: bool,
    /// The function that says how many bytes one holds, for a collector that cannot see them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Function {
    pub name: String,
    pub docs: String,
    /// Whether it may take long, as one that talks to an instrument or compiles does.
    pub is_long: bool,
    pub returns: Returns,
    /// In the order C takes them.
    pub parameters: Vec<Parameter>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Returns {
    /// The ABI's status: anything but 0 is a failure, which the error functions describe.
    Status,
    Nothing,
    /// A value, from a function that cannot fail.
    Value(ValueType),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Parameter {
    pub name: String,
    #[serde(rename = "type")]
    pub value: ValueType,
    pub pass: Pass,
}

/// What one value is. How many there are, and which way they go, is its [`Pass`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ValueType {
    Bool,
    U8,
    U16,
    U32,
    I32,
    I64,
    U64,
    Usize,
    F64,
    /// Zero-terminated UTF-8 text, or null, that whoever gives it keeps.
    Text,
    /// Text the library gives away: the caller frees it with the ABI's `free_text`.
    OwnedText,
    Enum(String),
    Struct(String),
    /// A pointer to a handle, or null.
    Handle(String),
}

/// How a parameter or a field carries its values.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Pass {
    /// The value itself.
    Value,
    /// A pointer to the value, or null for none.
    Optional,
    /// A pointer to the value, which a parameter must be given: the library refuses null.
    Required,
    /// A pointer to as many values as the parameter or field `length` says.
    Array { length: String },
    /// `size` values in place. Only the first few are used if a field `length` says how many.
    FixedArray { size: u64, length: Option<String> },
    /// How many values the arrays that name it hold.
    Length,
    /// A pointer the function writes the value to. A handle or an owned text written there
    /// is the caller's to free.
    Out,
    /// A pointer the function writes an array to, which the library keeps: as many values
    /// as it writes to the parameter `length`.
    OutArray { length: String },
    /// A pointer the function writes the length of an out array to.
    OutLength,
}

/// Whether a wrapper offers the function as it is: the ones that free and that read the last
/// error are called by the wrapper itself.
pub fn is_called_by_users(abi: &Abi, function: &Function) -> bool {
    let name = Some(&function.name);
    let is_error_function = name == Some(&abi.errors.message)
        || name == abi.errors.detail.as_ref()
        || name == abi.errors.line.as_ref()
        || name == abi.errors.column.as_ref();
    let is_free = name == abi.free_text.as_ref()
        || abi
            .handles
            .iter()
            .any(|handle| handle.free == function.name);
    !is_error_function && !is_free
}

/// The struct of that name, which an `abi.json` written by hand may lack.
pub fn get_struct<'a>(abi: &'a Abi, name: &str) -> Result<&'a Struct> {
    abi.structs
        .iter()
        .find(|item| item.name == name)
        .ok_or_else(|| Error::new(format!("the ABI names the struct {name}, and has none")))
}
