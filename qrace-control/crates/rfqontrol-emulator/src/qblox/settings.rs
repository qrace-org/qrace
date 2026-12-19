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

//! The settings a module keeps: values it is given and gives back when asked.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::message::{Reply, get_block};
use super::module::ModuleType;

const TRIGGER_COUNT: usize = 15;
/// Module settings that take one number and give it back to the same header with a `?`.
const NUMBER_SETTINGS: &[&str] = &[
    "AFE:ATT:IN#",
    "AFE:ATT:OUT#",
    "AFE:GAIN:INAMP#",
    "AFE:OFFSet:DAC#",
    "AFE:OFFSet:IN#",
    "AFE:OFFSet:OUTAMP#",
    "LO#:ENAble",
    "STATus:QUEStionable:FREQuency:LO#",
];

/// The settings of a module that are not a sequencer's.
#[derive(Clone)]
pub(crate) struct ModuleSettings {
    numbers: BTreeMap<String, String>,
    scope_config: Value,
}

/// The settings of one sequencer.
#[derive(Clone)]
pub(crate) struct SequencerSettings {
    config: Value,
    channel_map: Value,
    acquisition_channel_map: Value,
}

/// A channel of a QTM: its configuration, and what its scope gives when it is read.
#[derive(Clone)]
pub(crate) struct IoChannel {
    config: Value,
    pub(crate) scope_data: Value,
}

impl IoChannel {
    pub(crate) fn new() -> Self {
        Self {
            config: json!({
                "out_mode": "disabled",
                "in_threshold_primary": 0.0,
                "binned_acq_time_source": "first",
                "binned_acq_time_ref": "start",
                "binned_acq_on_invalid_time_delta": "error",
                "binned_acq_count_source": "timetags",
                "binned_acq_on_invalid_count": "error",
                "binned_acq_on_invalid_threshold": "error",
                "binned_acq_threshold_source": "thresh0",
                "in_trigger_en": false,
                "in_trigger_mode": "sampled-high",
                "in_trigger_address": 1,
                "scope_trigger_mode": "sequencer",
                "scope_trigger_level": "any",
                "scope_mode": "scope",
                "thresholded_acq_trigger_en": false,
                "thresholded_acq_trigger_address_low": 0,
                "thresholded_acq_trigger_address_mid": 0,
                "thresholded_acq_trigger_address_high": 0,
                "thresholded_acq_trigger_address_invalid": 0,
                "thresholded_acq_lut_en": false,
            }),
            scope_data: json!([]),
        }
    }

    pub(crate) fn handle(
        &mut self,
        command: &str,
        block: Option<&[u8]>,
        errors: &mut Vec<String>,
    ) -> Option<Reply> {
        match command {
            "CONFig?" => Some(get_json_reply(&self.config)),
            "CONFig" => {
                set_json(&mut self.config, block, errors);
                Some(Reply::None)
            }
            // The scope gives what it recorded once.
            "SCOpe:DATA?" => Some(get_json_reply(&self.scope_data.take())).inspect(|_| {
                self.scope_data = json!([]);
            }),
            _ => None,
        }
    }
}

impl ModuleSettings {
    pub(crate) fn new() -> Self {
        Self {
            numbers: BTreeMap::new(),
            scope_config: json!({
                "sel_acq": false,
                "avg_en_path": [false, false],
                "sel_path": [0, 0],
                "trig": {"mode_path": [false, false], "lvl_path": [0.0, 0.0]},
            }),
        }
    }

    /// Acts on a command if it is a module setting; `None` if it is something else.
    pub(crate) fn handle(
        &mut self,
        header: &str,
        numbers: &[u32],
        arguments: &[String],
        block: Option<&[u8]>,
        errors: &mut Vec<String>,
    ) -> Option<Reply> {
        match header {
            "ACQ:SCOpe:CONFiguration?" => return Some(get_json_reply(&self.scope_config)),
            "ACQ:SCOpe:CONFiguration" => {
                set_json(&mut self.scope_config, block, errors);
                return Some(Reply::None);
            }
            _ => {}
        }
        let name = header.strip_suffix('?').unwrap_or(header);
        if !NUMBER_SETTINGS.contains(&name) {
            return None;
        }
        let key = format!("{name} {}", numbers.first().copied().unwrap_or_default());
        if header.ends_with('?') {
            let value = self.numbers.get(&key).cloned();
            return Some(Reply::Line(value.unwrap_or_else(|| "0".to_owned())));
        }
        match arguments.first() {
            Some(value) if value.parse::<f64>().is_ok() => {
                self.numbers.insert(key, value.clone());
            }
            _ => errors.push(format!("{name} takes a number.")),
        }
        Some(Reply::None)
    }
}

impl SequencerSettings {
    pub(crate) fn new(module_type: ModuleType) -> Self {
        let channel_map = match module_type {
            ModuleType::Qcm | ModuleType::QcmRf => json!([[0, 2], [1, 3]]),
            ModuleType::Qrm | ModuleType::QrmRf => json!([[0], [1]]),
            ModuleType::Qtm => json!([[], []]),
        };
        Self {
            config: get_default_config(),
            channel_map,
            acquisition_channel_map: json!([[0], [1]]),
        }
    }

    /// Acts on a command if it is a sequencer setting; `None` if it is something else.
    pub(crate) fn handle(
        &mut self,
        command: &str,
        block: Option<&[u8]>,
        errors: &mut Vec<String>,
    ) -> Option<Reply> {
        let (setting, is_query) = match command.strip_suffix('?') {
            Some(name) => (name, true),
            None => (command, false),
        };
        let value = match setting {
            "CONFiguration" => &mut self.config,
            "CHANnelmap" => &mut self.channel_map,
            "ACQ:CHANnelmap" => &mut self.acquisition_channel_map,
            _ => return None,
        };
        if is_query {
            return Some(get_json_reply(value));
        }
        set_json(value, block, errors);
        Some(Reply::None)
    }
}

fn get_json_reply(value: &Value) -> Reply {
    Reply::Blocks(get_block(value.to_string().as_bytes()))
}

fn set_json(value: &mut Value, block: Option<&[u8]>, errors: &mut Vec<String>) {
    match serde_json::from_slice(block.unwrap_or_default()) {
        Ok(new_value) => *value = new_value,
        Err(error) => errors.push(format!("The configuration is not JSON: {error}.")),
    }
}

/// What a sequencer answers to `CONFiguration?` before anything is set.
fn get_default_config() -> Value {
    let trigger = json!({"count_threshold": 1, "threshold_invert": false});
    json!({
        "acq": [{
            "demod": {"en": false},
            "th_acq": {
                "discr_threshold": 0.0,
                "non_weighed_integration_len": 1024,
                "rotation_matrix_a11": 1.0,
                "rotation_matrix_a12": 0.0,
            },
            "th_acq_mrk_map": {"addr": 0, "en": false, "inv": false},
            "th_acq_trg_map": {"addr": 0, "en": false, "inv": false},
            "ttl": {"auto_bin_incr_en": false, "in": 0, "threshold": 0.0},
        }],
        "awg": [{
            "cont_mode": {"en_path": [false, false], "wave_idx_path": [0, 0]},
            "real_mode_en": false,
            "mixer": {"en": false, "corr_gain_ratio": 1.0, "corr_phase_offset_degree": 0.0},
            "marker_ovr": {"en": false, "val": 0},
            "gain_path": [1.0, 1.0],
            "nco": {"freq_hz": 0.0, "po": 0.0, "delay_comp": 0, "delay_comp_en": false},
            "offs_path": [0.0, 0.0],
            "upsample_rate_path": [0, 0],
        }],
        "seq_proc": {"sync_en": false, "trg": vec![trigger; TRIGGER_COUNT]},
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_setting_is_kept_per_index() {
        let mut settings = ModuleSettings::new();
        let mut errors = Vec::new();

        settings.handle("AFE:ATT:OUT#", &[1], &["12".to_owned()], None, &mut errors);

        let get = |settings: &mut ModuleSettings, index| match settings.handle(
            "AFE:ATT:OUT#?",
            &[index],
            &[],
            None,
            &mut Vec::new(),
        ) {
            Some(Reply::Line(line)) => line,
            _ => panic!("a query is answered with a line"),
        };
        assert_eq!(get(&mut settings, 1), "12");
        assert_eq!(get(&mut settings, 0), "0");
        assert!(errors.is_empty());
    }

    #[test]
    fn a_configuration_that_is_not_json_is_an_error() {
        let mut settings = SequencerSettings::new(ModuleType::Qcm);
        let mut errors = Vec::new();

        settings.handle("CONFiguration", Some(b"{"), &mut errors);

        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn a_command_that_is_no_setting_is_left_alone() {
        let mut settings = SequencerSettings::new(ModuleType::Qrm);

        assert!(settings.handle("ARM", None, &mut Vec::new()).is_none());
    }
}
