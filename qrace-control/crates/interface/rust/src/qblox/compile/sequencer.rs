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

//! One sequencer's program, waveforms, weights, acquisitions and settings.

mod acquisitions;
mod q1asm;
mod settings;

use std::collections::BTreeMap;

use crate::error::{Error, ErrorKind, Result};
use crate::schedule::TimedSchedule;

use self::acquisitions::{check_counts, get_acquisition_data, get_passes};
use self::q1asm::write_program;
use self::settings::{
    get_acquisition_mapping, get_output_switches, get_settings, set_acquisition_settings,
};
use super::assign::{Sequencer, get_port_clock, has_acquisitions, is_digital};
use super::crosstalk::Crosstalk;
use super::distortion::correct_distortion;
use super::feedback::Feedback;
use super::instructions::{SequencerInstructions, SequencerSettings};
use super::operations::{
    Acquisition, Operation, OperationKind, Pulse, SCHEDULE_START, get_operations,
};
use super::program::MIN_TIME_BETWEEN_OPERATIONS;
use super::settings::Modulation;
use super::timetag;
use super::waveforms::{MAX_SAMPLE_SIZE_WAVEFORMS, Shape, WaveformStore, get_samples, normalize};
use crate::qblox::config::{
    ChannelKind, DistortionCorrection, HardwareConfig, HardwareOptions, ModuleType, RfOutputMode,
};
use crate::qblox::transport::{AcquisitionSpec, Sequence};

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
///
/// The `'a` says it only borrows: it is a view of what the compiler already holds, and
/// copies none of it.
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
    let operations = get_corrected_operations(input)?;
    let acquisitions = get_acquisitions(&operations);
    check_operations(input, &operations, &acquisitions)?;

    let mut generated = generate_data(sequencer, &operations)?;
    check_sample_counts(sequencer, &generated)?;
    let bin_count = place_bins(input, &mut generated.groups)?;

    let settings = get_sequencer_settings(input, &operations, &acquisitions)?;
    let program = write_program(
        input,
        &settings,
        &operations,
        &generated.data,
        &mut generated.groups,
    )?;
    let acquisition_specs = get_acquisition_specs(&operations, &generated, bin_count);
    Ok(SequencerInstructions {
        settings,
        acq_hardware_mapping: get_acquisition_mapping(
            &operations,
            &generated.data,
            &generated.groups,
        ),
        sequence: Sequence {
            program,
            waveforms: generated.waveforms.get_waveforms(),
            weights: generated.weights.get_waveforms(),
            acquisitions: acquisition_specs,
        },
    })
}

/// What the port and clock do, with the correction of distortion that is made in software.
fn get_corrected_operations(input: &SequencerInput) -> Result<Vec<Operation>> {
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
            .map_err(|error| add_port_clock(sequencer, error))?;
    }
    Ok(operations)
}

fn get_acquisitions(operations: &[Operation]) -> Vec<&Acquisition> {
    let mut acquisitions = Vec::new();
    for operation in operations {
        if let OperationKind::Acquisition(acquisition) = &operation.kind {
            acquisitions.push(acquisition);
        }
    }
    acquisitions
}

/// Checks that the sequencer can do its operations: a QTM does other things than the rest.
fn check_operations(
    input: &SequencerInput,
    operations: &[Operation],
    acquisitions: &[&Acquisition],
) -> Result<()> {
    let sequencer = input.sequencer;
    if timetag::is_timetag(sequencer) {
        return timetag::check_operations(sequencer, operations);
    }
    timetag::check_needs_no_timetag(sequencer, operations)?;
    if !acquisitions.is_empty() && !has_acquisitions(sequencer.module_type) {
        return Err(get_error(
            sequencer,
            format!("it acquires, and a {} has no inputs", sequencer.module_type),
        ));
    }
    check_counts(sequencer, acquisitions)?;
    check_markers(sequencer, operations, input.rf_output_mode)
}

/// The settings of the sequencer, those that its operations and acquisitions give included.
fn get_sequencer_settings(
    input: &SequencerInput,
    operations: &[Operation],
    acquisitions: &[&Acquisition],
) -> Result<SequencerSettings> {
    let sequencer = input.sequencer;
    if timetag::is_timetag(sequencer) {
        return timetag::get_settings(input, operations);
    }
    let mut settings = get_settings(input)?;
    let is_real_output = sequencer.channel.kind == ChannelKind::RealOutput;
    settings.real_mode_enabled = is_real_output && has_path_q_output(operations);
    set_acquisition_settings(&mut settings, acquisitions)
        .map_err(|error| get_error(sequencer, error.message))?;
    Ok(settings)
}

/// What the operations of a sequencer come to, before its program is written.
#[derive(Default)]
struct Generated {
    /// One for each operation, in the order of the operations.
    data: Vec<Data>,
    waveforms: WaveformStore,
    weights: WaveformStore,
    groups: Vec<Group>,
}

/// Samples the pulses and weights, and groups the integrations.
fn generate_data(sequencer: &Sequencer, operations: &[Operation]) -> Result<Generated> {
    // Those with a bin for each time they are done share the first acquisition; those with
    // one of their own come after it.
    let has_binned = operations.iter().any(|operation| {
        matches!(&operation.kind, OperationKind::Acquisition(acquisition) if acquisition.is_binned())
    });
    let first_own_index = BINNED_ACQUISITION_INDEX + u32::from(has_binned);
    // The labels that have an index of their own, borrowed from the operations, not copied.
    let mut own_labels: Vec<&str> = Vec::new();
    let mut generated = Generated::default();
    let passes = get_passes(operations).map_err(|error| get_error(sequencer, error.message))?;
    for (operation, passes) in operations.iter().zip(&passes) {
        let data = match &operation.kind {
            OperationKind::Pulse(pulse) => get_pulse_data(pulse, &mut generated.waveforms)
                .map_err(|error| {
                    let message = format!(
                        "{} at {} ns: {}",
                        pulse.name,
                        operation.time - SCHEDULE_START,
                        error.message
                    );
                    get_error(sequencer, message)
                })?,
            OperationKind::Acquisition(acquisition) => {
                let index = if acquisition.is_binned() {
                    BINNED_ACQUISITION_INDEX
                } else {
                    get_own_index(&mut own_labels, &acquisition.label, first_own_index)
                };
                get_acquisition_data(
                    acquisition,
                    *passes,
                    index,
                    &mut generated.weights,
                    &mut generated.groups,
                )
                .map_err(|error| get_error(sequencer, error.message))?
            }
            _ => Data::None,
        };
        generated.data.push(data);
    }
    Ok(generated)
}

/// The index of the acquisition of a label that is not binned with the others: a trace and
/// each label of a distribution have one of their own, in the order they come.
// `'a`: `labels` keeps the label it is given, so the label must live as long.
fn get_own_index<'a>(labels: &mut Vec<&'a str>, label: &'a str, first_index: u32) -> u32 {
    let position = match labels.iter().position(|taken| *taken == label) {
        Some(position) => position,
        None => {
            labels.push(label);
            labels.len() - 1
        }
    };
    first_index + position as u32
}

fn check_sample_counts(sequencer: &Sequencer, generated: &Generated) -> Result<()> {
    let stores = [
        (&generated.waveforms, "waveforms"),
        (&generated.weights, "weights"),
    ];
    for (store, what) in stores {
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
    Ok(())
}

/// Gives each group its place among the bins, and returns how many bins there are.
fn place_bins(input: &SequencerInput, groups: &mut [Group]) -> Result<u32> {
    let mut bin_count: u32 = 0;
    for group in groups {
        group.bin_offset = bin_count;
        let repetitions = if group.is_appended {
            input.schedule.repetitions
        } else {
            1
        };
        let total = match group.count.checked_mul(repetitions) {
            Some(bins) => bins.checked_add(bin_count),
            None => None,
        };
        let Some(total) = total else {
            return Err(get_error(
                input.sequencer,
                "it acquires more bins than can be counted".to_owned(),
            ));
        };
        bin_count = total;
    }
    Ok(bin_count)
}

/// The acquisitions the sequencer is set up with, by their index, and the bins of each.
fn get_acquisition_specs(
    operations: &[Operation],
    generated: &Generated,
    bin_count: u32,
) -> BTreeMap<String, AcquisitionSpec> {
    let mut specs = BTreeMap::new();
    if !generated.groups.is_empty() {
        specs.insert(
            BINNED_ACQUISITION_INDEX.to_string(),
            AcquisitionSpec {
                num_bins: bin_count,
                index: Some(BINNED_ACQUISITION_INDEX),
            },
        );
    }
    for (operation, data) in operations.iter().zip(&generated.data) {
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
        specs.insert(
            index.to_string(),
            AcquisitionSpec {
                num_bins,
                index: Some(*index),
            },
        );
    }
    specs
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
    let Some(normalized) = normalize(&samples) else {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            "its amplitude is beyond full scale, alone or with what overlaps it added; \
             amplitudes are between -1 and 1"
                .to_owned(),
        ));
    };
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
    // The marker of an output that is not on throughout switches it on.
    let is_switch = mode != RfOutputMode::On && get_output_switches(sequencer) != 0;
    let can_set_marker = is_digital(sequencer) || is_switch;
    for operation in operations {
        if matches!(operation.kind, OperationKind::Markers { .. }) {
            if can_set_marker {
                continue;
            }
            return Err(get_error(
                sequencer,
                format!(
                    "a MarkerPulse is for a port on a digital output; the port is wired to \
                     '{channel}'"
                ),
            ));
        }
        let plays_or_acquires = matches!(
            operation.kind,
            OperationKind::Pulse(_)
                | OperationKind::Offset { .. }
                | OperationKind::SteppedOffset { .. }
                | OperationKind::VariableOffset { .. }
                | OperationKind::Acquisition(_)
        );
        if plays_or_acquires && is_digital(sequencer) {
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

/// An error with the port and clock of the sequencer put before its message, of its own kind.
fn add_port_clock(sequencer: &Sequencer, error: Error) -> Error {
    Error::new(error.kind, get_error(sequencer, error.message).message)
}

/// An `InvalidInput` of the port and clock of the sequencer.
fn get_error(sequencer: &Sequencer, message: String) -> Error {
    Error::new(
        ErrorKind::InvalidInput,
        format!(
            "port '{}', clock '{}': {message}",
            sequencer.port, sequencer.clock
        ),
    )
}
