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

//! One sequencer's program, waveforms, weights, acquisitions and settings.

use std::collections::BTreeMap;

use rfqontrol_error::{Error, ErrorKind, Result};
use rfqontrol_schedule::TimedSchedule;

use super::assign::{
    Sequencer, get_connected_input_indices, get_connected_output_indices, get_input,
    get_port_clock, has_acquisitions, is_digital, is_rf,
};
use super::crosstalk::Crosstalk;
use super::distortion::correct_distortion;
use super::feedback::Feedback;
use super::instructions::{
    AcquisitionMapping, AcquisitionProtocol, BinMode, SequencerInstructions, SequencerSettings,
};
use super::is_within;
use super::operations::{
    Acquisition, Operation, OperationKind, Pulse, get_operations, is_parameter,
};
use super::program::{LoopKind, MIN_TIME_BETWEEN_OPERATIONS, Program};
use super::settings::{MAX_NCO_FREQUENCY, Modulation};
use super::stepped::{self, Step};
use super::timetag;
use super::waveforms::{
    MAX_SAMPLE_SIZE_WAVEFORMS, Shape, WaveformStore, check_is_interpolable, get_samples,
    interpolate, normalize,
};
use crate::config::{
    ChannelKind, DistortionCorrection, HardwareConfig, HardwareOptions, ModuleType, RfOutputMode,
    SequencerOptions, SidebandCalibration,
};
use crate::transport::{AcquisitionSpec, Sequence};

const MIN_TIME_BETWEEN_ACQUISITIONS: i64 = 300;
/// The most lines a program has, blank and label lines counted.
const MAX_INSTRUCTIONS_QCM: usize = 16384;
const MAX_INSTRUCTIONS_QRM: usize = 12288;
/// The acquisition every integration of a sequencer is binned in.
const BINNED_ACQUISITION_INDEX: u32 = 0;
/// The bins of a distribution of counts: one for each count up to this.
const DISTRIBUTION_BIN_COUNT: u32 = 4096;
/// The shortest a count of triggers lasts: 4 ns to open its window and 4 ns to close it.
const MIN_COUNT_DURATION: i64 = 2 * MIN_TIME_BETWEEN_OPERATIONS;
/// The most samples a trace holds.
const MAX_TRACE_LENGTH: i64 = 16384;
/// The largest integrated value a threshold is compared with.
const MAX_THRESHOLD: f64 = 16_777_212.0;
const NCO_PHASE_STEPS_PER_DEGREE: f64 = 1e9 / 360.0;
const NCO_FREQUENCY_STEPS_PER_HERTZ: f64 = 4.0;
/// Steps of the 16 bits a gain or offset is written in, for full scale.
const FULL_SCALE: f64 = 32768.0;

/// What a sequencer is compiled from.
pub(crate) struct SequencerInput<'a> {
    pub(crate) schedule: &'a TimedSchedule,
    pub(crate) sequencer: &'a Sequencer,
    pub(crate) config: &'a HardwareConfig,
    pub(crate) options: &'a HardwareOptions,
    pub(crate) modulation: Modulation,
    /// Nanoseconds the sequencer starts after the earliest one.
    pub(crate) latency: i64,
    /// When an RF module's outputs are switched on.
    pub(crate) rf_output_mode: RfOutputMode,
    pub(crate) feedback: &'a Feedback,
    pub(crate) crosstalk: &'a Crosstalk,
}

/// What generating an operation's data gives, for writing its instructions.
enum Data {
    None,
    Pulse {
        gain_i: f64,
        gain_q: f64,
        index_i: Option<u32>,
        index_q: Option<u32>,
    },
    Acquisition {
        /// The indices of the weights of a weighted integration.
        weights: Option<(u32, u32)>,
        /// The position of its group, or `None` for a trace and for a distribution of counts.
        group: Option<usize>,
        /// The acquisition of the sequencer it is stored in.
        index: u32,
    },
}

/// Integrations whose bins a register counts: those averaged over the repetitions, or those
/// that keep every repetition.
struct Group {
    is_appended: bool,
    /// Integrations in one repetition.
    count: u32,
    bin_offset: u32,
    register: u32,
}

pub(crate) fn compile_sequencer(input: &SequencerInput) -> Result<SequencerInstructions> {
    let sequencer = input.sequencer;
    let mut operations = get_operations(
        input.schedule,
        &sequencer.port,
        &sequencer.clock,
        input.feedback,
        input.crosstalk,
    )?;
    let key = get_port_clock(&sequencer.port, &sequencer.clock);
    if let Some(DistortionCorrection::Software(correction)) =
        input.options.distortion_corrections.get(&key)
    {
        correct_distortion(&mut operations, correction)
            .map_err(|error| Error::new(error.kind, get_error(sequencer, error.message).message))?;
    }
    let acquisitions: Vec<&Acquisition> = operations
        .iter()
        .filter_map(|operation| match &operation.kind {
            OperationKind::Acquisition(acquisition) => Some(acquisition),
            _ => None,
        })
        .collect();
    let is_timetag = timetag::is_timetag(sequencer);
    if is_timetag {
        timetag::check_operations(sequencer, &operations)?;
    } else {
        timetag::check_needs_no_timetag(sequencer, &operations)?;
        if !acquisitions.is_empty() && !has_acquisitions(sequencer.module_type) {
            return Err(get_error(
                sequencer,
                format!("it acquires, and a {} has no inputs", sequencer.module_type),
            ));
        }
        check_counts(sequencer, &acquisitions)?;
        check_markers(sequencer, &operations, input.rf_output_mode)?;
    }

    // Those with a bin for each time they are done share the first acquisition; a trace and
    // each label of a distribution have one of their own after it, in the order they come.
    let has_binned = acquisitions
        .iter()
        .any(|acquisition| acquisition.is_binned());
    let mut next_index = BINNED_ACQUISITION_INDEX + u32::from(has_binned);
    let mut own_indices: Vec<(&str, u32)> = Vec::new();
    let mut waveforms = WaveformStore::default();
    let mut weights = WaveformStore::default();
    let mut groups: Vec<Group> = Vec::new();
    let mut data = Vec::with_capacity(operations.len());
    let passes = get_passes(&operations).map_err(|error| get_error(sequencer, error.message))?;
    for (operation, passes) in operations.iter().zip(&passes) {
        data.push(match &operation.kind {
            OperationKind::Pulse(pulse) => {
                get_pulse_data(pulse, &mut waveforms).map_err(|error| {
                    get_error(
                        sequencer,
                        format!(
                            "{} at {} ns: {}",
                            pulse.name,
                            operation.time - 4,
                            error.message
                        ),
                    )
                })?
            }
            OperationKind::Acquisition(acquisition) => {
                let index = if acquisition.is_binned() {
                    BINNED_ACQUISITION_INDEX
                } else if let Some((_, index)) = own_indices
                    .iter()
                    .find(|(label, _)| *label == acquisition.label)
                {
                    *index
                } else {
                    own_indices.push((&acquisition.label, next_index));
                    next_index += 1;
                    next_index - 1
                };
                get_acquisition_data(acquisition, *passes, index, &mut weights, &mut groups)
                    .map_err(|error| get_error(sequencer, error.message))?
            }
            _ => Data::None,
        });
    }
    let real_mode_enabled =
        sequencer.channel.kind == ChannelKind::RealOutput && has_path_q_output(&operations);
    for (store, what) in [(&waveforms, "waveforms"), (&weights, "weights")] {
        if store.get_sample_count() > MAX_SAMPLE_SIZE_WAVEFORMS {
            return Err(get_error(
                sequencer,
                format!(
                    "its {what} take {} samples; a sequencer stores {MAX_SAMPLE_SIZE_WAVEFORMS}",
                    store.get_sample_count()
                ),
            ));
        }
    }

    let mut bin_count = 0;
    for group in &mut groups {
        group.bin_offset = bin_count;
        let repetitions = if group.is_appended {
            input.schedule.repetitions
        } else {
            1
        };
        bin_count = group
            .count
            .checked_mul(repetitions)
            .and_then(|bins| bins.checked_add(bin_count))
            .ok_or_else(|| {
                get_error(
                    sequencer,
                    "it acquires more bins than can be counted".to_owned(),
                )
            })?;
    }
    let settings = if is_timetag {
        timetag::get_settings(input, &operations)?
    } else {
        let mut settings = get_settings(input)?;
        settings.real_mode_enabled = real_mode_enabled;
        set_acquisition_settings(&mut settings, &acquisitions)
            .map_err(|error| get_error(sequencer, error.message))?;
        settings
    };

    let program = write_program(input, &settings, &operations, &data, &mut groups)?;

    let mut acquisition_specs = BTreeMap::new();
    if !groups.is_empty() {
        acquisition_specs.insert(
            BINNED_ACQUISITION_INDEX.to_string(),
            AcquisitionSpec {
                num_bins: bin_count,
                index: Some(BINNED_ACQUISITION_INDEX),
            },
        );
    }
    for (operation, data) in operations.iter().zip(&data) {
        let (OperationKind::Acquisition(acquisition), Data::Acquisition { index, .. }) =
            (&operation.kind, data)
        else {
            continue;
        };
        if acquisition.is_binned() {
            continue;
        }
        let num_bins = if acquisition.is_distribution {
            DISTRIBUTION_BIN_COUNT
        } else {
            1
        };
        acquisition_specs.insert(
            index.to_string(),
            AcquisitionSpec {
                num_bins,
                index: Some(*index),
            },
        );
    }

    Ok(SequencerInstructions {
        settings,
        sequence: Sequence {
            program,
            waveforms: waveforms.get_waveforms(),
            weights: weights.get_waveforms(),
            acquisitions: acquisition_specs,
        },
        acq_hardware_mapping: get_acquisition_mapping(&operations, &data, &groups),
    })
}

/// The gain of each path of a pulse.
fn get_gains(pulse: &Pulse) -> Result<[f64; 2]> {
    match get_pulse_data(pulse, &mut WaveformStore::default())? {
        Data::Pulse { gain_i, gain_q, .. } => Ok([gain_i, gain_q]),
        _ => Ok([0.0, 0.0]),
    }
}

/// Samples a pulse and stores its waveforms.
fn get_pulse_data(pulse: &Pulse, waveforms: &mut WaveformStore) -> Result<Data> {
    let sample_count = usize::try_from(pulse.duration).unwrap_or_default();
    if sample_count == 0 {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            "it has no duration".to_owned(),
        ));
    }
    let samples = get_samples(&pulse.shape, pulse.duration_seconds, sample_count)?;
    let normalized = normalize(&samples).ok_or_else(|| {
        Error::new(
            ErrorKind::InvalidInput,
            "its amplitude is beyond full scale, alone or with what overlaps it added; \
             amplitudes are between -1 and 1"
                .to_owned(),
        )
    })?;
    Ok(Data::Pulse {
        gain_i: normalized.gain_i,
        gain_q: normalized.gain_q,
        index_i: normalized
            .waveform_i
            .map(|waveform| waveforms.add(waveform)),
        index_q: normalized
            .waveform_q
            .map(|waveform| waveforms.add(waveform)),
    })
}

/// Whether anything is played on path Q, as qblox-scheduler tells: by the amplitude a pulse is
/// given, not by its samples. It turns real mode on for a real output that plays such a thing.
///
/// A Gaussian and a DRAG pulse always count, and a square or numerical pulse only with an
/// amplitude that has an imaginary part, so not one with samples that have one.
fn has_path_q_output(operations: &[Operation]) -> bool {
    operations.iter().any(|operation| match &operation.kind {
        OperationKind::Pulse(pulse) => has_path_q(&pulse.shape),
        OperationKind::Offset { path_q, .. } => *path_q != 0.0,
        _ => false,
    })
}

fn has_path_q(shape: &Shape) -> bool {
    match shape {
        Shape::Square { amplitude } | Shape::Numerical { amplitude, .. } => amplitude.im != 0.0,
        Shape::Drag { amplitude, .. } => *amplitude != 0.0,
        Shape::Ramp { .. } | Shape::SoftSquare { .. } => false,
        Shape::Scaled { factor, shape } => factor.im != 0.0 || has_path_q(shape),
    }
}

/// Checks that a digital output holds its marker high and does nothing else, and that no
/// other channel is asked to.
fn check_markers(
    sequencer: &Sequencer,
    operations: &[Operation],
    mode: RfOutputMode,
) -> Result<()> {
    let channel = &sequencer.channel.name;
    for operation in operations {
        match &operation.kind {
            OperationKind::Markers { .. } if is_digital(sequencer) => continue,
            // The marker of an output that is not on throughout switches it on.
            OperationKind::Markers { .. }
                if mode != RfOutputMode::On && get_output_switches(sequencer) != 0 =>
            {
                continue;
            }
            OperationKind::Markers { .. } => {
                return Err(get_error(
                    sequencer,
                    format!(
                        "a MarkerPulse is for a port on a digital output; the port is wired to \
                         '{channel}'"
                    ),
                ));
            }
            OperationKind::Pulse(_)
            | OperationKind::Offset { .. }
            | OperationKind::SteppedOffset { .. }
            | OperationKind::VariableOffset { .. }
            | OperationKind::Acquisition(_) => {}
            _ => continue,
        }
        if is_digital(sequencer) {
            return Err(get_error(
                sequencer,
                format!(
                    "the port is wired to '{channel}', a digital output, which a MarkerPulse \
                     holds high; pulses, offsets and acquisitions are for a complex or a real \
                     channel"
                ),
            ));
        }
    }
    Ok(())
}

/// The bit of the markers that a marker pulse sets: that of a digital output, or the switch of
/// an RF output.
fn get_marker(sequencer: &Sequencer) -> u32 {
    if !is_digital(sequencer) {
        return get_output_switches(sequencer);
    }
    let index = sequencer.channel.index;
    match sequencer.module_type {
        // Bits 0 and 1 switch the outputs on; bit 3 is digital output 0, and bit 2 output 1.
        ModuleType::QcmRf => 0b1000 >> index,
        // Bit 1 switches the output on.
        ModuleType::QrmRf => 0b0100 << index,
        _ => 1 << index,
    }
}

/// Checks that triggers are counted where a sequencer can: on one real input, and either as a
/// distribution or not.
fn check_counts(sequencer: &Sequencer, acquisitions: &[&Acquisition]) -> Result<()> {
    let counts: Vec<&&Acquisition> = acquisitions
        .iter()
        .filter(|acquisition| acquisition.is_count())
        .collect();
    let Some(first) = counts.first() else {
        return Ok(());
    };
    let input = get_input(sequencer);
    if input.is_none_or(|input| input.kind != ChannelKind::RealInput) {
        let wired = input.map_or_else(
            || "no input".to_owned(),
            |input| format!("'{}'", input.name),
        );
        return Err(get_error(
            sequencer,
            format!(
                "'{}' counts triggers, which a QRM does on one real input; the port is wired to \
                 {wired}",
                first.label
            ),
        ));
    }
    if let Some(distribution) = counts.iter().find(|count| count.is_distribution)
        && let Some(other) = counts.iter().find(|count| !count.is_distribution)
    {
        return Err(get_error(
            sequencer,
            format!(
                "'{}' is a TriggerCountDistribution and '{}' another count of triggers; a port \
                 and clock counts in one of the two ways",
                distribution.label, other.label
            ),
        ));
    }
    Ok(())
}

/// Stores an acquisition's weights and counts it in its group.
fn get_acquisition_data(
    acquisition: &Acquisition,
    passes: u32,
    index: u32,
    weights: &mut WaveformStore,
    groups: &mut Vec<Group>,
) -> Result<Data> {
    let what = format!("the acquisition '{}'", acquisition.label);
    if acquisition.duration < MIN_TIME_BETWEEN_OPERATIONS {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "{what} lasts {} ns; an acquisition lasts {MIN_TIME_BETWEEN_OPERATIONS} ns or \
                 longer, and one without weights needs its duration given",
                acquisition.duration
            ),
        ));
    }
    if acquisition.is_count() && acquisition.duration < MIN_COUNT_DURATION {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "{what} lasts {} ns; a count of triggers lasts {MIN_COUNT_DURATION} ns or longer",
                acquisition.duration
            ),
        ));
    }
    let weight_indices = match &acquisition.weights {
        Some((weights_a, weights_b)) => {
            let sample_count = usize::try_from(acquisition.duration).unwrap_or_default();
            let times: Vec<f64> = (0..sample_count).map(|index| index as f64 / 1e9).collect();
            let mut indices = [0; 2];
            for (index, path_weights) in indices.iter_mut().zip([weights_a, weights_b]) {
                if weights_a.len() != weights_b.len() {
                    return Err(Error::new(
                        ErrorKind::InvalidInput,
                        format!(
                            "{what} has {} weights for one path and {} for the other",
                            weights_a.len(),
                            weights_b.len()
                        ),
                    ));
                }
                // The weights are spread evenly over the acquisition.
                let rate = path_weights.len() as f64 / acquisition.duration_seconds;
                let t_samples: Vec<f64> = (0..path_weights.len())
                    .map(|sample| sample as f64 / rate)
                    .collect();
                check_is_interpolable(
                    &t_samples,
                    path_weights.len(),
                    &format!("a path of {what}"),
                )?;
                let sampled = interpolate(&times, &t_samples, path_weights);
                if sampled.iter().any(|weight| !is_within(*weight, 1.0)) {
                    return Err(Error::new(
                        ErrorKind::InvalidInput,
                        format!(
                            "{what} has a weight beyond full scale; weights are between -1 and 1"
                        ),
                    ));
                }
                *index = weights.add(sampled);
            }
            Some((indices[0], indices[1]))
        }
        None => None,
    };
    if acquisition.protocol == AcquisitionProtocol::Trace {
        if passes > 1 {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "{what} is a trace in a loop that the instrument runs: a module records \
                     one trace"
                ),
            ));
        }
        return Ok(Data::Acquisition {
            weights: None,
            group: None,
            index,
        });
    }
    if acquisition.is_distribution {
        return Ok(Data::Acquisition {
            weights: None,
            group: None,
            index,
        });
    }
    // Each trace of times has bins of its own, one after the other, as its windows are in
    // what the scope of the channel records.
    let is_apart = acquisition.protocol == AcquisitionProtocol::TimetagTrace;
    let position = groups
        .iter()
        .position(|group| group.is_appended == acquisition.is_appended && !is_apart)
        .unwrap_or_else(|| {
            groups.push(Group {
                is_appended: acquisition.is_appended,
                count: 0,
                bin_offset: 0,
                register: 0,
            });
            groups.len() - 1
        });
    groups[position].count = groups[position].count.checked_add(passes).ok_or_else(|| {
        Error::new(
            ErrorKind::InvalidInput,
            "it acquires more bins than can be counted",
        )
    })?;
    Ok(Data::Acquisition {
        weights: weight_indices,
        group: Some(position),
        index,
    })
}

/// The settings that do not depend on what the sequencer acquires.
fn get_settings(input: &SequencerInput) -> Result<SequencerSettings> {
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
fn get_default_markers(sequencer: &Sequencer, mode: RfOutputMode) -> u32 {
    if mode == RfOutputMode::On {
        get_output_switches(sequencer)
    } else {
        0
    }
}

/// The markers that are the switches of the outputs of an RF module a sequencer plays on.
fn get_output_switches(sequencer: &Sequencer) -> u32 {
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
fn get_ttl_threshold(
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
fn set_acquisition_settings(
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

fn get_acquisition_mapping(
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

/// How many times each operation is done in one repetition of the schedule: once, or as often
/// as the loops it is in have passes.
fn get_passes(operations: &[Operation]) -> Result<Vec<u32>> {
    let mut open: Vec<u32> = Vec::new();
    let mut passes = Vec::with_capacity(operations.len());
    for operation in operations {
        if matches!(operation.kind, OperationKind::RepeatEnd) {
            open.pop();
        }
        let count = open.iter().try_fold(1_u32, |count, repetitions| {
            count.checked_mul(*repetitions).ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidInput,
                    "its loops have more passes than can be counted",
                )
            })
        })?;
        passes.push(count);
        if let OperationKind::RepeatBegin { repetitions, .. } = operation.kind {
            open.push(repetitions);
        }
    }
    Ok(passes)
}

/// The positions of the acquisitions in the order they are done in one repetition: one in a
/// loop once for each pass.
fn get_acquisition_order(operations: &[Operation]) -> Vec<usize> {
    let mut open: Vec<(u32, Vec<usize>)> = vec![(1, Vec::new())];
    for (index, operation) in operations.iter().enumerate() {
        match operation.kind {
            OperationKind::RepeatBegin { repetitions, .. } => open.push((repetitions, Vec::new())),
            OperationKind::RepeatEnd if open.len() > 1 => {
                let (repetitions, pass) = open.pop().unwrap_or_default();
                if let Some((_, outer)) = open.last_mut() {
                    for _ in 0..repetitions {
                        outer.extend(&pass);
                    }
                }
            }
            OperationKind::Acquisition(_) => {
                if let Some((_, pass)) = open.last_mut() {
                    pass.push(index);
                }
            }
            _ => {}
        }
    }
    open.pop().map(|(_, order)| order).unwrap_or_default()
}

fn write_program(
    input: &SequencerInput,
    settings: &SequencerSettings,
    operations: &[Operation],
    data: &[Data],
    groups: &mut [Group],
) -> Result<String> {
    let sequencer = input.sequencer;
    let mut program = Program::new();
    let is_timetag = timetag::is_timetag(sequencer);
    if is_timetag {
        timetag::write_thresholds(&mut program, settings);
    } else {
        let markers = get_default_markers(sequencer, input.rf_output_mode);
        program.emit(
            "set_mrk",
            &[markers.to_string()],
            &format!("set markers to {markers} (init)"),
        );
    }
    let has_conditional = operations
        .iter()
        .any(|operation| matches!(operation.kind, OperationKind::ConditionalBegin { .. }));
    if has_conditional {
        // Count the triggers of the trigger network.
        let args = ["1".to_owned(), MIN_TIME_BETWEEN_OPERATIONS.to_string()];
        program.emit("set_latch_en", &args, "");
    }
    program.emit("wait_sync", &[MIN_TIME_BETWEEN_OPERATIONS.to_string()], "");
    program.emit("upd_param", &[MIN_TIME_BETWEEN_OPERATIONS.to_string()], "");
    for group in groups.iter_mut() {
        group.register = program.allocate_bin_register(group.is_appended)?;
        program.emit(
            "move",
            &[group.bin_offset.to_string(), format!("R{}", group.register)],
            "Initialize acquisition bin_idx for acq. group",
        );
    }
    let latency = input.latency;
    program.auto_wait(
        MIN_TIME_BETWEEN_OPERATIONS + latency,
        false,
        Some(&format!(
            "latency correction of {MIN_TIME_BETWEEN_OPERATIONS} + {latency} ns"
        )),
    )?;

    // The registers of what steps in each loop that is open.
    let mut stepped: Vec<OpenSteps> = Vec::new();
    for (position, (operation, data)) in operations.iter().zip(data).enumerate() {
        let wait = operation.time - program.get_elapsed_time();
        if wait > 0 {
            program
                .auto_wait(wait, true, None)
                .map_err(|error| get_error(sequencer, error.message))?;
        } else if wait < 0
            && operation.kind != OperationKind::Idle
            && !matches!(operation.kind, OperationKind::SteppedWait { .. })
        {
            if let Some(message) = get_short_fault(operations, operation.time) {
                return Err(get_error(sequencer, message));
            }
            let what = if is_parameter(&operation.kind) {
                "a parameter is set"
            } else {
                "an operation starts"
            };
            return Err(get_error(
                sequencer,
                format!(
                    "{what} at {} ns, {} ns before what is ahead of it in the schedule is done; \
                     operations on one port and clock start {MIN_TIME_BETWEEN_OPERATIONS} ns apart or \
                     more, and a parameter is set before what plays at the same time",
                    operation.time - MIN_TIME_BETWEEN_OPERATIONS,
                    -wait
                ),
            ));
        }
        write_stepped(
            &mut program,
            input,
            operations,
            position,
            data,
            &mut stepped,
        )
        .and_then(|is_written| {
            if is_written {
                Ok(())
            } else {
                write_operation(&mut program, input, operation, data, groups)
            }
        })
        .map_err(|error| Error::new(error.kind, get_error(sequencer, error.message).message))?;
    }
    program.emit("stop", &[], "");

    let max_instructions = if is_timetag {
        timetag::MAX_INSTRUCTIONS_QTM
    } else if has_acquisitions(sequencer.module_type) {
        MAX_INSTRUCTIONS_QRM
    } else {
        MAX_INSTRUCTIONS_QCM
    };
    let instruction_count = program.get_instruction_count();
    if instruction_count > max_instructions {
        return Err(get_error(
            sequencer,
            format!(
                "its program is {instruction_count} instructions; a {} holds {max_instructions}",
                sequencer.module_type
            ),
        ));
    }
    Ok(program.get_text())
}

/// The registers of the parameters that step in a loop that is open.
struct OpenSteps {
    passes: u32,
    registers: Vec<stepped::Registers>,
}

/// Writes what the operation at `position` does about parameters that step, and says whether
/// that is all it is.
fn write_stepped(
    program: &mut Program,
    input: &SequencerInput,
    operations: &[Operation],
    position: usize,
    data: &Data,
    open: &mut Vec<OpenSteps>,
) -> Result<bool> {
    let operation = &operations[position];
    let slot = match &operation.kind {
        OperationKind::RepeatBegin {
            repetitions, steps, ..
        } => {
            let registers = steps
                .iter()
                .enumerate()
                .map(|(slot, step)| {
                    write_step(
                        program,
                        input,
                        operations,
                        position,
                        slot,
                        step,
                        *repetitions,
                    )
                })
                .collect::<Result<Vec<_>>>()?;
            open.push(OpenSteps {
                passes: *repetitions,
                registers,
            });
            // The loop itself is written as any other.
            return Ok(false);
        }
        OperationKind::RepeatEnd => {
            let Some(closed) = open.pop() else {
                return Ok(false);
            };
            let mut extra = 0;
            for registers in &closed.registers {
                registers.emit_step(program);
                extra += registers.get_extra_time(closed.passes);
            }
            program.end_stretched_loop(extra)?;
            for registers in closed.registers.iter().rev() {
                registers.free(program);
            }
            return Ok(true);
        }
        OperationKind::Pulse(Pulse {
            step: Some(slot), ..
        })
        | OperationKind::SteppedOffset { slot }
        | OperationKind::SteppedShiftPhase { slot, .. }
        | OperationKind::SteppedFrequency { slot }
        | OperationKind::SteppedWait { slot, .. } => *slot,
        _ => return Ok(false),
    };
    let in_no_loop = || Error::new(ErrorKind::InvalidInput, "a parameter steps in no loop");
    let open = open.last().ok_or_else(in_no_loop)?;
    let registers = open.registers.get(slot).ok_or_else(in_no_loop)?;
    match (&operation.kind, data) {
        (OperationKind::SteppedOffset { .. }, _) => registers.emit_offset(program)?,
        (OperationKind::SteppedShiftPhase { degrees, .. }, _) => {
            registers.emit_phase(program, get_phase_steps(*degrees))?;
        }
        (OperationKind::SteppedFrequency { .. }, _) => registers.emit_frequency(program)?,
        (OperationKind::SteppedWait { duration, .. }, _) => {
            let end = operation.time + duration;
            let first = end - program.get_elapsed_time();
            let least = registers.emit_wait(program, first, open.passes)?;
            program.add_elapsed_time(first);
            program.shorten(first - least);
        }
        (
            OperationKind::Pulse(pulse),
            Data::Pulse {
                index_i, index_q, ..
            },
        ) => {
            check_pulse_distance(program)?;
            let name = pulse.name;
            match (index_i.or(*index_q), index_q.or(*index_i)) {
                (Some(first), Some(second)) => {
                    registers.emit_gain(program, name)?;
                    emit_play(program, first, second, pulse);
                }
                _ => emit_silent(program, name),
            }
            program.add_elapsed_time(MIN_TIME_BETWEEN_OPERATIONS);
        }
        _ => return Ok(false),
    }
    Ok(true)
}

/// Gives the registers of a step of the loop that opens at `position` their first values.
fn write_step(
    program: &mut Program,
    input: &SequencerInput,
    operations: &[Operation],
    position: usize,
    slot: usize,
    step: &Step,
    passes: u32,
) -> Result<stepped::Registers> {
    match *step {
        Step::Gain { first, step, full } => {
            // The gain of each path for an amplitude of 1, from that of the largest.
            let mut depth = 0;
            let mut shape = None;
            for operation in &operations[position + 1..] {
                match &operation.kind {
                    OperationKind::RepeatBegin { .. } => depth += 1,
                    OperationKind::RepeatEnd if depth == 0 => break,
                    OperationKind::RepeatEnd => depth -= 1,
                    OperationKind::Pulse(pulse) if depth == 0 && pulse.step == Some(slot) => {
                        shape = Some(pulse);
                        break;
                    }
                    _ => {}
                }
            }
            let gains = shape.map_or(Ok([0.0, 0.0]), get_gains)?;
            let values = gains.map(|gain| {
                let per_amplitude = gain / full * FULL_SCALE;
                (first * per_amplitude, step * per_amplitude)
            });
            stepped::Registers::gain(program, values, passes)
        }
        Step::Frequency { first, step } => {
            let steps_of_step = step * NCO_FREQUENCY_STEPS_PER_HERTZ;
            if (steps_of_step - steps_of_step.round()).abs() > 1e-6 {
                return Err(Error::new(
                    ErrorKind::InvalidInput,
                    format!(
                        "a frequency steps by {step} Hz; it steps by whole quarters of a hertz"
                    ),
                ));
            }
            let last = first + step * f64::from(passes.saturating_sub(1));
            get_frequency_steps(input, Some(last))?;
            let start = get_frequency_steps(input, Some(first))?;
            stepped::Registers::frequency(program, start, to_integer(steps_of_step))
        }
        Step::Phase { first, step } => {
            stepped::Registers::phase(program, get_phase_steps(first), get_phase_steps(step))
        }
        Step::Wait { step } => stepped::Registers::wait(program, step),
    }
}

/// Degrees as steps of 1e-9 turns, less than a turn.
fn get_phase_steps(degrees: f64) -> u32 {
    let steps = to_integer(degrees.rem_euclid(360.0) * NCO_PHASE_STEPS_PER_DEGREE);
    u32::try_from(steps.rem_euclid(1_000_000_000)).unwrap_or_default()
}

/// What `set_freq` takes the clock of the sequencer to a frequency with, or back to its own.
fn get_frequency_steps(input: &SequencerInput, frequency: Option<f64>) -> Result<i64> {
    let clock = &input.sequencer.clock;
    let (Some(modulation_freq), Some(clock_frequency)) = (
        input.modulation.modulation_freq,
        input.schedule.clocks.get(clock),
    ) else {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!("the frequency of the clock '{clock}' is set, and it has none to start from"),
        ));
    };
    let new_frequency = frequency.map_or(modulation_freq, |new| {
        modulation_freq + new - clock_frequency
    });
    if !is_within(new_frequency, MAX_NCO_FREQUENCY) {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "setting the clock '{clock}' to {} takes the sequencer to {new_frequency} Hz; \
                 it reaches -{MAX_NCO_FREQUENCY} Hz to {MAX_NCO_FREQUENCY} Hz",
                frequency.map_or_else(
                    || "its own frequency".to_owned(),
                    |frequency| format!("{frequency} Hz")
                )
            ),
        ));
    }
    Ok(to_integer(new_frequency * NCO_FREQUENCY_STEPS_PER_HERTZ))
}

fn check_pulse_distance(program: &mut Program) -> Result<()> {
    let elapsed_time = program.get_elapsed_time();
    if let Some(last) = program.time_last_pulse
        && elapsed_time - last < MIN_TIME_BETWEEN_OPERATIONS
    {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "a pulse starts at {} ns and the one before it at {} ns; pulses start \
                 {MIN_TIME_BETWEEN_OPERATIONS} ns apart or more",
                elapsed_time - MIN_TIME_BETWEEN_OPERATIONS,
                last - MIN_TIME_BETWEEN_OPERATIONS
            ),
        ));
    }
    program.time_last_pulse = Some(elapsed_time);
    Ok(())
}

fn emit_play(program: &mut Program, first: u32, second: u32, pulse: &Pulse) {
    program.emit(
        "play",
        &[
            first.to_string(),
            second.to_string(),
            MIN_TIME_BETWEEN_OPERATIONS.to_string(),
        ],
        &format!("play {} ({} ns)", pulse.name, pulse.duration),
    );
}

fn emit_silent(program: &mut Program, name: &str) {
    program.emit(
        "upd_param",
        &[MIN_TIME_BETWEEN_OPERATIONS.to_string()],
        &format!("{name} has too low amplitude to be played, updating parameters instead"),
    );
}

fn write_operation(
    program: &mut Program,
    input: &SequencerInput,
    operation: &Operation,
    data: &Data,
    groups: &[Group],
) -> Result<()> {
    let elapsed_time = program.get_elapsed_time();
    match (&operation.kind, data) {
        (OperationKind::LoopBegin { repetitions }, _) => {
            program.begin_loop(*repetitions, LoopKind::Repetition)?;
        }
        (
            OperationKind::RepeatBegin {
                repetitions,
                is_swept,
                ..
            },
            _,
        ) => {
            let kind = if *is_swept {
                LoopKind::Swept
            } else {
                LoopKind::Counted
            };
            program.begin_loop(*repetitions, kind)?;
        }
        (OperationKind::LoopEnd | OperationKind::RepeatEnd, _) => program.end_loop()?,
        (OperationKind::Assign { variable, value }, _) => program.assign(*variable, *value)?,
        (OperationKind::AddToVariable { variable, amount }, _) => {
            program.add_to_variable(*variable, *amount)?;
        }
        (OperationKind::VariableOffset { variable }, _) => {
            program.emit_variable_offset(*variable, "setting offset for VoltageOffset")?;
        }
        (OperationKind::ClearOffset, _) => {
            let args = ["0".to_owned(), "0".to_owned()];
            program.emit("set_awg_offs", &args, "setting offset for VoltageOffset");
        }
        (OperationKind::Idle, _) => {}
        (OperationKind::ConditionalBegin { mask, operator }, _) => {
            program.begin_conditional(*mask, *operator)?;
        }
        (OperationKind::ConditionalEnd, _) => program.end_conditional()?,
        (OperationKind::LatchReset, _) => {
            program.emit(
                "latch_rst",
                &[MIN_TIME_BETWEEN_OPERATIONS.to_string()],
                "reset trigger count",
            );
            program.add_elapsed_time(MIN_TIME_BETWEEN_OPERATIONS);
        }
        // A QTM has no oscillator to set back.
        (OperationKind::ResetPhase, _) if timetag::is_timetag(input.sequencer) => {}
        (OperationKind::ResetPhase, _) => {
            program.emit("reset_ph", &[], "");
        }
        (OperationKind::Timestamp, _) => {
            program.emit("set_time_ref", &[], "count time tags from here");
        }
        (OperationKind::Markers { is_on, fine_delay }, _)
            if timetag::is_timetag(input.sequencer) =>
        {
            timetag::write_digital(program, *is_on, *fine_delay)?;
        }
        (OperationKind::ShiftPhase { degrees }, _) => {
            if *degrees != 0.0 {
                let steps = to_integer(degrees.rem_euclid(360.0) * NCO_PHASE_STEPS_PER_DEGREE);
                program.emit("set_ph_delta", &[steps.to_string()], "increment nco phase");
            }
        }
        (OperationKind::SetFrequency { frequency }, _) => {
            let steps = get_frequency_steps(input, *frequency)?;
            program.emit("set_freq", &[steps.to_string()], "Update NCO frequency");
        }
        (OperationKind::Offset { path_i, path_q }, _) => {
            let args = [get_steps(*path_i, "offset")?, get_steps(*path_q, "offset")?];
            program.emit("set_awg_offs", &args, "setting offset for VoltageOffset");
        }
        (OperationKind::Markers { is_on, .. }, _) => {
            let default = get_default_markers(input.sequencer, input.rf_output_mode);
            let (markers, what) = if *is_on {
                (default | get_marker(input.sequencer), "marker pulse")
            } else {
                (default, "default, marker pulse")
            };
            program.emit(
                "set_mrk",
                &[markers.to_string()],
                &format!("set markers to {markers} ({what})"),
            );
        }
        (OperationKind::UpdateParameters, _) => {
            program.emit("upd_param", &[MIN_TIME_BETWEEN_OPERATIONS.to_string()], "");
            program.add_elapsed_time(MIN_TIME_BETWEEN_OPERATIONS);
        }
        (
            OperationKind::Pulse(pulse),
            Data::Pulse {
                gain_i,
                gain_q,
                index_i,
                index_q,
            },
        ) => {
            check_pulse_distance(program)?;
            let name = pulse.name;
            match (index_i.or(*index_q), index_q.or(*index_i)) {
                (Some(first), Some(second)) => {
                    let gains = [get_steps(*gain_i, "gain")?, get_steps(*gain_q, "gain")?];
                    program.emit("set_awg_gain", &gains, &format!("setting gain for {name}"));
                    emit_play(program, first, second, pulse);
                }
                _ => emit_silent(program, name),
            }
            program.add_elapsed_time(MIN_TIME_BETWEEN_OPERATIONS);
        }
        (
            OperationKind::Acquisition(acquisition),
            Data::Acquisition {
                weights,
                group,
                index,
            },
        ) => {
            program.set_acquisition_time(elapsed_time, MIN_TIME_BETWEEN_ACQUISITIONS)?;
            let group = group.map(|group| &groups[group]);
            if timetag::is_timetag(input.sequencer) {
                let register = group.map(|group| group.register);
                timetag::write_acquisition(program, acquisition, register, *index)?;
            } else if acquisition.is_count() {
                write_count(program, acquisition, group, *index);
            } else {
                write_acquisition(program, acquisition, *weights, group, *index)?;
            }
        }
        (
            OperationKind::SteppedOffset { .. }
            | OperationKind::SteppedShiftPhase { .. }
            | OperationKind::SteppedFrequency { .. }
            | OperationKind::SteppedWait { .. },
            _,
        ) => {
            debug_assert!(false, "{operation:?} is written as it steps");
        }
        (OperationKind::Pulse(_) | OperationKind::Acquisition(_), _) => {
            // Data is generated for every pulse and acquisition before the program is written.
            debug_assert!(false, "{operation:?} has no data");
        }
    }
    Ok(())
}

fn write_acquisition(
    program: &mut Program,
    acquisition: &Acquisition,
    weights: Option<(u32, u32)>,
    group: Option<&Group>,
    index: u32,
) -> Result<()> {
    let duration = MIN_TIME_BETWEEN_OPERATIONS.to_string();
    let index = index.to_string();
    let Some(group) = group else {
        // A trace has one bin.
        program.emit("acquire", &[index, "0".to_owned(), duration], "");
        program.add_elapsed_time(MIN_TIME_BETWEEN_OPERATIONS);
        return Ok(());
    };
    let bin_register = format!("R{}", group.register);
    let increment = [bin_register.clone(), "1".to_owned(), bin_register.clone()];
    let label = &acquisition.label;
    match weights {
        Some((weights_a, weights_b)) => {
            let register_a = program.allocate_register()?;
            let register_b = program.allocate_register()?;
            let (name_a, name_b) = (format!("R{register_a}"), format!("R{register_b}"));
            program.emit_blank_line();
            program.emit(
                "move",
                &[weights_a.to_string(), name_a.clone()],
                &format!("Store idx of acq I wave in {name_a}"),
            );
            program.emit(
                "move",
                &[weights_b.to_string(), name_b.clone()],
                &format!("Store idx of acq Q wave in {name_b}."),
            );
            program.emit(
                "acquire_weighed",
                &[index, bin_register.clone(), name_a, name_b, duration],
                &format!("Store acq in acq_label:{label}, bin_idx:{bin_register}"),
            );
            program.emit(
                "add",
                &increment,
                &format!("Increment bin_idx for ch{label}"),
            );
            program.count_bin(group.register);
            program.emit_blank_line();
            program.free_register(register_a);
            program.free_register(register_b);
        }
        None => {
            program.emit_blank_line();
            program.emit("acquire", &[index, bin_register, duration], "");
            program.emit(
                "add",
                &increment,
                &format!("Increment bin_idx for ch{label}"),
            );
            program.count_bin(group.register);
            program.emit_blank_line();
        }
    }
    program.add_elapsed_time(MIN_TIME_BETWEEN_OPERATIONS);
    Ok(())
}

/// Counts the triggers on the input for as long as the acquisition lasts: its window is opened,
/// and closed over the last 4 ns. A distribution has no group: the sequencer steps the bin of
/// each count that is reached.
fn write_count(
    program: &mut Program,
    acquisition: &Acquisition,
    group: Option<&Group>,
    index: u32,
) {
    let label = &acquisition.label;
    let (bin, stored) = match group {
        Some(group) => {
            let register = format!("R{}", group.register);
            (register.clone(), format!("store in bin:{register}"))
        }
        None => ("0".to_owned(), "bin_mode:distribution".to_owned()),
    };
    let open_time = acquisition.duration - MIN_TIME_BETWEEN_OPERATIONS;
    for (what, is_open, duration) in [
        ("Enable", "1", open_time),
        ("Disable", "0", MIN_TIME_BETWEEN_OPERATIONS),
    ] {
        program.emit(
            "acquire_ttl",
            &[
                index.to_string(),
                bin.clone(),
                is_open.to_owned(),
                duration.to_string(),
            ],
            &format!("{what} TTL acquisition of acq_label:{label}, {stored}"),
        );
    }
    if let Some(group) = group {
        program.emit("add", &[bin.clone(), "1".to_owned(), bin], "");
        program.count_bin(group.register);
    }
    program.add_elapsed_time(acquisition.duration);
}

/// A gain or offset, a fraction of full scale, as the 16 bits an instruction takes.
fn get_steps(fraction: f64, what: &str) -> Result<String> {
    if !is_within(fraction, 1.0) {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!("a {what} of {fraction}; it is between -1 and 1"),
        ));
    }
    let steps = to_integer((fraction * FULL_SCALE).clamp(-FULL_SCALE, FULL_SCALE - 1.0));
    Ok(steps.to_string())
}

/// The nearest whole number, halves to the even one, as qblox-scheduler rounds.
fn to_integer(value: f64) -> i64 {
    #[allow(clippy::cast_possible_truncation)] // Callers pass values checked to be small.
    let integer = value.round_ties_even() as i64;
    integer
}

/// What is wrong if a pulse or an acquisition shorter than the least time between operations
/// is why something at `time` comes too soon. A name for what comes too soon says less: it
/// can be the end of the schedule.
fn get_short_fault(operations: &[Operation], time: i64) -> Option<String> {
    operations.iter().find_map(|operation| {
        let (what, duration) = match &operation.kind {
            OperationKind::Pulse(pulse) => ("a pulse", pulse.duration),
            OperationKind::Acquisition(acquisition) => ("an acquisition", acquisition.duration),
            _ => return None,
        };
        let is_cause = duration < MIN_TIME_BETWEEN_OPERATIONS
            && operation.time < time
            && time - operation.time < MIN_TIME_BETWEEN_OPERATIONS;
        is_cause.then(|| {
            format!(
                "{what} that starts at {} ns lasts {duration} ns, and what is after it starts \
                 {} ns after it does; operations on one port and clock start \
                 {MIN_TIME_BETWEEN_OPERATIONS} ns apart or more, so {what} shorter than that has \
                 a delay after it",
                operation.time - MIN_TIME_BETWEEN_OPERATIONS,
                time - operation.time
            )
        })
    })
}

fn get_error(sequencer: &Sequencer, message: String) -> Error {
    Error::new(
        ErrorKind::InvalidInput,
        format!(
            "port '{}', clock '{}': {message}",
            sequencer.port, sequencer.clock
        ),
    )
}
