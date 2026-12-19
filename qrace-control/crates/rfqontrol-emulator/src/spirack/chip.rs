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

use super::{DacState, POWER_UP_CODE, POWER_UP_SPAN};

pub(crate) const WORD_LENGTH: usize = 4;
const DAC_COUNT: usize = 2;
const ALL_DACS: u8 = 0b1110;
const MAX_CODE: u32 = (1 << 18) - 1;
const SPAN_MASK: u8 = 0b111;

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

#[derive(Debug, Clone, Copy)]
struct Dac {
    /// What was written last.
    input: DacState,
    /// What is output: the input as it was at the last update.
    output: DacState,
}

#[derive(Debug, Clone)]
pub(crate) struct Chip {
    dacs: [Dac; DAC_COUNT],
}

impl Chip {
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

    pub(crate) fn get_output(&self, index: usize) -> DacState {
        self.dacs[index].output
    }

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
        let span = word[2] & SPAN_MASK;
        let code = (u32::from(word[1]) << 10 | u32::from(word[2]) << 2 | u32::from(word[3]) >> 6)
            & MAX_CODE;
        let selected: Vec<usize> = match address {
            ALL_DACS => (0..DAC_COUNT).collect(),
            0b0000 => vec![0],
            0b0010 => vec![1],
            _ => Vec::new(),
        };

        for &index in &selected {
            match command {
                WRITE_SPAN | WRITE_SPAN_UPDATE | WRITE_SPAN_UPDATE_ALL => {
                    self.dacs[index].input.span = span;
                }
                WRITE_CODE | WRITE_CODE_UPDATE | WRITE_CODE_UPDATE_ALL => {
                    self.dacs[index].input.code = code;
                }
                _ => {}
            }
            if matches!(command, UPDATE | WRITE_SPAN_UPDATE | WRITE_CODE_UPDATE) {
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

        let Some(dac) = selected.first().map(|&index| self.dacs[index]) else {
            return [0; WORD_LENGTH];
        };
        match command {
            READ_INPUT_SPAN => get_span_answer(dac.input.span),
            READ_DAC_SPAN => get_span_answer(dac.output.span),
            READ_INPUT_CODE => get_code_answer(dac.input.code),
            READ_DAC_CODE => get_code_answer(dac.output.code),
            _ => [0; WORD_LENGTH],
        }
    }
}

fn get_span_answer(span: u8) -> [u8; WORD_LENGTH] {
    [0, 0, span, 0]
}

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
