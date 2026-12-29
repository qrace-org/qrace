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

//! Names as each language writes them, from the names C has.

use crate::abi::{Abi, Enum};
use crate::error::{Error, Result};

/// The words of a name written with underscores, in lower case: `rel_time` is `rel` and
/// `time`, and so is `REL_TIME`. An underscore at an end, as in `register_`, is no word.
pub fn split_words(name: &str) -> Vec<String> {
    let words = name.split('_').filter(|word| !word.is_empty());
    words.map(str::to_lowercase).collect()
}

/// `RelTime`.
pub fn to_pascal_case(words: &[String]) -> String {
    let mut name = String::new();
    for word in words {
        name.push_str(&capitalize(word));
    }
    name
}

/// `relTime`.
pub fn to_camel_case(words: &[String]) -> String {
    let mut name = String::new();
    for (index, word) in words.iter().enumerate() {
        if index == 0 {
            name.push_str(word);
        } else {
            name.push_str(&capitalize(word));
        }
    }
    name
}

/// `REL_TIME`.
pub fn to_upper_snake_case(words: &[String]) -> String {
    let upper: Vec<String> = words.iter().map(|word| word.to_uppercase()).collect();
    upper.join("_")
}

/// The name, or the name with a `_` after it if one of the lists has it: a word the language
/// keeps for itself, or a name the generated code uses where this one goes.
pub fn escape_name(name: String, taken: &[&[&str]]) -> String {
    if taken.iter().any(|names| names.contains(&name.as_str())) {
        return format!("{name}_");
    }
    name
}

/// Fails if a type the layer adds of its own has the name of a type of the ABI.
pub fn check_own_names(abi: &Abi, own_names: &[String]) -> Result<()> {
    let handles = abi.handles.iter().map(|handle| &handle.name);
    let structs = abi.structs.iter().map(|item| &item.name);
    let enums = abi.enums.iter().map(|item| &item.name);
    for name in handles.chain(structs).chain(enums) {
        if own_names.contains(name) {
            let message = format!(
                "`{name}` is a type of the ABI and a type the generated layer adds: rename the \
                 ABI's type, as only one can have the name"
            );
            return Err(Error { message });
        }
    }
    Ok(())
}

/// The words of the prefix of the ABI's functions: `qrace` and `twin` for `qrace_twin_`. What a
/// wrapper names after the ABI, such as its exception, starts with them.
pub fn get_prefix_words(abi: &Abi) -> Vec<String> {
    split_words(&abi.prefix)
}

/// The words of a function's name after the prefix.
pub fn get_function_words(abi: &Abi, name: &str) -> Vec<String> {
    split_words(name.strip_prefix(&abi.prefix).unwrap_or(name))
}

/// The words of a constant's name after the prefix.
pub fn get_constant_words(abi: &Abi, name: &str) -> Vec<String> {
    let words = split_words(name);
    let prefix = get_prefix_words(abi);
    match words.strip_prefix(prefix.as_slice()) {
        Some(rest) if !rest.is_empty() => rest.to_vec(),
        _ => words,
    }
}

/// The words of each variant of an enum, without the words they all start with:
/// `QRACE_CONTROL_FORMAT_JSON` and `QRACE_CONTROL_FORMAT_YAML` are `json` and `yaml`. Fewer words are left out
/// where a name would be empty or start with a digit, which no language takes.
pub fn get_variant_words(abi: &Abi, item: &Enum) -> Vec<Vec<String>> {
    let variants: Vec<Vec<String>> = (item.variants.iter())
        .map(|variant| split_words(&variant.name))
        .collect();
    let mut shared_count = match variants.as_slice() {
        [only] => count_shared_words(only, &get_prefix_words(abi)),
        _ => count_words_shared_by_all(&variants),
    };
    while shared_count > 0 && !are_names(&variants, shared_count) {
        shared_count -= 1;
    }
    let short = variants.iter().map(|words| words[shared_count..].to_vec());
    short.collect()
}

fn capitalize(word: &str) -> String {
    let mut letters = word.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => String::new(),
    }
}

fn count_words_shared_by_all(variants: &[Vec<String>]) -> usize {
    let Some(first) = variants.first() else {
        return 0;
    };
    let mut shared_count = first.len();
    for words in variants {
        shared_count = shared_count.min(count_shared_words(first, words));
    }
    shared_count
}

/// How many words two names start with alike.
fn count_shared_words(a: &[String], b: &[String]) -> usize {
    let pairs = a.iter().zip(b);
    pairs.take_while(|(left, right)| left == right).count()
}

/// Whether each variant, without its first `skipped` words, is still a name.
fn are_names(variants: &[Vec<String>], skipped: usize) -> bool {
    variants.iter().all(|words| match words.get(skipped) {
        Some(first) => !first.starts_with(|letter: char| letter.is_ascii_digit()),
        None => false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::abi::Variant;

    fn get_enum(names: &[&str]) -> Enum {
        let variants = names.iter().map(|name| Variant {
            name: (*name).to_owned(),
            docs: String::new(),
            value: 0,
        });
        Enum {
            name: "AbcKind".to_owned(),
            docs: String::new(),
            variants: variants.collect(),
        }
    }

    fn get_short_names(names: &[&str]) -> Vec<String> {
        let abi = crate::languages::tests::get_small_abi();
        let words = get_variant_words(&abi, &get_enum(names));
        words.iter().map(|words| to_pascal_case(words)).collect()
    }

    #[test]
    fn a_name_is_written_in_each_case() {
        let words = split_words("rel_time_");
        assert_eq!(words, ["rel", "time"]);
        assert_eq!(to_pascal_case(&words), "RelTime");
        assert_eq!(to_camel_case(&words), "relTime");
    }

    #[test]
    fn variants_lose_the_words_they_all_start_with() {
        assert_eq!(
            get_short_names(&["ABC_FORMAT_JSON", "ABC_FORMAT_YAML"]),
            ["Json", "Yaml"]
        );
        assert_eq!(
            get_short_names(&["ABC_OK", "ABC_INVALID_INPUT"]),
            ["Ok", "InvalidInput"]
        );
    }

    #[test]
    fn a_variant_keeps_a_word_rather_than_start_with_a_digit_or_be_empty() {
        assert_eq!(
            get_short_names(&["ABC_SPAN_MAX", "ABC_SPAN_4V"]),
            ["SpanMax", "Span4v"]
        );
        assert_eq!(
            get_short_names(&["ABC_TRACE", "ABC_TRACE_LONG"]),
            ["Trace", "TraceLong"]
        );
    }

    #[test]
    fn the_only_variant_of_an_enum_loses_the_prefix() {
        assert_eq!(get_short_names(&["ABC_ONLY_ONE"]), ["OnlyOne"]);
    }
}
