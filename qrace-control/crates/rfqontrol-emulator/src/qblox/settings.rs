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
use super::run::network::Counting;
use super::run::setup::{ScopeSetup, SequencerSetup};
use super::run::timeline::PHASE_UNITS_PER_TURN;

const TRIGGER_COUNT: usize = 15;
const QUARTER_HERTZ_PER_HERTZ: f64 = 4.0;
const DEGREES_PER_TURN: f64 = 360.0;
pub(crate) const OUTPUT_ATTENUATION: &str = "AFE:ATT:OUT#";
pub(crate) const INPUT_ATTENUATION: &str = "AFE:ATT:IN#";
pub(crate) const INPUT_GAIN: &str = "AFE:GAIN:INAMP#";
/// The most an output of an RF module can be attenuated, in dB, which the driver of
/// `qblox-instruments` asks as it connects.
const MAX_OUTPUT_ATTENUATION: &str = "60";
const MAX_OUTPUT_ATTENUATION_QUERY: &str = "AFE:ATT:OUT#:MAX?";
pub(crate) const LO_FREQUENCY: &str = "STATus:QUEStionable:FREQuency:LO#";
/// Module settings that take one number and give it back to the same header with a `?`.
const NUMBER_SETTINGS: &[&str] = &[
    INPUT_ATTENUATION,
    OUTPUT_ATTENUATION,
    INPUT_GAIN,
    "AFE:OFFSet:DAC#",
    "AFE:OFFSet:IN#",
    "AFE:OFFSet:OUTAMP#",
    "LO#:ENAble",
    "MRK#:INVert:ENAble",
    LO_FREQUENCY,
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
            MAX_OUTPUT_ATTENUATION_QUERY => {
                return Some(Reply::Line(MAX_OUTPUT_ATTENUATION.to_owned()));
            }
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

    /// A number that was set, or 0: `name` is its header, with a `#` where its index stands.
    pub(crate) fn get_number(&self, name: &str, index: u32) -> f64 {
        let value = self.numbers.get(&format!("{name} {index}"));
        value
            .and_then(|value| value.parse().ok())
            .unwrap_or_default()
    }

    pub(crate) fn get_scope_setup(&self) -> ScopeSetup {
        let is_averaged = |path: usize| is_set(&self.scope_config["avg_en_path"][path]);
        ScopeSetup {
            sequencer: self.scope_config["sel_acq"].as_u64().unwrap_or_default() as usize,
            is_averaged: [is_averaged(0), is_averaged(1)],
        }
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

    /// Writes what a run needs of the settings into the setup of the sequencer.
    pub(crate) fn fill_setup(&self, setup: &mut SequencerSetup) {
        let (awg, acquiring) = (&self.config["awg"][0], &self.config["acq"][0]);
        let (nco, integration) = (&awg["nco"], &acquiring["th_acq"]);
        let offset = get_number(&nco["po"]) / DEGREES_PER_TURN * PHASE_UNITS_PER_TURN as f64;
        setup.nco_frequency =
            (get_number(&nco["freq_hz"]) * QUARTER_HERTZ_PER_HERTZ).round() as i64;
        setup.nco_offset = (offset.round() as i64).rem_euclid(PHASE_UNITS_PER_TURN);
        setup.is_modulated = is_set(&awg["mixer"]["en"]);
        setup.is_demodulated = is_set(&acquiring["demod"]["en"]);
        setup.gains = [0, 1].map(|path| get_number(&awg["gain_path"][path]));
        setup.offsets = [0, 1].map(|path| get_number(&awg["offs_path"][path]));
        setup.integration_length = get_number(&integration["non_weighed_integration_len"]) as usize;
        setup.rotation = [
            get_number(&integration["rotation_matrix_a11"]),
            get_number(&integration["rotation_matrix_a12"]),
        ];
        setup.threshold = get_number(&integration["discr_threshold"]);
        // The delay a module adds by itself makes up for its own, which the emulator has none of.
        setup.demodulation_delay = match is_set(&nco["delay_comp_en"]) {
            true => get_number(&nco["delay_comp"]) as i64,
            false => 0,
        };
        setup.marker_override =
            is_set(&awg["marker_ovr"]["en"]).then(|| get_number(&awg["marker_ovr"]["val"]) as u32);
        setup.outputs = [0, 1].map(|path| get_channels(&self.channel_map[path]));
        setup.inputs = [0, 1].map(|path| get_channels(&self.acquisition_channel_map[path]));
        let sending = &acquiring["th_acq_trg_map"];
        setup.trigger_sending = is_set(&sending["en"])
            .then(|| (get_number(&sending["addr"]) as u8, is_set(&sending["inv"])));
        let ttl = &acquiring["ttl"];
        setup.ttl_input = get_number(&ttl["in"]) as u32;
        setup.ttl_threshold = get_number(&ttl["threshold"]);
        setup.is_ttl_stepping = is_set(&ttl["auto_bin_incr_en"]);
        let counting = &self.config["seq_proc"]["trg"];
        setup.trigger_counting = std::array::from_fn(|index| Counting {
            threshold: get_number(&counting[index]["count_threshold"]) as u32,
            is_inverted: is_set(&counting[index]["threshold_invert"]),
        });
    }
}

fn get_number(value: &Value) -> f64 {
    value.as_f64().unwrap_or_default()
}

/// Whether a switch is on: it is written as true, or as a number that is not 0.
fn is_set(value: &Value) -> bool {
    value.as_bool().unwrap_or_else(|| get_number(value) != 0.0)
}

fn get_channels(value: &Value) -> Vec<u32> {
    let channels = value.as_array().map(Vec::as_slice).unwrap_or_default();
    let numbers = channels.iter().filter_map(Value::as_u64);
    numbers.map(|channel| channel as u32).collect()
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
    fn a_setup_is_read_from_the_settings() {
        let mut settings = SequencerSettings::new(ModuleType::QrmRf);
        let config = r#"{
            "awg": [{"nco": {"freq_hz": 50000000.25, "po": 90.0, "delay_comp": 20, "delay_comp_en": true},
                     "mixer": {"en": true}, "gain_path": [0.5, 1.0], "offs_path": [0.0, -0.25],
                     "marker_ovr": {"en": true, "val": 2}}],
            "acq": [{"demod": {"en": true},
                     "th_acq": {"non_weighed_integration_len": 2000, "discr_threshold": 12.5,
                                "rotation_matrix_a11": 0.0, "rotation_matrix_a12": -1.0}}]
        }"#;
        settings.handle("CONFiguration", Some(config.as_bytes()), &mut Vec::new());
        settings.handle("CHANnelmap", Some(b"[[0], [1]]"), &mut Vec::new());
        let mut setup = SequencerSetup::default();

        settings.fill_setup(&mut setup);

        assert_eq!(setup.nco_frequency, 200_000_001);
        assert_eq!(setup.nco_offset, PHASE_UNITS_PER_TURN / 4);
        assert!(setup.is_modulated && setup.is_demodulated);
        assert_eq!((setup.gains, setup.offsets), ([0.5, 1.0], [0.0, -0.25]));
        assert_eq!((setup.integration_length, setup.threshold), (2000, 12.5));
        assert_eq!(
            (setup.rotation, setup.demodulation_delay),
            ([0.0, -1.0], 20)
        );
        assert_eq!(setup.marker_override, Some(2));
        assert_eq!(setup.outputs, [vec![0], vec![1]]);
        assert_eq!(setup.inputs, [vec![0], vec![1]]);
    }

    #[test]
    fn a_command_that_is_no_setting_is_left_alone() {
        let mut settings = SequencerSettings::new(ModuleType::Qrm);

        assert!(settings.handle("ARM", None, &mut Vec::new()).is_none());
    }
}
