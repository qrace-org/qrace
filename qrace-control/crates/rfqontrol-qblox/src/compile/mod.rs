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
mod tests {
    use super::*;
    use crate::config::{LoCalibration, SidebandCalibration};

    const CONFIG: &str = r#"{
        "hardware_description": {"cluster0": {"instrument_type": "Cluster", "ref": "external", "modules": {
            "2": {"instrument_type": "QCM"}, "4": {"instrument_type": "QRM"}, "6": {"instrument_type": "QCM_RF"}
        }}},
        "hardware_options": OPTIONS,
        "connectivity": {"graph": [
            ["cluster0.module2.complex_output_0", "q0:mw"],
            ["cluster0.module4.complex_output_0", "q0:res"],
            ["cluster0.module4.complex_input_0", "q0:res"],
            ["cluster0.module6.complex_output_0", "q1:mw"],
            ["cluster0.module6.complex_output_1", "q2:mw"]
        ]}
    }"#;
    const PULSE: &str = r#"{"time": 0, "name": "GaussPulse", "amplitude": 0.5, "duration": 2e-8, "port": "q0:mw", "clock": "q0.01"}"#;

    fn compile_test(operations: &str, options: &str) -> Result<CompiledInstructions> {
        let schedule = TimedSchedule::from_json(&format!(
            r#"{{"name": "test", "clocks": {{"q0.01": 5e7, "q0.ro": 3e7, "q1.01": 5.1e9, "q2.01": 5.2e9}},
                "operations": [{operations}]}}"#
        ))?;
        let config = HardwareConfig::from_json(&CONFIG.replace("OPTIONS", options))?;
        compile(&schedule, &config)
    }

    fn get_acquisition(label: &str, port: &str, extra: &str) -> String {
        format!(
            r#"{{"time": 0, "name": "IQIntegration", "duration": 3e-7, "acq_label": "{label}", "port": "{port}",
                "clock": "q0.ro"{extra}}}"#
        )
    }

    #[test]
    fn only_modules_and_sequencers_that_are_used_are_compiled_for() {
        let compiled = compile_test(PULSE, "{}").unwrap();

        let cluster = &compiled.clusters["cluster0"];
        assert_eq!(
            cluster.settings.reference_source,
            crate::config::ReferenceSource::External
        );
        assert_eq!(cluster.modules.keys().collect::<Vec<_>>(), [&2]);
        let sequencer = &cluster.modules[&2].sequencers[&0];
        assert_eq!(sequencer.settings.port, "q0:mw");
        assert_eq!(sequencer.settings.modulation_freq, Some(5e7));
        assert!(
            sequencer
                .sequence
                .program
                .contains(" play 0,0,20 # play GaussPulse (20 ns)\n")
        );
        assert!(sequencer.acq_hardware_mapping.is_empty());
    }

    #[test]
    fn an_acquisition_is_mapped_to_its_bin() {
        let operations = [
            get_acquisition("mean", "q0:res", ""),
            get_acquisition(
                "shots",
                "q0:res",
                r#", "average_segment_repetitions": false"#,
            )
            .replace(": 0,", ": 1e-6,"),
        ]
        .join(",");

        let compiled = compile_test(&operations, "{}").unwrap();

        let mapping =
            &compiled.clusters["cluster0"].modules[&4].sequencers[&0].acq_hardware_mapping;
        assert_eq!(
            *mapping,
            [
                AcquisitionMapping {
                    acq_label: "mean".to_owned(),
                    protocol: AcquisitionProtocol::SsbIntegrationComplex,
                    qblox_acq_index: 0,
                    bin_mode: BinMode::Average,
                    qblox_acq_bin: 0,
                    bins_per_repetition: 0,
                    count_threshold: None,
                },
                AcquisitionMapping {
                    acq_label: "shots".to_owned(),
                    protocol: AcquisitionProtocol::SsbIntegrationComplex,
                    qblox_acq_index: 0,
                    bin_mode: BinMode::Append,
                    qblox_acq_bin: 1,
                    bins_per_repetition: 1,
                    count_threshold: None,
                },
            ]
        );
    }

    fn get_loop(time: u32, repetitions: u32, pass: u32, operations: &str) -> String {
        format!(
            r#"{{"time": {time}e-9, "name": "LoopOperation", "repetitions": {repetitions},
                "pass_duration": {pass}e-9, "operations": [{operations}]}}"#
        )
    }

    fn at(operation: &str, time: u32) -> String {
        operation.replacen(r#""time": 0"#, &format!(r#""time": {time}e-9"#), 1)
    }

    #[test]
    fn each_pass_of_a_loop_has_bins_of_its_own() {
        let shots = r#", "average_segment_repetitions": false"#;
        let inner = [
            at(&get_acquisition("mean", "q0:res", ""), 400),
            at(&get_acquisition("shots", "q0:res", shots), 800),
        ];
        let operations = [
            get_acquisition("first", "q0:res", ""),
            get_loop(400, 3, 800, &inner.join(",")),
            at(&get_acquisition("mean", "q0:res", ""), 2800),
        ];

        let compiled = compile_test(&operations.join(","), "{}").unwrap();

        let sequencer = &compiled.clusters["cluster0"].modules[&4].sequencers[&0];
        let bins: Vec<(&str, u32, u32)> = sequencer
            .acq_hardware_mapping
            .iter()
            .map(|mapping| {
                let label = mapping.acq_label.as_str();
                (label, mapping.qblox_acq_bin, mapping.bins_per_repetition)
            })
            .collect();
        // Five averaged bins, then three for each of the repetitions that are kept.
        assert_eq!(
            bins,
            [
                ("first", 0, 0),
                ("mean", 1, 0),
                ("shots", 5, 3),
                ("mean", 2, 0),
                ("shots", 6, 3),
                ("mean", 3, 0),
                ("shots", 7, 3),
                ("mean", 4, 0),
            ]
        );
        assert_eq!(sequencer.sequence.acquisitions["0"].num_bins, 5 + 3);
        assert_eq!(
            get_loop_body(&compiled, 4),
            [
                "reset_ph",
                "upd_param 4",
                "acquire 0,R0,4",
                "add R0,1,R0",
                "wait 396",
                "move 3,R4",
                "loop16:",
                "acquire 0,R0,4",
                "add R0,1,R0",
                "wait 396",
                "acquire 0,R1,4",
                "add R1,1,R1",
                "wait 396",
                // Nothing is counted back: the next pass has the next bins.
                "loop R4,@loop16",
                "acquire 0,R0,4",
                "add R0,1,R0",
                "wait 296",
                // The five that are averaged are counted back for the next repetition.
                "sub R0,5,R0",
                "loop R2,@loop6",
                "add R0,5,R0",
                "stop",
            ]
        );
    }

    #[test]
    fn a_port_and_clock_with_nothing_in_a_loop_wait_for_as_long() {
        let operations = [
            get_loop(0, 4, 100, PULSE),
            at(&get_acquisition("after", "q0:res", ""), 400),
        ];

        let compiled = compile_test(&operations.join(","), "{}").unwrap();

        let drive = get_loop_body(&compiled, 2);
        assert_eq!(
            drive[2..6],
            [
                "move 4,R2",
                "loop8:",
                "set_awg_gain 16369,0",
                "play 0,0,100"
            ]
        );
        let readout = get_loop_body(&compiled, 4);
        assert_eq!(
            readout[..3],
            ["reset_ph", "upd_param 404", "acquire 0,R0,4"]
        );
    }

    #[test]
    fn a_result_is_acquired_and_played_on_in_each_pass_of_a_loop() {
        let shots = r#", "average_segment_repetitions": false"#;
        let pass = [
            get_feedback_readout(0, "q0", "q0.ro"),
            get_conditional(
                800,
                404,
                "q0",
                &[
                    at(PULSE, 800),
                    at(&get_acquisition("then", "q0:res", shots), 840),
                ]
                .join(","),
            ),
        ]
        .join(",");

        let compiled = compile_test(&get_loop(0, 3, 2000, &pass), "{}").unwrap();

        // The count of triggers is set back as each pass acquires.
        let drive = get_loop_body(&compiled, 2);
        assert_eq!(
            drive,
            [
                "reset_ph",
                "upd_param 4",
                "move 3,R2",
                "loop9:",
                "wait 4",
                "latch_rst 796",
                "set_cond 1,1,0,4",
                "set_awg_gain 16369,0",
                "play 0,0,400",
                "set_cond 1,1,1,4",
                "upd_param 400",
                "set_cond 0,0,0,0",
                "wait 796",
                "loop R2,@loop9",
                "loop R0,@loop4",
                "stop",
            ]
        );
        let readout = get_loop_body(&compiled, 4);
        assert_eq!(
            readout[2..],
            [
                "move 3,R4",
                "loop12:",
                "acquire 0,R0,4",
                "add R0,1,R0",
                "latch_rst 796",
                "set_cond 1,1,0,4",
                "wait 40",
                "acquire 0,R1,4",
                "add R1,1,R1",
                "wait 356",
                "set_cond 1,1,1,4",
                "upd_param 392",
                "set_cond 0,0,0,0",
                "wait 796",
                "loop R4,@loop12",
                // The three results of the passes are averaged over the repetitions.
                "sub R0,3,R0",
                "loop R2,@loop7",
                "add R0,3,R0",
                "stop",
            ]
        );
        let sequencer = &compiled.clusters["cluster0"].modules[&4].sequencers[&0];
        assert!(sequencer.settings.thresholded_acq_trigger_write_en);
        assert_eq!(sequencer.sequence.acquisitions["0"].num_bins, 6);
    }

    #[test]
    fn a_loop_that_cannot_be_run_is_refused() {
        let get_error =
            |operations: &[String]| compile_test(&operations.join(","), "{}").unwrap_err();
        let acquisition = get_acquisition("m", "q0:res", "");

        let not_alone = get_error(&[get_loop(0, 4, 100, PULSE), at(PULSE, 200)]);
        let pass_end = get_error(&[get_loop(
            0,
            4,
            20,
            &format!(
                r#"{PULSE}, {{"time": 20e-9, "name": "ShiftClockPhase", "phase_shift": 90, "clock": "q0.01"}}"#
            ),
        )]);
        let too_close = get_error(&[get_loop(
            0,
            4,
            200,
            &at(&acquisition, 8).replace("3e-7", "1e-7"),
        )]);
        let trace = get_error(&[get_loop(
            0,
            2,
            1000,
            r#"{"time": 0, "name": "Trace", "duration": 1e-7, "acq_label": "t", "port": "q0:res", "clock": "q0.ro"}"#,
        )]);
        let conditional = |time: u32| get_conditional(time, 24, "q0", &at(PULSE, time));
        let result_of_no_loop = get_error(&[
            get_feedback_readout(0, "q0", "q0.ro"),
            get_loop(800, 2, 1000, &conditional(800)),
        ]);
        let result_of_a_loop = get_error(&[
            get_loop(0, 2, 1000, &get_feedback_readout(0, "q0", "q0.ro")),
            conditional(2400),
        ]);
        let result_of_the_pass_before = get_error(&[get_loop(
            0,
            2,
            2000,
            &[conditional(0), get_feedback_readout(1000, "q0", "q0.ro")].join(","),
        )]);
        let trigger = get_error(&[get_loop(
            0,
            2,
            1000,
            r#"{"time": 0, "name": "TimetagTrace", "duration": 1e-7, "acq_label": "t", "port": "q0:res"}"#,
        )]);

        for (error, kind, parts) in [
            (
                &not_alone,
                ErrorKind::InvalidInput,
                &[
                    "operation 1 is",
                    "from 200 ns to 220 ns",
                    "operation 0, a LoopOperation",
                    "0 ns to 400 ns",
                    "written out",
                ][..],
            ),
            (
                &pass_end,
                ErrorKind::InvalidInput,
                &["at 20 ns, as a pass of a loop ends", "leave 4 ns"][..],
            ),
            (
                &too_close,
                ErrorKind::InvalidInput,
                &["starts at 208 ns", "at 8 ns", "300 ns apart"][..],
            ),
            (
                &trace,
                ErrorKind::InvalidInput,
                &["'t' is a trace in a loop"][..],
            ),
            (
                &result_of_no_loop,
                ErrorKind::Unsupported,
                &[
                    "operation 0 of operation 1 is a ConditionalOperation on 'q0'",
                    "Acquire it in the loop of the conditional",
                    "written out",
                ][..],
            ),
            (
                &result_of_a_loop,
                ErrorKind::Unsupported,
                &["operation 1 is a ConditionalOperation on 'q0'"][..],
            ),
            (
                &result_of_the_pass_before,
                ErrorKind::InvalidInput,
                &[
                    "operation 0 of operation 0 is a ConditionalOperation on 'q0'",
                    "no acquisition before it",
                ][..],
            ),
            (
                &trigger,
                ErrorKind::InvalidInput,
                &["a TimetagTrace needs a QTM"][..],
            ),
        ] {
            assert_eq!(error.kind, kind, "{}", error.message);
            for part in parts {
                assert!(
                    error.message.contains(part),
                    "no {part:?} in: {}",
                    error.message
                );
            }
        }
    }

    #[test]
    fn compiled_instructions_survive_a_round_trip_through_json() {
        let compiled = compile_test(
            &[PULSE.to_owned(), get_acquisition("m0", "q0:res", "")].join(","),
            "{}",
        )
        .unwrap();

        let json = serde_json::to_string(&compiled).unwrap();

        assert_eq!(
            serde_json::from_str::<CompiledInstructions>(&json).unwrap(),
            compiled
        );
        assert!(json.contains(r#""init_gain_awg_path_I":1.0"#), "{json}");
    }

    #[test]
    fn sequencers_start_later_by_how_much_their_latency_correction_exceeds_the_least() {
        let operations = [PULSE.to_owned(), get_acquisition("m0", "q0:res", "")].join(",");

        let compiled = compile_test(
            &operations,
            r#"{"latency_corrections": {"q0:mw-q0.01": 2e-8, "q0:res-q0.ro": -4e-9}}"#,
        )
        .unwrap();

        let modules = &compiled.clusters["cluster0"].modules;
        assert!(
            modules[&2].sequencers[&0]
                .sequence
                .program
                .contains(" upd_param 32 \n")
        );
        assert!(
            modules[&4].sequencers[&0]
                .sequence
                .program
                .contains("latency correction of 4 + 0 ns")
        );
    }

    #[test]
    fn schedules_that_cannot_be_compiled_are_invalid_input() {
        let cases = [
            // A dash in a name.
            PULSE.replace("q0.01", "q0-01"),
            // A label on two ports, of two kinds, and on two traces.
            [
                get_acquisition("m0", "q0:res", ""),
                get_acquisition("m0", "q1:res", ""),
            ]
            .join(","),
            [
                get_acquisition("m0", "q0:res", ""),
                get_acquisition(
                    "m0",
                    "q0:res",
                    r#", "weights_a": [1, 1], "weights_b": [1, 1]"#,
                ),
            ]
            .join(","),
            [
                get_acquisition("m0", "q0:res", ""),
                get_acquisition("m0", "q0:res", "").replace("IQIntegration", "Trace"),
            ]
            .join(","),
            // A clock without a frequency, and no operations at all.
            PULSE.replace("q0.01", "q0.12"),
        ];
        for case in &cases {
            let error = compile_test(case, "{}").unwrap_err();

            assert_eq!(
                error.kind,
                ErrorKind::InvalidInput,
                "{case}: {}",
                error.message
            );
        }
    }

    #[test]
    fn a_port_on_real_channels_plays_and_acquires_on_one_of_each() {
        let real = CONFIG
            .replace("module4.complex_output_0", "module4.real_output_0")
            .replace("module4.complex_input_0", "module4.real_input_1");
        let schedule = TimedSchedule::from_json(&format!(
            r#"{{"name": "test", "clocks": {{"q0.ro": 3e7}}, "operations": [{}]}}"#,
            get_acquisition("m0", "q0:res", "")
        ))
        .unwrap();
        let compile_with = |config: &str, options: &str| {
            let config = HardwareConfig::from_json(&config.replace("OPTIONS", options))?;
            compile(&schedule, &config)
        };

        let compiled = compile_with(&real, r#"{"input_gain": {"q0:res-q0.ro": 4}}"#).unwrap();
        let complex_gain = r#"{"input_gain": {"q0:res-q0.ro": {"gain_I": 2, "gain_Q": 2}}}"#;
        let on_real = compile_with(&real, complex_gain).unwrap_err();
        let on_complex =
            compile_with(CONFIG, r#"{"input_gain": {"q0:res-q0.ro": 4}}"#).unwrap_err();

        let module = &compiled.clusters["cluster0"].modules[&4];
        let settings = &module.sequencers[&0].settings;
        assert_eq!(settings.channel_name, "real_output_0");
        assert_eq!(
            settings.channel_name_measure.as_deref(),
            Some("real_input_1")
        );
        assert_eq!(settings.connected_output_indices, [0]);
        assert_eq!(settings.connected_input_indices, [1]);
        // The gain is that of the input the port is wired to.
        assert_eq!(
            (module.settings.in0_gain, module.settings.in1_gain),
            (None, Some(4))
        );
        for (error, part) in [
            (on_real, "it takes one number on a real channel"),
            (
                on_complex,
                "it takes 'gain_I' and 'gain_Q' on a complex channel",
            ),
        ] {
            assert_eq!(error.kind, ErrorKind::InvalidInput, "{}", error.message);
            assert!(error.message.contains(part), "{}", error.message);
        }
    }

    #[test]
    fn hardware_options_that_do_not_fit_the_module_are_invalid_input() {
        let rf_pulses = [
            PULSE.replace("q0:mw", "q1:mw").replace("q0.01", "q1.01"),
            PULSE.replace("q0:mw", "q2:mw").replace("q0.01", "q2.01"),
        ]
        .join(",");
        let cases = [
            (PULSE, r#"{"output_att": {"q0:mw-q0.01": 4}}"#),
            (PULSE, r#"{"input_att": {"q0:mw-q0.01": 4}}"#),
            (
                PULSE,
                r#"{"input_gain": {"q0:mw-q0.01": {"gain_I": 2, "gain_Q": 2}}}"#,
            ),
            (
                PULSE,
                r#"{"mixer_corrections": {"q0:mw-q0.01": {"dc_offset_i": 2.6}}}"#,
            ),
            (
                PULSE,
                r#"{"mixer_corrections": {"q0:mw-q0.01": {"amp_ratio": 2.5}}}"#,
            ),
            (
                PULSE,
                r#"{"mixer_corrections": {"q0:mw-q0.01": {"phase_error": 50}}}"#,
            ),
            (
                PULSE,
                r#"{"sequencer_options": {"q0:mw-q0.01": {"init_gain_awg_path_I": 1.5}}}"#,
            ),
            (PULSE, r#"{"nco_prop_delay_comp": {"q0:mw-q0.01": 200}}"#),
            (PULSE, r#"{"latency_corrections": {"q0:mw-q0.01": 5}}"#),
            (
                rf_pulses.as_str(),
                r#"{"modulation_frequencies": {"q1:mw-q1.01": {"interm_freq": 1e8}, "q2:mw-q2.01": {"interm_freq": 1e8}},
                    "output_att": {"q1:mw-q1.01": 4.5}}"#,
            ),
            (
                rf_pulses.as_str(),
                r#"{"modulation_frequencies": {"q1:mw-q1.01": {"interm_freq": 1e8}, "q2:mw-q2.01": {"interm_freq": 1e8}},
                    "mixer_corrections": {"q1:mw-q1.01": {"dc_offset_q": -0.06}}}"#,
            ),
        ];
        for (operations, options) in cases {
            let error = compile_test(operations, options).unwrap_err();

            assert_eq!(
                error.kind,
                ErrorKind::InvalidInput,
                "{options}: {}",
                error.message
            );
        }
    }

    #[test]
    fn ports_on_one_rf_output_share_its_local_oscillator() {
        let pulses = [
            PULSE.replace("q0:mw", "q1:mw").replace("q0.01", "q1.01"),
            PULSE.replace("q0:mw", "q1:mw").replace("q0.01", "q2.01"),
        ]
        .join(",");

        let compiled = compile_test(
            &pulses,
            r#"{"modulation_frequencies": {"q1:mw-q1.01": {"interm_freq": 1e8}}}"#,
        )
        .unwrap();
        let conflict = compile_test(
            &pulses,
            r#"{"modulation_frequencies": {"q1:mw-q1.01": {"interm_freq": 1e8}, "q1:mw-q2.01": {"interm_freq": 1e8}}}"#,
        );

        let module = &compiled.clusters["cluster0"].modules[&6];
        assert_eq!(module.settings.lo0_freq, Some(5e9));
        assert_eq!(module.sequencers[&1].settings.modulation_freq, Some(2e8));
        assert_eq!(conflict.unwrap_err().kind, ErrorKind::InvalidInput);
    }

    /// A readout that sends its result under a label, from `time` nanoseconds on.
    fn get_feedback_readout(time: u32, label: &str, clock: &str) -> String {
        format!(
            r#"{{"time": {time}e-9, "name": "ThresholdedIQIntegration", "duration": 3e-7,
                "acq_label": "m {label}", "port": "q0:res", "clock": "{clock}",
                "feedback_trigger_label": "{label}"}}"#
        )
    }

    fn get_conditional(time: u32, duration: u32, label: &str, operations: &str) -> String {
        format!(
            r#"{{"time": {time}e-9, "name": "ConditionalOperation", "duration": {duration}e-9,
                "feedback_trigger_label": "{label}", "operations": [{operations}]}}"#
        )
    }

    /// The drive's instructions in one repetition of a schedule that is played four times.
    fn get_repeated_drive(operations: &[String]) -> Vec<String> {
        let schedule = TimedSchedule::from_json(&format!(
            r#"{{"name": "test", "repetitions": 4, "clocks": {{"q0.01": 5e7, "q0.ro": 3e7}},
                "operations": [{}]}}"#,
            operations.join(",")
        ));
        let config = HardwareConfig::from_json(&CONFIG.replace("OPTIONS", "{}")).unwrap();
        let compiled = compile(&schedule.unwrap(), &config).unwrap();
        get_loop_body(&compiled, 2)
    }

    #[test]
    fn a_count_is_set_back_once_the_results_that_are_not_played_on_are_counted() {
        let readout = |time: u32| get_feedback_readout(time, "q0", "q0.ro");
        let conditional = get_conditional(700, 24, "q0", &at(PULSE, 700));
        let last = at(&get_acquisition("last", "q0:res", ""), 1000);
        let get_reset = |body: Vec<String>| body[..body.len().min(4)].to_vec();

        // Active reset: what is played on is the one result of a repetition.
        let alone = get_repeated_drive(&[readout(0), conditional.clone()]);
        // The last result of a repetition is counted 360 ns into the next, which starts 4 ns
        // after its schedule does.
        let followed = get_repeated_drive(&[readout(0), conditional, last]);

        assert_eq!(
            get_reset(alone),
            [
                "reset_ph",
                "upd_param 8",
                "latch_rst 696",
                "set_cond 1,1,0,4"
            ]
        );
        assert_eq!(
            get_reset(followed),
            [
                "reset_ph",
                "upd_param 368",
                "latch_rst 336",
                "set_cond 1,1,0,4"
            ]
        );
    }

    #[test]
    fn a_count_of_a_loop_is_set_back_after_the_result_of_the_pass_before() {
        let pass = [
            get_feedback_readout(0, "q0", "q0.ro"),
            get_conditional(700, 24, "q0", &at(PULSE, 700)),
            at(&get_acquisition("last", "q0:res", ""), 1000),
        ];

        let compiled = compile_test(&get_loop(0, 3, 1300, &pass.join(",")), "{}").unwrap();

        let drive = get_loop_body(&compiled, 2);
        let reset = drive.iter().position(|line| line.starts_with("latch_rst"));
        assert_eq!(drive[reset.unwrap() - 1], "wait 368", "{drive:?}");
    }

    #[test]
    fn a_result_that_would_be_counted_with_the_one_played_on_is_refused() {
        let first = get_acquisition("first", "q0:res", "");
        let readout = |time: u32| get_feedback_readout(time, "q0", "q0.ro");
        let conditional =
            |time: u32, duration: u32| get_conditional(time, duration, "q0", &at(PULSE, time));
        let later = at(&get_acquisition("later", "q0:res", ""), 800);
        let cases = [
            // It is counted at 664 ns, and what plays on the second starts at 660 ns.
            (
                [first, readout(300), conditional(660, 24)],
                "operation 0 sends its result to 'q0', and operation 2, a ConditionalOperation \
                 on the result of an acquisition after it, would count it with that one. The \
                 count is set back between the two, for which they have to be 12 ns further apart",
            ),
            // It is counted at 1464 ns, while the conditional is played.
            (
                [readout(0), conditional(700, 1000), later],
                "operation 2 sends its result to 'q0' while operation 1, a ConditionalOperation \
                 on an earlier one, is played, which would count it: operation 2 has to start \
                 236 ns later",
            ),
        ];
        for (operations, text) in cases {
            let error = compile_test(&operations.join(","), "{}").unwrap_err();

            assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
            assert!(error.to_string().contains(text), "{error}");
        }
    }

    /// The instructions of one repetition, without their comments.
    fn get_loop_body(compiled: &CompiledInstructions, slot: u32) -> Vec<String> {
        let program = &compiled.clusters["cluster0"].modules[&slot].sequencers[&0]
            .sequence
            .program;
        let get_instruction = |line: &str| {
            let instruction = line.split('#').next().unwrap_or_default();
            instruction.split_whitespace().collect::<Vec<_>>().join(" ")
        };
        let lines = program.lines().map(get_instruction);
        let body = lines.skip_while(|line| !line.starts_with("loop"));
        body.skip(1).filter(|line| !line.is_empty()).collect()
    }

    const SHIFT: &str =
        r#"{"time": 800e-9, "name": "ShiftClockPhase", "phase_shift": 90, "clock": "q0.01"}"#;

    #[test]
    fn a_conditional_that_only_shifts_a_phase_shifts_it_on_the_condition_and_right_after() {
        let later = PULSE.replace(r#""time": 0"#, r#""time": 900e-9"#);
        let operations = [
            get_feedback_readout(0, "q0", "q0.ro"),
            get_conditional(800, 4, "q0", SHIFT),
            later,
        ];

        let compiled = compile_test(&operations.join(","), "{}").unwrap();

        // The clock is that of the pulse's port, which so plays the conditional. What it sets
        // takes effect with the update after it.
        assert_eq!(
            get_loop_body(&compiled, 2),
            [
                "reset_ph",
                "upd_param 8",
                "latch_rst 796",
                "set_cond 1,1,0,4",
                "set_ph_delta 250000000",
                "set_cond 1,1,1,4",
                "upd_param 4",
                "set_cond 0,0,0,0",
                "upd_param 96",
                "set_awg_gain 16369,0",
                "play 0,0,20",
                "loop R0,@loop4",
                "stop",
            ]
        );
        let settings = &compiled.clusters["cluster0"].modules[&4].sequencers[&0].settings;
        assert!(settings.thresholded_acq_trigger_write_en);
        assert_eq!(settings.thresholded_acq_trigger_write_address, Some(1));
        let settings = &compiled.clusters["cluster0"].modules[&2].sequencers[&0].settings;
        assert!(!settings.thresholded_acq_trigger_write_en);
        let addresses: Vec<&u32> = settings
            .thresholded_acq_trigger_read_settings
            .keys()
            .collect();
        assert_eq!(addresses, [&1]);
    }

    #[test]
    fn what_a_conditional_sets_last_takes_effect_at_the_start_of_the_next_repetition() {
        let pulse = PULSE.replace(r#""time": 0"#, r#""time": 780e-9"#);
        let operations = [
            get_feedback_readout(0, "q0", "q0.ro"),
            get_conditional(780, 24, "q0", &format!("{pulse}, {SHIFT}")),
        ];

        let compiled = compile_test(&operations.join(","), "{}").unwrap();

        let body = get_loop_body(&compiled, 2);
        let position = |instruction: &str| body.iter().position(|line| line == instruction);
        assert_eq!(body[..2], ["reset_ph", "upd_param 8"]);
        assert_eq!(
            body[position("set_cond 1,1,0,4").unwrap()..position("set_cond 0,0,0,0").unwrap()],
            [
                "set_cond 1,1,0,4",
                "set_awg_gain 16369,0",
                "play 0,0,20",
                "set_ph_delta 250000000",
                "set_cond 1,1,1,4",
                "upd_param 20",
            ]
        );
    }

    #[test]
    fn a_conditional_plays_on_what_its_operator_makes_of_its_labels() {
        let on = |time: u32, fields: &str| {
            let pulse = PULSE.replace(r#""time": 0"#, &format!(r#""time": {time}e-9"#));
            format!(
                r#"{{"time": {time}e-9, "name": "ConditionalOperation", "duration": 24e-9,
                    "feedback_trigger_label": "first", {fields} "operations": [{pulse}]}}"#
            )
        };
        let operations = [
            get_feedback_readout(0, "first", "q0.ro"),
            get_feedback_readout(0, "second", "cl0.baseband"),
            on(700, r#""feedback_trigger_operator": "nor","#),
            on(
                800,
                r#""other_feedback_trigger_labels": ["second"], "feedback_trigger_operator": "and","#,
            ),
            on(
                900,
                r#""other_feedback_trigger_labels": ["second"], "feedback_trigger_operator": "xnor","#,
            ),
        ];

        let compiled = compile_test(&operations.join(","), "{}").unwrap();

        // Each ends with what holds when its operator does not, to wait as long.
        let body = get_loop_body(&compiled, 2);
        let conditions: Vec<&String> = body
            .iter()
            .filter(|line| line.starts_with("set_cond 1,"))
            .collect();
        assert_eq!(
            conditions,
            [
                "set_cond 1,1,1,4",
                "set_cond 1,1,0,4",
                "set_cond 1,3,2,4",
                "set_cond 1,3,3,4",
                "set_cond 1,3,5,4",
                "set_cond 1,3,4,4",
            ]
        );
        // The sequencer that plays reads both addresses.
        let settings = &compiled.clusters["cluster0"].modules[&2].sequencers[&0].settings;
        assert_eq!(settings.thresholded_acq_trigger_read_settings.len(), 2);
    }

    #[test]
    fn an_operator_on_labels_it_is_not_for_is_invalid_input() {
        let conditional = |fields: &str| {
            format!(
                r#"{}, {{"time": 700e-9, "name": "ConditionalOperation", "duration": 24e-9,
                    "feedback_trigger_label": "first", {fields} "operations": [{}]}}"#,
                get_feedback_readout(0, "first", "q0.ro"),
                PULSE.replace(r#""time": 0"#, r#""time": 700e-9"#)
            )
        };
        let cases = [
            (
                r#""feedback_trigger_operator": "xor","#,
                "the operator 'xor' or 'xnor' and one label in all; either is on two labels",
            ),
            (
                r#""other_feedback_trigger_labels": ["first"],"#,
                "with the label 'first' twice",
            ),
            (
                r#""other_feedback_trigger_labels": ["second"], "feedback_trigger_operator": "and","#,
                "is a ConditionalOperation on 'second', and no acquisition before it has that",
            ),
            (
                r#""feedback_trigger_operator": "not","#,
                "unknown variant `not`",
            ),
        ];
        for (fields, message) in cases {
            let error = compile_test(&conditional(fields), "{}").unwrap_err();
            assert_eq!(error.kind, ErrorKind::InvalidInput, "{fields}");
            assert!(error.to_string().contains(message), "{fields}: {error}");
        }
    }

    #[test]
    fn two_labels_have_an_address_each_and_a_sequencer_reads_those_it_plays_on() {
        let pulse = |time: u32| PULSE.replace(r#""time": 0"#, &format!(r#""time": {time}e-9"#));
        let operations = [
            get_feedback_readout(0, "first", "q0.ro"),
            get_feedback_readout(0, "second", "cl0.baseband"),
            get_conditional(700, 24, "second", &pulse(700)),
            get_conditional(800, 24, "first", &pulse(800)),
        ];

        let compiled = compile_test(&operations.join(","), "{}").unwrap();

        let body = get_loop_body(&compiled, 2);
        assert!(body.contains(&"set_cond 1,2,0,4".to_owned()), "{body:?}");
        assert!(body.contains(&"set_cond 1,1,0,4".to_owned()), "{body:?}");
        // The two results are acquired at once: the count is set back once.
        let resets = body.iter().filter(|line| line.starts_with("latch_rst"));
        assert_eq!(resets.count(), 1);
        let sequencers = &compiled.clusters["cluster0"].modules[&4].sequencers;
        let addresses: BTreeMap<&str, Option<u32>> = sequencers
            .values()
            .map(|sequencer| {
                let settings = &sequencer.settings;
                (
                    settings.clock.as_str(),
                    settings.thresholded_acq_trigger_write_address,
                )
            })
            .collect();
        assert_eq!(addresses["q0.ro"], Some(1));
        assert_eq!(addresses["cl0.baseband"], Some(2));
    }

    #[test]
    fn a_conditional_that_cannot_be_played_is_refused() {
        let pulse = |time: u32| PULSE.replace(r#""time": 0"#, &format!(r#""time": {time}e-9"#));
        let readout = get_feedback_readout(0, "q0", "q0.ro");
        let get_error =
            |operations: &[String]| compile_test(&operations.join(","), "{}").unwrap_err();

        let nothing_acquired = get_error(&[get_conditional(800, 24, "q0", &pulse(800))]);
        let two_labels = get_error(&[readout.clone(), get_feedback_readout(400, "other", "q0.ro")]);
        let forgotten = get_error(&[
            readout.clone(),
            get_feedback_readout(400, "other", "cl0.baseband"),
            get_conditional(800, 24, "q0", &pulse(800)),
            get_conditional(900, 24, "other", &pulse(900)),
        ]);
        let not_alone = get_error(&[
            readout.clone(),
            get_conditional(800, 104, "q0", &pulse(800)),
            pulse(850),
        ]);
        let counted_twice = get_error(&[
            readout.clone(),
            get_acquisition("again", "q0:res", "").replace(r#""time": 0"#, r#""time": 400e-9"#),
            get_conditional(800, 24, "q0", &pulse(800)),
        ]);
        let too_long = get_error(&[
            readout.clone(),
            get_conditional(800, 70000, "q0", &pulse(800)),
        ]);
        let acquires = get_error(&[
            readout.clone(),
            get_conditional(800, 304, "q0", &get_feedback_readout(800, "q1", "q0.ro")),
        ]);
        // What a conditional acquires on the port and clock of the result is sent too.
        let counted_in_conditional = get_error(&[
            readout.clone(),
            get_conditional(
                800,
                304,
                "q0",
                &get_acquisition("again", "q0:res", "")
                    .replace(r#""time": 0"#, r#""time": 800e-9"#),
            ),
            get_conditional(1200, 24, "q0", &pulse(1200)),
        ]);

        for (error, parts) in [
            (
                &nothing_acquired,
                &[
                    "operation 0",
                    "'q0'",
                    "no acquisition",
                    "Give it to the ThresholdedIQIntegration",
                ][..],
            ),
            (
                &two_labels,
                &[
                    "'q0:res'",
                    "'q0'",
                    "'other'",
                    "under one label. Give them the same",
                ][..],
            ),
            (
                &forgotten,
                &["operation 2", "'q0'", "400 ns", "forgotten"][..],
            ),
            (
                &not_alone,
                &[
                    "operation 2 is",
                    "850 ns",
                    "operation 1",
                    "800 ns to 904 ns",
                ][..],
            ),
            (&too_long, &["operation 1", "70000 ns", "65535 ns"][..]),
            (
                &counted_twice,
                &["operation 2", "operation 1 acquires", "400 ns"][..],
            ),
            (
                &counted_in_conditional,
                &["operation 2", "operation 1 acquires", "800 ns"][..],
            ),
        ] {
            assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
            for part in parts {
                assert!(error.message.contains(part), "no '{part}' in: {error}");
            }
        }
        assert_eq!(acquires.kind, ErrorKind::Unsupported, "{acquires}");
        assert!(
            acquires.message.contains(
                "operation 0 of operation 1 is an acquisition with a 'feedback_trigger_label' in \
                 a ConditionalOperation"
            ),
            "{acquires}"
        );
    }

    #[test]
    fn an_acquisition_in_a_conditional_is_acquired_on_the_condition() {
        let shots = r#", "average_segment_repetitions": false"#;
        let at = |operation: String, time: u32| {
            operation.replace(r#""time": 0"#, &format!(r#""time": {time}e-9"#))
        };
        let operations = [
            get_feedback_readout(0, "q0", "q0.ro"),
            get_conditional(
                800,
                404,
                "q0",
                &at(get_acquisition("again", "q0:res", shots), 800),
            ),
            at(get_acquisition("after", "q0:res", shots), 1600),
        ]
        .join(",");

        let compiled = compile_test(&operations, "{}").unwrap();

        let sequencer = &compiled.clusters["cluster0"].modules[&4].sequencers[&0];
        let program = &sequencer.sequence.program;
        let lines: Vec<&str> = program.lines().map(str::trim).collect();
        let start = lines
            .iter()
            .position(|line| line.starts_with("set_cond 1,1,0,4"))
            .unwrap();
        // The bin is counted whether it is acquired or not, so the one after it has its own.
        assert_eq!(
            lines[start + 1..start + 7]
                .iter()
                .filter(|line| !line.is_empty())
                .map(|line| line.split(" #").next().unwrap())
                .collect::<Vec<_>>(),
            [
                "acquire 0,R1,4",
                "add R1,1,R1",
                "wait 396",
                "set_cond 1,1,1,4"
            ],
            "{program}"
        );
        // The sequencer plays on its own result.
        assert_eq!(
            sequencer
                .settings
                .thresholded_acq_trigger_read_settings
                .keys()
                .collect::<Vec<_>>(),
            [&1]
        );
        let bins: Vec<_> = sequencer
            .acq_hardware_mapping
            .iter()
            .map(|mapping| (mapping.acq_label.as_str(), mapping.qblox_acq_bin))
            .collect();
        assert_eq!(bins, [("m q0", 0), ("again", 1), ("after", 2)]);
    }

    #[test]
    fn a_conditional_on_a_count_plays_on_its_threshold_and_condition() {
        let get_counted = |time: u32, label: &str, extra: &str| {
            get_count("ThresholdedTriggerCount", time, label, extra).replace(
                r#""acq_label""#,
                &format!(r#""feedback_trigger_label": "{label}", "acq_label""#),
            )
        };
        let pulse = |time: u32| {
            format!(
                r#"{{"time": {time}e-9, "name": "SquarePulse", "amplitude": 0.2, "duration": 2e-8,
                    "port": "q0:mw", "clock": "q0.01"}}"#
            )
        };
        let few = r#", "threshold": 3, "feedback_trigger_condition": "less_than""#;
        let graph = r#"[["cluster0.module2.complex_output_0", "q0:mw"], ["cluster0.module4.real_input_0", "q0:res"]]"#;
        let compile_on = |extra: &str| {
            let operations = [
                get_counted(0, "n", extra),
                get_conditional(1500, 24, "n", &pulse(1500)),
            ]
            .join(",");
            compile_markers(&operations, graph).unwrap()
        };
        let two_thresholds = [
            get_counted(0, "n", r#", "threshold": 5"#),
            get_counted(2000, "n", r#", "threshold": 6"#)
                .replace(r#""acq_label": "n""#, r#""acq_label": "other""#),
        ]
        .join(",");

        let many = compile_on(r#", "threshold": 5"#);
        let few = compile_on(few);
        let two_thresholds = compile_markers(&two_thresholds, graph).unwrap_err();

        for (compiled, is_inverted, count) in [(&many, false, 5), (&few, true, 3)] {
            let modules = &compiled.clusters["cluster0"].modules;
            let counting = &modules[&4].sequencers[&0].settings;
            assert!(counting.thresholded_acq_trigger_write_en);
            assert_eq!(counting.thresholded_acq_trigger_write_address, Some(1));
            // The sequencer that plays counts the triggers that were sent to it.
            let playing = &modules[&2].sequencers[&0];
            assert_eq!(
                playing.settings.thresholded_acq_trigger_read_settings,
                BTreeMap::from([(
                    1,
                    TriggerReadSettings {
                        thresholded_acq_trigger_invert: is_inverted,
                        thresholded_acq_trigger_count: count,
                    }
                )])
            );
            assert!(playing.sequence.program.contains(" set_cond 1,1,0,4 "));
        }
        assert_eq!(
            two_thresholds.kind,
            ErrorKind::InvalidInput,
            "{two_thresholds}"
        );
        assert!(
            two_thresholds
                .message
                .contains("operation 1 sends its result under the 'feedback_trigger_label' 'n'"),
            "{two_thresholds}"
        );
    }

    #[test]
    fn pulses_that_overlap_are_added_to_one_another_with_their_phases() {
        let square = |time: u32, phase: u32| {
            format!(
                r#"{{"time": {time}e-9, "name": "SquarePulse", "amplitude": 0.25, "duration": 2e-8,
                    "phase": {phase}, "port": "q0:mw", "clock": "q0.01"}}"#
            )
        };
        let operations = [square(0, 0), square(12, 90), square(100, 90)];

        let compiled = compile_test(&operations.join(","), "{}").unwrap();

        // The second is a quarter turn from the first: where both play, it is on the other
        // path. qblox-scheduler leaves the phase of a pulse out when it adds it to another.
        assert_eq!(
            get_loop_body(&compiled, 2),
            [
                "reset_ph",
                "upd_param 4",
                "set_awg_gain 8192,0",
                "play 0,0,12",
                "set_awg_gain 8192,8192",
                "play 1,1,8",
                // What is left of the second keeps its phase, as does a pulse that is alone.
                "set_ph_delta 250000000",
                "set_awg_gain 8192,0",
                "play 0,0,12",
                "set_ph_delta 750000000",
                "upd_param 68",
                "set_ph_delta 250000000",
                "set_awg_gain 8192,0",
                "play 2,2,20",
                "set_ph_delta 750000000",
                "loop R0,@loop3",
                "stop",
            ]
        );
    }

    #[test]
    fn pulses_that_overlap_in_a_conditional_are_added_in_it() {
        let later = PULSE.replace(r#""time": 0"#, r#""time": 808e-9"#);
        let pulses = format!(
            "{}, {later}",
            PULSE.replace(r#""time": 0"#, r#""time": 800e-9"#)
        );
        let operations = [
            get_feedback_readout(0, "q0", "q0.ro"),
            get_conditional(800, 32, "q0", &pulses),
        ];

        let compiled = compile_test(&operations.join(","), "{}").unwrap();

        // Three pieces of 8, 12 and 8 ns: if none is played, 12 ns for them and 20 ns more.
        let body = get_loop_body(&compiled, 2);
        let plays: Vec<&String> = body
            .iter()
            .filter(|line| line.starts_with("play"))
            .collect();
        assert_eq!(plays.len(), 3, "{body:?}");
        let start = body.iter().position(|line| line == "set_cond 1,1,1,4");
        assert_eq!(body[start.unwrap() + 1], "upd_param 20", "{body:?}");
    }

    #[test]
    fn a_long_ramp_with_a_phase_shifts_the_clock_around_its_parts() {
        let ramp = r#"{"time": 0, "name": "RampPulse", "amplitude": 0.5, "duration": 4.5e-6, "phase": 90,
            "port": "q0:mw", "clock": "q0.01"}"#;
        let end = r#"{"time": 5e-6, "name": "IdlePulse", "duration": 4e-9}"#;

        let compiled = compile_test(&format!("{ramp}, {end}"), "{}").unwrap();

        assert_eq!(
            get_loop_body(&compiled, 2),
            [
                "reset_ph",
                "upd_param 4",
                "set_ph_delta 250000000",
                "move 0,R2",
                "move 1,R4",
                "move 2,R3",
                "loop10:",
                "asr R2,16,R5",
                "move 0,R6",
                "nop",
                "set_awg_offs R5,R6",
                "set_awg_gain 7278,0",
                "play 0,0,2000",
                "set_awg_offs 0,0",
                "add R2,477218588,R2",
                "add R4,1,R4",
                "loop R3,@loop10",
                "asr R2,16,R4",
                "move 0,R3",
                "nop",
                "set_awg_offs R4,R3",
                "set_awg_gain 1817,0",
                "play 1,1,500",
                "set_awg_offs 0,0",
                "set_ph_delta 750000000",
                "upd_param 504",
                "loop R0,@loop3",
                "stop",
            ]
        );
    }

    #[test]
    fn a_long_ramp_that_cannot_be_played_is_refused() {
        let ramp = |duration: &str| {
            format!(
                r#"{{"time": 800e-9, "name": "RampPulse", "amplitude": 0.5, "duration": {duration},
                    "port": "q0:mw", "clock": "q0.01"}}"#
            )
        };
        let end = r#"{"time": 1e-5, "name": "IdlePulse", "duration": 4e-9}"#;
        // What is left after the parts is too short to play.
        let short = format!("{}, {end}", ramp("4.002e-6"));
        let conditional = [
            get_feedback_readout(0, "q0", "q0.ro"),
            get_conditional(800, 4004, "q0", &ramp("4e-6")),
        ];

        let short = compile_test(&short, "{}").unwrap_err();
        let conditional = compile_test(&conditional.join(","), "{}").unwrap_err();

        assert_eq!(short.kind, ErrorKind::InvalidInput, "{}", short.message);
        assert_eq!(conditional.kind, ErrorKind::Unsupported);
        assert_eq!(
            conditional.message,
            "operation 0 of operation 1: a ramp longer than 2000 ns in a ConditionalOperation; it is \
             played in parts by a loop, which a conditional does not hold yet"
        );
        println!("{}", short.message);
    }

    /// `CONFIG` with the readout port on a real input of the QRM, and nothing else.
    fn compile_counts(operations: &str, options: &str) -> Result<CompiledInstructions> {
        let config = CONFIG
            .replace(r#"["cluster0.module4.complex_output_0", "q0:res"],"#, "")
            .replace("module4.complex_input_0", "module4.real_input_1")
            .replace("OPTIONS", options);
        let schedule = TimedSchedule::from_json(&format!(
            r#"{{"name": "test", "repetitions": 3, "clocks": {{"q0.ro": 3e7}}, "operations": [{operations}]}}"#
        ))?;
        compile(&schedule, &HardwareConfig::from_json(&config)?)
    }

    fn get_count(name: &str, time: u32, label: &str, extra: &str) -> String {
        format!(
            r#"{{"time": {time}e-9, "name": "{name}", "duration": 1e-6, "acq_label": "{label}", "port": "q0:res",
                "clock": "q0.ro"{extra}}}"#
        )
    }

    #[test]
    fn triggers_are_counted_on_the_real_input_a_port_is_wired_to() {
        let shots = r#", "average_segment_repetitions": false"#;
        let operations = [
            get_count("TriggerCount", 0, "mean", ""),
            get_count("TriggerCount", 2000, "shots", shots),
            get_count(
                "ThresholdedTriggerCount",
                4000,
                "few",
                r#", "threshold": 3, "feedback_trigger_condition": "less_than""#,
            ),
            get_acquisition("iq", "q0:res", "").replace(": 0,", ": 6e-6,"),
        ]
        .join(",");
        let options = r#"{"sequencer_options": {"q0:res-q0.ro": {"ttl_acq_threshold": 0.25}}}"#;

        let compiled = compile_counts(&operations, options).unwrap();

        let sequencer = &compiled.clusters["cluster0"].modules[&4].sequencers[&0];
        let settings = &sequencer.settings;
        assert_eq!(settings.ttl_acq_input_select, Some(1));
        assert_eq!(settings.ttl_acq_threshold, Some(0.25));
        assert_eq!(settings.ttl_acq_auto_bin_incr_en, Some(false));
        // A count has a window of its own length: only the integration sets the length.
        assert_eq!(settings.integration_length_acq, Some(300));
        let program = &sequencer.sequence.program;
        for lines in [
            " acquire_ttl 0,R0,1,996 # Enable TTL acquisition of acq_label:mean, store in bin:R0\n \
             acquire_ttl 0,R0,0,4 # Disable TTL acquisition of acq_label:mean, store in bin:R0\n \
             add R0,1,R0 \n",
            " acquire_ttl 0,R1,1,996 # Enable TTL acquisition of acq_label:shots, store in bin:R1\n",
            " acquire_ttl 0,R0,0,4 # Disable TTL acquisition of acq_label:few, store in bin:R0\n",
        ] {
            assert!(program.contains(lines), "no {lines:?} in:\n{program}");
        }
        // Counts are binned with the integrations: three averaged, and one for each repetition.
        assert_eq!(sequencer.sequence.acquisitions["0"].num_bins, 6);
        let mapping: Vec<_> = sequencer
            .acq_hardware_mapping
            .iter()
            .map(|mapping| {
                (
                    mapping.acq_label.as_str(),
                    mapping.protocol,
                    mapping.bin_mode,
                    mapping.qblox_acq_bin,
                    mapping.count_threshold,
                )
            })
            .collect();
        let few = CountThreshold {
            threshold: 3,
            condition: rfqontrol_schedule::TriggerCondition::LessThan,
        };
        assert_eq!(
            mapping,
            [
                (
                    "mean",
                    AcquisitionProtocol::TriggerCount,
                    BinMode::Average,
                    0,
                    None
                ),
                (
                    "shots",
                    AcquisitionProtocol::TriggerCount,
                    BinMode::Append,
                    3,
                    None
                ),
                (
                    "few",
                    AcquisitionProtocol::ThresholdedTriggerCount,
                    BinMode::Average,
                    1,
                    Some(few)
                ),
                (
                    "iq",
                    AcquisitionProtocol::SsbIntegrationComplex,
                    BinMode::Average,
                    2,
                    None
                ),
            ]
        );
    }

    #[test]
    fn a_distribution_of_counts_has_an_acquisition_for_each_label() {
        let operations = [
            get_count("TriggerCountDistribution", 0, "c0", ""),
            get_acquisition("iq", "q0:res", "").replace(": 0,", ": 2e-6,"),
            get_count("TriggerCountDistribution", 4000, "c1", ""),
            get_count("TriggerCountDistribution", 6000, "c0", ""),
            r#"{"time": 8e-6, "name": "IdlePulse", "duration": 4e-9}"#.to_owned(),
        ]
        .join(",");

        let compiled = compile_counts(&operations, "{}").unwrap();

        let sequencer = &compiled.clusters["cluster0"].modules[&4].sequencers[&0];
        assert_eq!(sequencer.settings.ttl_acq_auto_bin_incr_en, Some(true));
        assert_eq!(sequencer.settings.ttl_acq_threshold, None);
        let program = &sequencer.sequence.program;
        for lines in [
            // The sequencer steps the bins itself: none is named, and no register counts them.
            " acquire_ttl 1,0,1,996 # Enable TTL acquisition of acq_label:c0, bin_mode:distribution\n \
             acquire_ttl 1,0,0,1004 # Disable TTL acquisition of acq_label:c0, bin_mode:distribution\n",
            " acquire_ttl 2,0,1,996 # Enable TTL acquisition of acq_label:c1, bin_mode:distribution\n",
        ] {
            assert!(program.contains(lines), "no {lines:?} in:\n{program}");
        }
        assert_eq!(program.matches(" acquire_ttl 1,0,1,996 ").count(), 2);
        let bins: Vec<_> = sequencer
            .sequence
            .acquisitions
            .iter()
            .map(|(name, acquisition)| (name.as_str(), acquisition.num_bins))
            .collect();
        assert_eq!(bins, [("0", 1), ("1", 4096), ("2", 4096)]);
        let mapping: Vec<_> = sequencer
            .acq_hardware_mapping
            .iter()
            .map(|mapping| {
                (
                    mapping.acq_label.as_str(),
                    mapping.qblox_acq_index,
                    mapping.bin_mode,
                )
            })
            .collect();
        assert_eq!(
            mapping,
            [
                ("c0", 1, BinMode::Distribution),
                ("iq", 0, BinMode::Average),
                ("c1", 2, BinMode::Distribution),
                ("c0", 1, BinMode::Distribution),
            ]
        );
    }

    #[test]
    fn each_pass_of_a_loop_counts_into_a_bin_of_its_own() {
        let count = get_count("TriggerCount", 0, "c", "");

        let compiled = compile_counts(&get_loop(0, 4, 2000, &count), "{}").unwrap();

        let sequencer = &compiled.clusters["cluster0"].modules[&4].sequencers[&0];
        assert_eq!(sequencer.sequence.acquisitions["0"].num_bins, 4);
        assert_eq!(sequencer.acq_hardware_mapping.len(), 4);
        assert_eq!(sequencer.sequence.program.matches("acquire_ttl").count(), 2);
    }

    #[test]
    fn a_count_of_triggers_that_cannot_be_is_refused() {
        let count = get_count("TriggerCount", 0, "c", "");
        let short = count.replace("1e-6", "4e-9");
        let mixed = [
            get_count("TriggerCountDistribution", 0, "d", ""),
            get_count("TriggerCount", 2000, "c", ""),
        ]
        .join(",");
        let threshold = |port_clock: &str, value: &str| {
            format!(
                r#"{{"sequencer_options": {{"{port_clock}": {{"ttl_acq_threshold": {value}}}}}}}"#
            )
        };
        let on_qcm = count.replace("q0:res", "q0:mw").replace("q0.ro", "q0.01");
        let no_input = CONFIG
            .replace(r#"["cluster0.module4.complex_input_0", "q0:res"],"#, "")
            .replace("OPTIONS", "{}");
        let schedule = TimedSchedule::from_json(&format!(
            r#"{{"name": "test", "clocks": {{"q0.ro": 3e7}}, "operations": [{count}]}}"#
        ))
        .unwrap();
        let on_output = compile(&schedule, &HardwareConfig::from_json(&no_input).unwrap());

        for (error, part) in [
            (
                compile_test(&count, "{}"),
                "'c' counts triggers, which a QRM does on one real input; the port is wired to \
                 'complex_input_0'",
            ),
            (compile_test(&on_qcm, "{}"), "a QCM has no inputs"),
            // a QRM's output alone reads through its first complex input, as in
            // qblox-scheduler
            (on_output, "the port is wired to 'complex_input_0'"),
            (
                compile_counts(&short, "{}"),
                "'c' lasts 4 ns; a count of triggers lasts 8 ns or longer",
            ),
            (
                compile_counts(&mixed, "{}"),
                "'d' is a TriggerCountDistribution and 'c' another count of triggers",
            ),
            (
                compile_counts(&count, &threshold("q0:res-q0.ro", "1.5")),
                "'ttl_acq_threshold' is 1.5; it is between -1 and 1",
            ),
            (
                compile_test(PULSE, &threshold("q0:mw-q0.01", "0.5")),
                "'ttl_acq_threshold' is for a port on a QRM",
            ),
        ] {
            let error = error.unwrap_err();
            assert_eq!(error.kind, ErrorKind::InvalidInput, "{}", error.message);
            assert!(error.message.contains(part), "{}", error.message);
        }
    }

    #[test]
    fn what_of_triggers_needs_a_qtm_is_refused_on_another_module() {
        for (operation, parts) in [
            (
                r#""name": "TimetagTrace", "port": "q0:res", "clock": "q0.ro""#,
                &["a TimetagTrace needs a QTM", "wired to a QRM"][..],
            ),
            (
                r#""name": "Timetag", "port": "q0:res", "clock": "q0.ro""#,
                &["a Timetag needs a QTM", "wired to a QRM"][..],
            ),
            (
                r#""name": "TriggerCount", "port": "q0:res", "clock": "q0.ro", "fine_end_delay": 1e-10"#,
                &["a TriggerCount with a 'fine_start_delay'", "needs a QTM"][..],
            ),
        ] {
            let timed =
                format!(r#"{{"time": 0, "duration": 1e-6, "acq_label": "m", {operation}}}"#);

            let error = compile_counts(&timed, "{}").unwrap_err();

            assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
            for part in parts {
                assert!(error.message.contains(part), "{error}");
            }
        }
    }

    /// Compiles for a QTM in slot 5, beside the QCM of `CONFIG`.
    fn compile_timetag(operations: &str, options: &str) -> Result<CompiledInstructions> {
        let config = format!(
            r#"{{"hardware_description": {{"cluster0": {{"instrument_type": "Cluster", "ref": "internal", "modules": {{
                    "2": {{"instrument_type": "QCM"}}, "5": {{"instrument_type": "QTM"}}}}}}}},
                "hardware_options": {options},
                "connectivity": {{"graph": [
                    ["cluster0.module2.complex_output_0", "q0:mw"],
                    ["cluster0.module5.digital_output_0", "qe0:switch"],
                    ["cluster0.module5.digital_input_4", "qe0:in"],
                    ["cluster0.module5.digital_input_6", "qe0:ref"]]}}}}"#
        );
        let schedule = TimedSchedule::from_json(&format!(
            r#"{{"name": "test", "repetitions": 2, "clocks": {{"q0.01": 5e7}}, "operations": [{operations}]}}"#
        ))?;
        compile(&schedule, &HardwareConfig::from_json(&config)?)
    }

    fn get_on_input(name: &str, time: u32, label: &str, extra: &str) -> String {
        format!(
            r#"{{"time": {time}e-9, "name": "{name}", "duration": 1e-6, "acq_label": "{label}", "port": "qe0:in",
                "clock": "digital"{extra}}}"#
        )
    }

    #[test]
    fn a_sequencer_of_a_qtm_is_that_of_its_channel() {
        let operations = [
            get_marker(0, 100, "qe0:switch"),
            get_on_input("TriggerCount", 0, "c", ""),
            r#"{"time": 0, "name": "Timetag", "duration": 1e-6, "acq_label": "t", "port": "qe0:ref"}"#
                .to_owned(),
        ]
        .join(",");
        let options =
            r#"{"digitization_thresholds": {"qe0:in-digital": {"analog_threshold": 0.5}}}"#;

        let compiled = compile_timetag(&operations, options).unwrap();

        let module = &compiled.clusters["cluster0"].modules[&5];
        assert_eq!(module.instrument_type, ModuleType::Qtm);
        assert_eq!(
            module.sequencers.keys().copied().collect::<Vec<u32>>(),
            [0, 4, 6]
        );
        let get_settings = |index: u32| &module.sequencers[&index].settings;
        assert_eq!(get_settings(0).connected_output_indices, [0]);
        assert!(get_settings(0).connected_input_indices.is_empty());
        assert_eq!(get_settings(4).connected_input_indices, [4]);
        let get_timetag = |index: u32| get_settings(index).timetag.clone().unwrap();
        assert_eq!(get_timetag(0), TimetagSettings::default());
        assert_eq!(get_timetag(4).analog_threshold, Some(0.5));
        assert_eq!(get_timetag(4).time_source, None);
        assert_eq!(get_timetag(6).analog_threshold, None);
        assert_eq!(
            get_timetag(6).time_source,
            Some(rfqontrol_schedule::TimeSource::First)
        );
        assert_eq!(
            get_timetag(6).time_ref,
            Some(rfqontrol_schedule::TimeRef::Start)
        );
        let mapping = &module.sequencers[&6].acq_hardware_mapping[0];
        assert_eq!(mapping.protocol, AcquisitionProtocol::Timetag);
        assert_eq!(mapping.bin_mode, BinMode::Average);
        // No other module has the settings of a QTM.
        let other = &compiled.clusters["cluster0"].modules.get(&2);
        assert!(other.is_none());
    }

    #[test]
    fn a_trace_of_times_in_a_loop_has_a_bin_for_each_pass() {
        let trace = r#"{"time": 0, "name": "TimetagTrace", "duration": 1e-6, "acq_label": "LABEL", "port": "qe0:in"}"#;
        let looped = format!(
            r#"{{"time": 0, "name": "LoopOperation", "repetitions": 3, "pass_duration": 2e-6,
                "operations": [{}]}}"#,
            trace.replace("LABEL", "a")
        );
        let after = trace
            .replace(r#""time": 0"#, r#""time": 6e-6"#)
            .replace("LABEL", "a");

        let compiled = compile_timetag(&format!("{looped},{after}"), "{}").unwrap();

        let sequencer = &compiled.clusters["cluster0"].modules[&5].sequencers[&4];
        let mappings: Vec<(u32, u32, BinMode)> = sequencer
            .acq_hardware_mapping
            .iter()
            .map(|mapping| {
                (
                    mapping.qblox_acq_bin,
                    mapping.bins_per_repetition,
                    mapping.bin_mode,
                )
            })
            .collect();
        // Three passes in each of two repetitions, then the one after the loop.
        assert_eq!(
            mappings,
            [
                (0, 3, BinMode::Append),
                (1, 3, BinMode::Append),
                (2, 3, BinMode::Append),
                (6, 1, BinMode::Append)
            ]
        );
        assert_eq!(sequencer.sequence.acquisitions["0"].num_bins, 8);
        let timetag = sequencer.settings.timetag.clone().unwrap();
        assert_eq!(timetag.scope_trace_type, Some(ScopeTraceType::Timetag));
    }

    #[test]
    fn what_a_qtm_cannot_do_is_refused() {
        let pulse = |port: &str| {
            format!(
                r#"{{"time": 0, "name": "SquarePulse", "amplitude": 0.1, "duration": 2e-8, "port": "{port}",
                    "clock": "digital"}}"#
            )
        };
        let on_switch = |name: &str, extra: &str| {
            format!(
                r#"{{"time": 0, "name": "{name}", "port": "qe0:switch", "clock": "digital"{extra}}}"#
            )
        };
        let timetag =
            |time: u32, label: &str, extra: &str| get_on_input("Timetag", time, label, extra);
        let delayed = |start: &str, end: &str| {
            format!(
                r#"{{"time": 0, "name": "MarkerPulse", "duration": 2e-8, "port": "qe0:switch",
                    "fine_start_delay": {start}, "fine_end_delay": {end}}}"#
            )
        };
        let threshold = |key: &str| {
            format!(r#"{{"digitization_thresholds": {{"{key}": {{"analog_threshold": 0.5}}}}}}"#)
        };
        let count = get_on_input("TriggerCount", 0, "c", "");
        for (operations, options, part) in [
            (
                pulse("qe0:switch"),
                "{}".to_owned(),
                "it plays a SquarePulse, and the port is wired to a QTM",
            ),
            (
                format!(
                    r#"{},{{"time": 0, "name": "ShiftClockPhase", "phase_shift": 90, "clock": "digital"}}"#,
                    get_marker(0, 20, "qe0:switch")
                ),
                "{}".to_owned(),
                "its phase is shifted, and a QTM has no oscillator",
            ),
            (
                on_switch(
                    "VoltageOffset",
                    r#", "offset_path_I": 0.1, "offset_path_Q": 0"#,
                ),
                "{}".to_owned(),
                "it holds an offset, and a QTM has no waveforms",
            ),
            (
                get_marker(0, 20, "qe0:in"),
                "{}".to_owned(),
                "a MarkerPulse is for an output, and the port is wired to 'digital_input_4'",
            ),
            (
                on_switch("TriggerCount", r#", "duration": 1e-6, "acq_label": "c""#),
                "{}".to_owned(),
                "it acquires, and the port is wired to 'digital_output_0', which is an output",
            ),
            (
                on_switch("Timestamp", ""),
                "{}".to_owned(),
                "a Timestamp is for an input",
            ),
            (
                get_on_input("IQIntegration", 0, "m", ""),
                "{}".to_owned(),
                "'m' is a SSBIntegrationComplex, and the port is wired to a QTM, which does not integrate",
            ),
            (
                get_on_input("TriggerCountDistribution", 0, "d", ""),
                "{}".to_owned(),
                "'d' is a TriggerCountDistribution, which a QRM keeps",
            ),
            (
                timetag(0, "t", r#", "duration": 4e-9"#).replacen(r#""duration": 1e-6, "#, "", 1),
                "{}".to_owned(),
                "'t' lasts 4 ns; an acquisition of a QTM lasts 8 ns or longer",
            ),
            (
                timetag(0, "t", r#", "time_ref": "timestamp""#),
                "{}".to_owned(),
                "'t' counts its times from a Timestamp, and the port has none",
            ),
            (
                timetag(0, "t", r#", "time_ref": "port", "time_ref_port": "q0:mw""#),
                "{}".to_owned(),
                "which the schedule acquires nothing on",
            ),
            (
                format!(
                    "{},{PULSE}",
                    timetag(0, "t", r#", "time_ref": "port", "time_ref_port": "q0:mw""#)
                ),
                "{}".to_owned(),
                "the 'time_ref_port' 'q0:mw' is wired to no channel of the module in slot 5",
            ),
            (
                format!(
                    "{},{}",
                    timetag(0, "a", ""),
                    timetag(1500, "b", r#", "time_source": "last""#)
                ),
                "{}".to_owned(),
                "'a' and 'b' have two of 'time_source', 'time_ref' or 'time_ref_port'",
            ),
            (
                format!(
                    "{count},{}",
                    get_on_input("ThresholdedTriggerCount", 1500, "d", r#", "threshold": 2"#)
                ),
                "{}".to_owned(),
                "'c' is a TriggerCount and 'd' a ThresholdedTriggerCount",
            ),
            (
                format!(
                    "{},{}",
                    get_on_input("ThresholdedTriggerCount", 0, "c", r#", "threshold": 2"#),
                    get_on_input("ThresholdedTriggerCount", 1500, "d", r#", "threshold": 3"#)
                ),
                "{}".to_owned(),
                "'c' and 'd' are counts with two thresholds or conditions",
            ),
            (
                format!("{},{}", timetag(0, "a", ""), timetag(200, "b", ""))
                    .replace("1e-6", "1e-7"),
                "{}".to_owned(),
                "300 ns apart",
            ),
            (
                format!(
                    "{},{}",
                    timetag(0, "a", ""),
                    get_on_input("TimetagTrace", 1500, "b", "")
                ),
                "{}".to_owned(),
                "a port that records a TimetagTrace acquires nothing else",
            ),
            (
                delayed("2e-8", "0"),
                "{}".to_owned(),
                "a fine delay of 0.00000002 s; it is from 0 to 15.9921875 ns",
            ),
            (
                delayed("0", "5e-10").replace("2e-8", "4e-9"),
                "{}".to_owned(),
                "the MarkerPulse at 0 ns ends 4500 ps after it starts",
            ),
            (
                format!("{count},{}", get_marker(0, 20, "qe0:switch")),
                threshold("qe0:switch-digital"),
                "'digitization_thresholds' for it, which is of an input",
            ),
            (
                format!("{count},{PULSE}"),
                threshold("q0:mw-q0.01"),
                "'digitization_thresholds' for it, which is of an input of a QTM",
            ),
            (
                count.clone(),
                r#"{"modulation_frequencies": {"qe0:in-digital": {"interm_freq": 5e7}}}"#
                    .to_owned(),
                "the hardware options set 'modulation_frequencies' for it, which a QTM has not",
            ),
            (
                count.clone(),
                r#"{"input_gain": {"qe0:in-digital": 2}}"#.to_owned(),
                "'input_gain'",
            ),
        ] {
            let error = match compile_timetag(&operations, &options) {
                Ok(_) => panic!("{operations} compiled"),
                Err(error) => error,
            };
            assert_eq!(error.kind, ErrorKind::InvalidInput, "{}", error.message);
            assert!(error.message.contains(part), "{part}: {}", error.message);
        }
    }

    /// Compiles for the QCM, QRM and QCM_RF of `CONFIG`, wired as the graph says.
    fn compile_markers(operations: &str, graph: &str) -> Result<CompiledInstructions> {
        let start = CONFIG.find(r#""connectivity""#).unwrap();
        let config = format!(
            r#"{}"connectivity": {{"graph": {graph}}}}}"#,
            CONFIG[..start].replace("OPTIONS", "{}")
        );
        let schedule = TimedSchedule::from_json(&format!(
            r#"{{"name": "test", "repetitions": 2, "clocks": {{"q0.01": 5e7, "q0.ro": 3e7}}, "operations": [{operations}]}}"#
        ))?;
        compile(&schedule, &HardwareConfig::from_json(&config)?)
    }

    fn get_marker(time: u32, duration: u32, port: &str) -> String {
        format!(
            r#"{{"time": {time}e-9, "name": "MarkerPulse", "duration": {duration}e-9, "port": "{port}"}}"#
        )
    }

    fn get_marker_lines(compiled: &CompiledInstructions, slot: u32, sequencer: u32) -> Vec<String> {
        compiled.clusters["cluster0"].modules[&slot].sequencers[&sequencer]
            .sequence
            .program
            .lines()
            .map(str::trim)
            .filter(|line| line.starts_with("set_mrk") || line.starts_with("upd_param"))
            .map(|line| line.split(" #").next().unwrap_or(line).to_owned())
            .collect()
    }

    #[test]
    fn a_marker_pulse_holds_the_marker_of_its_digital_output_high() {
        // The second pulse is listed before the first, which it follows at once.
        let operations = [
            get_marker(1000, 200, "q0:sw"),
            get_marker(0, 1000, "q0:sw"),
            get_marker(0, 100, "q1:sw"),
            r#"{"time": 2e-6, "name": "IdlePulse", "duration": 4e-9}"#.to_owned(),
        ]
        .join(",");
        let graph = r#"[["cluster0.module2.digital_output_2", "q0:sw"], ["cluster0.module6.digital_output_0", "q1:sw"]]"#;

        let compiled = compile_markers(&operations, graph).unwrap();

        let settings = &compiled.clusters["cluster0"].modules[&2].sequencers[&0].settings;
        assert_eq!(settings.channel_name, "digital_output_2");
        assert_eq!(settings.connected_output_indices, [2]);
        // A marker is not modulated, whatever its clock.
        assert_eq!((settings.nco_en, settings.modulation_freq), (false, None));
        assert_eq!(
            get_marker_lines(&compiled, 2, 0),
            [
                "set_mrk 0",
                "upd_param 8",
                "set_mrk 4",
                "upd_param 1000",
                "set_mrk 0",
                "set_mrk 4",
                "upd_param 200",
                "set_mrk 0",
                "upd_param 804",
            ]
        );
        // The markers that switch the outputs of an RF module on stay as they are.
        assert_eq!(
            get_marker_lines(&compiled, 6, 0),
            [
                "set_mrk 3",
                "upd_param 8",
                "set_mrk 11",
                "upd_param 100",
                "set_mrk 3",
                "upd_param 1904",
            ]
        );
    }

    #[test]
    fn a_marker_pulse_in_a_loop_and_in_a_conditional_is_set_there() {
        let looped = get_loop(0, 5, 400, &get_marker(0, 100, "q0:sw"));
        let conditional = [
            get_feedback_readout(0, "q0", "q0.ro"),
            get_conditional(800, 204, "q0", &get_marker(800, 100, "q0:sw")),
        ]
        .join(",");
        let graph = r#"[["cluster0.module2.digital_output_0", "q0:sw"],
            ["cluster0.module4.complex_output_0", "q0:res"], ["cluster0.module4.complex_input_0", "q0:res"]]"#;

        let looped = compile_markers(&looped, graph).unwrap();
        let conditional = compile_markers(&conditional, graph).unwrap();

        let get_program = |compiled: &CompiledInstructions| {
            compiled.clusters["cluster0"].modules[&2].sequencers[&0]
                .sequence
                .program
                .clone()
        };
        let program = get_program(&looped);
        let body = " set_mrk 1 # set markers to 1 (marker pulse)\n upd_param 100 \n set_mrk 0 # set \
                    markers to 0 (default, marker pulse)\n upd_param 300 \n loop R";
        assert!(program.contains(body), "{program}");
        let program = get_program(&conditional);
        let lines: Vec<&str> = program.lines().map(str::trim).collect();
        let start = lines
            .iter()
            .position(|line| line.starts_with("set_cond 1,"))
            .unwrap();
        assert!(lines[start + 1].starts_with("set_mrk 1 "), "{program}");
        assert!(lines[start + 2].starts_with("upd_param 100"), "{program}");
        assert!(lines[start + 3].starts_with("set_mrk 0 "), "{program}");
    }

    #[test]
    fn a_marker_pulse_that_cannot_be_played_is_refused() {
        let pulse = get_marker(0, 1000, "q0:sw");
        let digital = r#"[["cluster0.module2.digital_output_0", "q0:sw"]]"#;
        let get_graph = |channel: &str| format!(r#"[["cluster0.{channel}", "q0:sw"]]"#);
        let square = r#"{"time": 0, "name": "SquarePulse", "amplitude": 0.2, "duration": 1e-7, "port": "q0:sw", "clock": "digital"}"#;
        let overlapping = [pulse.clone(), get_marker(500, 1000, "q0:sw")].join(",");
        let both = r#"[["cluster0.module4.digital_output_0", "q0:sw"], ["cluster0.module4.real_input_0", "q0:sw"]]"#;

        for (error, kind, part) in [
            (
                compile_markers(&pulse, &get_graph("module2.complex_output_0")),
                ErrorKind::InvalidInput,
                "a MarkerPulse is for a port on a digital output; the port is wired to \
                 'complex_output_0'",
            ),
            (
                compile_markers(square, digital),
                ErrorKind::InvalidInput,
                "the port is wired to 'digital_output_0', a digital output, which a MarkerPulse \
                 holds high; pulses, offsets and acquisitions are for a complex or a real channel",
            ),
            (
                compile_markers(&overlapping, digital),
                ErrorKind::InvalidInput,
                "port 'q0:sw': a MarkerPulse starts at 500 ns, while the one from 0 ns lasts",
            ),
            (
                compile_markers(&get_marker(0, 2, "q0:sw"), digital),
                ErrorKind::InvalidInput,
                "operation 0: a MarkerPulse lasts 2 ns; it lasts 4 ns or longer",
            ),
            (
                compile_markers(&pulse, &get_graph("module2.digital_output_4")),
                ErrorKind::InvalidInput,
                "is a QCM, which has no channel 'digital_output_4'",
            ),
            (
                compile_markers(&pulse, &get_graph("module6.digital_output_2")),
                ErrorKind::InvalidInput,
                "is a QCM_RF, which has no channel 'digital_output_2'",
            ),
            (
                compile_markers(&pulse, both),
                ErrorKind::InvalidInput,
                "a port on 'digital_output_0' is wired to nothing else",
            ),
            (
                compile_markers(&pulse, &get_graph("module4.digital_input_0")),
                ErrorKind::InvalidInput,
                "'digital_input_0' is a digital input, which a QTM has",
            ),
            (
                compile_markers(
                    &pulse.replace('}', r#", "fine_start_delay": 1e-10}"#),
                    digital,
                ),
                ErrorKind::InvalidInput,
                "a MarkerPulse with a 'fine_start_delay' or a 'fine_end_delay' needs a QTM",
            ),
        ] {
            let error = error.unwrap_err();
            assert_eq!(error.kind, kind, "{}", error.message);
            assert!(error.message.contains(part), "{}", error.message);
        }
    }

    #[test]
    fn a_mixer_that_the_module_calibrates_has_no_corrections_of_its_own() {
        let pulse = PULSE.replace("q0:mw", "q1:mw").replace("q0.01", "q1.01");
        let get_options = |corrections: &str| {
            format!(
                r#"{{"modulation_frequencies": {{"q1:mw-q1.01": {{"interm_freq": 5e7}}}},
                    "mixer_corrections": {{"q1:mw-q1.01": {corrections}}}}}"#
            )
        };
        let calibrated = r#"{"auto_lo_cal": "on_lo_interm_freq_change", "auto_sideband_cal": "on_interm_freq_change"}"#;

        let compiled = compile_test(&pulse, &get_options(calibrated)).unwrap();
        let corrected = compile_test(&pulse, &get_options(r#"{"dc_offset_i": 0.01}"#)).unwrap();

        let module = &compiled.clusters["cluster0"].modules[&6];
        assert_eq!(
            (
                module.settings.out0_lo_freq_cal_type_default,
                module.settings.out1_lo_freq_cal_type_default
            ),
            (LoCalibration::OnLoIntermFreqChange, LoCalibration::Off)
        );
        assert_eq!(module.settings.offset_ch0_path_i, None);
        let sequencer = &module.sequencers[&0].settings;
        assert_eq!(
            sequencer.auto_sideband_cal,
            SidebandCalibration::OnIntermFreqChange
        );
        assert_eq!(sequencer.mixer_corr_gain_ratio, None);
        let module = &corrected.clusters["cluster0"].modules[&6];
        assert_eq!(
            module.settings.out0_lo_freq_cal_type_default,
            LoCalibration::Off
        );
        assert_eq!(
            module.sequencers[&0].settings.auto_sideband_cal,
            SidebandCalibration::Off
        );

        let cases = [
            (
                compile_test(
                    &pulse,
                    &get_options(r#"{"auto_lo_cal": "on_lo_freq_change", "dc_offset_q": 0.01}"#),
                ),
                "both an 'auto_lo_cal' and a 'dc_offset_i' or 'dc_offset_q'",
            ),
            (
                compile_test(
                    &pulse,
                    &get_options(
                        r#"{"auto_sideband_cal": "on_interm_freq_change", "phase_error": 2}"#,
                    ),
                ),
                "both an 'auto_sideband_cal' and an 'amp_ratio' or 'phase_error'",
            ),
            (
                compile_test(
                    PULSE,
                    r#"{"mixer_corrections": {"q0:mw-q0.01": {"auto_lo_cal": "on_lo_freq_change"}}}"#,
                ),
                "is on a QCM; an RF module calibrates its mixers",
            ),
            (
                compile_test(
                    PULSE,
                    r#"{"mixer_corrections": {"q0:mw-q0.01": {"auto_sideband_cal": "on_interm_freq_change"}}}"#,
                ),
                "is on a QCM; an RF module calibrates its mixers",
            ),
        ];
        for (compiled, part) in cases {
            let error = compiled.unwrap_err();
            assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
            assert!(error.message.contains(part), "no {part:?} in: {error}");
        }
    }

    /// Compiles two pulses for a QCM in slot 2 and an RF one in slot 6, with local oscillators
    /// and mixers outside the cluster.
    fn compile_mixed(graph: &str, frequencies: &str, lo0: &str) -> Result<CompiledInstructions> {
        let second = PULSE.replace("q0:mw", "q1:mw").replace("q0.01", "q1.01");
        let schedule = TimedSchedule::from_json(&format!(
            r#"{{"name": "test", "clocks": {{"q0.01": 5.1e9, "q1.01": 5.3e9}},
                "operations": [{PULSE}, {second}]}}"#
        ))?;
        let config = HardwareConfig::from_json(&format!(
            r#"{{"hardware_description": {{
                    "cluster0": {{"instrument_type": "Cluster", "ref": "internal", "modules": {{
                        "2": {{"instrument_type": "QCM"}}, "6": {{"instrument_type": "QCM_RF"}}}}}},
                    "lo0": {{"instrument_type": "LocalOscillator"{lo0}}},
                    "lo1": {{"instrument_type": "LocalOscillator"}},
                    "iq0": {{"instrument_type": "IQMixer"}}, "iq1": {{"instrument_type": "IQMixer"}}}},
                "hardware_options": {{"modulation_frequencies": {frequencies}}},
                "connectivity": {{"graph": {graph}}}}}"#
        ))?;
        compile(&schedule, &config)
    }

    const MIXED: &str = r#"[["cluster0.module2.complex_output_0", "iq0.if"], ["lo0.output", "iq0.lo"],
        ["iq0.rf", "q0:mw"], ["iq0.rf", "q1:mw"]]"#;

    #[test]
    fn a_port_through_a_mixer_is_played_below_its_local_oscillator() {
        let frequencies = r#"{"q0:mw-q0.01": {"interm_freq": 5e7}}"#;
        let named =
            r#", "power": 20, "frequency_param": "ch1.frequency", "power_param": "ch1.power""#;

        let compiled = compile_mixed(MIXED, frequencies, "").unwrap();
        let renamed = compile_mixed(MIXED, frequencies, named).unwrap();

        // The second port and clock has neither frequency: it takes what is left of its clock.
        let sequencers = &compiled.clusters["cluster0"].modules[&2].sequencers;
        assert_eq!(sequencers[&0].settings.modulation_freq, Some(5e7));
        assert_eq!(sequencers[&1].settings.modulation_freq, Some(2.5e8));
        assert_eq!(
            compiled.generic,
            BTreeMap::from([("lo0.frequency".to_owned(), 5.05e9)])
        );
        assert_eq!(
            renamed.generic,
            BTreeMap::from([
                ("lo0.ch1.frequency".to_owned(), 5.05e9),
                ("lo0.ch1.power".to_owned(), 20.0)
            ])
        );
        let text = serde_json::to_string(&renamed).unwrap();
        assert!(text.contains(r#""generic":{"lo0.ch1.frequency":5050000000.0"#));
        assert_eq!(
            serde_json::from_str::<CompiledInstructions>(&text).unwrap(),
            renamed
        );
        // Without such an oscillator nothing is written for one.
        let plain = compile_test(PULSE, "{}").unwrap();
        assert!(plain.generic.is_empty());
        assert!(!serde_json::to_string(&plain).unwrap().contains("generic"));
    }

    #[test]
    fn a_mixer_that_cannot_reach_a_clock_is_invalid_input() {
        let half = r#"{"q0:mw-q0.01": {"interm_freq": 5e7}}"#;
        let cases = [
            (MIXED, "{}", "no port and clock on it has a 'lo_freq'"),
            (
                MIXED,
                r#"{"q0:mw-q0.01": {"interm_freq": 5e7, "lo_freq": 5e9}}"#,
                "do not add up to its clock's 5100000000 Hz",
            ),
            (
                MIXED,
                r#"{"q0:mw-q0.01": {"interm_freq": 5e7}, "q1:mw-q1.01": {"interm_freq": 5e7}}"#,
                "the ports wired through one oscillator share its frequency",
            ),
            (
                MIXED,
                r#"{"q0:mw-q0.01": {"lo_freq": 4e9}}"#,
                "would modulate at 1100000000 Hz",
            ),
            (
                r#"[["cluster0.module6.complex_output_0", "iq0.if"], ["lo0.output", "iq0.lo"],
                    ["iq0.rf", "q0:mw"], ["iq0.rf", "q1:mw"]]"#,
                half,
                "a mixer outside the cluster is for a baseband module",
            ),
            (
                r#"[["cluster0.module2.complex_output_0", "iq0.if"], ["iq0.rf", "q0:mw"],
                    ["iq0.rf", "q1:mw"]]"#,
                half,
                "the 'lo' of the mixer 'iq0' is wired to 0 nodes",
            ),
            (
                r#"[["cluster0.module2.complex_output_0", "iq0.if"], ["iq1.rf", "iq0.lo"],
                    ["iq0.rf", "q0:mw"], ["iq0.rf", "q1:mw"]]"#,
                half,
                "is not the 'output' of a LocalOscillator",
            ),
            (
                r#"[["lo0.output", "iq0.lo"], ["iq0.rf", "q0:mw"], ["iq0.rf", "q1:mw"]]"#,
                half,
                "the 'if' of the mixer 'iq0' is wired to nothing",
            ),
            (
                r#"[["cluster0.module2.complex_output_0", "iq0.if"], ["lo0.output", "iq0.lo"],
                    ["cluster0.module2.complex_output_1", "iq1.if"], ["lo1.output", "iq1.lo"],
                    ["iq0.rf", "q0:mw"], ["iq1.rf", "q0:mw"], ["iq0.rf", "q1:mw"]]"#,
                half,
                "is wired through the local oscillators 'lo0' and 'lo1'",
            ),
        ];
        for (graph, frequencies, part) in cases {
            let error = compile_mixed(graph, frequencies, "").unwrap_err();

            assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
            assert!(error.message.contains(part), "no {part:?} in: {error}");
        }

        let other = compile_mixed(MIXED, half, r#", "generic_icc_name": "other""#).unwrap_err();
        assert_eq!(other.kind, ErrorKind::Unsupported, "{other}");
        assert!(other.message.contains("only 'generic' is supported"));
    }

    #[test]
    fn options_that_are_not_implemented_are_unsupported() {
        let cases = [
            r#"{"distortion_corrections": {"q0:mw-q0.01": {"filter_func": "x",
                "input_var_name": "y", "kwargs": {}}}}"#,
            r#"{"distortion_corrections": {"q0:mw-q0.01": {"exp0_coeffs": {"time_constant": 1e-8,
                "amplitude": 0.1}}}}"#,
            r#"{"sequencer_options": {"q0:mw-q0.01": {"qasm_isa_version": [2, 0]}}}"#,
        ];
        for options in cases {
            let error = compile_test(PULSE, options).unwrap_err();

            assert_eq!(
                error.kind,
                ErrorKind::Unsupported,
                "{options}: {}",
                error.message
            );
        }
    }
}
