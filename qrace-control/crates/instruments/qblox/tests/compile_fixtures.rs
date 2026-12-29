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

//! Compares what qrace-control compiles with what qblox-scheduler compiled from the same schedule
//! and hardware configuration.
//!
//! The fixtures are written by `tests/reference/qblox_compile_fixtures.py` from the scenarios
//! in `tests/reference/scenarios`. Some have a schedule of gates and a device configuration
//! in place of a timed schedule: both compilers then start from the gates.

use std::fs;
use std::path::PathBuf;

use qrace_control_error::{ErrorKind, Result};
use qrace_control_qblox::compile::{CompiledInstructions, compile};
use qrace_control_qblox::config::HardwareConfig;
use qrace_control_schedule::{QuantumDevice, Schedule, TimedSchedule, compile_to_device};
use serde_json::Value;

/// How far a sample may be from the reference's: both are sums of a few rounded terms.
const SAMPLE_TOLERANCE: f64 = 1e-12;
const GENERIC: &str = "generic";
/// The settings of a sequencer that are compared, by qblox-scheduler's names.
const SEQUENCER_SETTINGS: &[&str] = &[
    "sync_en",
    "channel_name",
    "connected_output_indices",
    "connected_input_indices",
    "nco_en",
    "modulation_freq",
    "init_offset_awg_path_I",
    "init_offset_awg_path_Q",
    "init_gain_awg_path_I",
    "init_gain_awg_path_Q",
    "real_mode_enabled",
    "mixer_corr_phase_offset_degree",
    "mixer_corr_gain_ratio",
    "integration_length_acq",
    "thresholded_acq_threshold",
    "thresholded_acq_rotation",
    "thresholded_acq_trigger_write_address",
    "thresholded_acq_trigger_write_invert",
    "nco_prop_delay_comp",
    "ttl_acq_input_select",
    "ttl_acq_threshold",
    "ttl_acq_auto_bin_incr_en",
    "auto_sideband_cal",
];
/// The settings of a module that are compared. qblox-scheduler leaves out those a module
/// type does not have.
const TIMETAG_SEQUENCER_SETTINGS: &[&str] = &[
    "sync_en",
    "channel_name",
    "connected_output_indices",
    "connected_input_indices",
    "thresholded_acq_trigger_write_address",
    "thresholded_acq_trigger_write_invert",
];
const TIMETAG_SETTINGS: &[&str] = &[
    "analog_threshold",
    "time_source",
    "time_ref",
    "time_ref_channel",
    "scope_trace_type",
    "trace_acq_duration",
    "thresholded_acq_trigger_write_address_low",
    "thresholded_acq_trigger_write_address_high",
    "thresholded_acq_trigger_write_threshold_low",
    "thresholded_acq_trigger_write_threshold_high",
];
const MODULE_SETTINGS: &[&str] = &[
    "offset_ch0_path_I",
    "offset_ch0_path_Q",
    "offset_ch1_path_I",
    "offset_ch1_path_Q",
    "in0_gain",
    "in1_gain",
    "lo0_freq",
    "lo1_freq",
    "out0_att",
    "out1_att",
    "in0_att",
    "out0_lo_freq_cal_type_default",
    "out1_lo_freq_cal_type_default",
];

fn get_fixtures() -> Vec<(String, Value)> {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut fixtures: Vec<(String, Value)> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .map(|path| {
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            let fixture = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
            (name, fixture)
        })
        .collect();
    fixtures.sort_by(|first, second| first.0.cmp(&second.0));
    fixtures
}

fn compile_fixture(fixture: &Value) -> Result<CompiledInstructions> {
    let schedule = match fixture.get("schedule") {
        Some(gates) => compile_to_device(
            &Schedule::from_json(&gates.to_string())?,
            &QuantumDevice::from_json(&fixture["device"].to_string())?,
        )?,
        None => TimedSchedule::from_json(&fixture["timed_schedule"].to_string())?,
    };
    let config = HardwareConfig::from_json(&fixture["hardware_config"].to_string())?;
    compile(&schedule, &config)
}

/// Whether two JSON values are the same, numbers to within the tolerance.
fn is_same(ours: &Value, reference: &Value) -> bool {
    match (ours, reference) {
        (Value::Number(ours), Value::Number(reference)) => {
            let (ours, reference) = (ours.as_f64().unwrap(), reference.as_f64().unwrap());
            (ours - reference).abs() <= SAMPLE_TOLERANCE * reference.abs().max(1.0)
        }
        (Value::Array(ours), Value::Array(reference)) => {
            ours.len() == reference.len()
                && ours
                    .iter()
                    .zip(reference)
                    .all(|(ours, reference)| is_same(ours, reference))
        }
        (Value::Object(ours), Value::Object(reference)) => {
            ours.len() == reference.len()
                && ours.iter().all(|(name, ours)| {
                    reference
                        .get(name)
                        .is_some_and(|reference| is_same(ours, reference))
                })
        }
        _ => ours == reference,
    }
}

/// Waveforms by index. qblox-scheduler names them by a hash of their samples; the fixtures and
/// qrace-control name them by index.
fn get_by_index(waveforms: &Value) -> Vec<(u64, Value)> {
    let mut by_index: Vec<(u64, Value)> = waveforms
        .as_object()
        .map(|waveforms| {
            waveforms
                .values()
                .map(|waveform| {
                    (
                        waveform["index"].as_u64().unwrap(),
                        waveform["data"].clone(),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    by_index.sort_by_key(|(index, _)| *index);
    by_index
}

/// A program without its comments. qblox-scheduler names the gate an instruction is for; a
/// timed schedule has no gates.
fn get_instructions(program: &str) -> String {
    let get_instruction = |line: &str| line.split('#').next().unwrap_or("").trim_end().to_owned();
    let instructions: Vec<String> = program.lines().map(get_instruction).collect();
    instructions.join("\n")
}

/// What of a fixture is not compared with the reference.
#[derive(Clone, Copy)]
struct Exceptions {
    /// The comments of a program: those of gates name the gates.
    has_gates: bool,
    /// The program and the bins of a sequencer that acquires: each pass of a loop that the
    /// instrument runs has a bin of its own here, and one bin for all of them in the reference.
    each_pass_has_a_bin: bool,
}

/// Lists how what was compiled differs from the reference, but for the `exceptions`.
fn get_differences(
    ours: &CompiledInstructions,
    reference: &Value,
    exceptions: Exceptions,
) -> Vec<String> {
    let mut differences = Vec::new();
    let ours = serde_json::to_value(ours).unwrap();
    // What the local oscillators outside the clusters are set to is beside the clusters.
    // qblox-scheduler writes a power that is not given as null; qrace-control leaves it out.
    let get_generic = |compiled: &Value| -> Vec<(String, Value)> {
        let settings = compiled.get(GENERIC).and_then(Value::as_object);
        let settings = settings.into_iter().flatten();
        let settings = settings.filter(|(_, value)| !value.is_null());
        settings
            .map(|(name, value)| (name.clone(), value.clone()))
            .collect()
    };
    let (our_generic, reference_generic) = (
        Value::from_iter(get_generic(&ours)),
        Value::from_iter(get_generic(reference)),
    );
    if !is_same(&our_generic, &reference_generic) {
        differences.push(format!(
            "generic is {our_generic}, reference {reference_generic}"
        ));
    }
    let get_clusters = |compiled: &Value| -> Vec<String> {
        let names = compiled.as_object().unwrap().keys();
        names.filter(|name| *name != GENERIC).cloned().collect()
    };
    let reference_clusters = get_clusters(reference);
    let our_clusters = get_clusters(&ours);
    if our_clusters != reference_clusters {
        differences.push(format!(
            "clusters {our_clusters:?}, reference {reference_clusters:?}"
        ));
        return differences;
    }
    for (cluster_name, reference_cluster) in reference.as_object().unwrap() {
        if cluster_name == GENERIC {
            continue;
        }
        let our_cluster = &ours[cluster_name];
        let source = &reference_cluster["settings"]["reference_source"];
        if &our_cluster["settings"]["reference_source"] != source {
            differences.push(format!("{cluster_name}: reference source is not {source}"));
        }
        let reference_modules: Vec<(String, &Value)> = reference_cluster
            .as_object()
            .unwrap()
            .iter()
            .filter(|(_, module)| module.get("sequencers").is_some())
            .map(|(key, module)| (key.replace(&format!("{cluster_name}_module"), ""), module))
            .collect();
        let our_modules = our_cluster["modules"].as_object().unwrap();
        let mut reference_slots: Vec<&String> =
            reference_modules.iter().map(|(slot, _)| slot).collect();
        reference_slots.sort();
        let mut our_slots: Vec<&String> = our_modules.keys().collect();
        our_slots.sort();
        if our_slots != reference_slots {
            differences.push(format!(
                "{cluster_name}: modules {our_slots:?}, reference {reference_slots:?}"
            ));
            continue;
        }
        for (slot, reference_module) in reference_modules {
            let our_module = &our_modules[&slot];
            let place = format!("{cluster_name} module {slot}");
            // A QTM has no settings of its own.
            let is_timetag = our_module["instrument_type"] == "QTM";
            for name in MODULE_SETTINGS.iter().filter(|_| !is_timetag) {
                let reference_setting = reference_module["settings"]
                    .get(name)
                    .unwrap_or(&Value::Null);
                let our_setting = &our_module["settings"][name];
                if !is_same(our_setting, reference_setting) {
                    differences.push(format!(
                        "{place}: {name} is {our_setting}, reference {reference_setting}"
                    ));
                }
            }
            let reference_sequencers = reference_module["sequencers"].as_object().unwrap();
            let our_sequencers = our_module["sequencers"].as_object().unwrap();
            let reference_indices: Vec<String> = reference_sequencers
                .keys()
                .map(|key| key.replace("seq", ""))
                .collect();
            let our_indices: Vec<String> = our_sequencers.keys().cloned().collect();
            if our_indices != reference_indices {
                differences.push(format!(
                    "{place}: sequencers {our_indices:?}, reference {reference_indices:?}"
                ));
                continue;
            }
            for (key, reference_sequencer) in reference_sequencers {
                let index = key.replace("seq", "");
                let our_sequencer = &our_sequencers[&index];
                let place = format!("{place} sequencer {index}");
                compare_sequencers(
                    &place,
                    our_sequencer,
                    reference_sequencer,
                    exceptions,
                    &mut differences,
                );
            }
        }
    }
    differences
}

fn compare_sequencers(
    place: &str,
    ours: &Value,
    reference: &Value,
    exceptions: Exceptions,
    differences: &mut Vec<String>,
) {
    // A sequencer of a QTM has settings of its own, and none of a waveform or an oscillator.
    let is_timetag = reference.get("time_source").is_some();
    let settings = if is_timetag {
        TIMETAG_SEQUENCER_SETTINGS
    } else {
        SEQUENCER_SETTINGS
    };
    for name in settings {
        let (our_setting, reference_setting) = (&ours["settings"][name], &reference[name]);
        if !is_same(our_setting, reference_setting) {
            differences.push(format!(
                "{place}: {name} is {our_setting}, reference {reference_setting}"
            ));
        }
    }
    for name in TIMETAG_SETTINGS.iter().filter(|_| is_timetag) {
        let (our_setting, reference_setting) =
            (&ours["settings"]["timetag"][name], &reference[name]);
        if !is_same(our_setting, reference_setting) {
            differences.push(format!(
                "{place}: {name} is {our_setting}, reference {reference_setting}"
            ));
        }
    }
    if !is_timetag && !ours["settings"]["timetag"].is_null() {
        differences.push(format!("{place}: it has the settings of a QTM"));
    }
    // qblox-scheduler leaves unset what qrace-control sets to what the cluster starts with: that
    // nothing is sent, and that one trigger is a result of 1.
    let name = "thresholded_acq_trigger_write_en";
    let is_sent = reference[name].as_bool().unwrap_or(false);
    if ours["settings"][name] != is_sent {
        differences.push(format!("{place}: {name} is not {is_sent}"));
    }
    let name = "thresholded_acq_trigger_read_settings";
    let get_addresses = |settings: &Value| -> Vec<String> {
        let addresses = settings.as_object().unwrap();
        addresses.keys().cloned().collect()
    };
    let (our_addresses, reference_addresses) = (
        get_addresses(&ours["settings"][name]),
        get_addresses(&reference[name]),
    );
    if our_addresses != reference_addresses {
        differences.push(format!(
            "{place}: {name} are for {our_addresses:?}, reference {reference_addresses:?}"
        ));
    }
    // A count of triggers is played on with its threshold and condition.
    for address in &reference_addresses {
        let (our_read, reference_read) =
            (&ours["settings"][name][address], &reference[name][address]);
        for setting in [
            "thresholded_acq_trigger_count",
            "thresholded_acq_trigger_invert",
        ] {
            if !reference_read[setting].is_null() && our_read[setting] != reference_read[setting] {
                differences.push(format!(
                    "{place}: {setting} of address {address} is {}, reference {}",
                    our_read[setting], reference_read[setting]
                ));
            }
        }
    }
    // qblox-scheduler lists the inputs a sequencer measures on; there is one at most here.
    let reference_measure = reference["channel_name_measure"]
        .get(0)
        .unwrap_or(&Value::Null);
    if &ours["settings"]["channel_name_measure"] != reference_measure {
        differences.push(format!(
            "{place}: channel_name_measure is not {reference_measure}"
        ));
    }

    let (our_sequence, reference_sequence) = (&ours["sequence"], &reference["sequence"]);
    let mut our_program = our_sequence["program"].as_str().unwrap().to_owned();
    let mut reference_program = reference_sequence["program"].as_str().unwrap().to_owned();
    // The comments of the bins of a QTM are written by Python.
    if exceptions.has_gates || is_timetag {
        our_program = get_instructions(&our_program);
        reference_program = get_instructions(&reference_program);
    }
    let is_excepted = exceptions.each_pass_has_a_bin && reference_program.contains(" acquire");
    if our_program != reference_program && !is_excepted {
        let mut lines = vec![format!("{place}: the program differs (ours | reference)")];
        let (our_lines, reference_lines): (Vec<&str>, Vec<&str>) = (
            our_program.lines().collect(),
            reference_program.lines().collect(),
        );
        for index in 0..our_lines.len().max(reference_lines.len()) {
            let our_line = our_lines.get(index).copied().unwrap_or("<none>");
            let reference_line = reference_lines.get(index).copied().unwrap_or("<none>");
            let mark = if our_line == reference_line { ' ' } else { '!' };
            lines.push(format!("  {mark} {our_line:<60} | {reference_line}"));
        }
        differences.push(lines.join("\n"));
    }
    for stored in ["waveforms", "weights"] {
        let (our_waveforms, reference_waveforms) = (
            get_by_index(&our_sequence[stored]),
            get_by_index(&reference_sequence[stored]),
        );
        let our_shape: Vec<(u64, usize)> = our_waveforms
            .iter()
            .map(|(index, data)| (*index, data.as_array().unwrap().len()))
            .collect();
        let reference_shape: Vec<(u64, usize)> = reference_waveforms
            .iter()
            .map(|(index, data)| (*index, data.as_array().unwrap().len()))
            .collect();
        if our_shape != reference_shape {
            differences.push(format!(
                "{place}: {stored} are (index, length) {our_shape:?}, reference {reference_shape:?}"
            ));
            continue;
        }
        for ((index, our_data), (_, reference_data)) in
            our_waveforms.iter().zip(&reference_waveforms)
        {
            if !is_same(our_data, reference_data) {
                differences.push(format!(
                    "{place}: {stored} {index} is\n  {our_data}\nreference\n  {reference_data}"
                ));
            }
        }
    }
    let empty = Value::Object(serde_json::Map::new());
    let reference_acquisitions = match &reference_sequence["acquisitions"] {
        Value::Null => &empty,
        acquisitions => acquisitions,
    };
    if &our_sequence["acquisitions"] != reference_acquisitions && !is_excepted {
        differences.push(format!(
            "{place}: acquisitions are {}, reference {reference_acquisitions}",
            our_sequence["acquisitions"]
        ));
    }
}

#[test]
fn schedules_compile_to_what_qblox_scheduler_compiles_them_to() {
    let mut failures = Vec::new();
    let mut compared = 0;
    for (name, fixture) in get_fixtures() {
        let Some(reference) = fixture.get("compiled_instructions") else {
            continue;
        };
        compared += 1;
        match compile_fixture(&fixture) {
            Ok(compiled) => {
                let exceptions = Exceptions {
                    has_gates: fixture.get("schedule").is_some(),
                    each_pass_has_a_bin: fixture["each_pass_has_a_bin"] == true,
                };
                let differences = get_differences(&compiled, reference, exceptions);
                if !differences.is_empty() {
                    failures.push(format!("== {name}\n{}", differences.join("\n")));
                }
            }
            Err(error) => failures.push(format!("== {name}\nfailed to compile: {error}")),
        }
    }

    assert!(compared >= 26, "only {compared} fixtures were compared");
    assert!(failures.is_empty(), "\n{}", failures.join("\n\n"));
}

#[test]
fn schedules_qblox_scheduler_refuses_are_invalid_input() {
    let mut refused = 0;
    for (name, fixture) in get_fixtures() {
        let Some(reference_error) = fixture.get("error") else {
            continue;
        };
        refused += 1;

        let result = compile_fixture(&fixture);

        match result {
            Err(error) => assert_eq!(error.kind, ErrorKind::InvalidInput, "{name}: {error}"),
            Ok(_) => panic!("{name} compiled; qblox-scheduler refuses it with {reference_error}"),
        }
    }

    assert!(
        refused >= 6,
        "only {refused} fixtures of refusals were found"
    );
}
