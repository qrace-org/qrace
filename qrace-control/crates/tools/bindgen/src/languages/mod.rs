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

//! Writes the low layer of a wrapper in one language from an ABI.
//!
//! A low layer offers every function of the ABI with the language's own values: text,
//! numbers, arrays, a record for each struct and a class for each handle. A handle frees
//! itself in the language's own way and can be freed early, and a call that fails throws
//! the language's exception, with what the library says of the failure read on the thread
//! that made the call.

mod code;
mod cpp;
mod csharp;
mod dart;
mod go;
mod java;
mod javascript;
mod layout;
mod names;
mod plan;
mod python;
mod r;
mod ruby;
mod swift;

use crate::abi::Abi;
use crate::error::Result;
use crate::files::GeneratedFile;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Cpp,
    CSharp,
    Dart,
    Go,
    Java,
    JavaScript,
    Python,
    R,
    Ruby,
    Swift,
}

// How do we hear, everyone in our own native language? (Acts 2:8)
/// Every language, with the name its folder under `bindings/` has.
pub const LANGUAGES: [(Language, &str); 10] = [
    (Language::Cpp, "cpp"),
    (Language::CSharp, "csharp"),
    (Language::Dart, "dart"),
    (Language::Go, "go"),
    (Language::Java, "java"),
    (Language::JavaScript, "javascript"),
    (Language::Python, "python"),
    (Language::R, "r"),
    (Language::Ruby, "ruby"),
    (Language::Swift, "swift"),
];

/// The language whose folder under `bindings/` has that name.
pub fn find_language(name: &str) -> Option<Language> {
    let found = LANGUAGES.iter().find(|(_, folder)| *folder == name);
    found.map(|(language, _)| *language)
}

/// The files of a language's low layer, which are all that its folder
/// `bindings/<language>/generated/<name of the ABI>` holds.
pub fn generate(abi: &Abi, language: Language) -> Result<Vec<GeneratedFile>> {
    match language {
        Language::Cpp => cpp::generate(abi),
        Language::CSharp => csharp::generate(abi),
        Language::Dart => dart::generate(abi),
        Language::Go => go::generate(abi),
        Language::Java => java::generate(abi),
        Language::JavaScript => javascript::generate(abi),
        Language::Python => python::generate(abi),
        Language::R => r::generate(abi),
        Language::Ruby => ruby::generate(abi),
        Language::Swift => swift::generate(abi),
    }
}

#[cfg(test)]
mod tests;
