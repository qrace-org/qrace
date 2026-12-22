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

use serde_json::{Map, Value, json};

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
const PREDISTORTION_CONFIGURATION: &str = "PREDISTortion:CONFiguration";
/// How long the filters of a channel delay it: nothing is filtered here, so not at all.
const PREDISTORTION_DELAY_QUERY: &str = "PREDISTortion:CONFiguration:IO:CHANnel#:DELAY?";
const HIGH_PASS_RESET: &str = "PREDISTortion:HIgh:PASS:FILTer:RESET";
/// The outputs of a module have filters, and a setting of the net-zero pulse, of their own.
const FILTERED_OUTPUT_COUNT: usize = 4;
const IIR_STAGE_COUNT: usize = 4;
const FILTER_STATE_COUNT: usize = 6;
const FIR_COEFFICIENT_COUNT: usize = 32;
/// Settings of the net-zero pulse, each of one output: named first, then its value.
const NET_ZERO_SETTINGS: &[&str] = &[
    "PREDISTortion:NETZero:PULSE:AMPlitude",
    "PREDISTortion:NETZero:PULSE:SLEWRate",
    "PREDISTortion:NETZero:PULSE:ENable",
];
/// Settings of the cluster that take one number, with what each is until it is set.
const TRIGGER_INPUT_SETTINGS: &[(&str, &str)] = &[
    ("TRG:IN:DLY", "0"),
    ("TRG:IN:MAP:ENAble", "0"),
    ("TRG:IN:MAP:ADDRess", "1"),
];
/// The counts of the triggers the cluster saw, and the address of the last: none is counted.
const TRIGGER_MONITOR_QUERIES: [&str; 2] = ["TNN:TRG:MON:COUNT?", "TNN:TRG:MON:LAST?"];
const TRIGGER_MONITOR_RESET: &str = "TNN:TRG:MON:COUNT:RST";
/// How the clock of the cluster is synchronized: there is nothing to say of it.
const TIMEKEEPING_STATUS_QUERY: &str = "TIMEkeeping:STATus?";
const LED_BRIGHTNESS: &str = "STATus:QUEStionable:LED:BRIGHTness";
const DEFAULT_LED_BRIGHTNESS: &str = "HIGH";
const LED_BRIGHTNESSES: [&str; 4] = [DEFAULT_LED_BRIGHTNESS, "MEDIUM", "LOW", "OFF"];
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

/// The settings of the cluster itself: its external trigger input and its LEDs.
#[derive(Default)]
pub(crate) struct ClusterSettings {
    values: BTreeMap<&'static str, String>,
}

impl ClusterSettings {
    /// Acts on a command if it is a setting of the cluster; `None` if it is something else.
    pub(crate) fn handle(
        &mut self,
        header: &str,
        arguments: &[String],
        errors: &mut Vec<String>,
    ) -> Option<Reply> {
        if TRIGGER_MONITOR_QUERIES.contains(&header) {
            return Some(Reply::Line("0".to_owned()));
        }
        if header == TRIGGER_MONITOR_RESET {
            return Some(Reply::None);
        }
        if header == TIMEKEEPING_STATUS_QUERY {
            return Some(get_json_reply(&json!({})));
        }
        let name = header.strip_suffix('?').unwrap_or(header);
        let trigger_input = TRIGGER_INPUT_SETTINGS.iter().copied();
        let (name, default) = trigger_input
            .chain([(LED_BRIGHTNESS, DEFAULT_LED_BRIGHTNESS)])
            .find(|(setting, _)| *setting == name)?;
        if header.ends_with('?') {
            let value = self.values.get(name).map_or(default, String::as_str);
            return Some(Reply::Line(value.to_owned()));
        }
        match arguments.first() {
            Some(value) if name == LED_BRIGHTNESS => {
                if LED_BRIGHTNESSES.contains(&value.as_str()) {
                    self.values.insert(name, value.clone());
                } else {
                    errors.push(format!("{value} is no LED brightness."));
                }
            }
            Some(value) if value.parse::<i64>().is_ok() => {
                self.values.insert(name, value.clone());
            }
            _ => errors.push(format!("{name} takes a number.")),
        }
        Some(Reply::None)
    }
}

/// The settings of a module that are not a sequencer's.
#[derive(Clone)]
pub(crate) struct ModuleSettings {
    numbers: BTreeMap<String, String>,
    scope_config: Value,
    predistortion: Value,
    /// What was set of the net-zero pulse, by setting and output.
    net_zero: BTreeMap<String, String>,
}

/// The settings of one sequencer.
#[derive(Clone)]
pub(crate) struct SequencerSettings {
    config: Value,
    channel_map: Value,
    acquisition_channel_map: Value,
}

/// Four channels of a QTM that share settings. The defaults are those of the dummy cluster of
/// `qblox-instruments`.
#[derive(Clone)]
pub(crate) struct Quad {
    config: Value,
}

/// A channel of a QTM: its configuration, and what its scope gives when it is read.
#[derive(Clone)]
pub(crate) struct IoChannel {
    config: Value,
    pub(crate) scope_data: Value,
}

impl Quad {
    pub(crate) fn new() -> Self {
        Self {
            config: json!({
                "timetag_oversampling": "disabled",
                "tdc_latency": 0.0,
                "channel_combine": "fan-out",
            }),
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
            _ => None,
        }
    }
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
            // Nothing drives an emulated channel, so its input reads low.
            "STATus?" => Some(get_json_reply(&json!({"io_monitor": 0}))),
            // The scope gives what it recorded once.
            "SCOpe:DATA?" => Some(get_json_reply(&self.scope_data.take())).inspect(|_| {
                self.scope_data = json!([]);
            }),
            _ => None,
        }
    }
}

impl ModuleSettings {
    pub(crate) fn new(module_type: ModuleType) -> Self {
        Self {
            predistortion: get_default_predistortion(module_type),
            net_zero: BTreeMap::new(),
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
        if let Some(reply) = self.handle_predistortion(header, arguments, block, errors) {
            return Some(reply);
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

    /// Acts on a command about the filters of the outputs, which are kept and not played.
    fn handle_predistortion(
        &mut self,
        header: &str,
        arguments: &[String],
        block: Option<&[u8]>,
        errors: &mut Vec<String>,
    ) -> Option<Reply> {
        let name = header.strip_suffix('?').unwrap_or(header);
        let is_query = header.ends_with('?');
        if header == PREDISTORTION_DELAY_QUERY {
            return Some(Reply::Line("0".to_owned()));
        }
        // There is no filter whose memory could be cleared.
        if header == HIGH_PASS_RESET {
            return Some(Reply::None);
        }
        if name == PREDISTORTION_CONFIGURATION {
            if is_query {
                return Some(get_json_reply(&self.predistortion));
            }
            merge_json(&mut self.predistortion, block, errors);
            return Some(Reply::None);
        }
        if !NET_ZERO_SETTINGS.contains(&name) {
            return None;
        }
        let output = arguments
            .first()
            .and_then(|output| output.parse::<usize>().ok())
            .filter(|output| *output < FILTERED_OUTPUT_COUNT);
        let value = arguments
            .get(1)
            .filter(|value| value.parse::<f64>().is_ok());
        match (output, value) {
            (Some(output), _) if is_query => {
                let value = self.net_zero.get(&format!("{name} {output}"));
                let value = value.map_or("0", String::as_str);
                return Some(Reply::Line(value.to_owned()));
            }
            (Some(output), Some(value)) => {
                self.net_zero
                    .insert(format!("{name} {output}"), value.clone());
            }
            _ => errors.push(format!("{header} takes an output and a number.")),
        }
        Some(if is_query {
            Reply::Line("0".to_owned())
        } else {
            Reply::None
        })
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

    /// Whether the sequencer takes part in the synchronization of `wait_sync`.
    pub(crate) fn is_synchronized(&self) -> bool {
        is_set(&self.config["seq_proc"]["sync_en"])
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

/// Sets what the block names and leaves the rest: the driver writes some of the filters only.
fn merge_json(value: &mut Value, block: Option<&[u8]>, errors: &mut Vec<String>) {
    match serde_json::from_slice(block.unwrap_or_default()) {
        Ok(changes) => merge(value, changes),
        Err(error) => errors.push(format!("The configuration is not JSON: {error}.")),
    }
}

fn merge(value: &mut Value, change: Value) {
    match (value, change) {
        (Value::Object(entries), Value::Object(changes)) => {
            for (key, change) in changes {
                merge(entries.entry(key).or_insert(Value::Null), change);
            }
        }
        (value, change) => *value = change,
    }
}

/// The filters of a module before anything is set, as the dummy cluster of
/// `qblox-instruments` gives them: only a QCM has coefficients to set.
fn get_default_predistortion(module_type: ModuleType) -> Value {
    let states: Map<String, Value> = (0..FILTER_STATE_COUNT)
        .map(|stage| (format!("stage{stage}"), json!("enabled")))
        .collect();
    let mut output = json!({"state": states.clone(), "markers": {"state": states}});
    if matches!(module_type, ModuleType::Qcm | ModuleType::QcmRf) {
        let iir: Map<String, Value> = (0..IIR_STAGE_COUNT)
            .map(|stage| (format!("stage{stage}"), json!({"tau": 0.0, "amp": 0.0})))
            .collect();
        output["IIR"] = Value::Object(iir);
        output["FIR"] = json!({"stage0": vec![0.0; FIR_COEFFICIENT_COUNT]});
        output["bias tee"] = json!({"reset": false, "stage0": {"tau": 0.0}});
    }
    let outputs = (0..FILTERED_OUTPUT_COUNT).map(|index| (format!("out{index}"), output.clone()));
    Value::Object(outputs.collect())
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
        let mut settings = ModuleSettings::new(ModuleType::QcmRf);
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
    fn a_predistortion_configuration_keeps_what_it_is_not_given() {
        let mut settings = ModuleSettings::new(ModuleType::Qcm);
        let change = br#"{"out1": {"state": {"stage0": "disabled"}}}"#;
        let header = PREDISTORTION_CONFIGURATION;

        settings.handle(header, &[], &[], Some(change), &mut Vec::new());

        let output = &settings.predistortion["out1"];
        assert_eq!(output["state"]["stage0"], "disabled");
        assert_eq!(output["state"]["stage1"], "enabled");
        assert_eq!(output["IIR"]["stage3"]["amp"], 0.0);
    }

    #[test]
    fn a_setting_of_the_cluster_is_given_back() {
        let mut settings = ClusterSettings::default();
        let mut errors = Vec::new();
        let mut ask = |header: &str, argument: &str, errors: &mut Vec<String>| {
            let arguments = [argument.to_owned()];
            match settings.handle(header, &arguments, errors) {
                Some(Reply::Line(line)) => line,
                _ => String::new(),
            }
        };

        assert_eq!(
            ask("STATus:QUEStionable:LED:BRIGHTness?", "", &mut errors),
            "HIGH"
        );
        ask("STATus:QUEStionable:LED:BRIGHTness", "LOW", &mut errors);
        ask("STATus:QUEStionable:LED:BRIGHTness", "DIM", &mut errors);
        ask("TRG:IN:DLY", "78", &mut errors);

        assert_eq!(
            ask("STATus:QUEStionable:LED:BRIGHTness?", "", &mut errors),
            "LOW"
        );
        assert_eq!(ask("TRG:IN:DLY?", "", &mut errors), "78");
        assert_eq!(errors, ["DIM is no LED brightness."]);
    }

    #[test]
    fn a_command_that_is_no_setting_is_left_alone() {
        let mut settings = SequencerSettings::new(ModuleType::Qrm);

        assert!(settings.handle("ARM", None, &mut Vec::new()).is_none());
    }
}
