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

//! One line of a Q1 program: a label, an instruction and its arguments, and a comment, each of
//! which may be left out.
//!
//! The rules are those the assembler of qblox-instruments reads by, found by trying it. Where it
//! marks an argument, it marks the first place in the line that has the same text, which is not
//! always where the argument is: `wait a` is wrong at the `a` of `wait`.

use super::AssemblyError;

const COMMENT_START: u8 = b'#';
const LABEL_END: u8 = b':';
const ARGUMENT_SEPARATOR: u8 = b',';
const REGISTER_PREFIX: u8 = b'R';
const LABEL_PREFIX: u8 = b'@';
const SYMBOL_PREFIX: u8 = b'$';
const DIRECTIVE_PREFIX: u8 = b'.';
const MINUS: u8 = b'-';
const CARET: u8 = b'^';
const HEXADECIMAL: u32 = 16;
const OCTAL: u32 = 8;
const DECIMAL: u32 = 10;
/// What makes a line no statement, wherever it stands.
const MISPLACED: &[u8] = b":[]^";
/// What is no argument, where an argument starts.
const NO_ARGUMENT: &[u8] = b"[]";
const SPURIOUS: &str = "Syntax error: AsmParser: spurious characters after statement";
const INVALID: &str = "Syntax error: Invalid argument";
const INVALID_REFERENCE: &str = "Syntax error: Invalid address label reference";
const INVALID_SYMBOL: &str = "Syntax error: Invalid symbol name";

/// What one line of a program says.
pub(super) struct Statement {
    /// Counted from 1.
    pub(super) line: usize,
    pub(super) label: Option<Label>,
    pub(super) call: Option<Call>,
}

/// A label as it is written, without its colon.
pub(super) struct Label {
    pub(super) name: String,
    pub(super) column: usize,
}

/// An instruction as it is written, before it is known to be one.
pub(super) struct Call {
    pub(super) mnemonic: String,
    pub(super) column: usize,
    pub(super) arguments: Vec<Argument>,
    /// Where an error of the arguments as a whole is marked, and how far: from the first place
    /// of the text of the first argument.
    pub(super) arguments_column: usize,
    pub(super) arguments_width: usize,
}

/// One argument of an instruction as it is written.
pub(super) struct Argument {
    pub(super) value: ArgumentValue,
    /// Where an error of its value is marked: the first place of its text in the line.
    pub(super) column: usize,
    pub(super) width: usize,
}

/// What an argument is.
pub(super) enum ArgumentValue {
    /// The number of a register, in range or not.
    Register(i128),
    Immediate(i128),
    /// The name of a label, whose address is the value, with where an error of it is marked.
    Label {
        name: String,
        column: usize,
    },
    /// A letter and a number, as a register is written with another letter than `R`.
    Other(char),
}

/// A place in the text of a line, with its comment cut off.
///
/// The `'a` says it borrows the line from the program rather than copying it.
struct Cursor<'a> {
    /// The whole line, which an argument is looked for in.
    line_text: &'a [u8],
    text: &'a [u8],
    line: usize,
    position: usize,
}

/// The lines of a program: a line ends at a line feed, a carriage return, or both.
pub(super) fn get_lines(source: &str) -> Vec<&str> {
    let mut lines = Vec::new();
    let mut rest = source;
    while !rest.is_empty() {
        let end = rest.find(['\n', '\r']).unwrap_or(rest.len());
        lines.push(&rest[..end]);
        rest = &rest[end..];
        rest = match rest.strip_prefix("\r\n") {
            Some(after) => after,
            // A lone line feed or carriage return, or nothing at the end of the program.
            None => rest.get(1..).unwrap_or_default(),
        };
    }
    lines
}

/// Reads one line of a program; `line` is its number.
pub(super) fn parse_line(line: usize, text: &str) -> Result<Statement, AssemblyError> {
    let mut cursor = Cursor::new(line, text.as_bytes());
    let mut statement = Statement {
        line,
        label: None,
        call: None,
    };
    cursor.skip_spaces();
    let Some(first) = cursor.peek() else {
        return Ok(statement);
    };
    cursor.check_start(first)?;
    // A line that starts with anything else that is no name is not read.
    if !is_name_byte(first) {
        return Ok(statement);
    }
    let (mut column, mut name) = cursor.take_word();
    // A name that starts with a digit is no label: what follows it is taken as its argument.
    if !first.is_ascii_digit() && cursor.take_label_end() {
        statement.label = Some(Label { name, column });
        let Some(word) = cursor.take_word_after_label()? else {
            return Ok(statement);
        };
        (column, name) = word;
    }
    let mut call = cursor.take_call(column, name)?;
    // An instruction that is not found is marked at the first place of its name.
    call.column = cursor.find(call.mnemonic.as_bytes(), column);
    statement.call = Some(call);
    Ok(statement)
}

impl<'a> Cursor<'a> {
    /// A cursor at the start of a line.
    fn new(line: usize, line_text: &'a [u8]) -> Self {
        let code_length = line_text
            .iter()
            .position(|byte| *byte == COMMENT_START)
            .unwrap_or(line_text.len());
        Cursor {
            line_text,
            text: &line_text[..code_length],
            line,
            position: 0,
        }
    }

    /// The byte at the position; `None` at the end of the line.
    fn peek(&self) -> Option<u8> {
        self.text.get(self.position).copied()
    }

    /// Skips spaces, and says whether there were any.
    fn skip_spaces(&mut self) -> bool {
        let start = self.position;
        while self.peek().is_some_and(is_space) {
            self.position += 1;
        }
        self.position > start
    }

    /// Takes letters, digits and `_`.
    fn take_word(&mut self) -> (usize, String) {
        let start = self.position;
        while self.peek().is_some_and(is_name_byte) {
            self.position += 1;
        }
        (start, self.get_text(start, self.position))
    }

    /// Refuses a line that starts with a directive or with punctuation.
    fn check_start(&mut self, first: u8) -> Result<(), AssemblyError> {
        if first == DIRECTIVE_PREFIX {
            return Err(self.get_directive_error());
        }
        if MISPLACED.contains(&first) {
            let error = self.get_spurious_error(self.position);
            // Only a `^` is marked with what it is written onto.
            let width = if first == CARET { error.width } else { 1 };
            // `..error` takes the other fields from the error.
            return Err(AssemblyError { width, ..error });
        }
        Ok(())
    }

    /// Takes the `:` that makes the word just taken a label, and says whether it was there.
    /// Nothing is taken if it was not.
    fn take_label_end(&mut self) -> bool {
        let end = self.position;
        self.skip_spaces();
        if self.peek() == Some(LABEL_END) {
            self.position += 1;
            return true;
        }
        self.position = end;
        false
    }

    /// Takes the name of the instruction that follows a label, if one does.
    fn take_word_after_label(&mut self) -> Result<Option<(usize, String)>, AssemblyError> {
        self.skip_spaces();
        match self.peek() {
            Some(byte) if is_name_byte(byte) => Ok(Some(self.take_word())),
            Some(byte) if byte == DIRECTIVE_PREFIX || MISPLACED.contains(&byte) => {
                Err(self.get_spurious_error(self.position))
            }
            // What follows a label and is no instruction is not read.
            _ => Ok(None),
        }
    }

    /// The text from `start` to `end`.
    fn get_text(&self, start: usize, end: usize) -> String {
        String::from_utf8_lossy(&self.text[start..end]).into_owned()
    }

    /// Takes the arguments of the instruction that starts at `column`, which commas separate.
    ///
    /// They end with the line, with an empty argument, or with what can start none, and
    /// nothing after that is read. What is written onto an argument is refused.
    fn take_call(&mut self, column: usize, mnemonic: String) -> Result<Call, AssemblyError> {
        let end = self.position;
        let is_apart = self.skip_spaces();
        let arguments = match self.peek() {
            Some(byte) if is_argument_byte(byte) => self.take_arguments()?,
            Some(byte) if is_refused_argument(byte) => {
                return Err(self.get_refused_argument_error(byte));
            }
            // What is written onto the name of the instruction is marked at that name.
            Some(byte) if !is_apart && (byte == DIRECTIVE_PREFIX || MISPLACED.contains(&byte)) => {
                return Err(self.get_spurious_error(column));
            }
            _ => Vec::new(),
        };
        let arguments_column = arguments.first().map_or(end, |first| first.column);
        // One argument is marked alone; more are marked to the end of the line.
        let arguments_width = match arguments.as_slice() {
            [] => 0,
            [one] => one.width,
            _ => self.line_text.len().saturating_sub(arguments_column),
        };
        Ok(Call {
            mnemonic,
            column,
            arguments_width,
            arguments_column,
            arguments,
        })
    }

    /// Takes arguments from where the first one starts.
    fn take_arguments(&mut self) -> Result<Vec<Argument>, AssemblyError> {
        let mut arguments = Vec::new();
        loop {
            arguments.push(self.take_argument()?);
            self.skip_spaces();
            match self.peek() {
                None => break,
                Some(ARGUMENT_SEPARATOR) => {
                    self.position += 1;
                    self.skip_spaces();
                    match self.peek() {
                        Some(byte) if is_argument_byte(byte) => {}
                        Some(byte) if is_refused_argument(byte) => {
                            return Err(self.get_refused_argument_error(byte));
                        }
                        _ => break,
                    }
                }
                // What follows an argument is marked to the end of the line.
                Some(_) => {
                    let width = self.line_text.len() - self.position;
                    return Err(self.get_error(self.position, width, SPURIOUS));
                }
            }
        }
        Ok(arguments)
    }

    /// The error of a byte that stands where an argument would, and is refused.
    fn get_refused_argument_error(&self, byte: u8) -> AssemblyError {
        let found = self.find(&[byte], self.position);
        self.get_invalid_error(found, 1)
    }

    /// Takes one argument: letters, digits, `_`, `@`, `$` and `-`.
    fn take_argument(&mut self) -> Result<Argument, AssemblyError> {
        let start = self.position;
        while self.peek().is_some_and(is_argument_byte) {
            self.position += 1;
        }
        let token = &self.text[start..self.position];
        let width = token.len();
        let found = self.find(token, start);
        let value = self.get_value(token, start, found)?;
        Ok(Argument {
            value,
            column: found,
            width,
        })
    }

    /// What the text of an argument is. It starts at `start`, and is first found at `found`.
    fn get_value(
        &self,
        token: &[u8],
        start: usize,
        found: usize,
    ) -> Result<ArgumentValue, AssemblyError> {
        let width = token.len();
        // The patterns take the text apart: `[LABEL_PREFIX, name @ ..]` is an `@` and the rest.
        match token {
            [LABEL_PREFIX] => Err(self.get_invalid_error(found, width)),
            [LABEL_PREFIX, name @ ..] if is_name(name) => Ok(ArgumentValue::Label {
                name: String::from_utf8_lossy(name).into_owned(),
                column: self.find(name, start + 1),
            }),
            [LABEL_PREFIX, ..] => Err(self.get_error(start + 1, width - 1, INVALID_REFERENCE)),
            [SYMBOL_PREFIX, name @ ..] if is_name(name) => {
                let name = String::from_utf8_lossy(name);
                let message = format!("Unresolved symbol: {name}.");
                Err(self.get_error(start + 1, width - 1, &message))
            }
            [SYMBOL_PREFIX, _, ..] => Err(self.get_error(start + 1, width - 1, INVALID_SYMBOL)),
            // A letter and a digit start a register: one of another letter than `R` is of no form.
            [prefix, digit, ..] if prefix.is_ascii_alphabetic() && digit.is_ascii_digit() => {
                self.get_register(*prefix, &token[1..], start)
            }
            _ if token.iter().all(is_number_byte) => match get_signed_number(token) {
                Ok(number) => Ok(ArgumentValue::Immediate(number)),
                Err((index, wrong)) => {
                    let message = get_invalid_number("Immediate", token, index, wrong);
                    Err(self.get_error(found, width, &message))
                }
            },
            _ => Err(self.get_invalid_error(found, width)),
        }
    }

    /// A register from its letter and its number; `start` is where the letter is.
    fn get_register(
        &self,
        prefix: u8,
        digits: &[u8],
        start: usize,
    ) -> Result<ArgumentValue, AssemblyError> {
        let number = match get_number(digits) {
            Ok(number) => get_held(number),
            Err((index, wrong)) => {
                let message = get_invalid_number("Register", digits, index, wrong);
                let found = self.find(digits, start + 1);
                return Err(self.get_error(found, digits.len(), &message));
            }
        };
        match prefix {
            REGISTER_PREFIX => Ok(ArgumentValue::Register(number)),
            other => Ok(ArgumentValue::Other(char::from(other))),
        }
    }

    /// The first place of a text in the line, which is at `position` if not before.
    fn find(&self, text: &[u8], position: usize) -> usize {
        let mut places = self.line_text.windows(text.len().max(1));
        places
            .position(|place| place == text)
            .unwrap_or(position)
            .min(position)
    }

    /// A directive: what the assembler of a cluster takes none of.
    fn get_directive_error(&mut self) -> AssemblyError {
        let column = self.position;
        self.position += 1;
        let start = self.position;
        while self
            .peek()
            .is_some_and(|byte| is_name_byte(byte) || byte == DIRECTIVE_PREFIX)
        {
            self.position += 1;
        }
        let name = self.get_text(start, self.position);
        if name.is_empty() {
            return self.get_spurious_error(column);
        }
        self.skip_spaces();
        let message = match self.peek() {
            None => format!("Syntax error: AsmParser: empty directive .{name}"),
            Some(_) => format!("Syntax error: AsmParser: directive .{name} has no value"),
        };
        let end = self.text.trim_ascii_end().len();
        self.get_error(end, 1, &message)
    }

    /// Characters where none are read: marked to the end of what they are written onto.
    fn get_spurious_error(&self, column: usize) -> AssemblyError {
        let rest = &self.text[column..];
        let width = rest
            .iter()
            .position(|byte| is_space(*byte) || matches!(*byte, ARGUMENT_SEPARATOR | LABEL_END))
            .unwrap_or(rest.len());
        self.get_error(column, width, SPURIOUS)
    }

    /// The error of what is no argument.
    fn get_invalid_error(&self, column: usize, width: usize) -> AssemblyError {
        self.get_error(column, width, INVALID)
    }

    /// An error at a place in the line.
    fn get_error(&self, column: usize, width: usize, message: &str) -> AssemblyError {
        AssemblyError {
            line: Some(self.line),
            column: Some(column),
            width,
            message: message.to_owned(),
        }
    }
}

/// A space: a vertical tab is one too.
fn is_space(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\x0b' | b'\x0c' | b'\r' | b'\n')
}

/// Whether a byte can be part of a name.
fn is_name_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

/// A name, as that of a label: letters, digits and `_`, not starting with a digit.
fn is_name(text: &[u8]) -> bool {
    text.first().is_some_and(|first| !first.is_ascii_digit())
        && text.iter().all(|byte| is_name_byte(*byte))
}

/// Whether a byte can be part of an argument.
fn is_argument_byte(byte: u8) -> bool {
    is_name_byte(byte) || matches!(byte, LABEL_PREFIX | SYMBOL_PREFIX | MINUS)
}

/// Whether a byte is refused where an argument would start.
fn is_refused_argument(byte: u8) -> bool {
    byte == LABEL_END || NO_ARGUMENT.contains(&byte)
}

/// What a number is read from, right or wrong: digits, the letters of hexadecimal, `x` and `-`.
fn is_number_byte(byte: &u8) -> bool {
    byte.is_ascii_hexdigit() || matches!(byte, b'x' | b'X' | &MINUS)
}

/// The message of a number that cannot be read.
fn get_invalid_number(kind: &str, token: &[u8], index: usize, wrong: char) -> String {
    format!(
        "Syntax error: AsmParser: Invalid {kind} argument: Value '{}' is not a valid integer. \
         Invalid character '{wrong}' at index {index}",
        String::from_utf8_lossy(token)
    )
}

/// A number with a `-` before it or none. One that is wrong where its digits start is wrong at
/// its `-`.
fn get_signed_number(token: &[u8]) -> Result<i128, (usize, char)> {
    let [MINUS, digits @ ..] = token else {
        return get_number(token).map(get_held);
    };
    match get_number(digits) {
        Ok(number) => Ok(get_held(-number)),
        Err((0, _)) => Err((0, char::from(MINUS))),
        // The index counts the `-` too.
        Err((index, wrong)) => Err((index + 1, wrong)),
    }
}

/// A number as C reads one with no base given: `0x` starts a hexadecimal one, and any other `0`
/// an octal one, so `010` is 8. An error is where the first wrong character is, and the
/// character.
fn get_number(digits: &[u8]) -> Result<i128, (usize, char)> {
    let (radix, skipped) = match digits {
        [b'0', b'x' | b'X', ..] => (HEXADECIMAL, 2),
        [b'0', _, ..] => (OCTAL, 1),
        _ => (DECIMAL, 0),
    };
    let body = &digits[skipped..];
    let is_hexadecimal_empty =
        radix == HEXADECIMAL && body.first().is_none_or(|first| !first.is_ascii_hexdigit());
    if body.is_empty() || is_hexadecimal_empty {
        // `0x` with no digit after it is wrong at its `x`; nothing at all is wrong at its start.
        let index = skipped.saturating_sub(1);
        let wrong = match digits.get(index) {
            Some(byte) => char::from(*byte),
            None => char::from(MINUS),
        };
        return Err((index, wrong));
    }
    let mut number: i128 = 0;
    for (index, byte) in body.iter().enumerate() {
        let character = char::from(*byte);
        let Some(digit) = character.to_digit(radix) else {
            return Err((skipped + index, character));
        };
        number = number
            .saturating_mul(i128::from(radix))
            .saturating_add(i128::from(digit));
    }
    Ok(number)
}

/// A number as the assembler holds one: within 64 bits.
fn get_held(number: i128) -> i128 {
    number.clamp(i128::from(i64::MIN), i128::from(i64::MAX))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_values(text: &str) -> Vec<i128> {
        let statement = parse_line(1, text).ok().unwrap();
        let arguments = statement.call.unwrap().arguments;
        arguments
            .into_iter()
            .map(|argument| match argument.value {
                ArgumentValue::Register(value) | ArgumentValue::Immediate(value) => value,
                ArgumentValue::Label { .. } | ArgumentValue::Other(_) => -1,
            })
            .collect()
    }

    fn get_message(text: &str) -> (Option<usize>, String) {
        let error = parse_line(1, text).err().unwrap();
        (error.column, error.message)
    }

    #[test]
    fn a_line_has_a_label_an_instruction_and_a_comment_or_none_of_them() {
        let statement = parse_line(4, "  start : play 0,1,4 # the pulse")
            .ok()
            .unwrap();
        let call = statement.call.unwrap();

        assert_eq!(statement.label.unwrap().name, "start");
        assert_eq!((call.mnemonic.as_str(), call.column), ("play", 10));
        // Arguments are marked to the end of the line, comment and all.
        assert_eq!((call.arguments_column, call.arguments_width), (15, 17));
        assert!(parse_line(1, "   # nothing").ok().unwrap().call.is_none());
        assert!(parse_line(1, "end:").ok().unwrap().call.is_none());
    }

    #[test]
    fn a_number_is_decimal_hexadecimal_or_octal() {
        assert_eq!(get_values("move 010, R063"), [8, 51]);
        assert_eq!(get_values("move 0XfF, R0x10"), [255, 16]);
        assert_eq!(get_values("move -0x1, R0"), [-1, 0]);
        assert_eq!(get_values("wait\t4"), [4]);
    }

    #[test]
    fn arguments_end_with_an_empty_one_or_with_what_starts_none() {
        assert_eq!(get_values("move 1,R0,"), [1, 0]);
        assert_eq!(get_values("move 1,,R0"), [1]);
        assert!(get_values("move ,1,R0").is_empty());
        assert!(get_values("move +1,R1").is_empty());
        assert_eq!(
            parse_line(1, "move +1,R1")
                .ok()
                .unwrap()
                .call
                .unwrap()
                .arguments_column,
            4
        );
        assert!(get_values("nop ; not read").is_empty());
    }

    #[test]
    fn what_is_no_argument_is_refused_where_it_is() {
        assert_eq!(
            get_message("wait 08"),
            (
                Some(5),
                "Syntax error: AsmParser: Invalid Immediate argument: Value '08' is not a valid \
                 integer. Invalid character '8' at index 1"
                    .to_owned()
            )
        );
        assert_eq!(
            get_message("wait 0x").1.split("Invalid character").nth(1),
            Some(" 'x' at index 1")
        );
        assert_eq!(
            get_message("move --1,R0")
                .1
                .split("Invalid character")
                .nth(1),
            Some(" '-' at index 0")
        );
        assert_eq!(
            get_message("move 1,R"),
            (Some(7), "Syntax error: Invalid argument".to_owned())
        );
        assert_eq!(
            get_message("jmp @"),
            (Some(4), "Syntax error: Invalid argument".to_owned())
        );
        assert_eq!(get_message("move 1 R0"), (Some(7), SPURIOUS.to_owned()));
        assert_eq!(get_message("wait 4.0"), (Some(6), SPURIOUS.to_owned()));
        assert_eq!(
            get_message("jmp @1a"),
            (Some(5), INVALID_REFERENCE.to_owned())
        );
        assert_eq!(
            get_message("jmp a").1.split("Invalid character").nth(1),
            Some(" 'a' at index 0")
        );
    }

    #[test]
    fn a_line_or_an_instruction_ends_at_punctuation() {
        assert!(parse_line(1, "; nop").ok().unwrap().call.is_none());
        assert!(parse_line(1, "\u{e9} nop").ok().unwrap().call.is_none());
        assert!(get_values("nop;wait 4").is_empty());
        assert_eq!(get_values("move\x0b1,R0"), [1, 0]);
        assert_eq!(get_lines("nop\rnop\r\nnop\n"), ["nop", "nop", "nop"]);
    }

    #[test]
    fn an_argument_is_marked_where_its_text_is_first_found() {
        assert_eq!(get_message("wait a").0, Some(1));
        assert_eq!(get_message("nop nop"), (Some(0), INVALID.to_owned()));
        assert_eq!(get_message("1a: nop"), (Some(2), INVALID.to_owned()));
        assert_eq!(get_message("move 1,R0x").0, Some(8));
    }

    #[test]
    fn symbols_and_other_registers_are_named_as_the_reference_names_them() {
        assert_eq!(
            get_message("mo$ve 1"),
            (Some(3), "Unresolved symbol: ve.".to_owned())
        );
        assert_eq!(get_message("wait $4"), (Some(6), INVALID_SYMBOL.to_owned()));
        assert_eq!(get_message("nop $"), (Some(4), INVALID.to_owned()));
        let statement = parse_line(1, "move 1,x1").ok().unwrap();
        let arguments = statement.call.unwrap().arguments;
        assert!(matches!(arguments[1].value, ArgumentValue::Other('x')));
        assert_eq!(
            get_message("move 1,af").1.split("Value").nth(1),
            Some(" 'af' is not a valid integer. Invalid character 'a' at index 0")
        );
        assert_eq!(get_message("move 1,ag"), (Some(7), INVALID.to_owned()));
    }

    #[test]
    fn a_number_beyond_64_bits_is_held_in_64() {
        assert_eq!(
            get_values("move 99999999999999999999,R0")[0],
            i128::from(i64::MAX)
        );
        assert_eq!(
            get_values("move -99999999999999999999,R0")[0],
            i128::from(i64::MIN)
        );
    }

    #[test]
    fn a_line_that_starts_with_no_name_is_refused() {
        assert!(parse_line(1, ": nop").is_err());
        assert!(parse_line(1, ".x").is_err());
    }
}
