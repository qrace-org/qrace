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

//! Reading the commands a client sends, and framing the answers.

use std::io::{self, BufRead};

const COMMAND_END: u8 = b'\n';
const BLOCK_START: u8 = b'#';
const QUOTE: u8 = b'"';
const ARGUMENT_SEPARATOR: char = ',';
/// Stands in a header where a number stood, as in `SLOT#:SEQuencer#:ARM`.
const NUMBER_PLACEHOLDER: char = '#';

/// One command as it arrived.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Message {
    /// The command with each number replaced by `#`.
    pub(crate) header: String,
    /// The numbers the header held, in order.
    pub(crate) numbers: Vec<u32>,
    /// The comma-separated arguments, without their quotes.
    pub(crate) arguments: Vec<String>,
    pub(crate) block: Option<Vec<u8>>,
}

/// What a command is answered with.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Reply {
    None,
    Line(String),
    /// One or more binary blocks, already framed.
    Blocks(Vec<u8>),
}

/// Reads the next command, or `None` once the client has gone.
///
/// `impl BufRead` takes any buffered source of bytes: a socket, or bytes in a test.
pub(crate) fn read_message(reader: &mut impl BufRead) -> io::Result<Option<Message>> {
    let mut text = Vec::new();
    let mut block = None;
    let mut is_quoted = false;
    loop {
        let mut byte = [0];
        if reader.read(&mut byte)? == 0 {
            return Ok(None);
        }
        match byte[0] {
            COMMAND_END if !is_quoted => break,
            BLOCK_START if !is_quoted => {
                block = Some(read_block(reader)?);
                // A block ends a command: what follows it on the line is dropped.
                reader.read_until(COMMAND_END, &mut Vec::new())?;
                break;
            }
            QUOTE => {
                is_quoted = !is_quoted;
                text.push(QUOTE);
            }
            other => text.push(other),
        }
    }
    Ok(Some(parse_message(&String::from_utf8_lossy(&text), block)))
}

/// Frames `data` as a binary block: `#`, the digit count, the length, the data.
pub(crate) fn get_block(data: &[u8]) -> Vec<u8> {
    let length = data.len().to_string();
    let mut block = format!("#{}{length}", length.len()).into_bytes();
    block.extend(data);
    block
}

/// Reads a binary block after its `#`.
fn read_block(reader: &mut impl BufRead) -> io::Result<Vec<u8>> {
    let digit_count = read_number(reader, 1)?;
    let length = read_number(reader, digit_count)?;
    let mut data = vec![0; length];
    reader.read_exact(&mut data)?;
    Ok(data)
}

/// Reads a number written with that many digits.
fn read_number(reader: &mut impl BufRead, digit_count: usize) -> io::Result<usize> {
    let mut digits = vec![0; digit_count];
    reader.read_exact(&mut digits)?;
    String::from_utf8_lossy(&digits)
        .parse()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "a block header holds digits"))
}

/// Splits the text of a command into its header, numbers and arguments.
fn parse_message(text: &str, block: Option<Vec<u8>>) -> Message {
    let text = text.trim();
    let (command, argument_text) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
    let (header, numbers) = take_numbers(command);
    Message {
        header,
        numbers,
        arguments: split_arguments(argument_text),
        block,
    }
}

/// The command with each number replaced by `#`, and those numbers.
fn take_numbers(command: &str) -> (String, Vec<u32>) {
    let mut header = String::new();
    let mut numbers = Vec::new();
    let mut digits = String::new();
    for character in command.chars() {
        if character.is_ascii_digit() {
            digits.push(character);
            continue;
        }
        move_number(&mut digits, &mut header, &mut numbers);
        header.push(character);
    }
    move_number(&mut digits, &mut header, &mut numbers);
    (header, numbers)
}

/// Moves the number that the digits spell, if there are any, into the numbers, and leaves a `#`
/// in the header.
fn move_number(digits: &mut String, header: &mut String, numbers: &mut Vec<u32>) {
    if digits.is_empty() {
        return;
    }
    // Only a number too large to be one fails to parse.
    numbers.push(digits.parse().unwrap_or(u32::MAX));
    header.push(NUMBER_PLACEHOLDER);
    digits.clear();
}

/// The comma-separated arguments that are not empty, without their quotes.
fn split_arguments(text: &str) -> Vec<String> {
    let mut arguments = Vec::new();
    for argument in text.split(ARGUMENT_SEPARATOR) {
        let argument = argument.trim().trim_matches('"');
        if !argument.is_empty() {
            arguments.push(argument.to_owned());
        }
    }
    arguments
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(bytes: &[u8]) -> Message {
        read_message(&mut io::Cursor::new(bytes)).unwrap().unwrap()
    }

    #[test]
    fn a_query_without_numbers_is_its_own_header() {
        let message = read(b"*IDN?\n");

        assert_eq!(message.header, "*IDN?");
        assert!(message.numbers.is_empty() && message.arguments.is_empty());
        assert_eq!(message.block, None);
    }

    #[test]
    fn numbers_in_a_header_are_taken_out() {
        let message = read(b"SLOT12:SEQuencer3:ACQ:ALISt:ACQuisition:NEW \"single\",10\n");

        assert_eq!(message.header, "SLOT#:SEQuencer#:ACQ:ALISt:ACQuisition:NEW");
        assert_eq!(message.numbers, [12, 3]);
        assert_eq!(message.arguments, ["single", "10"]);
    }

    #[test]
    fn a_block_may_hold_line_ends_and_hashes() {
        let message = read(b"SLOT2:SEQuencer0:PROGram #210nop\n#x\nsto\nNEXT\n");

        assert_eq!(message.header, "SLOT#:SEQuencer#:PROGram");
        assert_eq!(message.block.as_deref(), Some(b"nop\n#x\nsto".as_slice()));
    }

    #[test]
    fn a_block_after_a_name_keeps_the_name() {
        let message =
            read(b"SLOT2:SEQuencer0:AWG:WLISt:WAVeform:DATA \"a#b\",#14\x00\x00\x80\x3f\n");

        assert_eq!(message.arguments, ["a#b"]);
        assert_eq!(
            message.block.as_deref(),
            Some([0, 0, 0x80, 0x3f].as_slice())
        );
    }

    #[test]
    fn the_end_of_the_stream_is_no_message() {
        assert_eq!(read_message(&mut io::Cursor::new(b"")).unwrap(), None);
    }

    #[test]
    fn a_block_is_framed_with_its_length() {
        assert_eq!(get_block(b"hello"), b"#15hello");
        assert_eq!(get_block(&[]), b"#10");
    }
}
