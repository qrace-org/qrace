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

use super::AssemblyError;

const COMMENT_START: char = '#';
const LABEL_END: u8 = b':';
const ARGUMENT_SEPARATOR: u8 = b',';
const REGISTER_PREFIX: u8 = b'R';
const LABEL_PREFIX: u8 = b'@';
const MINUS: u8 = b'-';
const HEXADECIMAL: u32 = 16;
const OCTAL: u32 = 8;
const DECIMAL: u32 = 10;
const SPURIOUS: &str = "Syntax error: AsmParser: spurious characters after statement";
const INVALID: &str = "Syntax error: Invalid argument";
const INVALID_REFERENCE: &str = "Syntax error: Invalid address label reference";

/// What one line of a program says.
pub(super) struct Statement {
    /// Counted from 1.
    pub(super) line: usize,
    pub(super) label: Option<Label>,
    pub(super) call: Option<Call>,
}

pub(super) struct Label {
    pub(super) name: String,
    pub(super) column: usize,
}

/// An instruction as it is written, before it is known to be one.
pub(super) struct Call {
    pub(super) mnemonic: String,
    pub(super) column: usize,
    pub(super) arguments: Vec<Argument>,
    /// Where the arguments start, or where they would.
    pub(super) arguments_column: usize,
    pub(super) arguments_width: usize,
}

pub(super) struct Argument {
    pub(super) value: ArgumentValue,
    pub(super) column: usize,
    pub(super) width: usize,
}

pub(super) enum ArgumentValue {
    /// The number of a register, in range or not.
    Register(i128),
    Immediate(i128),
    /// The name of a label, whose address is the value.
    Label(String),
}

/// A place in the text of a line, with its comment cut off.
struct Cursor<'a> {
    text: &'a [u8],
    line: usize,
    position: usize,
}

pub(super) fn parse_line(line: usize, text: &str) -> Result<Statement, AssemblyError> {
    let code = text.split(COMMENT_START).next().unwrap_or_default();
    let mut cursor = Cursor {
        text: code.as_bytes(),
        line,
        position: 0,
    };
    let mut statement = Statement {
        line,
        label: None,
        call: None,
    };
    cursor.skip_spaces();
    if cursor.is_at_end() {
        return Ok(statement);
    }
    let (mut column, mut name) = cursor.take_name();
    if name.is_empty() {
        return Err(cursor.get_error(column, 1, SPURIOUS));
    }
    let mut end = cursor.position;
    cursor.skip_spaces();
    if cursor.peek() == Some(LABEL_END) {
        cursor.position += 1;
        statement.label = Some(Label { name, column });
        cursor.skip_spaces();
        (column, name) = cursor.take_name();
        // What follows a label and is no instruction is not read.
        if name.is_empty() {
            return Ok(statement);
        }
        end = cursor.position;
    }
    cursor.position = end;
    let arguments = cursor.take_arguments(column)?;
    let first = arguments.first().map_or(end, |one| one.column);
    let last = arguments.last().map_or(first, |one| one.column + one.width);
    statement.call = Some(Call {
        mnemonic: name,
        column,
        arguments,
        arguments_column: first,
        arguments_width: last - first,
    });
    Ok(statement)
}

impl Cursor<'_> {
    fn peek(&self) -> Option<u8> {
        self.text.get(self.position).copied()
    }

    fn is_at_end(&self) -> bool {
        self.position >= self.text.len()
    }

    /// Skips spaces, and says whether there were any.
    fn skip_spaces(&mut self) -> bool {
        let start = self.position;
        while self.peek().is_some_and(|byte| byte.is_ascii_whitespace()) {
            self.position += 1;
        }
        self.position > start
    }

    /// Takes a name, which is empty if none starts here: letters, digits and `_`, not starting
    /// with a digit.
    fn take_name(&mut self) -> (usize, String) {
        let start = self.position;
        if self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
            return (start, String::new());
        }
        self.skip_name_bytes();
        let name = String::from_utf8_lossy(&self.text[start..self.position]).into_owned();
        (start, name)
    }

    fn skip_name_bytes(&mut self) {
        while self.peek().is_some_and(is_name_byte) {
            self.position += 1;
        }
    }

    /// Takes the arguments of the instruction that starts at `column`, which commas separate.
    ///
    /// They end with the line, with an empty argument, or after a space with what can start
    /// none, and nothing after that is read. Anything else that is not an argument is refused.
    fn take_arguments(&mut self, column: usize) -> Result<Vec<Argument>, AssemblyError> {
        let mut arguments = Vec::new();
        let mut is_after_separator = false;
        loop {
            let is_apart = self.skip_spaces() || is_after_separator;
            match self.peek() {
                None | Some(ARGUMENT_SEPARATOR) => return Ok(arguments),
                Some(byte) if is_argument_start(byte) => {
                    if !arguments.is_empty() && !is_after_separator {
                        return Err(self.get_error(self.position, 1, SPURIOUS));
                    }
                    arguments.push(self.take_argument()?);
                }
                Some(_) if is_apart => return Ok(arguments),
                // What is written onto the name of the instruction is marked at that name.
                Some(_) if arguments.is_empty() => return Err(self.get_error(column, 1, SPURIOUS)),
                Some(_) => return Err(self.get_error(self.position, 1, SPURIOUS)),
            }
            if self
                .peek()
                .is_some_and(|byte| !byte.is_ascii_whitespace() && byte != ARGUMENT_SEPARATOR)
            {
                return Err(self.get_error(self.position, 1, SPURIOUS));
            }
            self.skip_spaces();
            is_after_separator = self.peek() == Some(ARGUMENT_SEPARATOR);
            if is_after_separator {
                self.position += 1;
            }
        }
    }

    /// Takes one argument: an `@` or any `-`, or neither, and then letters, digits and `_`.
    fn take_argument(&mut self) -> Result<Argument, AssemblyError> {
        let column = self.position;
        if self.peek() == Some(LABEL_PREFIX) {
            self.position += 1;
        }
        while self.peek() == Some(MINUS) {
            self.position += 1;
        }
        self.skip_name_bytes();
        let token = &self.text[column..self.position];
        let width = token.len();
        let value = match token {
            [LABEL_PREFIX] => Err((column, width, INVALID.to_owned())),
            [LABEL_PREFIX, name @ ..] if name[0].is_ascii_digit() => {
                Err((column + 1, width - 1, INVALID_REFERENCE.to_owned()))
            }
            [LABEL_PREFIX, name @ ..] => Ok(ArgumentValue::Label(
                String::from_utf8_lossy(name).into_owned(),
            )),
            [REGISTER_PREFIX, digits @ ..] => get_number(digits)
                .map(ArgumentValue::Register)
                .map_err(|_| (column, width, INVALID.to_owned())),
            // A negative number that is none is wrong at its sign.
            [MINUS, digits @ ..] => get_number(digits)
                .map(|number| ArgumentValue::Immediate(-number))
                .map_err(|_| {
                    (
                        column,
                        width,
                        get_invalid_immediate(token, 0, char::from(MINUS)),
                    )
                }),
            _ => get_number(token)
                .map(ArgumentValue::Immediate)
                .map_err(|(index, wrong)| {
                    (column, width, get_invalid_immediate(token, index, wrong))
                }),
        };
        match value {
            Ok(value) => Ok(Argument {
                value,
                column,
                width,
            }),
            Err((column, width, message)) => Err(self.get_error(column, width, &message)),
        }
    }

    fn get_error(&self, column: usize, width: usize, message: &str) -> AssemblyError {
        AssemblyError {
            line: Some(self.line),
            column: Some(column),
            width,
            message: message.to_owned(),
        }
    }
}

fn is_name_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

fn is_argument_start(byte: u8) -> bool {
    is_name_byte(byte) || byte == LABEL_PREFIX || byte == MINUS
}

fn get_invalid_immediate(token: &[u8], index: usize, wrong: char) -> String {
    format!(
        "Syntax error: AsmParser: Invalid Immediate argument: Value '{}' is not a valid integer. \
         Invalid character '{wrong}' at index {index}",
        String::from_utf8_lossy(token)
    )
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
    if body.is_empty() {
        // `0x` alone is wrong at its `x`; nothing at all is wrong at its start.
        let wrong = digits.last().copied().map_or(char::from(MINUS), char::from);
        return Err((skipped.saturating_sub(1), wrong));
    }
    let mut number: i128 = 0;
    for (index, byte) in body.iter().enumerate() {
        let digit = char::from(*byte)
            .to_digit(radix)
            .ok_or((skipped + index, char::from(*byte)))?;
        number = number
            .saturating_mul(i128::from(radix))
            .saturating_add(i128::from(digit));
    }
    Ok(number)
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
                ArgumentValue::Label(_) => -1,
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
        assert_eq!((call.arguments_column, call.arguments_width), (15, 5));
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
    fn a_line_that_starts_with_no_name_is_refused() {
        assert!(parse_line(1, ": nop").is_err());
        assert!(parse_line(1, "1a: nop").is_err());
    }
}
