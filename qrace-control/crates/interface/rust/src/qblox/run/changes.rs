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

//! Compiled settings as what a cluster is sent: parameters, channel maps, and changes to the
//! configuration of a sequencer, a scope or a channel.

use crate::schedule::TimeRef;
use serde_json::{Value, json};

use super::{SYNC_ENABLED, find_trace, is_readout, is_rf};
use crate::qblox::compile::{
    ModuleInstructions, ModuleSettings, ScopeTraceType, SequencerSettings, TimetagSettings,
};
use crate::qblox::config::{LoCalibration, ModuleType};
use crate::qblox::transport::{ChannelMap, ModuleParameter, NCO_FREQUENCY};

/// What a module's scope records and when, for traces.
const SCOPE_TRIGGER_MODES: &str = "/trig/mode_path";
const SCOPE_AVERAGING: &str = "/avg_en_path";
const SCOPE_SEQUENCER: &str = "/sel_acq";
/// The scope starts recording when the sequencer acquires, rather than on a level.
const SCOPE_TRIGGER_BY_SEQUENCER: u32 = 0;

/// A local oscillator of an RF module: its number, the output it mixes into, the frequency
/// it is set to, if it is, and when its leakage is calibrated.
pub(super) struct LocalOscillator {
    pub(super) index: u32,
    pub(super) output: u32,
    pub(super) frequency: Option<f64>,
    pub(super) calibration: LoCalibration,
}

/// The local oscillators of a module, with the frequencies compiled for them. A baseband
/// module has none.
pub(super) fn get_local_oscillators(
    module_type: ModuleType,
    settings: &ModuleSettings,
) -> Vec<LocalOscillator> {
    match module_type {
        // An RF readout module's one output and input share its second oscillator.
        ModuleType::QrmRf => vec![LocalOscillator {
            index: 1,
            output: 0,
            frequency: settings.lo0_freq,
            calibration: settings.out0_lo_freq_cal_type_default,
        }],
        ModuleType::QcmRf => vec![
            LocalOscillator {
                index: 0,
                output: 0,
                frequency: settings.lo0_freq,
                calibration: settings.out0_lo_freq_cal_type_default,
            },
            LocalOscillator {
                index: 1,
                output: 1,
                frequency: settings.lo1_freq,
                calibration: settings.out1_lo_freq_cal_type_default,
            },
        ],
        _ => Vec::new(),
    }
}

/// The module's settings that were compiled, as the parameters that set them.
pub(super) fn get_module_parameters(
    module_type: ModuleType,
    settings: &ModuleSettings,
) -> Vec<(ModuleParameter, f64)> {
    let mut optional_parameters = get_offset_parameters(module_type, settings);
    optional_parameters.extend(get_decibel_parameters(settings));
    optional_parameters.extend(get_lo_parameters(module_type, settings));

    let mut parameters = Vec::new();
    for (parameter, value) in optional_parameters {
        if let Some(value) = value {
            parameters.push((parameter, value));
        }
    }
    parameters
}

/// What a sequencer sends to the trigger network and how it counts what it reads from it, as
/// changes to its configuration, by JSON pointer.
pub(super) fn get_trigger_config_changes(
    module_type: ModuleType,
    settings: &SequencerSettings,
) -> Vec<(String, Value)> {
    let mut changes = Vec::new();
    if is_readout(module_type) {
        changes.extend(get_trigger_send_changes(settings));
    }
    for (address, read) in &settings.thresholded_acq_trigger_read_settings {
        // The first address is 1.
        let trigger = format!("/seq_proc/trg/{}", address.saturating_sub(1));
        changes.push((
            format!("{trigger}/count_threshold"),
            json!(read.thresholded_acq_trigger_count),
        ));
        changes.push((
            format!("{trigger}/threshold_invert"),
            json!(read.thresholded_acq_trigger_invert),
        ));
    }
    changes
}

/// The sequencer's settings as changes to its configuration, by JSON pointer.
pub(super) fn get_sequencer_config_changes(
    module_type: ModuleType,
    settings: &SequencerSettings,
) -> Vec<(&'static str, Value)> {
    let mut changes = get_oscillator_changes(module_type, settings);
    changes.extend(get_waveform_changes(module_type, settings));
    changes.push((SYNC_ENABLED, json!(settings.sync_en)));
    changes.extend(get_acquisition_changes(settings));
    changes.extend(get_output_changes(module_type, settings));
    changes
}

/// Which outputs, or inputs, each path of a sequencer is connected to: the first of a
/// pair to path 0, the second to path 1; the one of a real output to path 0.
pub(super) fn get_channel_map(connected_indices: &[u32]) -> ChannelMap {
    match connected_indices {
        [first, second] => [vec![*first], vec![*second]],
        [only] => [vec![*only], Vec::new()],
        _ => [Vec::new(), Vec::new()],
    }
}

/// Input 0 is acquired on path I and input 1 on path Q, also when only one is connected, as
/// qblox-scheduler connects them.
pub(super) fn get_acquisition_channel_map(connected_indices: &[u32]) -> ChannelMap {
    let get_path = |input: u32| -> Vec<u32> {
        connected_indices
            .iter()
            .copied()
            .filter(|index| *index == input)
            .collect()
    };
    [get_path(0), get_path(1)]
}

/// The scope's settings as changes to its configuration, by JSON pointer.
pub(super) fn get_scope_config_changes(module: &ModuleInstructions) -> Vec<(String, Value)> {
    let mut changes = vec![
        (
            format!("{SCOPE_TRIGGER_MODES}/0"),
            json!(SCOPE_TRIGGER_BY_SEQUENCER),
        ),
        (
            format!("{SCOPE_TRIGGER_MODES}/1"),
            json!(SCOPE_TRIGGER_BY_SEQUENCER),
        ),
        (format!("{SCOPE_AVERAGING}/0"), json!(true)),
        (format!("{SCOPE_AVERAGING}/1"), json!(true)),
    ];
    for (index, sequencer) in &module.sequencers {
        if find_trace(sequencer).is_some() {
            changes.push((SCOPE_SEQUENCER.to_owned(), json!(index)));
            break;
        }
    }
    changes
}

/// The settings of a sequencer of a QTM as changes to the configuration of its channel, by
/// name.
pub(super) fn get_io_channel_changes(
    settings: &SequencerSettings,
    timetag: &TimetagSettings,
) -> Vec<(&'static str, Value)> {
    let is_output = !settings.connected_output_indices.is_empty();
    let mut changes = vec![(
        "out_mode",
        json!(if is_output { "sequencer" } else { "disabled" }),
    )];
    if let Some(threshold) = timetag.analog_threshold {
        changes.push(("in_threshold_primary", json!(threshold)));
    }
    // The input sends no trigger of its own, and a window with no trigger has the time 0.
    changes.push(("in_trigger_en", json!(false)));
    changes.push(("binned_acq_on_invalid_time_delta", json!("record_0")));
    changes.extend(get_io_acquisition_changes(timetag));
    changes.extend(get_io_trigger_changes(settings, timetag));
    changes
}

/// The offsets of the four paths, which an RF module sets on its output amplifiers and a
/// baseband module on its converters.
fn get_offset_parameters(
    module_type: ModuleType,
    settings: &ModuleSettings,
) -> Vec<(ModuleParameter, Option<f64>)> {
    let offsets = [
        settings.offset_ch0_path_i,
        settings.offset_ch0_path_q,
        settings.offset_ch1_path_i,
        settings.offset_ch1_path_q,
    ];
    let mut parameters = Vec::new();
    for (index, offset) in (0..).zip(offsets) {
        let parameter = if is_rf(module_type) {
            ModuleParameter::OutputAmplifierOffset(index)
        } else {
            ModuleParameter::DacOffset(index)
        };
        parameters.push((parameter, offset));
    }
    parameters
}

/// The gains and attenuations.
fn get_decibel_parameters(settings: &ModuleSettings) -> [(ModuleParameter, Option<f64>); 5] {
    #[allow(clippy::cast_precision_loss)] // Decibels: small whole numbers.
    let get_decibels = |value: Option<i64>| value.map(|value| value as f64);
    [
        (
            ModuleParameter::InputGain(0),
            get_decibels(settings.in0_gain),
        ),
        (
            ModuleParameter::InputGain(1),
            get_decibels(settings.in1_gain),
        ),
        (
            ModuleParameter::OutputAttenuation(0),
            get_decibels(settings.out0_att),
        ),
        (
            ModuleParameter::OutputAttenuation(1),
            get_decibels(settings.out1_att),
        ),
        (
            ModuleParameter::InputAttenuation(0),
            get_decibels(settings.in0_att),
        ),
    ]
}

/// The frequencies of the local oscillators.
fn get_lo_parameters(
    module_type: ModuleType,
    settings: &ModuleSettings,
) -> Vec<(ModuleParameter, Option<f64>)> {
    if module_type == ModuleType::QrmRf {
        // An RF readout module's one output and input share its second oscillator.
        vec![(ModuleParameter::LoFrequency(1), settings.lo0_freq)]
    } else {
        vec![
            (ModuleParameter::LoFrequency(0), settings.lo0_freq),
            (ModuleParameter::LoFrequency(1), settings.lo1_freq),
        ]
    }
}

/// Where a sequencer sends the result of a thresholded acquisition.
fn get_trigger_send_changes(settings: &SequencerSettings) -> Vec<(String, Value)> {
    // Set also when it sends nothing, so that what an earlier run sent is not sent again.
    let map = "/acq/0/th_acq_trg_map";
    let mut changes = vec![(
        format!("{map}/en"),
        json!(settings.thresholded_acq_trigger_write_en),
    )];
    if let Some(address) = settings.thresholded_acq_trigger_write_address {
        changes.push((format!("{map}/addr"), json!(address)));
        changes.push((
            format!("{map}/inv"),
            json!(settings.thresholded_acq_trigger_write_invert),
        ));
    }
    changes
}

/// Whether and at what frequency a sequencer modulates and demodulates.
fn get_oscillator_changes(
    module_type: ModuleType,
    settings: &SequencerSettings,
) -> Vec<(&'static str, Value)> {
    let mut changes = vec![("/awg/0/mixer/en", json!(settings.nco_en))];
    if is_readout(module_type) {
        changes.push(("/acq/0/demod/en", json!(settings.nco_en)));
    }
    if let Some(frequency) = settings.modulation_freq {
        changes.push((NCO_FREQUENCY, json!(frequency)));
    }
    changes.push((
        "/awg/0/nco/delay_comp_en",
        json!(settings.nco_prop_delay_comp.is_some()),
    ));
    if let Some(delay) = settings.nco_prop_delay_comp {
        changes.push(("/awg/0/nco/delay_comp", json!(delay)));
    }
    changes
}

/// The offsets, gains and mode the waveforms are played with.
fn get_waveform_changes(
    module_type: ModuleType,
    settings: &SequencerSettings,
) -> Vec<(&'static str, Value)> {
    let mut changes = vec![
        ("/awg/0/offs_path/0", json!(settings.init_offset_awg_path_i)),
        ("/awg/0/offs_path/1", json!(settings.init_offset_awg_path_q)),
        ("/awg/0/gain_path/0", json!(settings.init_gain_awg_path_i)),
        ("/awg/0/gain_path/1", json!(settings.init_gain_awg_path_q)),
    ];
    if !is_rf(module_type) {
        changes.push(("/awg/0/real_mode_en", json!(settings.real_mode_enabled)));
    }
    changes
}

/// How inputs are integrated, thresholded and counted.
fn get_acquisition_changes(settings: &SequencerSettings) -> Vec<(&'static str, Value)> {
    let mut changes = Vec::new();
    if let Some(length) = settings.integration_length_acq {
        changes.push(("/acq/0/th_acq/non_weighed_integration_len", json!(length)));
    }
    if let Some(rotation) = settings.thresholded_acq_rotation {
        // The sequencer turns the other way.
        let angle = (360.0 - rotation).to_radians();
        changes.push(("/acq/0/th_acq/rotation_matrix_a11", json!(angle.cos())));
        changes.push(("/acq/0/th_acq/rotation_matrix_a12", json!(angle.sin())));
    }
    if let Some(threshold) = settings.thresholded_acq_threshold {
        changes.push(("/acq/0/th_acq/discr_threshold", json!(threshold)));
    }
    if let Some(is_distribution) = settings.ttl_acq_auto_bin_incr_en {
        changes.push(("/acq/0/ttl/auto_bin_incr_en", json!(is_distribution)));
    }
    if let Some(threshold) = settings.ttl_acq_threshold {
        changes.push(("/acq/0/ttl/threshold", json!(threshold)));
    }
    if let Some(input) = settings.ttl_acq_input_select {
        changes.push(("/acq/0/ttl/in", json!(input)));
    }
    changes
}

/// The markers of an RF output, and the corrections of the mixer.
fn get_output_changes(
    module_type: ModuleType,
    settings: &SequencerSettings,
) -> Vec<(&'static str, Value)> {
    let mut changes = Vec::new();
    if is_rf(module_type) {
        // The markers that switch the output on are the program's, not an override.
        changes.push(("/awg/0/marker_ovr/en", json!(false)));
    }
    if let Some(phase_offset) = settings.mixer_corr_phase_offset_degree {
        changes.push(("/awg/0/mixer/corr_phase_offset_degree", json!(phase_offset)));
    }
    if let Some(gain_ratio) = settings.mixer_corr_gain_ratio {
        changes.push(("/awg/0/mixer/corr_gain_ratio", json!(gain_ratio)));
    }
    changes
}

/// What a channel's scope records, and what its time tags are of and counted from.
fn get_io_acquisition_changes(timetag: &TimetagSettings) -> Vec<(&'static str, Value)> {
    let mut changes = Vec::new();
    if let Some(trace) = timetag.scope_trace_type {
        changes.push(("scope_trigger_mode", json!("sequencer")));
        changes.push((
            "scope_mode",
            json!(match trace {
                ScopeTraceType::Scope => "scope",
                ScopeTraceType::Timetag => "timetags-windowed",
            }),
        ));
    }
    if let Some(source) = timetag.time_source {
        changes.push(("binned_acq_time_source", json!(source)));
    }
    if let Some(reference) = timetag.time_ref {
        let reference = match (reference, timetag.time_ref_channel) {
            (TimeRef::Timestamp, _) => json!("sequencer"),
            (TimeRef::Port, Some(channel)) => json!(format!("first{channel}")),
            (reference, _) => json!(reference),
        };
        changes.push(("binned_acq_time_ref", reference));
    }
    changes
}

/// What a channel sends to the trigger network.
fn get_io_trigger_changes(
    settings: &SequencerSettings,
    timetag: &TimetagSettings,
) -> [(&'static str, Value); 5] {
    // Set also when it sends nothing, so that what an earlier run sent is not sent again.
    [
        (
            "thresholded_acq_trigger_address_high",
            json!(timetag.thresholded_acq_trigger_write_address_high),
        ),
        ("thresholded_acq_trigger_address_mid", json!(0)),
        (
            "thresholded_acq_trigger_address_low",
            json!(timetag.thresholded_acq_trigger_write_address_low),
        ),
        ("thresholded_acq_trigger_address_invalid", json!(0)),
        (
            "thresholded_acq_trigger_en",
            json!(settings.thresholded_acq_trigger_write_en),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::qblox::compile::TriggerReadSettings;
    use crate::qblox::config::SidebandCalibration;

    fn get_settings() -> SequencerSettings {
        SequencerSettings {
            port: "q0:res".to_owned(),
            clock: "q0.ro".to_owned(),
            sync_en: true,
            channel_name: "complex_output_0".to_owned(),
            channel_name_measure: Some("complex_input_0".to_owned()),
            connected_output_indices: vec![0, 1],
            connected_input_indices: vec![0, 1],
            default_markers: 0,
            nco_en: true,
            modulation_freq: Some(3e7),
            init_offset_awg_path_i: 0.0,
            init_offset_awg_path_q: 0.0,
            init_gain_awg_path_i: 1.0,
            init_gain_awg_path_q: 0.5,
            real_mode_enabled: false,
            ttl_acq_input_select: None,
            ttl_acq_threshold: None,
            ttl_acq_auto_bin_incr_en: None,
            mixer_corr_phase_offset_degree: None,
            mixer_corr_gain_ratio: Some(1.01),
            auto_sideband_cal: SidebandCalibration::Off,
            integration_length_acq: Some(300),
            thresholded_acq_threshold: Some(9.6),
            thresholded_acq_rotation: Some(90.0),
            thresholded_acq_trigger_write_en: false,
            thresholded_acq_trigger_write_address: None,
            thresholded_acq_trigger_write_invert: false,
            thresholded_acq_trigger_read_settings: BTreeMap::new(),
            nco_prop_delay_comp: None,
            timetag: None,
        }
    }

    #[test]
    fn what_is_sent_to_and_read_from_the_trigger_network_becomes_configuration_changes() {
        let mut settings = get_settings();
        let get = |changes: &[(String, Value)], pointer: &str| {
            let change = changes.iter().find(|(changed, _)| changed == pointer);
            change.map(|(_, value)| value.clone())
        };

        let silent = get_trigger_config_changes(ModuleType::Qrm, &settings);
        settings.thresholded_acq_trigger_write_en = true;
        settings.thresholded_acq_trigger_write_address = Some(3);
        settings.thresholded_acq_trigger_read_settings.insert(
            15,
            TriggerReadSettings {
                thresholded_acq_trigger_invert: false,
                thresholded_acq_trigger_count: 1,
            },
        );
        let sending = get_trigger_config_changes(ModuleType::Qrm, &settings);
        let control = get_trigger_config_changes(ModuleType::Qcm, &settings);

        assert_eq!(
            silent,
            [("/acq/0/th_acq_trg_map/en".to_owned(), json!(false))]
        );
        assert_eq!(get(&sending, "/acq/0/th_acq_trg_map/en"), Some(json!(true)));
        assert_eq!(get(&sending, "/acq/0/th_acq_trg_map/addr"), Some(json!(3)));
        assert_eq!(
            get(&sending, "/acq/0/th_acq_trg_map/inv"),
            Some(json!(false))
        );
        assert_eq!(
            get(&sending, "/seq_proc/trg/14/count_threshold"),
            Some(json!(1))
        );
        assert_eq!(get(&control, "/acq/0/th_acq_trg_map/en"), None);
        assert_eq!(
            get(&control, "/seq_proc/trg/14/threshold_invert"),
            Some(json!(false))
        );
    }

    fn get_change(changes: &[(&str, Value)], pointer: &str) -> Option<Value> {
        changes
            .iter()
            .find(|(changed, _)| *changed == pointer)
            .map(|(_, value)| value.clone())
    }

    #[test]
    fn a_readout_sequencers_settings_become_configuration_changes() {
        let changes = get_sequencer_config_changes(ModuleType::Qrm, &get_settings());

        assert_eq!(get_change(&changes, "/awg/0/mixer/en"), Some(json!(true)));
        assert_eq!(get_change(&changes, "/acq/0/demod/en"), Some(json!(true)));
        assert_eq!(get_change(&changes, "/awg/0/nco/freq_hz"), Some(json!(3e7)));
        assert_eq!(
            get_change(&changes, "/awg/0/nco/delay_comp_en"),
            Some(json!(false))
        );
        assert_eq!(get_change(&changes, "/awg/0/gain_path/1"), Some(json!(0.5)));
        assert_eq!(get_change(&changes, SYNC_ENABLED), Some(json!(true)));
        assert_eq!(
            get_change(&changes, "/acq/0/th_acq/non_weighed_integration_len"),
            Some(json!(300))
        );
        assert_eq!(
            get_change(&changes, "/acq/0/th_acq/discr_threshold"),
            Some(json!(9.6))
        );
        assert_eq!(
            get_change(&changes, "/awg/0/mixer/corr_gain_ratio"),
            Some(json!(1.01))
        );
        assert_eq!(
            get_change(&changes, "/awg/0/mixer/corr_phase_offset_degree"),
            None
        );
        assert_eq!(get_change(&changes, "/awg/0/marker_ovr/en"), None);
        let sine = get_change(&changes, "/acq/0/th_acq/rotation_matrix_a12")
            .unwrap()
            .as_f64()
            .unwrap();
        assert!((sine + 1.0).abs() < 1e-12, "{sine}");
    }

    #[test]
    fn an_input_is_acquired_on_the_path_of_its_number() {
        let none: Vec<u32> = Vec::new();

        assert_eq!(get_acquisition_channel_map(&[0, 1]), [vec![0], vec![1]]);
        assert_eq!(get_acquisition_channel_map(&[0]), [vec![0], none.clone()]);
        assert_eq!(get_acquisition_channel_map(&[1]), [none.clone(), vec![1]]);
        assert_eq!(
            get_acquisition_channel_map(&[]),
            [none.clone(), none.clone()]
        );
        // An output is played from path I.
        assert_eq!(get_channel_map(&[1]), [vec![1], none]);
    }

    #[test]
    fn a_sequencer_of_a_baseband_module_is_in_real_mode_if_its_settings_say_so() {
        let mut settings = get_settings();

        let off = get_sequencer_config_changes(ModuleType::Qcm, &settings);
        settings.real_mode_enabled = true;
        let on = get_sequencer_config_changes(ModuleType::Qcm, &settings);

        assert_eq!(get_change(&off, "/awg/0/real_mode_en"), Some(json!(false)));
        assert_eq!(get_change(&on, "/awg/0/real_mode_en"), Some(json!(true)));
    }

    #[test]
    fn a_control_sequencer_on_an_rf_module_has_no_acquisition_settings() {
        let mut settings = get_settings();
        settings.integration_length_acq = None;
        settings.thresholded_acq_rotation = None;
        settings.thresholded_acq_threshold = None;

        let changes = get_sequencer_config_changes(ModuleType::QcmRf, &settings);

        assert_eq!(get_change(&changes, "/acq/0/demod/en"), None);
        assert_eq!(get_change(&changes, "/awg/0/real_mode_en"), None);
        assert_eq!(
            get_change(&changes, "/awg/0/marker_ovr/en"),
            Some(json!(false))
        );
        assert!(
            changes
                .iter()
                .all(|(pointer, _)| !pointer.starts_with("/acq"))
        );
    }

    #[test]
    fn the_settings_of_a_sequencer_of_a_qtm_become_changes_to_its_channel() {
        let get = |changes: &[(&str, Value)], name: &str| {
            changes
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| value.clone())
        };
        let mut settings = get_settings();
        settings.connected_output_indices = Vec::new();
        settings.connected_input_indices = vec![4];
        settings.thresholded_acq_trigger_write_en = true;
        let timetag = TimetagSettings {
            analog_threshold: Some(0.25),
            time_source: Some(crate::schedule::TimeSource::Second),
            time_ref: Some(TimeRef::Port),
            time_ref_channel: Some(6),
            scope_trace_type: Some(ScopeTraceType::Timetag),
            thresholded_acq_trigger_write_address_low: 3,
            ..TimetagSettings::default()
        };

        let changes = get_io_channel_changes(&settings, &timetag);

        assert_eq!(get(&changes, "out_mode"), Some(json!("disabled")));
        assert_eq!(get(&changes, "in_threshold_primary"), Some(json!(0.25)));
        assert_eq!(
            get(&changes, "binned_acq_time_source"),
            Some(json!("second"))
        );
        assert_eq!(get(&changes, "binned_acq_time_ref"), Some(json!("first6")));
        assert_eq!(
            get(&changes, "scope_mode"),
            Some(json!("timetags-windowed"))
        );
        assert_eq!(
            get(&changes, "thresholded_acq_trigger_en"),
            Some(json!(true))
        );
        assert_eq!(
            get(&changes, "thresholded_acq_trigger_address_low"),
            Some(json!(3))
        );
        assert_eq!(
            get(&changes, "thresholded_acq_trigger_address_high"),
            Some(json!(0))
        );

        // An output is driven by its sequencer, and what was not asked for is left as it is.
        settings.connected_output_indices = vec![0];
        let changes = get_io_channel_changes(&settings, &TimetagSettings::default());

        assert_eq!(get(&changes, "out_mode"), Some(json!("sequencer")));
        for name in [
            "in_threshold_primary",
            "scope_mode",
            "binned_acq_time_source",
            "binned_acq_time_ref",
        ] {
            assert_eq!(get(&changes, name), None, "{name}");
        }
        for (reference, text) in [
            (TimeRef::Start, "start"),
            (TimeRef::End, "end"),
            (TimeRef::First, "first"),
            (TimeRef::Timestamp, "sequencer"),
        ] {
            let timetag = TimetagSettings {
                time_ref: Some(reference),
                ..TimetagSettings::default()
            };
            let changes = get_io_channel_changes(&settings, &timetag);
            assert_eq!(get(&changes, "binned_acq_time_ref"), Some(json!(text)));
        }
    }

    #[test]
    fn paths_are_connected_to_the_pair_of_a_complex_channel() {
        assert_eq!(get_channel_map(&[2, 3]), [vec![2], vec![3]]);
        assert_eq!(get_channel_map(&[]), [Vec::<u32>::new(), Vec::new()]);
    }

    #[test]
    fn module_settings_become_the_parameters_of_the_module_type() {
        let settings = ModuleSettings {
            offset_ch0_path_i: Some(-5.4),
            offset_ch1_path_q: Some(1.0),
            lo0_freq: Some(7.1e9),
            out0_att: Some(12),
            in0_att: Some(10),
            ..ModuleSettings::default()
        };

        let readout = get_module_parameters(ModuleType::QrmRf, &settings);
        let control = get_module_parameters(ModuleType::Qcm, &settings);

        assert_eq!(
            readout,
            [
                (ModuleParameter::OutputAmplifierOffset(0), -5.4),
                (ModuleParameter::OutputAmplifierOffset(3), 1.0),
                (ModuleParameter::OutputAttenuation(0), 12.0),
                (ModuleParameter::InputAttenuation(0), 10.0),
                (ModuleParameter::LoFrequency(1), 7.1e9),
            ]
        );
        assert_eq!(
            control[..2],
            [
                (ModuleParameter::DacOffset(0), -5.4),
                (ModuleParameter::DacOffset(3), 1.0)
            ]
        );
        assert_eq!(control[4], (ModuleParameter::LoFrequency(0), 7.1e9));
    }
}
