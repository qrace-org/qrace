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

//! Running compiled instructions on a cluster: its settings, its sequences, and the start.
//!
//! The settings are written in the order qblox-scheduler's instrument coordinator writes them.

use std::time::{Duration, Instant};

use rfqontrol_error::{Error, ErrorKind, Result};
use serde_json::{Value, json};

use crate::compile::{
    AcquisitionProtocol, ClusterInstructions, ModuleInstructions, ModuleSettings,
    SequencerInstructions, SequencerSettings,
};
use crate::config::{LoCalibration, ModuleType, ReferenceSource, SidebandCalibration};
use crate::transport::{
    ChannelMap, Cluster, ModuleParameter, NCO_FREQUENCY, Oscillator, SequencerStatus,
    SequencerStatuses, has_acquisitions,
};

/// A module has this many sequencers.
const SEQUENCER_COUNT: u32 = 6;
/// What the name of a digital channel starts with.
const DIGITAL_CHANNEL_PREFIX: &str = "digital_";
const SYNC_ENABLED: &str = "/seq_proc/sync_en";
/// What a module's scope records and when, for traces.
const SCOPE_TRIGGER_MODES: &str = "/trig/mode_path";
const SCOPE_AVERAGING: &str = "/avg_en_path";
const SCOPE_SEQUENCER: &str = "/sel_acq";
/// The scope starts recording when the sequencer acquires, rather than on a level.
const SCOPE_TRIGGER_BY_SEQUENCER: u32 = 0;

impl Cluster {
    /// Sets the cluster up to run compiled instructions: its reference, the settings of each
    /// module and sequencer, and each sequencer's program, waveforms, weights and acquisitions.
    ///
    /// Fails with `InvalidInput` if it does not have the modules compiled for.
    pub fn prepare(&mut self, instructions: &ClusterInstructions) -> Result<()> {
        for (slot, module) in &instructions.modules {
            check_module(self, *slot, module)?;
        }
        let is_internal = instructions.settings.reference_source == ReferenceSource::Internal;
        self.set_reference_source(is_internal)?;
        let mut calibrations = Vec::new();
        for (slot, module) in &instructions.modules {
            calibrations.extend(configure_module(self, *slot, module)?);
        }
        for (slot, module) in &instructions.modules {
            for (index, sequencer) in &module.sequencers {
                self.upload_sequence(*slot, *index, &sequencer.sequence)?;
            }
        }
        // A mixer is calibrated at the frequencies it is to play at: the leakage of its
        // local oscillator first, then the sidebands, as the module itself does.
        calibrations.sort();
        for calibration in calibrations {
            match calibration {
                MixerCalibration::Lo { slot, index } => self.calibrate_lo(slot, index)?,
                MixerCalibration::Sidebands { slot, sequencer } => {
                    self.calibrate_sidebands(slot, sequencer)?;
                }
            }
        }
        Ok(())
    }

    /// Starts the sequencers of prepared instructions together. Anything still running on the
    /// cluster is stopped first, and what the sequencers acquired before is cleared.
    pub fn start(&mut self, instructions: &ClusterInstructions) -> Result<()> {
        self.stop_all_sequencers()?;
        for (slot, module) in &instructions.modules {
            for (index, sequencer) in &module.sequencers {
                if !sequencer.sequence.acquisitions.is_empty() {
                    self.delete_acquisition_data(*slot, *index)?;
                }
                self.arm_sequencer(*slot, *index)?;
            }
        }
        self.start_all_sequencers()
    }

    /// Waits until every sequencer of the instructions has stopped, then moves a recorded trace
    /// to where [`Cluster::get_acquisitions`] finds it.
    ///
    /// Fails with `Timeout` if one is still running after `timeout`, and with `Instrument` if one
    /// stopped on an error.
    pub fn wait_done(
        &mut self,
        instructions: &ClusterInstructions,
        timeout: Duration,
    ) -> Result<()> {
        let deadline = Instant::now() + timeout;
        for (slot, module) in &instructions.modules {
            for (index, sequencer) in &module.sequencers {
                let remaining = deadline.saturating_duration_since(Instant::now());
                let status = self.wait_for_sequencer(*slot, *index, remaining)?;
                check_status(*slot, *index, &status)?;
                let trace = sequencer
                    .acq_hardware_mapping
                    .iter()
                    .find(|acquisition| acquisition.protocol == AcquisitionProtocol::Trace);
                if let Some(trace) = trace {
                    self.store_scope_acquisition(
                        *slot,
                        *index,
                        &trace.qblox_acq_index.to_string(),
                    )?;
                }
            }
        }
        Ok(())
    }
}

/// Checks that the cluster has, in a slot, the kind of module that was compiled for.
fn check_module(cluster: &Cluster, slot: u32, instructions: &ModuleInstructions) -> Result<()> {
    let compiled_for = instructions.instrument_type;
    let Some(module) = cluster.get_modules().get(&slot) else {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "the instructions are for a {compiled_for} in slot {slot}, and the cluster has no module there"
            ),
        ));
    };
    let is_same =
        has_acquisitions(module) == acquires(compiled_for) && module.is_rf == is_rf(compiled_for);
    if !is_same {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "the instructions are for a {compiled_for} in slot {slot}, and the cluster has a '{}'{} there",
                module.model,
                if module.is_rf { " (RF)" } else { "" }
            ),
        ));
    }
    Ok(())
}

/// A calibration of a mixer that a module does by itself: of the leakage of a local
/// oscillator, or of the unwanted sideband of a sequencer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum MixerCalibration {
    Lo { slot: u32, index: u32 },
    Sidebands { slot: u32, sequencer: u32 },
}

/// Sets a module and its sequencers up, and lists the calibrations of its mixers that the
/// frequencies it was set to call for.
fn configure_module(
    cluster: &mut Cluster,
    slot: u32,
    module: &ModuleInstructions,
) -> Result<Vec<MixerCalibration>> {
    let module_type = module.instrument_type;
    // Sequencers that are not used must not hold back the ones that start together.
    for sequencer in 0..SEQUENCER_COUNT {
        cluster.update_sequencer_config(slot, sequencer, &[(SYNC_ENABLED, json!(false))])?;
    }
    // A frequency is changed if this connection did not set it to the same before.
    let is_changed = |cluster: &Cluster, oscillator: Oscillator, frequency: Option<f64>| {
        frequency.is_some_and(|frequency| cluster.frequencies.get(&oscillator) != Some(&frequency))
    };
    let los = get_local_oscillators(module_type, &module.settings);
    let changed_los: Vec<bool> = los
        .iter()
        .map(|lo| {
            let oscillator = Oscillator::Local {
                slot,
                index: lo.index,
            };
            is_changed(cluster, oscillator, lo.frequency)
        })
        .collect();
    let changed_sequencers: Vec<u32> = module
        .sequencers
        .iter()
        .filter(|(index, sequencer)| {
            let oscillator = Oscillator::Sequencer {
                slot,
                index: **index,
            };
            is_changed(cluster, oscillator, sequencer.settings.modulation_freq)
        })
        .map(|(index, _)| *index)
        .collect();
    for (parameter, value) in get_module_parameters(module_type, &module.settings) {
        cluster.set_module_parameter(slot, parameter, value)?;
    }
    for (index, sequencer) in &module.sequencers {
        configure_sequencer(cluster, slot, *index, module_type, sequencer)?;
    }
    let mut calibrations = Vec::new();
    for (lo, is_lo_changed) in los.iter().zip(changed_los) {
        // The sequencers that play on the output of the oscillator.
        let is_sequencer_changed = module.sequencers.iter().any(|(index, sequencer)| {
            let settings = &sequencer.settings;
            let plays = !settings.channel_name.starts_with(DIGITAL_CHANNEL_PREFIX)
                && settings
                    .connected_output_indices
                    .first()
                    .map(|path| path / 2)
                    == Some(lo.output);
            plays && changed_sequencers.contains(index)
        });
        let is_due = match lo.calibration {
            LoCalibration::Off => false,
            LoCalibration::OnLoFreqChange => is_lo_changed,
            LoCalibration::OnLoIntermFreqChange => is_lo_changed || is_sequencer_changed,
        };
        if is_due {
            calibrations.push(MixerCalibration::Lo {
                slot,
                index: lo.index,
            });
        }
    }
    for (index, sequencer) in &module.sequencers {
        let is_due = match sequencer.settings.auto_sideband_cal {
            SidebandCalibration::Off => false,
            SidebandCalibration::OnIntermFreqChange => changed_sequencers.contains(index),
        };
        if is_due {
            calibrations.push(MixerCalibration::Sidebands {
                slot,
                sequencer: *index,
            });
        }
    }
    if acquires(module_type) {
        let mut scope_changes = vec![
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
        let trace_sequencer = module.sequencers.iter().find(|(_, sequencer)| {
            sequencer
                .acq_hardware_mapping
                .iter()
                .any(|acquisition| acquisition.protocol == AcquisitionProtocol::Trace)
        });
        if let Some((index, _)) = trace_sequencer {
            scope_changes.push((SCOPE_SEQUENCER.to_owned(), json!(index)));
        }
        let scope_changes: Vec<(&str, Value)> = scope_changes
            .iter()
            .map(|(pointer, value)| (pointer.as_str(), value.clone()))
            .collect();
        cluster.update_scope_config(slot, &scope_changes)?;
    }
    Ok(calibrations)
}

/// A local oscillator of an RF module: its number, the output it mixes into, the frequency
/// it is set to, if it is, and when its leakage is calibrated.
struct LocalOscillator {
    index: u32,
    output: u32,
    frequency: Option<f64>,
    calibration: LoCalibration,
}

fn get_local_oscillators(
    module_type: ModuleType,
    settings: &ModuleSettings,
) -> Vec<LocalOscillator> {
    let first = (settings.lo0_freq, settings.out0_lo_freq_cal_type_default);
    let second = (settings.lo1_freq, settings.out1_lo_freq_cal_type_default);
    let get = |index: u32, output: u32, (frequency, calibration): (Option<f64>, LoCalibration)| {
        LocalOscillator {
            index,
            output,
            frequency,
            calibration,
        }
    };
    match module_type {
        // An RF readout module's one output and input share its second oscillator.
        ModuleType::QrmRf => vec![get(1, 0, first)],
        ModuleType::QcmRf => vec![get(0, 0, first), get(1, 1, second)],
        _ => Vec::new(),
    }
}

/// The module's settings that were compiled, as the parameters that set them.
fn get_module_parameters(
    module_type: ModuleType,
    settings: &ModuleSettings,
) -> Vec<(ModuleParameter, f64)> {
    let offsets = [
        settings.offset_ch0_path_i,
        settings.offset_ch0_path_q,
        settings.offset_ch1_path_i,
        settings.offset_ch1_path_q,
    ];
    let mut parameters: Vec<(ModuleParameter, Option<f64>)> = (0..)
        .zip(offsets)
        .map(|(index, offset)| {
            let parameter = if is_rf(module_type) {
                ModuleParameter::OutputAmplifierOffset(index)
            } else {
                ModuleParameter::DacOffset(index)
            };
            (parameter, offset)
        })
        .collect();
    #[allow(clippy::cast_precision_loss)] // Decibels: small whole numbers.
    let get_decibels = |value: Option<i64>| value.map(|value| value as f64);
    parameters.extend([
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
    ]);
    if module_type == ModuleType::QrmRf {
        // An RF readout module's one output and input share its second oscillator.
        parameters.push((ModuleParameter::LoFrequency(1), settings.lo0_freq));
    } else {
        parameters.push((ModuleParameter::LoFrequency(0), settings.lo0_freq));
        parameters.push((ModuleParameter::LoFrequency(1), settings.lo1_freq));
    }
    parameters
        .into_iter()
        .filter_map(|(parameter, value)| Some((parameter, value?)))
        .collect()
}

fn configure_sequencer(
    cluster: &mut Cluster,
    slot: u32,
    index: u32,
    module_type: ModuleType,
    sequencer: &SequencerInstructions,
) -> Result<()> {
    let settings = &sequencer.settings;
    let trigger_changes = get_trigger_config_changes(module_type, settings);
    let mut changes = get_sequencer_config_changes(module_type, settings);
    changes.extend(
        trigger_changes
            .iter()
            .map(|(pointer, value)| (pointer.as_str(), value.clone())),
    );
    cluster.update_sequencer_config(slot, index, &changes)?;
    // A digital output is a marker, which the program sets: no output plays its sequencer.
    let outputs: &[u32] = if settings.channel_name.starts_with(DIGITAL_CHANNEL_PREFIX) {
        &[]
    } else {
        &settings.connected_output_indices
    };
    cluster.set_channel_map(slot, index, &get_channel_map(outputs))?;
    if acquires(module_type) {
        cluster.set_acquisition_channel_map(
            slot,
            index,
            &get_acquisition_channel_map(&settings.connected_input_indices),
        )?;
    }
    Ok(())
}

/// The sequencer's settings as changes to its configuration, by JSON pointer.
fn get_sequencer_config_changes(
    module_type: ModuleType,
    settings: &SequencerSettings,
) -> Vec<(&'static str, Value)> {
    let mut changes = vec![("/awg/0/mixer/en", json!(settings.nco_en))];
    if acquires(module_type) {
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
    changes.extend([
        ("/awg/0/offs_path/0", json!(settings.init_offset_awg_path_i)),
        ("/awg/0/offs_path/1", json!(settings.init_offset_awg_path_q)),
        ("/awg/0/gain_path/0", json!(settings.init_gain_awg_path_i)),
        ("/awg/0/gain_path/1", json!(settings.init_gain_awg_path_q)),
    ]);
    if !is_rf(module_type) {
        changes.push(("/awg/0/real_mode_en", json!(settings.real_mode_enabled)));
    }
    changes.push((SYNC_ENABLED, json!(settings.sync_en)));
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

/// What a sequencer sends to the trigger network and how it counts what it reads from it, as
/// changes to its configuration, by JSON pointer.
fn get_trigger_config_changes(
    module_type: ModuleType,
    settings: &SequencerSettings,
) -> Vec<(String, Value)> {
    let mut changes = Vec::new();
    if acquires(module_type) {
        // Set also when it sends nothing, so that what an earlier run sent is not sent again.
        let map = "/acq/0/th_acq_trg_map";
        changes.push((
            format!("{map}/en"),
            json!(settings.thresholded_acq_trigger_write_en),
        ));
        if let Some(address) = settings.thresholded_acq_trigger_write_address {
            changes.push((format!("{map}/addr"), json!(address)));
            changes.push((
                format!("{map}/inv"),
                json!(settings.thresholded_acq_trigger_write_invert),
            ));
        }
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

/// Which outputs, or inputs, each path of a sequencer is connected to: the first of a
/// pair to path 0, the second to path 1; the one of a real output to path 0.
fn get_channel_map(connected_indices: &[u32]) -> ChannelMap {
    match connected_indices {
        [first, second] => [vec![*first], vec![*second]],
        [only] => [vec![*only], Vec::new()],
        _ => [Vec::new(), Vec::new()],
    }
}

/// Input 0 is acquired on path I and input 1 on path Q, also when only one is connected, as
/// qblox-scheduler connects them.
fn get_acquisition_channel_map(connected_indices: &[u32]) -> ChannelMap {
    let get_path = |input: u32| -> Vec<u32> {
        connected_indices
            .iter()
            .copied()
            .filter(|index| *index == input)
            .collect()
    };
    [get_path(0), get_path(1)]
}

fn check_status(slot: u32, sequencer: u32, status: &SequencerStatus) -> Result<()> {
    if status.status == SequencerStatuses::Error {
        return Err(Error::new(
            ErrorKind::Instrument,
            format!(
                "sequencer {sequencer} of the module in slot {slot} stopped on an error: {}",
                serde_json::to_string(status).unwrap_or_default()
            ),
        ));
    }
    Ok(())
}

fn is_rf(module_type: ModuleType) -> bool {
    matches!(module_type, ModuleType::QcmRf | ModuleType::QrmRf)
}

fn acquires(module_type: ModuleType) -> bool {
    matches!(module_type, ModuleType::Qrm | ModuleType::QrmRf)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::compile::TriggerReadSettings;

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
