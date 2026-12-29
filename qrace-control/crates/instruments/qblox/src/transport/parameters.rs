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

//! The settings of a cluster, its modules and their sequencers.

use qrace_control_error::{Error, ErrorKind, Result};
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::cluster::{Cluster, Oscillator, get_no_acquisitions_error, get_sequencer_prefix};
use super::identity::{has_acquisitions, is_timetag};

/// A QTM has this many channels.
const TIMETAG_CHANNEL_COUNT: u32 = 8;
/// Where the configuration of a sequencer has the frequency of its oscillator, in hertz.
pub(crate) const NCO_FREQUENCY: &str = "/awg/0/nco/freq_hz";

/// Which outputs or inputs each of a sequencer's two paths is connected to.
///
/// `map[0]` lists those of path 0 (I), `map[1]` those of path 1 (Q). Outputs and inputs are
/// numbered as the module's converters are: on an RF module, output 0 is converters 0 and 1.
pub type ChannelMap = [Vec<u32>; 2];

/// A setting of a module that is one number. The index says which output, input or oscillator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModuleParameter {
    /// Decibels, a whole even number. RF modules only.
    OutputAttenuation(u32),
    /// Decibels, a whole even number. RF readout modules only.
    InputAttenuation(u32),
    /// Decibels, a whole number. Baseband readout modules only.
    InputGain(u32),
    /// Volts, on a baseband module's output.
    DacOffset(u32),
    /// Millivolts, on one path of an RF module's output: index 0 and 1 are output 0.
    OutputAmplifierOffset(u32),
    /// Volts, on a readout module's input.
    InputOffset(u32),
    /// Hertz, a whole number. RF modules only. A control module has oscillator 0 for output 0
    /// and 1 for output 1; a readout module has only oscillator 1, for its output and input.
    LoFrequency(u32),
    /// 1 if the local oscillator is on, else 0. RF modules only.
    LoEnabled(u32),
}

/// Makes a parameter of the output, input or oscillator with an index.
type MakeParameter = fn(u32) -> ModuleParameter;

/// The names of the parameters, as [`ModuleParameter::from_name`] takes them.
const PARAMETER_NAMES: &[(&str, MakeParameter)] = &[
    ("output_attenuation", ModuleParameter::OutputAttenuation),
    ("input_attenuation", ModuleParameter::InputAttenuation),
    ("input_gain", ModuleParameter::InputGain),
    ("dac_offset", ModuleParameter::DacOffset),
    (
        "output_amplifier_offset",
        ModuleParameter::OutputAmplifierOffset,
    ),
    ("input_offset", ModuleParameter::InputOffset),
    ("lo_frequency", ModuleParameter::LoFrequency),
    ("lo_enabled", ModuleParameter::LoEnabled),
];

impl ModuleParameter {
    /// The parameter with this name, such as `output_attenuation` for
    /// [`ModuleParameter::OutputAttenuation`], on the output, input or oscillator `index`.
    pub fn from_name(name: &str, index: u32) -> Result<Self> {
        for (known, make) in PARAMETER_NAMES {
            if *known == name {
                return Ok(make(index));
            }
        }
        let names: Vec<&str> = PARAMETER_NAMES.iter().map(|(known, _)| *known).collect();
        Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "a module has no parameter '{name}'; it has {}",
                names.join(", ")
            ),
        ))
    }
}

impl Cluster {
    /// Takes the 10 MHz reference from the cluster's own clock, or from its reference input.
    pub fn set_reference_source(&mut self, is_internal: bool) -> Result<()> {
        self.run(&format!(
            "STATus:QUEStionable:FREQuency:REFerence:SRC {}",
            u8::from(is_internal)
        ))
    }

    pub fn set_module_parameter(
        &mut self,
        slot: u32,
        parameter: ModuleParameter,
        value: f64,
    ) -> Result<()> {
        self.get_module(slot)?;
        let header = get_parameter_header(slot, parameter);
        let value = get_value_text(parameter, value)?;
        self.run(&format!("{header} {value}"))?;
        if let ModuleParameter::LoFrequency(index) = parameter
            && let Ok(frequency) = value.parse()
        {
            self.frequencies
                .insert(Oscillator::Local { slot, index }, frequency);
        }
        Ok(())
    }

    /// Has an RF module calibrate the leakage of a local oscillator through its mixer: 0 or 1
    /// on a control module, for its output of that number, and 1 on a readout module. The
    /// module sets the offsets of that output to what it finds.
    pub fn calibrate_lo(&mut self, slot: u32, index: u32) -> Result<()> {
        self.get_module(slot)?;
        self.run(&format!("SLOT{slot}:MIXer:LO:CALIB {index}"))
    }

    /// Has an RF module calibrate the unwanted sideband of a sequencer. The module sets the
    /// gain ratio and the phase offset of the sequencer's mixer to what it finds.
    pub fn calibrate_sidebands(&mut self, slot: u32, sequencer: u32) -> Result<()> {
        self.get_module(slot)?;
        self.run(&format!("SLOT{slot}:MIXer:SIDEbands:CALIB {sequencer}"))
    }

    pub fn get_module_parameter(&mut self, slot: u32, parameter: ModuleParameter) -> Result<f64> {
        self.get_module(slot)?;
        let header = get_parameter_header(slot, parameter);
        let answer = self.connection.query_line(&format!("{header}?"))?;
        self.check_error_queue()?;
        answer.trim().parse().map_err(|_| {
            Error::new(
                ErrorKind::Protocol,
                format!("the cluster answered {header}? with '{answer}', which is not a number"),
            )
        })
    }

    /// The whole configuration of a sequencer, as the cluster keeps it.
    pub fn get_sequencer_config(&mut self, slot: u32, sequencer: u32) -> Result<Value> {
        self.get_module(slot)?;
        self.query_json(&format!(
            "{}:CONFiguration?",
            get_sequencer_prefix(slot, sequencer)
        ))
    }

    /// Sets some values of a sequencer's configuration and leaves the rest as it is.
    ///
    /// Each change is a JSON pointer into the configuration, such as `/awg/0/nco/freq_hz`, and
    /// the value to put there. Fails with `InvalidInput` if the configuration has no such value.
    pub fn update_sequencer_config(
        &mut self,
        slot: u32,
        sequencer: u32,
        changes: &[(&str, Value)],
    ) -> Result<()> {
        if changes.is_empty() {
            return Ok(());
        }
        let mut config = self.get_sequencer_config(slot, sequencer)?;
        let owner = format!("a sequencer of the module in slot {slot}");
        set_pointers(&mut config, changes, &owner)?;
        self.write_json(
            &format!("{}:CONFiguration", get_sequencer_prefix(slot, sequencer)),
            &config,
        )?;
        self.note_nco_frequency(slot, sequencer, changes);
        Ok(())
    }

    pub fn get_channel_map(&mut self, slot: u32, sequencer: u32) -> Result<ChannelMap> {
        self.get_module(slot)?;
        self.query_json(&format!(
            "{}:CHANnelmap?",
            get_sequencer_prefix(slot, sequencer)
        ))
    }

    /// Connects a sequencer's paths to the module's outputs; an empty map disconnects it.
    pub fn set_channel_map(&mut self, slot: u32, sequencer: u32, map: &ChannelMap) -> Result<()> {
        self.get_module(slot)?;
        self.write_json(
            &format!("{}:CHANnelmap", get_sequencer_prefix(slot, sequencer)),
            map,
        )
    }

    pub fn get_acquisition_channel_map(&mut self, slot: u32, sequencer: u32) -> Result<ChannelMap> {
        self.check_acquires(slot)?;
        self.query_json(&format!(
            "{}:ACQ:CHANnelmap?",
            get_sequencer_prefix(slot, sequencer)
        ))
    }

    /// Connects a sequencer's acquisition paths to the module's inputs. Readout modules only.
    pub fn set_acquisition_channel_map(
        &mut self,
        slot: u32,
        sequencer: u32,
        map: &ChannelMap,
    ) -> Result<()> {
        self.check_acquires(slot)?;
        self.write_json(
            &format!("{}:ACQ:CHANnelmap", get_sequencer_prefix(slot, sequencer)),
            map,
        )
    }

    /// The configuration of a readout module's scope, which records raw input.
    ///
    /// Fails with `InvalidInput` on a module that does not acquire.
    pub fn get_scope_config(&mut self, slot: u32) -> Result<Value> {
        self.check_acquires(slot)?;
        self.query_json(&format!("SLOT{slot}:ACQ:SCOpe:CONFiguration?"))
    }

    /// Sets some values of a scope's configuration, as [`Cluster::update_sequencer_config`] does.
    pub fn update_scope_config(&mut self, slot: u32, changes: &[(&str, Value)]) -> Result<()> {
        if changes.is_empty() {
            return Ok(());
        }
        let mut config = self.get_scope_config(slot)?;
        let owner = format!("the scope of the module in slot {slot}");
        set_pointers(&mut config, changes, &owner)?;
        self.write_json(&format!("SLOT{slot}:ACQ:SCOpe:CONFiguration"), &config)
    }

    /// The whole configuration of a channel of a QTM, as the cluster keeps it.
    pub fn get_io_channel_config(&mut self, slot: u32, channel: u32) -> Result<Value> {
        self.check_is_io_channel(slot, channel)?;
        self.query_json(&format!("SLOT{slot}:IO:CHANnel{channel}:CONFig?"))
    }

    /// Sets some values of the configuration of a channel of a QTM and leaves the rest as it
    /// is. Each change is the name of a value, such as `scope_mode`, and what to set it to.
    /// Fails with `InvalidInput` if the configuration has no such value.
    pub fn update_io_channel_config(
        &mut self,
        slot: u32,
        channel: u32,
        changes: &[(&str, Value)],
    ) -> Result<()> {
        self.check_is_io_channel(slot, channel)?;
        if changes.is_empty() {
            return Ok(());
        }
        let mut config = self.get_io_channel_config(slot, channel)?;
        for (name, value) in changes {
            let target = config.get_mut(*name).ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidInput,
                    format!("a channel of the module in slot {slot} has no setting '{name}'"),
                )
            })?;
            *target = value.clone();
        }
        self.write_json(&format!("SLOT{slot}:IO:CHANnel{channel}:CONFig"), &config)
    }

    /// What the scope of a channel of a QTM recorded since it was last read: its level each
    /// nanosecond, or `[kind, time]` for each event, as the channel's `scope_mode` says.
    pub fn get_io_channel_scope_data(&mut self, slot: u32, channel: u32) -> Result<Value> {
        self.check_is_io_channel(slot, channel)?;
        self.query_json(&format!("SLOT{slot}:IO:CHANnel{channel}:SCOpe:DATA?"))
    }

    /// Remembers the frequency of a sequencer's oscillator, if the changes set it.
    fn note_nco_frequency(&mut self, slot: u32, sequencer: u32, changes: &[(&str, Value)]) {
        let change = changes
            .iter()
            .find(|(pointer, _)| *pointer == NCO_FREQUENCY);
        if let Some((_, value)) = change
            && let Some(frequency) = value.as_f64()
        {
            let oscillator = Oscillator::Sequencer {
                slot,
                index: sequencer,
            };
            self.frequencies.insert(oscillator, frequency);
        }
    }

    /// Checks that a module is a QTM and has the channel.
    fn check_is_io_channel(&self, slot: u32, channel: u32) -> Result<()> {
        let module = self.get_module(slot)?;
        if !is_timetag(module) {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "the module in slot {slot} is a '{}'; channels that are set up one by one \
                     are those of a QTM",
                    module.model
                ),
            ));
        }
        if channel >= TIMETAG_CHANNEL_COUNT {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "a QTM has channels 0 to {}; the module in slot {slot} has no channel \
                     {channel}",
                    TIMETAG_CHANNEL_COUNT - 1
                ),
            ));
        }
        Ok(())
    }

    pub(super) fn check_acquires(&self, slot: u32) -> Result<()> {
        let module = self.get_module(slot)?;
        if has_acquisitions(module) {
            Ok(())
        } else {
            Err(get_no_acquisitions_error(module))
        }
    }

    /// Asks for a block of JSON, and reads it as whichever type the caller expects.
    fn query_json<T: DeserializeOwned>(&mut self, query: &str) -> Result<T> {
        let block = self.connection.query_block(query)?;
        self.check_error_queue()?;
        serde_json::from_slice(&block).map_err(|error| {
            Error::new(
                ErrorKind::Protocol,
                format!("the cluster's answer to {query} cannot be read: {error}"),
            )
        })
    }

    fn write_json<T: serde::Serialize>(&mut self, command: &str, value: &T) -> Result<()> {
        let json = serde_json::to_vec(value).map_err(|error| {
            Error::new(
                ErrorKind::InvalidInput,
                format!("the value for {command} cannot be written as JSON: {error}"),
            )
        })?;
        self.connection.write_block(command, &json)?;
        self.check_error_queue()
    }
}

/// Puts each value where its JSON pointer says, which must be there. `owner` names what has
/// the configuration.
fn set_pointers(config: &mut Value, changes: &[(&str, Value)], owner: &str) -> Result<()> {
    for (pointer, value) in changes {
        let Some(target) = config.pointer_mut(pointer) else {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!("{owner} has no setting '{pointer}'"),
            ));
        };
        *target = value.clone();
    }
    Ok(())
}

fn get_parameter_header(slot: u32, parameter: ModuleParameter) -> String {
    let name = match parameter {
        ModuleParameter::OutputAttenuation(index) => format!("AFE:ATT:OUT{index}"),
        ModuleParameter::InputAttenuation(index) => format!("AFE:ATT:IN{index}"),
        ModuleParameter::InputGain(index) => format!("AFE:GAIN:INAMP{index}"),
        ModuleParameter::DacOffset(index) => format!("AFE:OFFSet:DAC{index}"),
        ModuleParameter::OutputAmplifierOffset(index) => format!("AFE:OFFSet:OUTAMP{index}"),
        ModuleParameter::InputOffset(index) => format!("AFE:OFFSet:IN{index}"),
        ModuleParameter::LoFrequency(index) => {
            format!("STATus:QUEStionable:FREQuency:LO{index}")
        }
        ModuleParameter::LoEnabled(index) => format!("LO{index}:ENAble"),
    };
    format!("SLOT{slot}:{name}")
}

/// The value of a parameter as it is sent, having checked that it takes it.
fn get_value_text(parameter: ModuleParameter, value: f64) -> Result<String> {
    if is_whole_number(parameter) {
        Ok(get_whole_number(parameter, value)?.to_string())
    } else if value.is_finite() {
        Ok(value.to_string())
    } else {
        Err(get_value_error(parameter, value))
    }
}

fn is_whole_number(parameter: ModuleParameter) -> bool {
    matches!(
        parameter,
        ModuleParameter::OutputAttenuation(_)
            | ModuleParameter::InputAttenuation(_)
            | ModuleParameter::InputGain(_)
            | ModuleParameter::LoFrequency(_)
            | ModuleParameter::LoEnabled(_)
    )
}

fn get_whole_number(parameter: ModuleParameter, value: f64) -> Result<i64> {
    const LIMIT: f64 = 1e15;
    if value.fract() == 0.0 && value.abs() < LIMIT {
        #[allow(clippy::cast_possible_truncation)] // Whole and within range: checked above.
        Ok(value as i64)
    } else {
        Err(get_value_error(parameter, value))
    }
}

fn get_value_error(parameter: ModuleParameter, value: f64) -> Error {
    let expected = if is_whole_number(parameter) {
        "a whole number"
    } else {
        "a number"
    };
    Error::new(
        ErrorKind::InvalidInput,
        format!("{parameter:?} takes {expected}; {value} is not one"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_parameter_is_addressed_by_slot_and_index() {
        assert_eq!(
            get_parameter_header(8, ModuleParameter::LoFrequency(1)),
            "SLOT8:STATus:QUEStionable:FREQuency:LO1"
        );
        assert_eq!(
            get_parameter_header(2, ModuleParameter::OutputAmplifierOffset(3)),
            "SLOT2:AFE:OFFSet:OUTAMP3"
        );
    }

    #[test]
    fn a_fraction_is_no_whole_number() {
        let parameter = ModuleParameter::OutputAttenuation(0);

        assert_eq!(get_whole_number(parameter, 12.0).unwrap(), 12);
        assert_eq!(
            get_whole_number(parameter, 12.5).unwrap_err().kind,
            ErrorKind::InvalidInput
        );
        assert_eq!(
            get_whole_number(parameter, f64::NAN).unwrap_err().kind,
            ErrorKind::InvalidInput
        );
    }
}
