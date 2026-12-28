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

//! The LTC2758: two 18-bit DACs behind one chip select, spoken to in 32-bit words.

use std::ops::Range;

use super::{DacState, POWER_UP_CODE, POWER_UP_SPAN};

pub(crate) const WORD_LENGTH: usize = 4;
const DAC_COUNT: usize = 2;
const ALL_DACS: u8 = 0b1110;
const MAX_CODE: u32 = (1 << 18) - 1;
const SPAN_MASK: u8 = 0b111;

// The commands, in the high half of a word's first byte.
const WRITE_SPAN: u8 = 0b0010;
const WRITE_CODE: u8 = 0b0011;
const UPDATE: u8 = 0b0100;
const UPDATE_ALL: u8 = 0b0101;
const WRITE_SPAN_UPDATE: u8 = 0b0110;
const WRITE_CODE_UPDATE: u8 = 0b0111;
const WRITE_SPAN_UPDATE_ALL: u8 = 0b1000;
const WRITE_CODE_UPDATE_ALL: u8 = 0b1001;
const READ_INPUT_SPAN: u8 = 0b1010;
const READ_INPUT_CODE: u8 = 0b1011;
const READ_DAC_SPAN: u8 = 0b1100;
const READ_DAC_CODE: u8 = 0b1101;

/// The two registers of one DAC.
#[derive(Debug, Clone, Copy)]
struct Dac {
    /// What was written last.
    input: DacState,
    /// What is output: the input as it was at the last update.
    output: DacState,
}

/// One LTC2758 chip.
#[derive(Debug, Clone)]
pub(crate) struct Chip {
    dacs: [Dac; DAC_COUNT],
}

impl Chip {
    /// A chip at power-up.
    pub(crate) fn new() -> Self {
        let state = DacState {
            span: POWER_UP_SPAN,
            code: POWER_UP_CODE,
        };
        Self {
            dacs: [Dac {
                input: state,
                output: state,
            }; DAC_COUNT],
        }
    }

    /// What a DAC of the chip outputs.
    pub(crate) fn get_output(&self, index: usize) -> DacState {
        self.dacs[index].output
    }

    /// Sets both registers of a DAC, as if it had been written and updated.
    pub(crate) fn set_output(&mut self, index: usize, state: DacState) {
        self.dacs[index] = Dac {
            input: state,
            output: state,
        };
    }

    /// Takes one word and returns what the chip shifts out while it comes in. A read answers
    /// in the last three bytes of the same word.
    pub(crate) fn transfer(&mut self, word: [u8; WORD_LENGTH]) -> [u8; WORD_LENGTH] {
        let (command, address) = (word[0] >> 4, word[0] & 0x0f);
        let selected = get_selected_dacs(address);
        for index in selected.clone() {
            self.write_input(index, command, word);
        }
        self.update_outputs(command, selected.clone());
        // A read of both DACs answers for the first.
        match selected.into_iter().next() {
            Some(index) => get_read_answer(self.dacs[index], command),
            None => [0; WORD_LENGTH],
        }
    }

    /// Writes the span or the code of a word into the input register of a DAC, if the command
    /// writes one.
    fn write_input(&mut self, index: usize, command: u8, word: [u8; WORD_LENGTH]) {
        match command {
            WRITE_SPAN | WRITE_SPAN_UPDATE | WRITE_SPAN_UPDATE_ALL => {
                self.dacs[index].input.span = word[2] & SPAN_MASK;
            }
            WRITE_CODE | WRITE_CODE_UPDATE | WRITE_CODE_UPDATE_ALL => {
                self.dacs[index].input.code = get_code(word);
            }
            _ => {}
        }
    }

    /// Takes inputs to outputs as the command asks: of the selected DACs, or of all of them.
    fn update_outputs(&mut self, command: u8, selected: Range<usize>) {
        if matches!(command, UPDATE | WRITE_SPAN_UPDATE | WRITE_CODE_UPDATE) {
            for index in selected {
                self.dacs[index].output = self.dacs[index].input;
            }
        }
        if matches!(
            command,
            UPDATE_ALL | WRITE_SPAN_UPDATE_ALL | WRITE_CODE_UPDATE_ALL
        ) {
            for dac in &mut self.dacs {
                dac.output = dac.input;
            }
        }
    }
}

/// The DACs that the address of a word names.
fn get_selected_dacs(address: u8) -> Range<usize> {
    match address {
        ALL_DACS => 0..DAC_COUNT,
        0b0000 => 0..1,
        0b0010 => 1..2,
        _ => 0..0,
    }
}

/// The 18-bit code of a word, left-aligned in its last three bytes.
fn get_code(word: [u8; WORD_LENGTH]) -> u32 {
    let code = u32::from(word[1]) << 10 | u32::from(word[2]) << 2 | u32::from(word[3]) >> 6;
    code & MAX_CODE
}

/// What the chip shifts out for a command on a DAC: zeros unless it reads.
fn get_read_answer(dac: Dac, command: u8) -> [u8; WORD_LENGTH] {
    match command {
        READ_INPUT_SPAN => get_span_answer(dac.input.span),
        READ_DAC_SPAN => get_span_answer(dac.output.span),
        READ_INPUT_CODE => get_code_answer(dac.input.code),
        READ_DAC_CODE => get_code_answer(dac.output.code),
        _ => [0; WORD_LENGTH],
    }
}

/// The answer to a read of a span.
fn get_span_answer(span: u8) -> [u8; WORD_LENGTH] {
    [0, 0, span, 0]
}

/// The answer to a read of a code.
fn get_code_answer(code: u32) -> [u8; WORD_LENGTH] {
    // The 18 bits are left-aligned in the last three bytes.
    let [_, high, middle, low] = (code << 6).to_be_bytes();
    [0, high, middle, low]
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAC_B: u8 = 0b0010;

    #[test]
    fn a_written_code_reaches_the_output_only_when_the_dac_is_updated() {
        let mut chip = Chip::new();
        let code: u32 = 0b10_1100_1110_0011_0101;
        let [_, high, middle, low] = (code << 6).to_be_bytes();

        chip.transfer([WRITE_CODE << 4 | DAC_B, high, middle, low]);
        let input = chip.transfer([READ_INPUT_CODE << 4 | DAC_B, 0, 0, 0]);
        let before = chip.get_output(1).code;
        chip.transfer([UPDATE << 4 | DAC_B, 0, 0, 0]);
        let answer = chip.transfer([READ_DAC_CODE << 4 | DAC_B, 0, 0, 0]);

        assert_eq!(before, POWER_UP_CODE);
        assert_eq!(input, [0, high, middle, low]);
        assert_eq!(answer, [0, high, middle, low]);
        assert_eq!(chip.get_output(1).code, code);
        assert_eq!(chip.get_output(0).code, POWER_UP_CODE);
    }

    #[test]
    fn an_update_takes_the_span_and_the_code_together() {
        let mut chip = Chip::new();

        chip.transfer([WRITE_SPAN << 4, 0, 4, 0]);
        chip.transfer([WRITE_CODE << 4, 0, 0, 0]);
        let before = chip.get_output(0);
        chip.transfer([UPDATE << 4, 0, 0, 0]);

        assert_eq!(
            before,
            DacState {
                span: POWER_UP_SPAN,
                code: POWER_UP_CODE
            }
        );
        assert_eq!(chip.get_output(0), DacState { span: 4, code: 0 });
        assert_eq!(chip.transfer([READ_DAC_SPAN << 4, 0, 0, 0]), [0, 0, 4, 0]);
    }

    #[test]
    fn a_write_with_update_changes_the_output_at_once() {
        let mut chip = Chip::new();

        chip.transfer([WRITE_CODE_UPDATE << 4 | DAC_B, 0xff, 0xff, 0xc0]);
        chip.transfer([WRITE_SPAN_UPDATE << 4 | ALL_DACS, 0, 3, 0]);

        assert_eq!(
            chip.get_output(1),
            DacState {
                span: 3,
                code: MAX_CODE
            }
        );
        assert_eq!(chip.get_output(0).span, 3);
    }
}
