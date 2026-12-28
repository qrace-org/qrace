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

//! The functions that the C header of a crate declares, which must all have been read from its
//! source: one that a macro writes is in the header, and is not read.

use std::fs;
use std::path::Path;

use crate::error::{Error, Result};
use crate::source::Source;

/// Checks the header of the crate, `include/<name>.h`, if it has one there: every function it
/// declares must have been read from the source.
pub fn check_header(crate_dir: &Path, name: &str, prefix: &str, source: &Source) -> Result<()> {
    let path = crate_dir.join("include").join(format!("{name}.h"));
    if !path.exists() {
        return Ok(());
    }
    let text = fs::read_to_string(&path)
        .map_err(|error| Error::new(format!("{}: {error}", path.display())))?;
    check_declared_functions_were_read(&text, prefix, source)
        .map_err(|error| Error::new(format!("{}: {}", path.display(), error.message)))
}

/// Refuses the text of a header that declares a function the source was not read to have.
pub fn check_declared_functions_were_read(
    header: &str,
    prefix: &str,
    source: &Source,
) -> Result<()> {
    for name in find_declared_functions(header, prefix) {
        let is_read = source
            .functions
            .iter()
            .any(|function| function.name == name);
        if !is_read {
            return Err(Error::new(format!(
                "it declares `{name}`, which was not read from the source. The generator reads \
                 the source as it is written, so a function that a macro writes would be left \
                 out of every wrapper: write it out"
            )));
        }
    }
    Ok(())
}

/// The names that start with `prefix` and are followed by `(` in the text of a header, outside
/// its comments: those of the functions it declares.
pub fn find_declared_functions(header: &str, prefix: &str) -> Vec<String> {
    let code = remove_comments(header);
    let mut names = Vec::new();
    for (parenthesis, _) in code.match_indices('(') {
        let before = code[..parenthesis].trim_end();
        let is_of_name = |character: char| character.is_ascii_alphanumeric() || character == '_';
        let start = match before.rfind(|character| !is_of_name(character)) {
            Some(index) => index + 1,
            None => 0,
        };
        if before[start..].starts_with(prefix) {
            names.push(before[start..].to_owned());
        }
    }
    names
}

/// The text of a header with a space for each comment, `// ...` or `/* ... */`.
fn remove_comments(header: &str) -> String {
    let mut code = String::new();
    let mut rest = header;
    while let Some(start) = rest.find("//").into_iter().chain(rest.find("/*")).min() {
        code.push_str(&rest[..start]);
        code.push(' ');
        let end_mark = if rest[start..].starts_with("//") {
            "\n"
        } else {
            "*/"
        };
        rest = match rest[start..].find(end_mark) {
            Some(length) => &rest[start + length + end_mark.len()..],
            None => "",
        };
    }
    code.push_str(rest);
    code
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::add_source_text;

    const HEADER: &str = "\
// abc_in_a_comment(1) is no function.
typedef struct AbcThing AbcThing;
typedef void (*abc_callback)(int);
/* Nor is abc_in_a_block(2),
   on any line of it: abc_still_in_it(). */
AbcStatus abc_thing_new(struct AbcThing **thing);
void abc_thing_free (struct AbcThing *thing);
const char *abc_last_error_message(void);
int other_function(void);
";

    #[test]
    fn the_functions_of_a_header_are_the_names_before_a_parenthesis() {
        assert_eq!(
            find_declared_functions(HEADER, "abc_"),
            ["abc_thing_new", "abc_thing_free", "abc_last_error_message"]
        );
    }

    #[test]
    fn a_function_of_the_header_that_was_not_read_is_refused() {
        let mut source = Source::default();
        let text = r#"
            #[unsafe(no_mangle)]
            pub extern "C" fn abc_last_error_message() -> *const c_char { todo!() }
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn abc_thing_free(thing: *mut AbcThing) {}
            written_by_a_macro!(abc_thing_new);
        "#;
        add_source_text(&mut source, "src/lib.rs", text).unwrap();

        let error = check_declared_functions_were_read(HEADER, "abc_", &source).unwrap_err();

        assert!(
            error
                .message
                .starts_with("it declares `abc_thing_new`, which was not read")
        );
        let header = HEADER.replace("AbcStatus abc_thing_new(struct AbcThing **thing);", "");
        assert_eq!(
            check_declared_functions_were_read(&header, "abc_", &source),
            Ok(())
        );
    }

    #[test]
    fn a_crate_without_a_header_is_not_checked() {
        let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));

        assert_eq!(
            check_header(crate_dir, "abc", "abc_", &Source::default()),
            Ok(())
        );
    }
}
