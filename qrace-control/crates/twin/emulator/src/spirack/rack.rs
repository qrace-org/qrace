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

//! The controller of an SPI rack and what is behind it, as a machine that takes bytes.

use std::collections::BTreeMap;

use super::chip::{Chip, WORD_LENGTH};
use super::{DacState, ModuleType, RackConfig};

const CONTROLLER: u8 = 0;
const ADC_CHIP: u8 = 0;
const THERMOMETER_CHIP: u8 = 1;
const ADC_LENGTH: usize = 3;
const THERMOMETER_LENGTH: usize = 2;
const SELECT_LENGTH: usize = 4;
const MAX_ADDRESS: u8 = 15;

const ADC_STEPS: f64 = 4096.0;
const ADC_REFERENCE: f64 = 3.3;
const POSITIVE_BATTERY_SCALE: f64 = 2.171;
const NEGATIVE_BATTERY_SCALE: f64 = -2.148;
const THERMOMETER_STEPS_PER_DEGREE: f64 = 32.0;
const THERMOMETER_MASK: i32 = 0x3fff;

/// The DAC chips of an S4g, by DAC: its four current sources are on two of the chip selects.
const S4G_DAC_MAPPING: [u8; 4] = [7, 6, 3, 2];
const D5A_DAC_COUNT: u8 = 16;

/// A module of the rack: its chips, by chip select.
#[derive(Debug, Clone)]
struct Module {
    module_type: ModuleType,
    chips: BTreeMap<u8, Chip>,
}

/// An SPI rack: [`Rack::receive`] takes what the controller is sent and returns its answer.
///
/// The rack starts locked, as a controller does: until it is unlocked, a write does nothing
/// and a read answers zeros.
#[derive(Debug, Clone)]
pub struct Rack {
    modules: BTreeMap<u8, Module>,
    firmware_version: String,
    temperature: f64,
    battery_voltages: [f64; 2],
    is_locked: bool,
    /// The module and the chip that data goes to.
    active: Option<(u8, u8)>,
    /// Bytes of a command that has not arrived whole.
    pending: Vec<u8>,
}

impl Rack {
    /// Fails if a module is at an address other than 1 to 15.
    pub fn new(config: &RackConfig) -> Result<Self, String> {
        let mut modules = BTreeMap::new();
        for (&address, &module_type) in &config.modules {
            if address == CONTROLLER || address > MAX_ADDRESS {
                return Err(format!(
                    "a module is at address 1 to {MAX_ADDRESS}, not {address}"
                ));
            }
            let chips = (0..get_dac_count(module_type))
                .map(|dac| (get_location(module_type, dac).0, Chip::new()))
                .collect();
            modules.insert(address, Module { module_type, chips });
        }
        Ok(Self {
            modules,
            firmware_version: config.firmware_version.clone(),
            temperature: config.temperature,
            battery_voltages: config.battery_voltages,
            is_locked: true,
            active: None,
            pending: Vec::new(),
        })
    }

    /// Whether writes are ignored and reads answer zeros.
    pub fn is_locked(&self) -> bool {
        self.is_locked
    }

    /// What a DAC outputs; `None` if there is no such DAC.
    pub fn get_dac(&self, module: u8, dac: u8) -> Option<DacState> {
        // `?` gives `None` at once if there is no module there.
        let found = self.modules.get(&module)?;
        if dac >= get_dac_count(found.module_type) {
            return None;
        }
        let (chip, index) = get_location(found.module_type, dac);
        Some(found.chips.get(&chip)?.get_output(index))
    }

    /// Sets what a DAC outputs, as if it had been left so. Returns whether there is such a DAC.
    pub fn set_dac(&mut self, module: u8, dac: u8, state: DacState) -> bool {
        let Some(found) = self.modules.get_mut(&module) else {
            return false;
        };
        if dac >= get_dac_count(found.module_type) {
            return false;
        }
        let (chip, index) = get_location(found.module_type, dac);
        let Some(chip) = found.chips.get_mut(&chip) else {
            return false;
        };
        chip.set_output(index, state);
        true
    }

    /// Takes bytes as they arrive, in pieces of any size, and returns the answer to the
    /// commands that are now whole.
    pub fn receive(&mut self, bytes: &[u8]) -> Vec<u8> {
        self.pending.extend_from_slice(bytes);
        let mut answer = Vec::new();
        while let Some(&command) = self.pending.first() {
            let length = self.get_command_length(command);
            if self.pending.len() < length {
                break;
            }
            // `drain` takes the whole command out of `pending`; `skip` passes over its letter.
            let data: Vec<u8> = self.pending.drain(..length).skip(1).collect();
            self.run_command(command, &data, &mut answer);
        }
        answer
    }

    /// How many bytes a command has, its letter included.
    fn get_command_length(&self, command: u8) -> usize {
        match command {
            b'c' => SELECT_LENGTH,
            b'w' | b'r' => 1 + self.get_transfer_length(),
            _ => 1,
        }
    }

    /// A controller is told how long a transfer is by the USB packet it comes in. A serial
    /// port has no packets, so the length is that of the chip's word.
    fn get_transfer_length(&self) -> usize {
        match self.active {
            Some((CONTROLLER, ADC_CHIP)) => ADC_LENGTH,
            Some((CONTROLLER, THERMOMETER_CHIP)) => THERMOMETER_LENGTH,
            Some((CONTROLLER, _)) => 1,
            _ => WORD_LENGTH,
        }
    }

    /// Acts on one whole command, and adds what it answers.
    fn run_command(&mut self, command: u8, data: &[u8], answer: &mut Vec<u8>) {
        match command {
            b'c' => self.active = Some((data[0] & 0x0f, data[0] >> 4)),
            b'u' => self.is_locked = false,
            b'l' => self.is_locked = true,
            b'v' => {
                answer.extend_from_slice(self.firmware_version.as_bytes());
                answer.push(b'\n');
            }
            b'w' => {
                if !self.is_locked {
                    self.transfer(data);
                }
            }
            b'r' => {
                if self.is_locked {
                    answer.resize(answer.len() + data.len(), 0);
                } else {
                    answer.extend(self.transfer(data));
                }
            }
            // Anything else, a trigger among them, is taken and does nothing.
            _ => {}
        }
    }

    /// Passes data to the active chip, and gives what it shifts out.
    fn transfer(&mut self, data: &[u8]) -> Vec<u8> {
        match self.active {
            Some((CONTROLLER, ADC_CHIP)) => self.get_adc_answer(data),
            Some((CONTROLLER, THERMOMETER_CHIP)) => self.get_thermometer_answer(),
            Some((module, chip)) => self.transfer_to_module(module, chip, data),
            None => vec![0; data.len()],
        }
    }

    /// Passes a word to a DAC chip of a module.
    fn transfer_to_module(&mut self, module: u8, chip: u8, data: &[u8]) -> Vec<u8> {
        // `try_from` gives the data as a word if it is as long as one.
        if let Some(module) = self.modules.get_mut(&module)
            && let Some(chip) = module.chips.get_mut(&chip)
            && let Ok(word) = <[u8; WORD_LENGTH]>::try_from(data)
        {
            return chip.transfer(word).to_vec();
        }
        // Nothing is there to answer.
        vec![0; data.len()]
    }

    /// The MCP320x: the second byte names the channel, and 12 bits come back.
    fn get_adc_answer(&self, data: &[u8]) -> Vec<u8> {
        let is_positive = data[1] >> 6 & 1 == 1;
        let (voltage, scale) = if is_positive {
            (self.battery_voltages[0], POSITIVE_BATTERY_SCALE)
        } else {
            (self.battery_voltages[1], NEGATIVE_BATTERY_SCALE)
        };
        let steps = (voltage / (scale * ADC_REFERENCE) * ADC_STEPS).round();
        // A voltage beyond what the converter measures reads as its end.
        let steps = steps.clamp(0.0, ADC_STEPS - 1.0) as u16;
        let [high, low] = steps.to_be_bytes();
        vec![0, high, low]
    }

    /// The ADT7301: 14 bits, two's complement, 32 steps to a degree.
    fn get_thermometer_answer(&self) -> Vec<u8> {
        let steps = (self.temperature * THERMOMETER_STEPS_PER_DEGREE).round() as i32;
        let [.., high, low] = (steps & THERMOMETER_MASK).to_be_bytes();
        vec![high, low]
    }
}

/// How many DACs a module of a type has.
fn get_dac_count(module_type: ModuleType) -> u8 {
    match module_type {
        ModuleType::S4g => S4G_DAC_MAPPING.len() as u8,
        ModuleType::D5a => D5A_DAC_COUNT,
    }
}

/// The chip select a DAC is behind, and which of the chip's two DACs it is.
fn get_location(module_type: ModuleType, dac: u8) -> (u8, usize) {
    let position = match module_type {
        ModuleType::S4g => S4G_DAC_MAPPING[usize::from(dac)],
        ModuleType::D5a => dac,
    };
    (position / 2, usize::from(position % 2))
}
