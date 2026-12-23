// This code is part of Tergite
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE.txt file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! Env files, in the dotenv syntax as python-dotenv reads it, with its `${NAME}`
//! interpolation

use std::collections::BTreeMap;

/// Reads the keys of an env file, in their order; a key without `=` has no value. The
/// `${NAME}` and `${NAME:-default}` of a value are filled from the file's earlier keys over
/// the environment's variables
pub fn parse(text: &str, environment: &BTreeMap<String, String>) -> Vec<(String, Option<String>)> {
    let mut reader = Reader { rest: text };
    let mut values: Vec<(String, Option<String>)> = Vec::new();
    while !reader.rest.is_empty() {
        let Some((key, value)) = reader.binding() else {
            continue;
        };
        // interpolated as it is read, so that only the keys before it can fill it
        let value = value.map(|value| interpolate(&value, &values, environment));
        match values.iter_mut().find(|(name, _)| *name == key) {
            Some(entry) => entry.1 = value,
            None => values.push((key, value)),
        }
    }
    values
}

// `'a`: what it reads is borrowed from the file's text, not copied
struct Reader<'a> {
    rest: &'a str,
}

impl<'a> Reader<'a> {
    /// Takes the text up to the first character that `accepts` refuses
    // `impl Fn`: any test of a character, such as a closure
    fn take_while(&mut self, accepts: impl Fn(char) -> bool) -> &'a str {
        let end = self.rest.find(|c| !accepts(c)).unwrap_or(self.rest.len());
        let (taken, rest) = self.rest.split_at(end);
        self.rest = rest;
        taken
    }

    fn skip_spaces(&mut self) {
        self.take_while(is_inline_space);
    }

    /// Reads the next key and its value, or nothing of a blank, comment or malformed line
    fn binding(&mut self) -> Option<(String, Option<String>)> {
        self.take_while(char::is_whitespace);
        if self.rest.is_empty() {
            return None;
        }
        match self.statement() {
            Ok(binding) => binding,
            Err(()) => {
                self.skip_line();
                None
            }
        }
    }

    /// Passes over the rest of the line and the character that ends it
    fn skip_line(&mut self) {
        self.take_while(|c| c != '\r' && c != '\n');
        let mut chars = self.rest.chars();
        chars.next();
        self.rest = chars.as_str();
    }

    fn statement(&mut self) -> Result<Option<(String, Option<String>)>, ()> {
        if let Some(after) = self.rest.strip_prefix("export")
            && after.starts_with(is_inline_space)
        {
            self.rest = after;
            self.skip_spaces();
        }
        let key = match self.rest.chars().next() {
            Some('#') => None,
            Some('\'') => Some(self.quoted('\'')?.to_owned()),
            _ => {
                let key = self.take_while(|c| c != '=' && c != '#' && !c.is_whitespace());
                if key.is_empty() {
                    return Err(());
                }
                Some(key.to_owned())
            }
        };
        self.skip_spaces();
        let value = match self.rest.strip_prefix('=') {
            Some(after) => {
                self.rest = after;
                self.skip_spaces();
                Some(self.value()?)
            }
            None => None,
        };
        self.skip_spaces();
        if self.rest.starts_with('#') {
            self.take_while(|c| c != '\r' && c != '\n');
        }
        if !(self.rest.is_empty() || self.rest.starts_with(['\r', '\n'])) {
            return Err(());
        }
        Ok(key.map(|key| (key, value)))
    }

    /// Reads a quoted string, its backslashed quotes included as they are written
    fn quoted(&mut self, quote: char) -> Result<&'a str, ()> {
        let body = &self.rest[1..];
        let mut escaped = false;
        for (index, c) in body.char_indices() {
            if c == quote && !escaped {
                self.rest = &body[index + 1..];
                return Ok(&body[..index]);
            }
            escaped = c == '\\' && !escaped;
        }
        Err(())
    }

    fn value(&mut self) -> Result<String, ()> {
        match self.rest.chars().next() {
            Some(quote @ '\'') => Ok(unescape(self.quoted(quote)?, false)),
            Some(quote @ '"') => Ok(unescape(self.quoted(quote)?, true)),
            None | Some('\r' | '\n') => Ok(String::new()),
            _ => {
                let line = self.take_while(|c| c != '\r' && c != '\n');
                Ok(strip_comment(line).trim_end().to_owned())
            }
        }
    }
}

fn is_inline_space(c: char) -> bool {
    c.is_whitespace() && c != '\r' && c != '\n'
}

/// Drops a comment, which whitespace sets apart from an unquoted value
fn strip_comment(line: &str) -> &str {
    let mut after_space = None;
    for (index, c) in line.char_indices() {
        if c == '#'
            && let Some(start) = after_space
        {
            return &line[..start];
        }
        if c.is_whitespace() {
            after_space.get_or_insert(index);
        } else {
            after_space = None;
        }
    }
    line
}

fn unescape(value: &str, is_double_quoted: bool) -> String {
    let mut result = String::with_capacity(value.len());
    let mut chars = value.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\\' {
            result.push(c);
            continue;
        }
        let replacement = match chars.peek() {
            Some(&next) => escaped_character(next, is_double_quoted),
            None => None,
        };
        match replacement {
            Some(replacement) => {
                chars.next();
                result.push(replacement);
            }
            None => result.push(c),
        }
    }
    result
}

/// What a backslash and the character stand for, if they are an escape
fn escaped_character(next: char, is_double_quoted: bool) -> Option<char> {
    match next {
        '\\' => Some('\\'),
        '\'' => Some('\''),
        '"' if is_double_quoted => Some('"'),
        'a' if is_double_quoted => Some('\u{7}'),
        'b' if is_double_quoted => Some('\u{8}'),
        'f' if is_double_quoted => Some('\u{c}'),
        'n' if is_double_quoted => Some('\n'),
        'r' if is_double_quoted => Some('\r'),
        't' if is_double_quoted => Some('\t'),
        'v' if is_double_quoted => Some('\u{b}'),
        _ => None,
    }
}

/// The default, if any, of what follows a reference's name, `}` or `:-default}`, and the
/// text after it; none if neither
fn end_of_reference(after_name: &str) -> Option<(Option<&str>, &str)> {
    if let Some(after) = after_name.strip_prefix('}') {
        return Some((None, after));
    }
    let (default, after) = after_name.strip_prefix(":-")?.split_once('}')?;
    Some((Some(default), after))
}

fn interpolate(
    value: &str,
    values: &[(String, Option<String>)],
    environment: &BTreeMap<String, String>,
) -> String {
    let mut result = String::new();
    let mut rest = value;
    while let Some(start) = rest.find("${") {
        let body = &rest[start + 2..];
        let name_end = body.find(['}', ':']).unwrap_or(body.len());
        let (name, after) = body.split_at(name_end);
        let parsed = end_of_reference(after);
        let Some((default, after)) = parsed else {
            result.push_str(&rest[..start + 2]);
            rest = body;
            continue;
        };
        result.push_str(&rest[..start]);
        match values.iter().find(|(key, _)| key == name) {
            Some((_, found)) => result.push_str(found.as_deref().unwrap_or("")),
            None => {
                let variable = environment.get(name).map(String::as_str);
                result.push_str(variable.or(default).unwrap_or(""));
            }
        }
        rest = after;
    }
    result.push_str(rest);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Vec<(String, Option<String>)> {
        parse(text, &BTreeMap::from([("HOME".into(), "/home/a".into())]))
    }

    #[test]
    fn reads_quotes_comments_exports_and_interpolation() {
        let text = concat!(
            "# a comment\n",
            "export BCC_A=1 # trailing\n",
            "BCC_B='x # y'\n",
            "BCC_C=\"a\\nb\"\n",
            "BCC_D=${HOME}/${BCC_A}/${NONE:-z}#not-a-comment\n",
            "BARE\n",
            "BCC_E=\n",
            "BCC_F=\"two\nlines\"\n",
            "bad line here\n",
            "BCC_G = spaced value  \n",
        );

        let got: Vec<(String, Option<String>)> = read(text);

        let want = [
            ("BCC_A", Some("1")),
            ("BCC_B", Some("x # y")),
            ("BCC_C", Some("a\nb")),
            ("BCC_D", Some("/home/a/1/z#not-a-comment")),
            ("BARE", None),
            ("BCC_E", Some("")),
            ("BCC_F", Some("two\nlines")),
            ("BCC_G", Some("spaced value")),
        ]
        .map(|(key, value)| (key.to_owned(), value.map(str::to_owned)));
        assert_eq!(got, want);
    }
}
