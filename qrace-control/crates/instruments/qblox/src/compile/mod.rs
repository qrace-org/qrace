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

//! Compiles a timed schedule for the modules of a cluster.
//!
//! The result is what qblox-scheduler 1.1.1 compiles the same schedule to: the same Q1ASM
//! programs, waveforms and settings. Parts of this module are a port of its `backends.qblox`
//! package, which is under the BSD 3-Clause licence; see `NOTICE`.

mod assign;
mod crosstalk;
mod distortion;
mod feedback;
mod instructions;
mod operations;
mod program;
mod sequencer;
mod settings;
mod stack;
mod stepped;
mod switches;
mod time;
mod timetag;
mod waveforms;

use std::collections::{BTreeMap, BTreeSet};

use rfqontrol_error::{Error, ErrorKind, Result};
use rfqontrol_schedule::{
    BASEBAND_CLOCK, DIGITAL_CLOCK, PulseOperation, TimedSchedule, check_timed_schedule,
    get_acq_label, get_clock, get_port,
};

pub use instructions::{
    AcquisitionMapping, AcquisitionProtocol, BinMode, ClusterInstructions, ClusterSettings,
    CompiledInstructions, CountThreshold, ModuleInstructions, ModuleSettings, ScopeTraceType,
    SequencerInstructions, SequencerSettings, TimetagSettings, TriggerReadSettings,
};

use crate::config::{
    DistortionCorrection, DistortionFilter, HardwareConfig, HardwareOptions, InstrumentDescription,
    ModuleType, RfOutputMode,
};
use assign::{Sequencer, assign_sequencers, get_cluster, get_port_clock, is_digital, is_rf};
use crosstalk::Crosstalk;
use feedback::{Feedback, get_feedback};
use instructions::GENERIC_NAME;
use sequencer::{SequencerInput, compile_sequencer};
use settings::{
    Modulation, assign_frequencies, get_local_oscillator_frequencies, get_module_settings,
};

/// The instruction set programs are written in.
const QASM_ISA_VERSION: (u32, u32) = (1, 0);
/// The most bins the sequencers of one module acquire.
const MAX_BINS_PER_MODULE: u64 = 3_000_000;
const NANOSECONDS_PER_SECOND: f64 = 1e9;
/// The longest, in seconds, a sequencer is held back to line up with the others.
const MAX_LATENCY_CORRECTION: f64 = 1.0;

/// Compiles a timed schedule to the programs, waveforms and settings of the modules that the
/// hardware configuration wires its ports to.
///
/// Fails with `InvalidInput` if the schedule cannot be played on that hardware, and with
/// `Unsupported` if playing it takes something rfqontrol does not implement.
pub fn compile(schedule: &TimedSchedule, config: &HardwareConfig) -> Result<CompiledInstructions> {
    check_timed_schedule(schedule)?;
    config.check()?;
    check_config(config)?;
    let mut port_clocks = get_port_clocks(schedule)?;
    let crosstalk = Crosstalk::new(&config.hardware_options)?;
    crosstalk.add_port_clocks(schedule, &mut port_clocks)?;
    for (port, clock) in &port_clocks {
        if ![BASEBAND_CLOCK, DIGITAL_CLOCK].contains(&clock.as_str())
            && !crosstalk.is_empty()
            && !schedule.clocks.contains_key(clock)
        {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "the crosstalk is compensated on port '{port}' and clock '{clock}', which \
                     has no frequency in the schedule"
                ),
            ));
        }
    }
    check_acquisition_labels(schedule)?;
    let mut feedback = get_feedback(schedule, &port_clocks)?;
    let sequencers = assign_sequencers(&port_clocks, config)?;
    // A QTM compares a count with its threshold itself, and sends one trigger or none.
    for sequencer in sequencers
        .iter()
        .filter(|sequencer| timetag::is_timetag(sequencer))
    {
        feedback.set_sends_one_trigger(&sequencer.port, &sequencer.clock);
    }
    let switched = add_output_switches(schedule, config, &sequencers)?;
    let schedule = switched.as_ref().unwrap_or(schedule);
    let latencies = get_latency_corrections(&port_clocks, &config.hardware_options)?;
    let lo_frequencies =
        get_local_oscillator_frequencies(&sequencers, &config.hardware_options, &schedule.clocks)?;
    feedback.place_resets(schedule, &port_clocks, &latencies)?;

    let mut clusters: BTreeMap<String, ClusterInstructions> = BTreeMap::new();
    // The sequencers of a module follow one another, by index.
    for module_sequencers in sequencers
        .chunk_by(|first, second| first.cluster == second.cluster && first.slot == second.slot)
    {
        let first = &module_sequencers[0];
        let cluster = get_cluster(config, &first.cluster)?;
        let module = compile_module(
            schedule,
            config,
            module_sequencers,
            &latencies,
            &feedback,
            &lo_frequencies,
            &crosstalk,
        )?;
        clusters
            .entry(first.cluster.clone())
            .or_insert_with(|| ClusterInstructions {
                repetitions: schedule.repetitions,
                settings: ClusterSettings {
                    reference_source: cluster.reference_source,
                },
                modules: BTreeMap::new(),
            })
            .modules
            .insert(first.slot, module);
    }
    let generic = get_generic_settings(config, &lo_frequencies)?;
    if !generic.is_empty() && clusters.contains_key(GENERIC_NAME) {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "a cluster is called '{GENERIC_NAME}', which is what the settings of the local \
                 oscillators outside the clusters are compiled under; give it another name"
            ),
        ));
    }
    Ok(CompiledInstructions { clusters, generic })
}

/// The schedule with the markers of `rf_output_on: auto` added; none if nothing asks for them.
fn add_output_switches(
    schedule: &TimedSchedule,
    config: &HardwareConfig,
    sequencers: &[Sequencer],
) -> Result<Option<TimedSchedule>> {
    let mut automatic = BTreeSet::new();
    for sequencer in sequencers {
        let mode = get_rf_output_mode(config, sequencer)?;
        if mode == RfOutputMode::Auto && !is_digital(sequencer) {
            automatic.insert((sequencer.port.clone(), sequencer.clock.clone()));
        }
    }
    if automatic.is_empty() {
        return Ok(None);
    }
    switches::add_output_switches(schedule, &automatic).map(Some)
}

/// The `rf_output_on` of the module a sequencer is on.
fn get_rf_output_mode(config: &HardwareConfig, sequencer: &Sequencer) -> Result<RfOutputMode> {
    let mode = get_cluster(config, &sequencer.cluster)?
        .modules
        .get(&sequencer.slot)
        .and_then(|module| module.rf_output_on)
        .unwrap_or_default();
    if mode == RfOutputMode::Auto && !is_rf(sequencer.module_type) {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "the module in slot {} of '{}' is a {}; 'rf_output_on' is of an RF module",
                sequencer.slot, sequencer.cluster, sequencer.module_type
            ),
        ));
    }
    Ok(mode)
}

/// What the local oscillators outside the clusters are set to: `<name>.<what>` and a number.
fn get_generic_settings(
    config: &HardwareConfig,
    lo_frequencies: &BTreeMap<String, f64>,
) -> Result<BTreeMap<String, f64>> {
    let mut generic = BTreeMap::new();
    for (name, frequency) in lo_frequencies {
        let Some(InstrumentDescription::LocalOscillator(oscillator)) =
            config.hardware_description.get(name)
        else {
            continue;
        };
        if let Some(other) = &oscillator.generic_icc_name
            && other != GENERIC_NAME
        {
            return Err(Error::new(
                ErrorKind::Unsupported,
                format!(
                    "the local oscillator '{name}' has the 'generic_icc_name' '{other}'; only \
                     '{GENERIC_NAME}' is supported"
                ),
            ));
        }
        generic.insert(format!("{name}.{}", oscillator.frequency_param), *frequency);
        if let Some(power) = oscillator.power {
            #[allow(clippy::cast_precision_loss)] // A power: a small whole number.
            generic.insert(format!("{name}.{}", oscillator.power_param), power as f64);
        }
    }
    Ok(generic)
}

fn compile_module(
    schedule: &TimedSchedule,
    config: &HardwareConfig,
    sequencers: &[Sequencer],
    latencies: &BTreeMap<String, i64>,
    feedback: &Feedback,
    lo_frequencies: &BTreeMap<String, f64>,
    crosstalk: &Crosstalk,
) -> Result<ModuleInstructions> {
    let first = &sequencers[0];
    let options = &config.hardware_options;
    let rf_output_mode = get_rf_output_mode(config, first)?;
    let mut settings = get_module_settings(first.module_type, sequencers, options)?;

    let mut compiled = BTreeMap::new();
    let mut bin_count: u64 = 0;
    let mut trace_count = 0;
    for sequencer in sequencers {
        // The baseband clock and the digital one are at zero hertz without being listed.
        let clock_frequency = if [BASEBAND_CLOCK, DIGITAL_CLOCK].contains(&sequencer.clock.as_str())
        {
            Some(0.0)
        } else {
            schedule.clocks.get(&sequencer.clock).copied()
        };
        let modulation = if is_digital(sequencer) || timetag::is_timetag(sequencer) {
            // A marker is not modulated.
            Modulation {
                nco_en: false,
                modulation_freq: None,
            }
        } else {
            assign_frequencies(
                sequencer,
                options,
                clock_frequency,
                &mut settings,
                lo_frequencies,
            )?
        };
        let key = get_port_clock(&sequencer.port, &sequencer.clock);
        let instructions = compile_sequencer(&SequencerInput {
            schedule,
            sequencer,
            config,
            options,
            modulation,
            latency: latencies.get(&key).copied().unwrap_or_default(),
            rf_output_mode,
            feedback,
            crosstalk,
        })?;
        bin_count += instructions
            .sequence
            .acquisitions
            .values()
            .map(|acquisition| u64::from(acquisition.num_bins))
            .sum::<u64>();
        let has_trace = instructions
            .acq_hardware_mapping
            .iter()
            .any(|acquisition| acquisition.protocol == AcquisitionProtocol::Trace);
        trace_count += u32::from(has_trace);
        compiled.insert(sequencer.index, instructions);
    }
    let get_module_error = |message: String| {
        Error::new(
            ErrorKind::InvalidInput,
            format!(
                "the module in slot {} of '{}' {message}",
                first.slot, first.cluster
            ),
        )
    };
    if bin_count > MAX_BINS_PER_MODULE {
        return Err(get_module_error(format!(
            "would acquire {bin_count} bins; it holds {MAX_BINS_PER_MODULE}"
        )));
    }
    // Each channel of a QTM has a scope of its own.
    if trace_count > 1 && first.module_type != ModuleType::Qtm {
        return Err(get_module_error(
            "would record traces on more than one port and clock; it records one".to_owned(),
        ));
    }
    Ok(ModuleInstructions {
        instrument_type: first.module_type,
        settings,
        sequencers: compiled,
    })
}

/// Whether a value is no further from zero than a limit. A value that is not a number is not.
fn is_within(value: f64, limit: f64) -> bool {
    value.abs() <= limit
}

/// Each port and clock that an operation plays or acquires on, in the order of first use.
fn get_port_clocks(schedule: &TimedSchedule) -> Result<Vec<(String, String)>> {
    let mut port_clocks: Vec<(String, String)> = Vec::new();
    for timed in schedule.get_leaf_operations() {
        let (Some(port), Some(clock)) = (get_port(&timed.operation), get_clock(&timed.operation))
        else {
            continue;
        };
        // Hardware options are given under `port-clock`, which a dash in either would garble.
        for (name, what) in [(port, "port"), (clock, "clock")] {
            if name.is_empty() || name.contains('-') {
                return Err(Error::new(
                    ErrorKind::InvalidInput,
                    format!("'{name}' cannot name a {what}; a name is not empty and has no '-'"),
                ));
            }
        }
        let is_known = port_clocks
            .iter()
            .any(|(known_port, known_clock)| known_port == port && known_clock == clock);
        if !is_known {
            port_clocks.push((port.to_owned(), clock.to_owned()));
        }
    }
    Ok(port_clocks)
}

/// Checks that a label names acquisitions of one kind, on one port and clock, so that their
/// results can be told apart.
fn check_acquisition_labels(schedule: &TimedSchedule) -> Result<()> {
    let mut labels: BTreeMap<&str, &PulseOperation> = BTreeMap::new();
    for timed in schedule.get_leaf_operations() {
        let operation = &timed.operation;
        let Some(label) = get_acq_label(operation) else {
            continue;
        };
        let Some(first) = labels.get(label) else {
            labels.insert(label, operation);
            continue;
        };
        let get_invalid = |reason: &str| {
            Err(Error::new(
                ErrorKind::InvalidInput,
                format!("the acquisitions labelled '{label}' {reason}"),
            ))
        };
        if get_port(first) != get_port(operation) || get_clock(first) != get_clock(operation) {
            return get_invalid("are on more than one port and clock; a label is used on one");
        }
        let is_same_kind = match (first, operation) {
            (
                PulseOperation::IqIntegration {
                    weights_a: first_weights,
                    average_segment_repetitions: first_average,
                    ..
                },
                PulseOperation::IqIntegration {
                    weights_a,
                    average_segment_repetitions,
                    ..
                },
            ) => {
                first_weights.is_some() == weights_a.is_some()
                    && first_average == average_segment_repetitions
            }
            (
                PulseOperation::ThresholdedIqIntegration {
                    average_segment_repetitions: first_average,
                    ..
                },
                PulseOperation::ThresholdedIqIntegration {
                    average_segment_repetitions,
                    ..
                },
            ) => first_average == average_segment_repetitions,
            (
                PulseOperation::TriggerCount {
                    average_segment_repetitions: first_average,
                    ..
                },
                PulseOperation::TriggerCount {
                    average_segment_repetitions,
                    ..
                },
            ) => first_average == average_segment_repetitions,
            (
                PulseOperation::TriggerCountDistribution { .. },
                PulseOperation::TriggerCountDistribution { .. },
            ) => true,
            (
                PulseOperation::ThresholdedTriggerCount {
                    average_segment_repetitions: first_average,
                    threshold: first_threshold,
                    feedback_trigger_condition: first_condition,
                    ..
                },
                PulseOperation::ThresholdedTriggerCount {
                    average_segment_repetitions,
                    threshold,
                    feedback_trigger_condition,
                    ..
                },
            ) => {
                first_average == average_segment_repetitions
                    && first_threshold == threshold
                    && first_condition == feedback_trigger_condition
            }
            (PulseOperation::Trace { .. }, PulseOperation::Trace { .. }) => {
                return get_invalid("are more than one trace; a trace has a label of its own");
            }
            (
                PulseOperation::Timetag {
                    average_segment_repetitions: first_average,
                    ..
                },
                PulseOperation::Timetag {
                    average_segment_repetitions,
                    ..
                },
            ) => first_average == average_segment_repetitions,
            (PulseOperation::TimetagTrace { .. }, PulseOperation::TimetagTrace { .. }) => true,
            _ => false,
        };
        if !is_same_kind {
            return get_invalid(
                "differ in kind, in whether repetitions are averaged, or in the threshold or the \
                 condition of a count; a label names one kind",
            );
        }
    }
    Ok(())
}

/// Nanoseconds each sequencer starts after the earliest, by `port-clock`.
fn get_latency_corrections(
    port_clocks: &[(String, String)],
    options: &HardwareOptions,
) -> Result<BTreeMap<String, i64>> {
    let mut corrections = BTreeMap::new();
    for (port, clock) in port_clocks {
        let key = get_port_clock(port, clock);
        let correction = options
            .latency_corrections
            .get(&key)
            .copied()
            .unwrap_or_default();
        if !is_within(correction, MAX_LATENCY_CORRECTION) {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "the latency correction of '{key}' is {correction} s; it is between \
                     -{MAX_LATENCY_CORRECTION} s and {MAX_LATENCY_CORRECTION} s"
                ),
            ));
        }
        corrections.insert(key, correction);
    }
    let earliest = corrections.values().copied().fold(f64::INFINITY, f64::min);
    Ok(corrections
        .into_iter()
        .map(|(key, correction)| {
            let relative = ((correction - earliest) * NANOSECONDS_PER_SECOND).round_ties_even();
            #[allow(clippy::cast_possible_truncation)] // At most two seconds: checked above.
            (key, relative as i64)
        })
        .collect())
}

/// Refuses what the configuration asks for that is not implemented, rather than compiling as
/// if it were not there.
fn check_config(config: &HardwareConfig) -> Result<()> {
    let get_unsupported = |what: &str| {
        Err(Error::new(
            ErrorKind::Unsupported,
            format!("the hardware configuration sets {what}, which is not supported"),
        ))
    };
    let options = &config.hardware_options;
    if config
        .compiler_options
        .is_some_and(|options| options.retime_allowed)
    {
        return get_unsupported("compiler_options.retime_allowed");
    }
    for (key, correction) in &options.distortion_corrections {
        match correction {
            DistortionCorrection::Hardware(_) => {
                return get_unsupported(&format!(
                    "a hardware distortion correction, of the filters of a module's outputs, \
                     for '{key}'"
                ));
            }
            DistortionCorrection::Software(software) => {
                if let DistortionFilter::Other { filter_func, .. } = &software.filter {
                    return Err(distortion::get_unsupported_filter(filter_func));
                }
            }
        }
    }
    let unimplemented_options = [
        (
            "net_zero_pulse_parameters",
            options
                .net_zero_pulse_parameters
                .as_ref()
                .is_some_and(|map| !map.is_empty()),
        ),
        (
            "source_mode",
            options
                .source_mode
                .as_ref()
                .is_some_and(|map| !map.is_empty()),
        ),
        (
            "measure_mode",
            options
                .measure_mode
                .as_ref()
                .is_some_and(|map| !map.is_empty()),
        ),
        (
            "slew_rate",
            options
                .slew_rate
                .as_ref()
                .is_some_and(|map| !map.is_empty()),
        ),
        (
            "integration_time",
            options
                .integration_time
                .as_ref()
                .is_some_and(|map| !map.is_empty()),
        ),
        (
            "safe_voltage_range",
            options
                .safe_voltage_range
                .as_ref()
                .is_some_and(|map| !map.is_empty()),
        ),
    ];
    for (name, is_set) in unimplemented_options {
        if is_set {
            return get_unsupported(&format!("the hardware option '{name}'"));
        }
    }
    for (key, sequencer_options) in &options.sequencer_options {
        if sequencer_options.qasm_hook_func.is_some() {
            return get_unsupported(&format!("'qasm_hook_func' for '{key}'"));
        }
        if sequencer_options
            .qasm_isa_version
            .is_some_and(|version| version != QASM_ISA_VERSION)
        {
            return get_unsupported(&format!("a 'qasm_isa_version' other than 1.0 for '{key}'"));
        }
    }
    for (name, instrument) in &config.hardware_description {
        let InstrumentDescription::Cluster(cluster) = instrument else {
            continue;
        };
        if cluster.sync_on_external_trigger.is_some() {
            return get_unsupported(&format!("'sync_on_external_trigger' for '{name}'"));
        }
        let has_other_version = cluster.modules.values().any(|module| {
            module
                .sequencer_isa_version
                .is_some_and(|version| version != QASM_ISA_VERSION)
        });
        if has_other_version {
            return get_unsupported(&format!(
                "a 'sequencer_isa_version' other than 1.0 in '{name}'"
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
