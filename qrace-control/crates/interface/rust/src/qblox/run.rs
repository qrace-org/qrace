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

//! Running compiled instructions on a cluster: its settings, its sequences, and the start.
//!
//! The settings are written in the order qblox-scheduler's instrument coordinator writes them.

mod changes;

use std::time::{Duration, Instant};

use crate::error::{Error, ErrorKind, Result};
use serde_json::{Value, json};

use self::changes::{
    LocalOscillator, get_acquisition_channel_map, get_channel_map, get_io_channel_changes,
    get_local_oscillators, get_module_parameters, get_scope_config_changes,
    get_sequencer_config_changes, get_trigger_config_changes,
};
use crate::qblox::compile::{
    AcquisitionMapping, AcquisitionProtocol, ClusterInstructions, ModuleInstructions,
    SequencerInstructions, SequencerSettings, TimetagSettings,
};
use crate::qblox::config::{LoCalibration, ModuleType, ReferenceSource, SidebandCalibration};
use crate::qblox::transport::{
    Cluster, Oscillator, SequencerStatus, SequencerStatuses, has_acquisitions, is_timetag,
};

/// A module has this many sequencers; a QTM, one for each of its channels.
const SEQUENCER_COUNT: u32 = 6;
const TIMETAG_SEQUENCER_COUNT: u32 = 8;
/// What the name of a digital channel starts with.
const DIGITAL_CHANNEL_PREFIX: &str = "digital_";
const SYNC_ENABLED: &str = "/seq_proc/sync_en";

impl Cluster {
    /// Sets the cluster up to run compiled instructions: its reference, the settings of each
    /// module and sequencer, and each sequencer's program, waveforms, weights and acquisitions.
    ///
    /// Fails with `InvalidInput` if it does not have the modules compiled for.
    pub fn prepare(&mut self, instructions: &ClusterInstructions) -> Result<()> {
        check_modules(self, instructions)?;
        let is_internal = instructions.settings.reference_source == ReferenceSource::Internal;
        self.set_reference_source(is_internal)?;
        let calibrations = configure_modules(self, instructions)?;
        upload_sequences(self, instructions)?;
        calibrate_mixers(self, calibrations)
    }

    /// Starts the sequencers of prepared instructions together: [`Cluster::arm`], then
    /// [`Cluster::start_all_sequencers`].
    pub fn start(&mut self, instructions: &ClusterInstructions) -> Result<()> {
        self.arm(instructions)?;
        self.start_all_sequencers()
    }

    /// Arms the sequencers of prepared instructions, to be started by
    /// [`Cluster::start_all_sequencers`]. Anything still running on the cluster is stopped
    /// first, and what the sequencers acquired before is cleared.
    ///
    /// Clusters joined by SYNQ play together when each is armed before any is started: a
    /// sequencer waits at its `wait_sync` for those that are armed.
    pub fn arm(&mut self, instructions: &ClusterInstructions) -> Result<()> {
        self.stop_all_sequencers()?;
        self.run_control.reset();
        for (slot, module) in &instructions.modules {
            for (index, sequencer) in &module.sequencers {
                if !sequencer.sequence.acquisitions.is_empty() {
                    self.delete_acquisition_data(*slot, *index)?;
                }
                self.send_arm(*slot, *index)?;
            }
        }
        Ok(())
    }

    /// Waits until every sequencer of the instructions has stopped, then moves a recorded trace
    /// to where [`Cluster::get_acquisitions`] finds it.
    ///
    /// Fails with `Timeout` if one is still running after `timeout`, with `Instrument` if one
    /// stopped on an error, and with `Stopped` if the run was [stopped](crate::qblox::RunControl::stop).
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
                // The trace of a QTM stays with its channel, where the results read it.
                if module.instrument_type == ModuleType::Qtm {
                    continue;
                }
                if let Some(trace) = find_trace(sequencer) {
                    let name = trace.qblox_acq_index.to_string();
                    self.store_scope_acquisition(*slot, *index, &name)?;
                }
            }
        }
        Ok(())
    }
}

/// Checks that the cluster has every module that was compiled for.
fn check_modules(cluster: &Cluster, instructions: &ClusterInstructions) -> Result<()> {
    for (slot, module) in &instructions.modules {
        check_module(cluster, *slot, module)?;
    }
    Ok(())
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
    let is_same = has_acquisitions(module) == is_readout(compiled_for)
        && module.is_rf == is_rf(compiled_for)
        && is_timetag(module) == (compiled_for == ModuleType::Qtm);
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
/// oscillator, or of the unwanted sideband of a sequencer. They sort in the order they are
/// to be run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum MixerCalibration {
    Lo { slot: u32, index: u32 },
    Sidebands { slot: u32, sequencer: u32 },
}

/// Sets every module up, and lists the calibrations of mixers that are then due.
fn configure_modules(
    cluster: &mut Cluster,
    instructions: &ClusterInstructions,
) -> Result<Vec<MixerCalibration>> {
    let mut calibrations = Vec::new();
    for (slot, module) in &instructions.modules {
        calibrations.extend(configure_module(cluster, *slot, module)?);
    }
    Ok(calibrations)
}

/// Uploads every sequencer's program, waveforms, weights and acquisitions.
fn upload_sequences(cluster: &mut Cluster, instructions: &ClusterInstructions) -> Result<()> {
    for (slot, module) in &instructions.modules {
        for (index, sequencer) in &module.sequencers {
            cluster.upload_sequence(*slot, *index, &sequencer.sequence)?;
        }
    }
    Ok(())
}

/// A mixer is calibrated at the frequencies it is to play at: the leakage of its local
/// oscillator first, then the sidebands, as the module itself does.
fn calibrate_mixers(cluster: &mut Cluster, mut calibrations: Vec<MixerCalibration>) -> Result<()> {
    calibrations.sort();
    for calibration in calibrations {
        match calibration {
            MixerCalibration::Lo { slot, index } => cluster.calibrate_lo(slot, index)?,
            MixerCalibration::Sidebands { slot, sequencer } => {
                cluster.calibrate_sidebands(slot, sequencer)?;
            }
        }
    }
    Ok(())
}

/// Sets a module and its sequencers up, and lists the calibrations of its mixers that the
/// frequencies it was set to call for.
fn configure_module(
    cluster: &mut Cluster,
    slot: u32,
    module: &ModuleInstructions,
) -> Result<Vec<MixerCalibration>> {
    let module_type = module.instrument_type;
    disable_synchronization(cluster, slot, module_type)?;
    if module_type == ModuleType::Qtm {
        for (index, sequencer) in &module.sequencers {
            configure_timetag_sequencer(cluster, slot, *index, &sequencer.settings)?;
        }
        return Ok(Vec::new());
    }
    // What changes is looked up before the frequencies are written.
    let los = get_local_oscillators(module_type, &module.settings);
    let changed_los = get_changed_oscillators(cluster, slot, &los);
    let changed_sequencers = get_changed_sequencers(cluster, slot, module);
    for (parameter, value) in get_module_parameters(module_type, &module.settings) {
        cluster.set_module_parameter(slot, parameter, value)?;
    }
    for (index, sequencer) in &module.sequencers {
        configure_sequencer(cluster, slot, *index, module_type, &sequencer.settings)?;
    }
    let mut calibrations =
        get_lo_calibrations(slot, module, &los, &changed_los, &changed_sequencers);
    calibrations.extend(get_sideband_calibrations(slot, module, &changed_sequencers));
    if is_readout(module_type) {
        configure_scope(cluster, slot, module)?;
    }
    Ok(calibrations)
}

/// Sequencers that are not used must not hold back the ones that start together.
fn disable_synchronization(
    cluster: &mut Cluster,
    slot: u32,
    module_type: ModuleType,
) -> Result<()> {
    let sequencer_count = match module_type {
        ModuleType::Qtm => TIMETAG_SEQUENCER_COUNT,
        _ => SEQUENCER_COUNT,
    };
    for sequencer in 0..sequencer_count {
        cluster.update_sequencer_config(slot, sequencer, &[(SYNC_ENABLED, json!(false))])?;
    }
    Ok(())
}

/// A frequency is changed if this connection did not set it to the same before.
fn is_changed(cluster: &Cluster, oscillator: Oscillator, frequency: Option<f64>) -> bool {
    match frequency {
        Some(frequency) => cluster.frequencies.get(&oscillator) != Some(&frequency),
        None => false,
    }
}

/// For each local oscillator, whether it is to be set to another frequency.
fn get_changed_oscillators(cluster: &Cluster, slot: u32, los: &[LocalOscillator]) -> Vec<bool> {
    let mut changed = Vec::with_capacity(los.len());
    for lo in los {
        let oscillator = Oscillator::Local {
            slot,
            index: lo.index,
        };
        changed.push(is_changed(cluster, oscillator, lo.frequency));
    }
    changed
}

/// The sequencers whose oscillator is to be set to another frequency.
fn get_changed_sequencers(cluster: &Cluster, slot: u32, module: &ModuleInstructions) -> Vec<u32> {
    let mut changed = Vec::new();
    for (index, sequencer) in &module.sequencers {
        let oscillator = Oscillator::Sequencer {
            slot,
            index: *index,
        };
        if is_changed(cluster, oscillator, sequencer.settings.modulation_freq) {
            changed.push(*index);
        }
    }
    changed
}

/// The calibrations of local oscillator leakage that are due after the frequencies that change.
/// `changed_los` says of each of `los` whether it changes.
fn get_lo_calibrations(
    slot: u32,
    module: &ModuleInstructions,
    los: &[LocalOscillator],
    changed_los: &[bool],
    changed_sequencers: &[u32],
) -> Vec<MixerCalibration> {
    let mut calibrations = Vec::new();
    for (lo, &is_lo_changed) in los.iter().zip(changed_los) {
        let is_sequencer_changed = is_output_retuned(module, lo.output, changed_sequencers);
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
    calibrations
}

/// The calibrations of unwanted sidebands that are due after the frequencies that change.
fn get_sideband_calibrations(
    slot: u32,
    module: &ModuleInstructions,
    changed_sequencers: &[u32],
) -> Vec<MixerCalibration> {
    let mut calibrations = Vec::new();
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
    calibrations
}

/// Whether a sequencer that plays on an output is among those that change their frequency.
fn is_output_retuned(module: &ModuleInstructions, output: u32, changed_sequencers: &[u32]) -> bool {
    for (index, sequencer) in &module.sequencers {
        if is_playing_on_output(&sequencer.settings, output) && changed_sequencers.contains(index) {
            return true;
        }
    }
    false
}

/// Whether a sequencer's waveforms are played on an output of its module.
fn is_playing_on_output(settings: &SequencerSettings, output: u32) -> bool {
    if settings.channel_name.starts_with(DIGITAL_CHANNEL_PREFIX) {
        return false;
    }
    let Some(first_path) = settings.connected_output_indices.first() else {
        return false;
    };
    // Two paths, I and Q, make an output.
    first_path / 2 == output
}

/// Sets when and what the scope of a module records, for traces.
fn configure_scope(cluster: &mut Cluster, slot: u32, module: &ModuleInstructions) -> Result<()> {
    let changes = get_scope_config_changes(module);
    cluster.update_scope_config(slot, &borrow_pointers(&changes))
}

/// The acquisition of a sequencer that records a trace, if it has one.
fn find_trace(sequencer: &SequencerInstructions) -> Option<&AcquisitionMapping> {
    sequencer
        .acq_hardware_mapping
        .iter()
        .find(|acquisition| acquisition.protocol == AcquisitionProtocol::Trace)
}

/// Sets a sequencer's configuration, and which outputs and inputs its paths are on.
fn configure_sequencer(
    cluster: &mut Cluster,
    slot: u32,
    index: u32,
    module_type: ModuleType,
    settings: &SequencerSettings,
) -> Result<()> {
    let trigger_changes = get_trigger_config_changes(module_type, settings);
    let mut changes = get_sequencer_config_changes(module_type, settings);
    changes.extend(borrow_pointers(&trigger_changes));
    cluster.update_sequencer_config(slot, index, &changes)?;
    connect_paths(cluster, slot, index, module_type, settings)
}

/// Connects a sequencer's paths to the module's outputs, and on a readout module its inputs.
fn connect_paths(
    cluster: &mut Cluster,
    slot: u32,
    index: u32,
    module_type: ModuleType,
    settings: &SequencerSettings,
) -> Result<()> {
    // A digital output is a marker, which the program sets: no output plays its sequencer.
    let outputs: &[u32] = if settings.channel_name.starts_with(DIGITAL_CHANNEL_PREFIX) {
        &[]
    } else {
        &settings.connected_output_indices
    };
    cluster.set_channel_map(slot, index, &get_channel_map(outputs))?;
    if is_readout(module_type) {
        let inputs = get_acquisition_channel_map(&settings.connected_input_indices);
        cluster.set_acquisition_channel_map(slot, index, &inputs)?;
    }
    Ok(())
}

/// Sets up a sequencer of a QTM and the channel of its number, which it alone uses.
fn configure_timetag_sequencer(
    cluster: &mut Cluster,
    slot: u32,
    index: u32,
    settings: &SequencerSettings,
) -> Result<()> {
    let trigger_changes = get_trigger_config_changes(ModuleType::Qtm, settings);
    let mut changes = vec![(SYNC_ENABLED, json!(settings.sync_en))];
    changes.extend(borrow_pointers(&trigger_changes));
    cluster.update_sequencer_config(slot, index, &changes)?;
    let default = TimetagSettings::default();
    let timetag = settings.timetag.as_ref().unwrap_or(&default);
    cluster.update_io_channel_config(slot, index, &get_io_channel_changes(settings, timetag))
}

/// The same changes with their pointers lent as `&str`, as the cluster takes them: the result
/// borrows from `changes`.
fn borrow_pointers(changes: &[(String, Value)]) -> Vec<(&str, Value)> {
    changes
        .iter()
        .map(|(pointer, value)| (pointer.as_str(), value.clone()))
        .collect()
}

/// Fails if a sequencer stopped on an error, with the whole status in the message.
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

/// Whether a module type has its own local oscillators and mixers.
fn is_rf(module_type: ModuleType) -> bool {
    matches!(module_type, ModuleType::QcmRf | ModuleType::QrmRf)
}

/// Whether a module type has inputs to acquire on. A QTM does not count: its channels are set
/// up on their own.
fn is_readout(module_type: ModuleType) -> bool {
    matches!(module_type, ModuleType::Qrm | ModuleType::QrmRf)
}
