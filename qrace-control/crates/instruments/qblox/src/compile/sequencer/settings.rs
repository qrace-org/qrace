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

//! The settings of a sequencer and of its acquisitions.

use rfqontrol_error::{Error, ErrorKind, Result};

use super::acquisitions::get_acquisition_order;
use super::{Data, Group, MAX_THRESHOLD, MAX_TRACE_LENGTH, SequencerInput, get_error};
use crate::compile::assign::{
    Sequencer, get_connected_input_indices, get_connected_output_indices, get_port_clock, is_rf,
};
use crate::compile::instructions::{
    AcquisitionMapping, AcquisitionProtocol, BinMode, SequencerSettings,
};
use crate::compile::is_within;
use crate::compile::operations::{Acquisition, Operation, OperationKind};
use crate::config::{ChannelKind, ModuleType, RfOutputMode, SequencerOptions, SidebandCalibration};

/// The settings that do not depend on what the sequencer acquires.
pub(super) fn get_settings(input: &SequencerInput) -> Result<SequencerSettings> {
    let sequencer = input.sequencer;
    let key = get_port_clock(&sequencer.port, &sequencer.clock);
    let sequencer_options = input.options.sequencer_options.get(&key);
    let get_fraction = |value: Option<f64>, default: f64, name: &str| {
        let value = value.unwrap_or(default);
        if !is_within(value, 1.0) {
            return Err(get_error(
                sequencer,
                format!("'{name}' is {value}; it is between -1 and 1"),
            ));
        }
        Ok(value)
    };
    let mixer_corrections = input.options.mixer_corrections.get(&key);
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
    if input.options.digitization_thresholds.contains_key(&key) {
        return Err(get_error(
            sequencer,
            format!(
                "the hardware options set 'digitization_thresholds' for it, which is of an \
                 input of a QTM; the port is wired to a {}",
                sequencer.module_type
            ),
        ));
    }
    let nco_prop_delay_comp = input.options.nco_prop_delay_comp.get(&key).copied();
    if let Some(delay) = nco_prop_delay_comp
        && !(-50..=109).contains(&delay)
    {
        return Err(get_error(
            sequencer,
            format!("'nco_prop_delay_comp' is {delay} ns; it is between -50 and 109"),
        ));
    }

    let write_address = input
        .feedback
        .get_write_address(&sequencer.port, &sequencer.clock);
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
        init_offset_awg_path_i: get_fraction(
            sequencer_options.and_then(|options| options.init_offset_awg_path_i),
            0.0,
            "init_offset_awg_path_I",
        )?,
        init_offset_awg_path_q: get_fraction(
            sequencer_options.and_then(|options| options.init_offset_awg_path_q),
            0.0,
            "init_offset_awg_path_Q",
        )?,
        init_gain_awg_path_i: get_fraction(
            sequencer_options.and_then(|options| options.init_gain_awg_path_i),
            1.0,
            "init_gain_awg_path_I",
        )?,
        init_gain_awg_path_q: get_fraction(
            sequencer_options.and_then(|options| options.init_gain_awg_path_q),
            1.0,
            "init_gain_awg_path_Q",
        )?,
        real_mode_enabled: false,
        ttl_acq_input_select: None,
        ttl_acq_threshold: get_ttl_threshold(sequencer, sequencer_options)?,
        ttl_acq_auto_bin_incr_en: None,
        mixer_corr_phase_offset_degree: phase_error,
        mixer_corr_gain_ratio: amp_ratio,
        auto_sideband_cal,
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
            // A count has a window of its own length, and is of the one input that is wired.
            let is_distribution = settings.ttl_acq_auto_bin_incr_en == Some(true);
            settings.ttl_acq_auto_bin_incr_en =
                Some(is_distribution || acquisition.is_distribution);
            settings.ttl_acq_input_select = settings.connected_input_indices.first().copied();
            continue;
        }
        let length = u32::try_from(acquisition.duration).map_err(|_| {
            Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "the acquisition '{}' lasts {} ns, which is too long",
                    acquisition.label, acquisition.duration
                ),
            )
        })?;
        match settings.integration_length_acq {
            Some(previous) if previous != length => {
                return Err(Error::new(
                    ErrorKind::InvalidInput,
                    format!(
                        "the acquisition '{}' lasts {length} ns and another {previous} ns; the \
                         acquisitions on one port and clock all last the same",
                        acquisition.label
                    ),
                ));
            }
            _ => settings.integration_length_acq = Some(length),
        }
        if acquisition.protocol == AcquisitionProtocol::Trace {
            trace_count += 1;
            if acquisition.duration > MAX_TRACE_LENGTH {
                return Err(Error::new(
                    ErrorKind::InvalidInput,
                    format!(
                        "the trace '{}' lasts {} ns; a trace holds {MAX_TRACE_LENGTH} ns",
                        acquisition.label, acquisition.duration
                    ),
                ));
            }
        }
        if acquisition.protocol != AcquisitionProtocol::ThresholdedIqIntegration {
            continue;
        }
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
    }
    if trace_count > 1 {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            "it records more than one trace; a port and clock takes one in a schedule".to_owned(),
        ));
    }
    Ok(())
}

pub(super) fn get_acquisition_mapping(
    operations: &[Operation],
    data: &[Data],
    groups: &[Group],
) -> Vec<AcquisitionMapping> {
    let mut positions = vec![0; groups.len()];
    get_acquisition_order(operations)
        .into_iter()
        .filter_map(|index| match (&operations[index].kind, &data[index]) {
            (OperationKind::Acquisition(acquisition), Data::Acquisition { group, index, .. }) => {
                Some((acquisition, *group, *index))
            }
            _ => None,
        })
        .map(|(acquisition, group, index)| {
            let Some(group) = group else {
                return AcquisitionMapping {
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
                };
            };
            let position = positions[group];
            positions[group] += 1;
            let is_appended = groups[group].is_appended;
            AcquisitionMapping {
                acq_label: acquisition.label.clone(),
                protocol: acquisition.protocol,
                qblox_acq_index: index,
                bin_mode: if is_appended {
                    BinMode::Append
                } else {
                    BinMode::Average
                },
                qblox_acq_bin: groups[group].bin_offset + position,
                bins_per_repetition: if is_appended { groups[group].count } else { 0 },
                count_threshold: acquisition.count_threshold,
            }
        })
        .collect()
}
