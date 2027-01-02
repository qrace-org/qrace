// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2027
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! Places in a text, as the parser and as an editor count them.

use qrace_control::Position;
use qrace_control::qasm::ast::{Identifier, Span};
use serde::{Deserialize, Serialize};

/// A place between two characters, as the protocol counts: the line from 0, and the character
/// from 0 in units of UTF-16, of which an emoji is two.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) struct Place {
    pub(crate) line: u32,
    pub(crate) character: u32,
}

/// A stretch of a text. It ends before the character at `end`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Range {
    pub(crate) start: Place,
    pub(crate) end: Place,
}

impl Range {
    /// Whether a cursor at a place touches the range, before, in or after it.
    pub(crate) fn touches(self, place: Place) -> bool {
        self.start <= place && place <= self.end
    }
}

/// A text by its lines, in which places are found.
pub(crate) struct Lines<'a>(Vec<&'a str>);

impl<'a> Lines<'a> {
    pub(crate) fn of_text(text: &'a str) -> Self {
        Self(text.split('\n').collect())
    }

    /// The whole text.
    pub(crate) fn get_range(&self) -> Range {
        let last_line = self.0.len() - 1;
        Range {
            start: self.get_place(0, 0),
            end: self.get_place(last_line as u32, u32::MAX),
        }
    }

    pub(crate) fn get_range_of_name(&self, name: &Identifier) -> Range {
        let length = name.name.chars().count();
        let (line, column) = self.find_start_of_name(name);
        Range {
            start: self.get_place(line, column as u32),
            end: self.get_place(line, (column + length) as u32),
        }
    }

    /// The line and the column of a name. Its span starts before it where the name is alone in
    /// brackets, as in `bit[n]`, and a comment there may say the same word.
    fn find_start_of_name(&self, name: &Identifier) -> (u32, usize) {
        let characters: Vec<char> = name.name.chars().collect();
        let first_line = name.span.start_line - 1;
        let mut column = name.span.start_column as usize;
        let mut is_in_comment = false;
        for line in first_line..name.span.end_line {
            let text: Vec<char> = self.get_line(line).chars().collect();
            while column < text.len() {
                let rest = &text[column..];
                let comment_mark = if is_in_comment {
                    ['*', '/']
                } else {
                    ['/', '*']
                };
                if rest.starts_with(&comment_mark) {
                    is_in_comment = !is_in_comment;
                    column += comment_mark.len();
                } else if is_in_comment {
                    column += 1;
                } else if rest.starts_with(&['/', '/']) {
                    break;
                } else if rest.starts_with(&characters) {
                    return (line, column);
                } else {
                    column += 1;
                }
            }
            column = 0;
        }
        (first_line, name.span.start_column as usize)
    }

    /// The range of a span, whose end is its last character.
    pub(crate) fn get_range_of_span(&self, span: Span) -> Range {
        Range {
            start: self.get_place(span.start_line - 1, span.start_column),
            end: self.get_place(span.end_line - 1, span.end_column + 1),
        }
    }

    /// The word, or else the character, where a mistake is. At the end of a line it is the one
    /// before, as there is nothing else to mark.
    pub(crate) fn get_range_of_mistake(&self, position: Position) -> Range {
        let line = position.line - 1;
        let characters: Vec<char> = self.get_line(line).chars().collect();
        let mut start = position.column as usize - 1;
        if start >= characters.len() {
            start = characters.len().saturating_sub(1);
        }
        let mut end = start + 1;
        if is_of_word(characters.get(start)) {
            while is_of_word(characters.get(end)) {
                end += 1;
            }
        }
        Range {
            start: self.get_place(line, start as u32),
            end: self.get_place(line, end as u32),
        }
    }

    /// The words on the lines of a span.
    pub(crate) fn get_words(&self, span: Span) -> impl Iterator<Item = &'a str> {
        let lines = span.start_line - 1..span.end_line;
        let words = lines.map(|line| {
            let line = self.get_line(line);
            line.split(|character| !is_word_character(&character))
        });
        words.flatten()
    }

    /// The word that a cursor is in, before or after. None where there is none.
    pub(crate) fn get_word(&self, place: Place) -> Option<String> {
        let line = self.get_line(place.line);
        let (before, after) = line.split_at(get_index(line, place.character));
        let start: String = before.chars().rev().take_while(is_word_character).collect();
        let end: String = after.chars().take_while(is_word_character).collect();
        let word = start.chars().rev().collect::<String>() + &end;
        (!word.is_empty()).then_some(word)
    }

    /// What a line has before a place.
    pub(crate) fn get_text_before(&self, place: Place) -> &'a str {
        let line = self.get_line(place.line);
        &line[..get_index(line, place.character)]
    }

    /// A place by its line and column, both from 0, in characters. One past the end of its line
    /// is the end of it.
    fn get_place(&self, line: u32, column: u32) -> Place {
        let characters = self.get_line(line).chars().take(column as usize);
        let character = characters.map(|character| character.len_utf16() as u32);
        Place {
            line,
            character: character.sum(),
        }
    }

    fn get_line(&self, line: u32) -> &'a str {
        let line = self.0.get(line as usize).copied().unwrap_or_default();
        line.strip_suffix('\r').unwrap_or(line)
    }
}

/// Where in a line, in bytes, a number of units of UTF-16 ends.
fn get_index(line: &str, units: u32) -> usize {
    let mut units_before = 0;
    for (index, character) in line.char_indices() {
        if units_before >= units {
            return index;
        }
        units_before += character.len_utf16() as u32;
    }
    line.len()
}

fn is_of_word(character: Option<&char>) -> bool {
    character.is_some_and(is_word_character)
}

fn is_word_character(character: &char) -> bool {
    character.is_alphanumeric() || *character == '_'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_emoji_is_two_characters_to_an_editor() {
        let lines = Lines::of_text("/* 😀 */ foo q;");

        let range = lines.get_range_of_mistake(Position { line: 1, column: 9 });

        assert_eq!(range.start.character, 9);
        assert_eq!(range.end.character, 12);
        assert_eq!(lines.get_word(range.start), Some("foo".to_owned()));
    }

    #[test]
    fn a_mistake_at_the_end_of_a_line_marks_what_is_before_it() {
        let lines = Lines::of_text("qubit q\r\n");

        let range = lines.get_range_of_mistake(Position { line: 1, column: 8 });

        assert_eq!((range.start.character, range.end.character), (6, 7));
    }

    #[test]
    fn a_place_outside_the_text_has_no_word() {
        let lines = Lines::of_text("");

        for (line, character) in [(0, 0), (0, 7), (7, 0), (u32::MAX, u32::MAX)] {
            assert_eq!(lines.get_word(Place { line, character }), None);
        }
    }
}
