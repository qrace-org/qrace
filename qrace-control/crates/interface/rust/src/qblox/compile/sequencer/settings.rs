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

//! The settings of a sequencer and of its acquisitions.

use crate::error::{Error, ErrorKind, Result};

use super::acquisitions::get_acquisition_order;
use super::{Data, Group, MAX_THRESHOLD, MAX_TRACE_LENGTH, SequencerInput, get_error};
use crate::qblox::compile::assign::{
    Sequencer, get_connected_input_indices, get_connected_output_indices, get_port_clock, is_rf,
};
use crate::qblox::compile::instructions::{
    AcquisitionMapping, AcquisitionProtocol, BinMode, SequencerSettings,
};
use crate::qblox::compile::is_within;
use crate::qblox::compile::operations::{Acquisition, Operation, OperationKind};
use crate::qblox::config::{
    ChannelKind, ModuleType, RfOutputMode, SequencerOptions, SidebandCalibration,
};

/// The settings that do not depend on what the sequencer acquires.
pub(super) fn get_settings(input: &SequencerInput) -> Result<SequencerSettings> {
    let sequencer = input.sequencer;
    let key = get_port_clock(&sequencer.port, &sequencer.clock);
    let sequencer_options = input.options.sequencer_options.get(&key);
    let mixer = get_mixer_settings(input, &key)?;
    check_has_no_digitization_thresholds(input, &key)?;
    let nco_prop_delay_comp = get_nco_delay(input, &key)?;

    let write_address = input
        .feedback
        .get_write_address(&sequencer.port, &sequencer.clock);
    let [offset_i, offset_q, gain_i, gain_q] = get_initial_values(sequencer, sequencer_options)?;
    Ok(SequencerSettings {
        port: sequencer.port.clone(),
        clock: sequencer.clock.clone(),
        sync_en: true,
        channel_name: sequencer.channel.name.clone(),
        channel_name_measure: sequencer
            .channel_measure
            .as_ref()
            .map(|channel| channel.name.clone()),
        connected_output_indices: get_connected_output_indices(sequencer),
        connected_input_indices: get_connected_input_indices(sequencer),
        default_markers: get_default_markers(sequencer, input.rf_output_mode),
        nco_en: input.modulation.nco_en,
        modulation_freq: input.modulation.modulation_freq,
        init_offset_awg_path_i: offset_i,
        init_offset_awg_path_q: offset_q,
        init_gain_awg_path_i: gain_i,
        init_gain_awg_path_q: gain_q,
        real_mode_enabled: false,
        ttl_acq_input_select: None,
        ttl_acq_threshold: get_ttl_threshold(sequencer, sequencer_options)?,
        ttl_acq_auto_bin_incr_en: None,
        mixer_corr_phase_offset_degree: mixer.phase_error,
        mixer_corr_gain_ratio: mixer.amp_ratio,
        auto_sideband_cal: mixer.auto_sideband_cal,
        integration_length_acq: None,
        thresholded_acq_threshold: None,
        thresholded_acq_rotation: None,
        thresholded_acq_trigger_write_en: write_address.is_some(),
        thresholded_acq_trigger_write_address: write_address,
        thresholded_acq_trigger_write_invert: false,
        thresholded_acq_trigger_read_settings: input
            .feedback
            .get_read_settings(&sequencer.port, &sequencer.clock),
        nco_prop_delay_comp,
        timetag: None,
    })
}

/// How the sequencer corrects its mixer, as the hardware options give it.
struct MixerSettings {
    amp_ratio: Option<f64>,
    /// Degrees.
    phase_error: Option<f64>,
    auto_sideband_cal: SidebandCalibration,
}

/// The mixer corrections of the port and clock that `key` names, checked.
fn get_mixer_settings(input: &SequencerInput, key: &str) -> Result<MixerSettings> {
    let sequencer = input.sequencer;
    let mixer_corrections = input.options.mixer_corrections.get(key);
    let amp_ratio = mixer_corrections.and_then(|corrections| corrections.amp_ratio);
    if let Some(amp_ratio) = amp_ratio
        && !(0.5..=2.0).contains(&amp_ratio)
    {
        return Err(get_error(
            sequencer,
            format!("'amp_ratio' is {amp_ratio}; it is between 0.5 and 2"),
        ));
    }
    let phase_error = mixer_corrections.and_then(|corrections| corrections.phase_error);
    if let Some(phase_error) = phase_error
        && !(-45.0..=45.0).contains(&phase_error)
    {
        return Err(get_error(
            sequencer,
            format!("'phase_error' is {phase_error} degrees; it is between -45 and 45"),
        ));
    }
    // Whether it is on an RF module is checked with the settings of the module.
    let auto_sideband_cal = mixer_corrections
        .map(|corrections| corrections.auto_sideband_cal)
        .unwrap_or_default();
    if auto_sideband_cal != SidebandCalibration::Off
        && (amp_ratio.is_some() || phase_error.is_some())
    {
        return Err(get_error(
            sequencer,
            "it has both an 'auto_sideband_cal' and an 'amp_ratio' or 'phase_error' in \
             'mixer_corrections'; the calibration sets the two. Leave out one or the other"
                .to_owned(),
        ));
    }
    Ok(MixerSettings {
        amp_ratio,
        phase_error,
        auto_sideband_cal,
    })
}

/// Refuses the thresholds of an input of a QTM.
fn check_has_no_digitization_thresholds(input: &SequencerInput, key: &str) -> Result<()> {
    if input.options.digitization_thresholds.contains_key(key) {
        return Err(get_error(
            input.sequencer,
            format!(
                "the hardware options set 'digitization_thresholds' for it, which is of an \
                 input of a QTM; the port is wired to a {}",
                input.sequencer.module_type
            ),
        ));
    }
    Ok(())
}

/// Nanoseconds the oscillator makes up for, if the hardware options give them.
fn get_nco_delay(input: &SequencerInput, key: &str) -> Result<Option<i64>> {
    let nco_prop_delay_comp = input.options.nco_prop_delay_comp.get(key).copied();
    if let Some(delay) = nco_prop_delay_comp
        && !(-50..=109).contains(&delay)
    {
        return Err(get_error(
            input.sequencer,
            format!("'nco_prop_delay_comp' is {delay} ns; it is between -50 and 109"),
        ));
    }
    Ok(nco_prop_delay_comp)
}

/// What the offsets of paths I and Q and then their gains start at.
fn get_initial_values(
    sequencer: &Sequencer,
    options: Option<&SequencerOptions>,
) -> Result<[f64; 4]> {
    // `name` is the option's, for the error.
    let check = |value: f64, name: &str| {
        if !is_within(value, 1.0) {
            return Err(get_error(
                sequencer,
                format!("'{name}' is {value}; it is between -1 and 1"),
            ));
        }
        Ok(value)
    };
    let Some(options) = options else {
        return Ok([0.0, 0.0, 1.0, 1.0]);
    };
    let offset_i = options.init_offset_awg_path_i.unwrap_or(0.0);
    let offset_q = options.init_offset_awg_path_q.unwrap_or(0.0);
    let gain_i = options.init_gain_awg_path_i.unwrap_or(1.0);
    let gain_q = options.init_gain_awg_path_q.unwrap_or(1.0);
    Ok([
        check(offset_i, "init_offset_awg_path_I")?,
        check(offset_q, "init_offset_awg_path_Q")?,
        check(gain_i, "init_gain_awg_path_I")?,
        check(gain_q, "init_gain_awg_path_Q")?,
    ])
}

/// The markers that switch on the output of an RF module the sequencer plays on.
pub(super) fn get_default_markers(sequencer: &Sequencer, mode: RfOutputMode) -> u32 {
    if mode == RfOutputMode::On {
        get_output_switches(sequencer)
    } else {
        0
    }
}

/// The markers that are the switches of the outputs of an RF module a sequencer plays on.
pub(super) fn get_output_switches(sequencer: &Sequencer) -> u32 {
    if !is_rf(sequencer.module_type) {
        return 0;
    }
    match (
        sequencer.module_type,
        sequencer.channel.kind,
        sequencer.channel.index,
    ) {
        // A marker is set with both outputs of a QCM_RF switched on, and that of a QRM_RF.
        (ModuleType::QcmRf, ChannelKind::DigitalOutput, _) => 0b0011,
        (ModuleType::QrmRf, ChannelKind::DigitalOutput, _) => 0b0010,
        (ModuleType::QcmRf, ChannelKind::ComplexOutput, 0) => 0b0001,
        (ModuleType::QcmRf, ChannelKind::ComplexOutput, 1) | (ModuleType::QrmRf, _, 0) => 0b0010,
        _ => 0,
    }
}

/// What an input rises above to be a trigger, if the options give it.
pub(super) fn get_ttl_threshold(
    sequencer: &Sequencer,
    options: Option<&SequencerOptions>,
) -> Result<Option<f64>> {
    let Some(threshold) = options.and_then(|options| options.ttl_acq_threshold) else {
        return Ok(None);
    };
    if sequencer.module_type != ModuleType::Qrm {
        return Err(get_error(
            sequencer,
            format!(
                "'ttl_acq_threshold' is for a port on a QRM, which counts triggers; this is a {}",
                sequencer.module_type
            ),
        ));
    }
    if !is_within(threshold, 1.0) {
        return Err(get_error(
            sequencer,
            format!("'ttl_acq_threshold' is {threshold}; it is between -1 and 1"),
        ));
    }
    Ok(Some(threshold))
}

/// Sets the integration length, and the threshold and rotation, all acquisitions share.
pub(super) fn set_acquisition_settings(
    settings: &mut SequencerSettings,
    acquisitions: &[&Acquisition],
) -> Result<()> {
    let mut trace_count = 0;
    for acquisition in acquisitions {
        if acquisition.is_count() {
            set_count_settings(settings, acquisition);
            continue;
        }
        let length = set_integration_length(settings, acquisition)?;
        if acquisition.protocol == AcquisitionProtocol::Trace {
            trace_count += 1;
            check_trace_length(acquisition)?;
        }
        if acquisition.protocol == AcquisitionProtocol::ThresholdedIqIntegration {
            set_threshold(settings, acquisition, length)?;
        }
    }
    if trace_count > 1 {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            "it records more than one trace; a port and clock takes one in a schedule".to_owned(),
        ));
    }
    Ok(())
}

/// Sets what a count of triggers takes. A count has a window of its own length, and is of the
/// one input that is wired.
fn set_count_settings(settings: &mut SequencerSettings, acquisition: &Acquisition) {
    let is_distribution = settings.ttl_acq_auto_bin_incr_en == Some(true);
    settings.ttl_acq_auto_bin_incr_en = Some(is_distribution || acquisition.is_distribution);
    settings.ttl_acq_input_select = settings.connected_input_indices.first().copied();
}

/// Sets how long the acquisitions integrate, which is the same for all, and returns it in
/// nanoseconds.
fn set_integration_length(
    settings: &mut SequencerSettings,
    acquisition: &Acquisition,
) -> Result<u32> {
    let Ok(length) = u32::try_from(acquisition.duration) else {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "the acquisition '{}' lasts {} ns, which is too long",
                acquisition.label, acquisition.duration
            ),
        ));
    };
    match settings.integration_length_acq {
        Some(previous) if previous != length => Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "the acquisition '{}' lasts {length} ns and another {previous} ns; the \
                 acquisitions on one port and clock all last the same",
                acquisition.label
            ),
        )),
        _ => {
            settings.integration_length_acq = Some(length);
            Ok(length)
        }
    }
}

/// Refuses a trace that is longer than the scope holds.
fn check_trace_length(acquisition: &Acquisition) -> Result<()> {
    if acquisition.duration > MAX_TRACE_LENGTH {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "the trace '{}' lasts {} ns; a trace holds {MAX_TRACE_LENGTH} ns",
                acquisition.label, acquisition.duration
            ),
        ));
    }
    Ok(())
}

/// Sets the threshold and the rotation of a thresholded integration of `length` nanoseconds,
/// which all of them share.
fn set_threshold(
    settings: &mut SequencerSettings,
    acquisition: &Acquisition,
    length: u32,
) -> Result<()> {
    if !(0.0..=360.0).contains(&acquisition.rotation) {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "the acquisition '{}' has an 'acq_rotation' of {} degrees; it is between 0 and 360",
                acquisition.label, acquisition.rotation
            ),
        ));
    }
    let threshold = acquisition.threshold * f64::from(length);
    if !is_within(threshold, MAX_THRESHOLD) {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "the acquisition '{}' has an 'acq_threshold' of {}, which over {length} ns is \
                 {threshold}; that is between -{MAX_THRESHOLD} and {MAX_THRESHOLD}",
                acquisition.label, acquisition.threshold
            ),
        ));
    }
    let is_same = settings
        .thresholded_acq_rotation
        .is_none_or(|rotation| rotation == acquisition.rotation)
        && settings
            .thresholded_acq_threshold
            .is_none_or(|previous| previous == threshold);
    if !is_same {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "the acquisition '{}' has another threshold or rotation than one before it; the \
                 thresholded acquisitions on one port and clock share them",
                acquisition.label
            ),
        ));
    }
    settings.thresholded_acq_rotation = Some(acquisition.rotation);
    settings.thresholded_acq_threshold = Some(threshold);
    Ok(())
}

/// Where each acquisition is found in what the sequencer acquired, in the order they are done.
pub(super) fn get_acquisition_mapping(
    operations: &[Operation],
    data: &[Data],
    groups: &[Group],
) -> Vec<AcquisitionMapping> {
    // How many bins of each group are mapped so far.
    let mut positions = vec![0; groups.len()];
    let mut mappings = Vec::new();
    for operation_index in get_acquisition_order(operations) {
        let (OperationKind::Acquisition(acquisition), Data::Acquisition { group, index, .. }) =
            (&operations[operation_index].kind, &data[operation_index])
        else {
            continue;
        };
        let mapping = match *group {
            Some(group) => {
                let position = positions[group];
                positions[group] += 1;
                get_group_mapping(acquisition, *index, &groups[group], position)
            }
            None => get_own_mapping(acquisition, *index),
        };
        mappings.push(mapping);
    }
    mappings
}

/// The mapping of the acquisition that is `position` bins into its group.
fn get_group_mapping(
    acquisition: &Acquisition,
    index: u32,
    group: &Group,
    position: u32,
) -> AcquisitionMapping {
    AcquisitionMapping {
        acq_label: acquisition.label.clone(),
        protocol: acquisition.protocol,
        qblox_acq_index: index,
        bin_mode: if group.is_appended {
            BinMode::Append
        } else {
            BinMode::Average
        },
        qblox_acq_bin: group.bin_offset + position,
        bins_per_repetition: if group.is_appended { group.count } else { 0 },
        count_threshold: acquisition.count_threshold,
    }
}

/// The mapping of a trace or a distribution, which has an acquisition of its own.
fn get_own_mapping(acquisition: &Acquisition, index: u32) -> AcquisitionMapping {
    AcquisitionMapping {
        acq_label: acquisition.label.clone(),
        protocol: acquisition.protocol,
        qblox_acq_index: index,
        bin_mode: if acquisition.is_distribution {
            BinMode::Distribution
        } else {
            BinMode::Average
        },
        qblox_acq_bin: 0,
        bins_per_repetition: 0,
        count_threshold: None,
    }
}
