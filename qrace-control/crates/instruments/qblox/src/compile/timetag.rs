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

//! What a sequencer of a QTM is compiled to.
//!
//! A QTM has no waveforms and no oscillator. Each of its eight channels is an input or an
//! output and has a sequencer of its own: an output is set high and low, and an input counts
//! its triggers and records when they came, both in steps finer than the nanosecond grid.

use qrace_control_error::{Error, ErrorKind, Result};
use qrace_control_schedule::{TimeRef, TriggerCondition, get_port};

use super::assign::{
    Sequencer, get_channel_of_port, get_connected_input_indices, get_connected_output_indices,
    get_port_clock,
};
use super::instructions::{
    AcquisitionProtocol, CountThreshold, ScopeTraceType, SequencerSettings, TimetagSettings,
};
use super::operations::{Acquisition, Operation, OperationKind, SCHEDULE_START};
use super::program::{MIN_TIME_BETWEEN_OPERATIONS, Program};
use super::sequencer::SequencerInput;
use crate::config::{ChannelKind, ModuleType, SidebandCalibration};

pub(super) const MAX_INSTRUCTIONS_QTM: usize = 16384;
/// A fine delay is a whole number of these in a nanosecond, in 11 bits.
const FINE_DELAY_STEPS_PER_SECOND: f64 = 128e9;
const MAX_FINE_DELAY_STEPS: f64 = 2047.0;
/// Picoseconds two edges with fine delays are apart, unless they are a whole number of
/// nanoseconds apart.
const MIN_FINE_DELAY_SPACING: i64 = 7000;
const PICOSECONDS_PER_NANOSECOND: i64 = 1000;
/// The window of an acquisition is opened over 4 ns and closed over 4 ns.
const MIN_WINDOW_DURATION: i64 = 2 * MIN_TIME_BETWEEN_OPERATIONS;

pub(super) fn is_timetag(sequencer: &Sequencer) -> bool {
    sequencer.module_type == ModuleType::Qtm
}

/// Refuses, on a module that is not a QTM, what only a QTM does.
pub(super) fn check_needs_no_timetag(
    sequencer: &Sequencer,
    operations: &[Operation],
) -> Result<()> {
    let module_type = sequencer.module_type;
    for operation in operations {
        let what = match &operation.kind {
            OperationKind::Markers { fine_delay, .. } if *fine_delay != 0.0 => {
                "a MarkerPulse with a 'fine_start_delay' or a 'fine_end_delay'".to_owned()
            }
            OperationKind::Timestamp => "a Timestamp".to_owned(),
            OperationKind::Acquisition(acquisition) if acquisition.is_timetag() => {
                format!("a {}", acquisition.protocol.get_name())
            }
            OperationKind::Acquisition(acquisition)
                if acquisition.timing.fine_start_delay != 0.0
                    || acquisition.timing.fine_end_delay != 0.0 =>
            {
                format!(
                    "a {} with a 'fine_start_delay' or a 'fine_end_delay'",
                    acquisition.protocol.get_name()
                )
            }
            _ => continue,
        };
        return Err(get_error(
            sequencer,
            format!("{what} needs a QTM; the port is wired to a {module_type}"),
        ));
    }
    Ok(())
}

/// Checks that a QTM can do the operations of a port and clock.
pub(super) fn check_operations(sequencer: &Sequencer, operations: &[Operation]) -> Result<()> {
    let mut acquisitions: Vec<&Acquisition> = Vec::new();
    let mut has_timestamp = false;
    for operation in operations {
        check_is_possible(sequencer, &operation.kind)?;
        match &operation.kind {
            OperationKind::Timestamp => has_timestamp = true,
            OperationKind::Acquisition(acquisition) => acquisitions.push(acquisition),
            _ => {}
        }
    }
    check_acquisitions(sequencer, &acquisitions, has_timestamp)?;
    check_fine_delays(sequencer, operations)
}

/// Refuses an operation that a channel of a QTM cannot do.
fn check_is_possible(sequencer: &Sequencer, kind: &OperationKind) -> Result<()> {
    let channel = &sequencer.channel.name;
    let is_input = sequencer.channel.kind == ChannelKind::DigitalInput;
    let message = match kind {
        OperationKind::Pulse(pulse) => format!(
            "it plays a {}, and the port is wired to a QTM, which has no waveforms: \
             its outputs are set high by a MarkerPulse",
            pulse.name
        ),
        OperationKind::SteppedShiftPhase { .. } => {
            "its phase is shifted, and a QTM has no oscillator".to_owned()
        }
        OperationKind::SteppedFrequency { .. } => {
            "its frequency is set, and a QTM has no oscillator".to_owned()
        }
        OperationKind::ShiftPhase { degrees } if *degrees != 0.0 => {
            "its phase is shifted, and a QTM has no oscillator".to_owned()
        }
        OperationKind::SetFrequency { .. } => {
            "its frequency is set, and a QTM has no oscillator".to_owned()
        }
        OperationKind::Offset { .. } | OperationKind::VariableOffset { .. } => {
            "it holds an offset, and a QTM has no waveforms: its outputs are high or low".to_owned()
        }
        OperationKind::Markers { .. } if is_input => {
            format!("a MarkerPulse is for an output, and the port is wired to '{channel}'")
        }
        OperationKind::Timestamp if !is_input => format!(
            "a Timestamp is for an input, whose time tags are counted from it; the port \
             is wired to '{channel}'"
        ),
        OperationKind::Acquisition(_) if !is_input => {
            format!("it acquires, and the port is wired to '{channel}', which is an output")
        }
        _ => return Ok(()),
    };
    Err(get_error(sequencer, message))
}

/// Checks that one channel of a QTM can make the acquisitions of a port and clock.
fn check_acquisitions(
    sequencer: &Sequencer,
    acquisitions: &[&Acquisition],
    has_timestamp: bool,
) -> Result<()> {
    for acquisition in acquisitions {
        check_acquisition(sequencer, acquisition, has_timestamp)?;
    }
    check_trace_is_alone(sequencer, acquisitions)?;
    check_timetag_trace_is_alone(sequencer, acquisitions)?;
    check_counts_one_way(sequencer, acquisitions)?;
    check_one_threshold(sequencer, acquisitions)?;
    check_one_time_setting(sequencer, acquisitions)
}

/// Checks what one acquisition of a QTM can be on its own.
fn check_acquisition(
    sequencer: &Sequencer,
    acquisition: &Acquisition,
    has_timestamp: bool,
) -> Result<()> {
    let (label, name) = (&acquisition.label, acquisition.protocol.get_name());
    let is_of_timetag = matches!(
        acquisition.protocol,
        AcquisitionProtocol::Trace
            | AcquisitionProtocol::TriggerCount
            | AcquisitionProtocol::ThresholdedTriggerCount
            | AcquisitionProtocol::Timetag
            | AcquisitionProtocol::TimetagTrace
    );
    if !is_of_timetag {
        return Err(get_error(
            sequencer,
            format!(
                "'{label}' is a {name}, and the port is wired to a QTM, which does not \
             integrate: it counts triggers, records their times and records a trace"
            ),
        ));
    }
    if acquisition.is_distribution {
        return Err(get_error(
            sequencer,
            format!(
                "'{label}' is a TriggerCountDistribution, which a QRM keeps; a QTM keeps a \
             count for each repetition, or their average"
            ),
        ));
    }
    if acquisition.duration < MIN_WINDOW_DURATION {
        return Err(get_error(
            sequencer,
            format!(
                "'{label}' lasts {} ns; an acquisition of a QTM lasts {MIN_WINDOW_DURATION} ns \
             or longer",
                acquisition.duration
            ),
        ));
    }
    if acquisition.timing.time_ref == Some(TimeRef::Timestamp) && !has_timestamp {
        return Err(get_error(
            sequencer,
            format!("'{label}' counts its times from a Timestamp, and the port has none"),
        ));
    }
    Ok(())
}

/// A channel has one scope, which a trace fills, and a trace has the bin the others start at.
fn check_trace_is_alone(sequencer: &Sequencer, acquisitions: &[&Acquisition]) -> Result<()> {
    let Some(trace) = find_by_protocol(acquisitions, AcquisitionProtocol::Trace) else {
        return Ok(());
    };
    // `ptr::eq` passes over the trace itself only, not one that is equal to it.
    let other = acquisitions
        .iter()
        .find(|acquisition| !std::ptr::eq(**acquisition, trace));
    if let Some(other) = other {
        return Err(get_error(
            sequencer,
            format!(
                "'{}' is a Trace and '{}' another acquisition; a port of a QTM that records a \
             Trace records one, and acquires nothing else",
                trace.label, other.label
            ),
        ));
    }
    Ok(())
}

/// The scope of a channel records its level or the times of its triggers, and the bins of a
/// trace of times are counted apart from the others.
fn check_timetag_trace_is_alone(
    sequencer: &Sequencer,
    acquisitions: &[&Acquisition],
) -> Result<()> {
    let Some(trace) = find_by_protocol(acquisitions, AcquisitionProtocol::TimetagTrace) else {
        return Ok(());
    };
    let other = acquisitions.iter().find(|acquisition| {
        acquisition.protocol != AcquisitionProtocol::TimetagTrace
            || acquisition.label != trace.label
    });
    if let Some(other) = other {
        return Err(get_error(
            sequencer,
            format!(
                "'{}' is a TimetagTrace and '{}' another acquisition; a port that records a \
             TimetagTrace acquires nothing else, under one label",
                trace.label, other.label
            ),
        ));
    }
    Ok(())
}

/// Refuses a port and clock that counts triggers both with and without a threshold.
fn check_counts_one_way(sequencer: &Sequencer, acquisitions: &[&Acquisition]) -> Result<()> {
    let count = find_by_protocol(acquisitions, AcquisitionProtocol::TriggerCount);
    let thresholded = find_by_protocol(acquisitions, AcquisitionProtocol::ThresholdedTriggerCount);
    if let (Some(count), Some(thresholded)) = (count, thresholded) {
        return Err(get_error(
            sequencer,
            format!(
                "'{}' is a TriggerCount and '{}' a ThresholdedTriggerCount; a port and clock of a \
             QTM counts in one of the two ways",
                count.label, thresholded.label
            ),
        ));
    }
    Ok(())
}

/// Refuses counts that have two thresholds or conditions.
fn check_one_threshold(sequencer: &Sequencer, acquisitions: &[&Acquisition]) -> Result<()> {
    // The label and the threshold of the first count that has one.
    let mut first: Option<(&str, CountThreshold)> = None;
    for acquisition in acquisitions {
        let Some(threshold) = acquisition.count_threshold else {
            continue;
        };
        let Some((first_label, first_threshold)) = first else {
            first = Some((&acquisition.label, threshold));
            continue;
        };
        if threshold != first_threshold {
            return Err(get_error(
                sequencer,
                format!(
                    "'{first_label}' and '{}' are counts with two thresholds or conditions; a \
                 channel of a QTM has one",
                    acquisition.label
                ),
            ));
        }
    }
    Ok(())
}

/// A channel has one setting for which trigger is the time tag and what it is counted from.
fn check_one_time_setting(sequencer: &Sequencer, acquisitions: &[&Acquisition]) -> Result<()> {
    let mut timed = acquisitions
        .iter()
        .filter(|acquisition| acquisition.is_timetag());
    let Some(first) = timed.next() else {
        return Ok(());
    };
    let get_time_setting = |acquisition: &Acquisition| {
        let timing = &acquisition.timing;
        (
            timing.time_source,
            timing.time_ref,
            timing.time_ref_port.clone(),
        )
    };
    let first_setting = get_time_setting(first);
    if let Some(other) = timed.find(|other| get_time_setting(other) != first_setting) {
        return Err(get_error(
            sequencer,
            format!(
                "'{}' and '{}' have two of 'time_source', 'time_ref' or 'time_ref_port'; the \
             time tags of a port have one of each",
                first.label, other.label
            ),
        ));
    }
    Ok(())
}

/// The first acquisition that has the protocol.
// `'a`: what is returned is borrowed from the acquisitions, not from the list of them.
fn find_by_protocol<'a>(
    acquisitions: &[&'a Acquisition],
    protocol: AcquisitionProtocol,
) -> Option<&'a Acquisition> {
    acquisitions
        .iter()
        .copied()
        .find(|acquisition| acquisition.protocol == protocol)
}

/// A fine delay in the steps an instruction takes.
fn get_fine_delay_steps(seconds: f64) -> Result<u32> {
    let steps = (seconds * FINE_DELAY_STEPS_PER_SECOND).round();
    if !(0.0..=MAX_FINE_DELAY_STEPS).contains(&steps) {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "a fine delay of {seconds} s; it is from 0 to {} ns, in steps of 1/128 ns",
                MAX_FINE_DELAY_STEPS / 128.0
            ),
        ));
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Checked: 0 to 2047.
    Ok(steps as u32)
}

/// What has a start and an end with a fine delay each: a marker pulse or an acquisition.
struct Window {
    /// Nanoseconds on the grid, as is `duration`.
    start: i64,
    duration: i64,
    /// Picoseconds, as is `fine_end`.
    fine_start: i64,
    fine_end: i64,
}

/// Checks the fine delays: each is one a QTM takes, and two edges that are not a whole number
/// of nanoseconds apart are 7 ns apart or more.
fn check_fine_delays(sequencer: &Sequencer, operations: &[Operation]) -> Result<()> {
    let mut pulses: Vec<Window> = Vec::new();
    let mut acquisitions: Vec<Window> = Vec::new();
    // When the marker that is high went high, and its fine delay.
    let mut high: Option<(i64, i64)> = None;
    for operation in operations {
        match &operation.kind {
            OperationKind::Markers {
                is_on: true,
                fine_delay,
            } => {
                high = Some((operation.time, get_picoseconds(sequencer, *fine_delay)?));
            }
            OperationKind::Markers {
                is_on: false,
                fine_delay,
            } => {
                let fine_end = get_picoseconds(sequencer, *fine_delay)?;
                if let Some((start, fine_start)) = high.take() {
                    pulses.push(Window {
                        start,
                        duration: operation.time - start,
                        fine_start,
                        fine_end,
                    });
                }
            }
            OperationKind::Acquisition(acquisition) => {
                let timing = &acquisition.timing;
                acquisitions.push(Window {
                    start: operation.time,
                    duration: acquisition.duration,
                    fine_start: get_picoseconds(sequencer, timing.fine_start_delay)?,
                    fine_end: get_picoseconds(sequencer, timing.fine_end_delay)?,
                });
            }
            _ => {}
        }
    }
    check_edges_are_apart(sequencer, &pulses, "MarkerPulse")?;
    check_edges_are_apart(sequencer, &acquisitions, "acquisition")
}

/// A fine delay in picoseconds, one a QTM takes.
fn get_picoseconds(sequencer: &Sequencer, seconds: f64) -> Result<i64> {
    get_fine_delay_steps(seconds).map_err(|error| get_error(sequencer, error.message))?;
    #[allow(clippy::cast_possible_truncation)] // Checked to be at most 16 ns.
    let picoseconds = (seconds * 1e12).round() as i64;
    Ok(picoseconds)
}

/// Checks the edges of windows that follow one another; `what` is how an error names one.
fn check_edges_are_apart(sequencer: &Sequencer, windows: &[Window], what: &str) -> Result<()> {
    let is_whole = |picoseconds: i64| picoseconds % PICOSECONDS_PER_NANOSECOND == 0;
    let mut last_end = -MIN_FINE_DELAY_SPACING;
    for window in windows {
        let start = window.start * PICOSECONDS_PER_NANOSECOND;
        let duration = window.duration * PICOSECONDS_PER_NANOSECOND;
        let (fine_start, fine_end) = (window.fine_start, window.fine_end);
        // When it starts in the schedule, in nanoseconds.
        let shown = window.start - SCHEDULE_START;
        if !is_whole(fine_end - fine_start)
            && duration + fine_end - fine_start < MIN_FINE_DELAY_SPACING
        {
            return Err(get_error(
                sequencer,
                format!(
                    "the {what} at {shown} ns ends {} ps after it starts; with fine delays \
                     its two edges are 7 ns apart or more, or a whole number of nanoseconds",
                    duration + fine_end - fine_start
                ),
            ));
        }
        if !is_whole(last_end - fine_start)
            && start + fine_start - last_end < MIN_FINE_DELAY_SPACING
        {
            return Err(get_error(
                sequencer,
                format!(
                    "the {what} at {shown} ns starts {} ps after the one before it ends; \
                     with fine delays the two are 7 ns apart or more, or a whole number of \
                     nanoseconds",
                    start + fine_start - last_end
                ),
            ));
        }
        last_end = start + duration + fine_end;
    }
    Ok(())
}

/// The settings of a sequencer of a QTM and of the channel it is on.
pub(super) fn get_settings(
    input: &SequencerInput,
    operations: &[Operation],
) -> Result<SequencerSettings> {
    let sequencer = input.sequencer;
    check_has_no_unused_options(input)?;
    let analog_threshold = get_analog_threshold(input)?;
    let write_address = input
        .feedback
        .get_write_address(&sequencer.port, &sequencer.clock);
    let timetag = get_timetag_settings(input, operations, analog_threshold, write_address)?;
    let has_thresholds = timetag
        .thresholded_acq_trigger_write_threshold_low
        .is_some();
    if write_address.is_some() && !has_thresholds {
        return Err(get_error(
            sequencer,
            "it sends a result that is not a ThresholdedTriggerCount; that is what a QTM \
             sends to a ConditionalOperation"
                .to_owned(),
        ));
    }
    Ok(SequencerSettings {
        port: sequencer.port.clone(),
        clock: sequencer.clock.clone(),
        sync_en: true,
        channel_name: sequencer.channel.name.clone(),
        channel_name_measure: None,
        connected_output_indices: get_connected_output_indices(sequencer),
        connected_input_indices: get_connected_input_indices(sequencer),
        default_markers: 0,
        nco_en: false,
        modulation_freq: None,
        init_offset_awg_path_i: 0.0,
        init_offset_awg_path_q: 0.0,
        init_gain_awg_path_i: 1.0,
        init_gain_awg_path_q: 1.0,
        real_mode_enabled: false,
        mixer_corr_phase_offset_degree: None,
        mixer_corr_gain_ratio: None,
        auto_sideband_cal: SidebandCalibration::default(),
        integration_length_acq: None,
        thresholded_acq_threshold: None,
        thresholded_acq_rotation: None,
        thresholded_acq_trigger_write_en: write_address.is_some(),
        // The address is that of the low or of the high threshold.
        thresholded_acq_trigger_write_address: None,
        thresholded_acq_trigger_write_invert: false,
        thresholded_acq_trigger_read_settings: input
            .feedback
            .get_read_settings(&sequencer.port, &sequencer.clock),
        nco_prop_delay_comp: None,
        ttl_acq_input_select: None,
        ttl_acq_threshold: None,
        ttl_acq_auto_bin_incr_en: None,
        timetag: Some(timetag),
    })
}

/// The settings of the channel, as the acquisitions of its sequencer set them.
fn get_timetag_settings(
    input: &SequencerInput,
    operations: &[Operation],
    analog_threshold: Option<f64>,
    write_address: Option<u32>,
) -> Result<TimetagSettings> {
    let mut timetag = TimetagSettings {
        analog_threshold,
        ..TimetagSettings::default()
    };
    for operation in operations {
        let OperationKind::Acquisition(acquisition) = &operation.kind else {
            continue;
        };
        add_trace_settings(&mut timetag, input.sequencer, acquisition)?;
        if acquisition.is_timetag() {
            add_time_settings(&mut timetag, input, acquisition)?;
        }
        add_threshold_settings(&mut timetag, acquisition, write_address);
    }
    Ok(timetag)
}

/// Refuses the hardware options that are of other modules.
fn check_has_no_unused_options(input: &SequencerInput) -> Result<()> {
    let sequencer = input.sequencer;
    let key = get_port_clock(&sequencer.port, &sequencer.clock);
    let options = input.options;
    let unused = [
        (
            "modulation_frequencies",
            options.modulation_frequencies.contains_key(&key),
        ),
        (
            "mixer_corrections",
            options.mixer_corrections.contains_key(&key),
        ),
        (
            "sequencer_options",
            options.sequencer_options.contains_key(&key),
        ),
        (
            "nco_prop_delay_comp",
            options.nco_prop_delay_comp.contains_key(&key),
        ),
        ("input_gain", options.input_gain.contains_key(&key)),
        ("output_att", options.output_att.contains_key(&key)),
        ("input_att", options.input_att.contains_key(&key)),
    ];
    for (option, is_set) in unused {
        if is_set {
            return Err(get_error(
                sequencer,
                format!("the hardware options set '{option}' for it, which a QTM has not"),
            ));
        }
    }
    Ok(())
}

/// The threshold, in volts, that the hardware options give an input, if they give one.
fn get_analog_threshold(input: &SequencerInput) -> Result<Option<f64>> {
    let sequencer = input.sequencer;
    let key = get_port_clock(&sequencer.port, &sequencer.clock);
    let thresholds = input.options.digitization_thresholds.get(&key);
    let Some(threshold) = thresholds.and_then(|thresholds| thresholds.analog_threshold) else {
        return Ok(None);
    };
    if sequencer.channel.kind != ChannelKind::DigitalInput {
        return Err(get_error(
            sequencer,
            format!(
                "the hardware options set 'digitization_thresholds' for it, which is of \
                 an input; the port is wired to '{}'",
                sequencer.channel.name
            ),
        ));
    }
    if !threshold.is_finite() {
        return Err(get_error(
            sequencer,
            "its 'analog_threshold' is not a number of volts".to_owned(),
        ));
    }
    Ok(Some(threshold))
}

/// Sets what a trace, of the signal or of the times of triggers, takes.
fn add_trace_settings(
    timetag: &mut TimetagSettings,
    sequencer: &Sequencer,
    acquisition: &Acquisition,
) -> Result<()> {
    match acquisition.protocol {
        AcquisitionProtocol::Trace => {
            timetag.scope_trace_type = Some(ScopeTraceType::Scope);
            let duration = u32::try_from(acquisition.duration).map_err(|_| {
                get_error(
                    sequencer,
                    format!("'{}' lasts too long for a trace", acquisition.label),
                )
            })?;
            timetag.trace_acq_duration = Some(duration);
        }
        AcquisitionProtocol::TimetagTrace => {
            timetag.scope_trace_type = Some(ScopeTraceType::Timetag);
        }
        _ => {}
    }
    Ok(())
}

/// Sets which trigger of a window is timed, and what its time is counted from.
fn add_time_settings(
    timetag: &mut TimetagSettings,
    input: &SequencerInput,
    acquisition: &Acquisition,
) -> Result<()> {
    let sequencer = input.sequencer;
    let timing = &acquisition.timing;
    timetag.time_source = timing.time_source;
    timetag.time_ref = timing.time_ref;
    let Some(port) = &timing.time_ref_port else {
        return Ok(());
    };
    // The channel of a port that does nothing is not set up as an input.
    let is_used = input
        .schedule
        .get_leaf_operations()
        .iter()
        .any(|timed| get_port(&timed.operation) == Some(port.as_str()));
    if !is_used {
        return Err(get_error(
            sequencer,
            format!(
                "'{}' counts its times from the first trigger on the port '{port}', which \
                 the schedule acquires nothing on",
                acquisition.label
            ),
        ));
    }
    let channel = get_channel_of_port(input.config, port, sequencer)
        .map_err(|error| get_error(sequencer, error.message))?;
    timetag.time_ref_channel = Some(channel);
    Ok(())
}

/// Sets the threshold of a count, and where its result is sent if it is sent.
///
/// A count has its thresholds whether it sends its result or not. One that does, does so
/// below the threshold, or at it and above.
fn add_threshold_settings(
    timetag: &mut TimetagSettings,
    acquisition: &Acquisition,
    write_address: Option<u32>,
) {
    let Some(count) = acquisition.count_threshold else {
        return;
    };
    timetag.thresholded_acq_trigger_write_threshold_low = Some(count.threshold);
    timetag.thresholded_acq_trigger_write_threshold_high = Some(count.threshold);
    let Some(address) = write_address else {
        return;
    };
    match count.condition {
        TriggerCondition::LessThan => {
            timetag.thresholded_acq_trigger_write_address_low = address;
        }
        TriggerCondition::GreaterThanEqualTo => {
            timetag.thresholded_acq_trigger_write_address_high = address;
        }
    }
}

/// Sets the thresholds that a count is compared with to send its result, before anything
/// else runs.
pub(super) fn write_thresholds(program: &mut Program, settings: &SequencerSettings) {
    let Some(timetag) = &settings.timetag else {
        return;
    };
    // A count that is only read is compared when it is read.
    if !settings.thresholded_acq_trigger_write_en {
        return;
    }
    let thresholds = [
        timetag.thresholded_acq_trigger_write_threshold_low,
        timetag.thresholded_acq_trigger_write_threshold_high,
    ];
    for (index, threshold) in (0..).zip(thresholds) {
        if let Some(threshold) = threshold {
            let args = [
                index.to_string(),
                threshold.to_string(),
                MIN_TIME_BETWEEN_OPERATIONS.to_string(),
            ];
            program.emit("upd_thres", &args, "");
        }
    }
}

/// Sets the output of the channel high or low.
pub(super) fn write_digital(program: &mut Program, is_on: bool, fine_delay: f64) -> Result<()> {
    let steps = get_fine_delay_steps(fine_delay)?;
    let (level, what) = if is_on { ("1", "high") } else { ("0", "low") };
    let args = [level.to_owned(), "1".to_owned(), steps.to_string()];
    program.emit("set_digital", &args, &format!("set the output {what}"));
    Ok(())
}

/// Opens the window of an acquisition, and closes it over its last 4 ns. `bin_register` is
/// the register that counts the bins of its group; a trace has none, and one bin.
pub(super) fn write_acquisition(
    program: &mut Program,
    acquisition: &Acquisition,
    bin_register: Option<u32>,
    index: u32,
) -> Result<()> {
    let has_scope = matches!(
        acquisition.protocol,
        AcquisitionProtocol::Trace | AcquisitionProtocol::TimetagTrace
    );
    if has_scope {
        program.emit("set_scope_en", &["1".to_owned()], "");
    }
    let fine_start = get_fine_delay_steps(acquisition.timing.fine_start_delay)?;
    let fine_end = get_fine_delay_steps(acquisition.timing.fine_end_delay)?;
    // An instruction takes all its values from registers, or none of them.
    let mut registers = Vec::new();
    let (bin, fine_delays) = match bin_register {
        Some(bin_register) => {
            let start_register = load_value(program, fine_start)?;
            registers.push(start_register);
            let end_register = if fine_end == fine_start {
                start_register
            } else {
                let end_register = load_value(program, fine_end)?;
                registers.push(end_register);
                end_register
            };
            let fine_delays = [format!("R{start_register}"), format!("R{end_register}")];
            (format!("R{bin_register}"), fine_delays)
        }
        None => (
            "0".to_owned(),
            [fine_start.to_string(), fine_end.to_string()],
        ),
    };
    let stored = if bin_register.is_some() {
        format!("store in bin:{bin}")
    } else {
        "bin_mode:average".to_owned()
    };
    emit_window(program, acquisition, index, &bin, fine_delays, &stored);
    if let Some(bin_register) = bin_register {
        program.emit("add", &[bin.clone(), "1".to_owned(), bin], "");
        program.count_bin(bin_register);
    }
    for register in registers {
        program.free_register(register);
    }
    if has_scope {
        program.emit("set_scope_en", &["0".to_owned()], "");
    }
    program.add_elapsed_time(acquisition.duration);
    Ok(())
}

/// Takes a register and puts a value in it.
fn load_value(program: &mut Program, value: u32) -> Result<u32> {
    let register = program.allocate_register()?;
    program.emit("move", &[value.to_string(), format!("R{register}")], "");
    Ok(register)
}

/// Writes the two `acquire_timetags` of a window: `bin` and `fine_delays`, those of its start
/// and its end, are numbers or registers, and `stored` is where its comment says it goes.
fn emit_window(
    program: &mut Program,
    acquisition: &Acquisition,
    index: u32,
    bin: &str,
    fine_delays: [String; 2],
    stored: &str,
) {
    let label = &acquisition.label;
    let open_time = acquisition.duration - MIN_TIME_BETWEEN_OPERATIONS;
    let [fine_start, fine_end] = fine_delays;
    for (what, is_open, fine_delay, duration) in [
        ("Enable", "1", fine_start, open_time),
        ("Disable", "0", fine_end, MIN_TIME_BETWEEN_OPERATIONS),
    ] {
        let args = [
            index.to_string(),
            bin.to_owned(),
            is_open.to_owned(),
            fine_delay,
            duration.to_string(),
        ];
        let comment = format!("{what} timetag acquisition of acq_label:{label}, {stored}");
        program.emit("acquire_timetags", &args, &comment);
    }
}

fn get_error(sequencer: &Sequencer, message: String) -> Error {
    Error::new(
        ErrorKind::InvalidInput,
        format!(
            "port '{}' and clock '{}': {message}",
            sequencer.port, sequencer.clock
        ),
    )
}
