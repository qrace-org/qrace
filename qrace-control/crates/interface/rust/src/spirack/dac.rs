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

//! The LTC2758, the DAC chip of the S4g and the D5a: two 18-bit DACs spoken to in 32-bit words.
//!
//! A value that is written goes to an input register. It reaches the output, the DAC
//! register, when the DAC is updated.

use crate::error::{Error, ErrorKind, Result};

use crate::spirack::controller::{Chip, Controller};

/// How many codes a DAC has: 18 bits.
pub(crate) const CODE_COUNT: u32 = 1 << 18;
const MODE: u8 = 0;
const WRITE_SPEED: u8 = 6;
const READ_SPEED: u8 = 8;

const WRITE_SPAN: u8 = 0b0010;
const WRITE_CODE: u8 = 0b0011;
const UPDATE: u8 = 0b0100;
const WRITE_CODE_AND_UPDATE: u8 = 0b0111;
const READ_DAC_SPAN: u8 = 0b1100;
const READ_DAC_CODE: u8 = 0b1101;

/// Where a DAC is: the module, the chip select in it, and which of the chip's two DACs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DacLocation {
    pub(crate) module: u8,
    pub(crate) chip: u8,
    /// 0 or 1.
    pub(crate) index: u8,
}

impl DacLocation {
    fn get_chip(self, speed: u8) -> Chip {
        Chip {
            module: self.module,
            chip: self.chip,
            mode: MODE,
            speed,
        }
    }

    fn get_word(self, command: u8, data: [u8; 3]) -> [u8; 4] {
        [command << 4 | self.index << 1, data[0], data[1], data[2]]
    }
}

/// The span and the code a DAC outputs.
pub(crate) fn read_output(controller: &mut Controller, dac: DacLocation) -> Result<(u8, u32)> {
    let chip = dac.get_chip(READ_SPEED);
    let code = controller.read_data(chip, &dac.get_word(READ_DAC_CODE, [0; 3]))?;
    let span = controller.read_data(chip, &dac.get_word(READ_DAC_SPAN, [0; 3]))?;
    let code = u32::from_be_bytes([0, code[1], code[2], code[3]]) >> 6;
    Ok((span[2], code))
}

/// Changes the code a DAC outputs, within its span.
pub(crate) fn write_code(controller: &mut Controller, dac: DacLocation, code: u32) -> Result<()> {
    let word = dac.get_word(WRITE_CODE_AND_UPDATE, get_code_bytes(code)?);
    controller.write_data(dac.get_chip(WRITE_SPEED), &word)
}

/// Changes the span and the code a DAC outputs, both at the same moment.
pub(crate) fn write_span_and_code(
    controller: &mut Controller,
    dac: DacLocation,
    span: u8,
    code: u32,
) -> Result<()> {
    let chip = dac.get_chip(WRITE_SPEED);
    let code = get_code_bytes(code)?;
    controller.write_data(chip, &dac.get_word(WRITE_SPAN, [0, span, 0]))?;
    controller.write_data(chip, &dac.get_word(WRITE_CODE, code))?;
    controller.write_data(chip, &dac.get_word(UPDATE, [0; 3]))
}

/// The 18 bits, left-aligned in three bytes.
fn get_code_bytes(code: u32) -> Result<[u8; 3]> {
    if code >= CODE_COUNT {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!("a DAC code is below {CODE_COUNT}, not {code}"),
        ));
    }
    let [_, high, middle, low] = (code << 6).to_be_bytes();
    Ok([high, middle, low])
}
