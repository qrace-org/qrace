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

//! One module of an emulated cluster: its sequencers and what they hold.

use std::collections::BTreeMap;

use super::message::{Reply, get_block};
use super::q1asm::{self, MAX_INSTRUCTION_COUNT, MAX_READOUT_INSTRUCTION_COUNT, Program};
use super::run::core::get_unplayed_mnemonic;
use super::run::setup::{ModuleSetup, SequencerSetup};
use super::run::{ModuleResult, ScopeTrace, SequencerResult};
use serde_json::Value;

use super::settings::{
    INPUT_ATTENUATION, INPUT_GAIN, IoChannel, LO_FREQUENCY, ModuleSettings, OUTPUT_ATTENUATION,
    OUTPUT_OFFSET, Quad, SequencerSettings,
};

const SEQUENCER_COUNT: usize = 6;
/// A QTM has a sequencer for each of its channels.
const TIMETAG_CHANNEL_COUNT: usize = 8;
const QUAD_COUNT: usize = TIMETAG_CHANNEL_COUNT / 4;
const IDLE_STATUS: &str = "OKAY;IDLE;;;;";
const ARMED_STATUS: &str = "OKAY;ARMED;;;;";
const RUNNING_STATUS: &str = "OKAY;RUNNING;;;;";
/// A sample of a waveform or a weight is sent as a float of 32 bits.
const SAMPLE_LENGTH: usize = 4;
/// How many samples the waveforms of a sequencer hold together, and its weights.
const MAX_SAMPLE_COUNT: usize = 16_384;
/// The voltage of a baseband output at full scale.
const QCM_FULL_SCALE: f64 = 2.5;
const QRM_FULL_SCALE: f64 = 0.5;
const STOPPED_STATUS: &str = "OKAY;STOPPED;;;;";
const CLEAR_FLAGS: &str = "CLR:FLAGS";
const ALL_NAMES: &str = "all";

/// The kinds of module the emulator plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModuleType {
    Qcm,
    QcmRf,
    Qrm,
    QrmRf,
    /// Eight digital channels, each with a sequencer of its own: no waveforms or weights.
    Qtm,
}

impl std::str::FromStr for ModuleType {
    type Err = String;

    /// A module type from its name: `qcm`, `qcm-rf`, `qrm`, `qrm-rf` or `qtm`, in any case.
    fn from_str(text: &str) -> Result<Self, String> {
        match text.to_ascii_lowercase().as_str() {
            "qcm" => Ok(Self::Qcm),
            "qcm-rf" => Ok(Self::QcmRf),
            "qrm" => Ok(Self::Qrm),
            "qrm-rf" => Ok(Self::QrmRf),
            "qtm" => Ok(Self::Qtm),
            other => Err(format!(
                "'{other}' is not one of qcm, qcm-rf, qrm, qrm-rf, qtm"
            )),
        }
    }
}

/// One bin as a cluster sends it, before any averaging or scaling.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RawBin {
    pub is_valid: bool,
    pub path0: i64,
    pub path1: i64,
    pub threshold: u32,
    pub avg_cnt: u32,
}

/// A calibration of a mixer that a module was told to do: of the leakage of the local
/// oscillator of that number, or of the unwanted sideband of the sequencer of that number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MixerCalibration {
    Lo(u32),
    Sidebands(u32),
}

pub(crate) struct Module {
    pub(crate) module_type: ModuleType,
    /// The calibrations of its mixers it was told to do, in that order.
    pub(crate) calibrations: Vec<MixerCalibration>,
    has_assembled: bool,
    assembler_log: String,
    settings: ModuleSettings,
    sequencers: Vec<Sequencer>,
    /// The channels of a QTM; none on another module.
    io_channels: Vec<IoChannel>,
    /// The quads of a QTM; none on another module.
    quads: Vec<Quad>,
    /// What the scope recorded in the last run that acquired.
    scope: Option<ScopeTrace>,
}

#[derive(Clone)]
struct Sequencer {
    status: String,
    /// What it was last given that assembled.
    program: Program,
    /// Whether it was started and waits for the run, which every started sequencer of the
    /// cluster plays together.
    is_pending: bool,
    settings: SequencerSettings,
    waveforms: BTreeMap<String, StoredWaveform>,
    weights: BTreeMap<String, StoredWaveform>,
    acquisitions: BTreeMap<String, StoredAcquisition>,
    /// What the next start acquires, by acquisition name.
    next_bins: BTreeMap<String, Vec<RawBin>>,
    /// Whether it plays waveforms and integrates against weights: one of a QTM does neither.
    is_analog: bool,
}

#[derive(Clone)]
struct StoredWaveform {
    index: u32,
    samples: Vec<f64>,
}

#[derive(Clone)]
struct StoredAcquisition {
    index: u32,
    bins: Vec<RawBin>,
    /// The trace of the scope that was moved here.
    scope: Option<ScopeTrace>,
}

impl Module {
    /// A module of a type, with every setting at its default and nothing uploaded.
    pub(crate) fn new(module_type: ModuleType) -> Self {
        Self {
            module_type,
            calibrations: Vec::new(),
            has_assembled: false,
            assembler_log: String::new(),
            settings: ModuleSettings::new(module_type),
            sequencers: vec![Sequencer::new(module_type); get_sequencer_count(module_type)],
            io_channels: match module_type {
                ModuleType::Qtm => vec![IoChannel::new(); TIMETAG_CHANNEL_COUNT],
                _ => Vec::new(),
            },
            quads: match module_type {
                ModuleType::Qtm => vec![Quad::new(); QUAD_COUNT],
                _ => Vec::new(),
            },
            scope: None,
        }
    }

    /// Whether a sequencer that synchronizes is armed and not yet started: those that wait for
    /// one another at `wait_sync` cannot go on until it is.
    pub(crate) fn has_awaited_sequencer(&self) -> bool {
        self.sequencers.iter().any(Sequencer::is_awaited)
    }

    /// Whether a sequencer that was started and can play does so from a `wait_sync`, with those
    /// it is synchronized with.
    pub(crate) fn has_synchronizing_sequencer(&self, is_any_awaited: bool) -> bool {
        let mut sequencers = self.sequencers.iter();
        sequencers
            .any(|sequencer| sequencer.is_ready(is_any_awaited) && sequencer.is_synchronizing())
    }

    /// The module as a run starts, with the sequencers that are ready for it. While one is
    /// awaited, those that would wait for it are not.
    pub(crate) fn get_setup(&self, slot: u32, is_any_awaited: bool) -> ModuleSetup {
        let get_number = |name: &str, index: u32| self.settings.get_number(name, index);
        let output_frequencies = self.get_output_frequencies();
        ModuleSetup {
            cluster: 0,
            slot,
            module_type: self.module_type,
            sequencers: self.get_ready_setups(is_any_awaited),
            output_frequencies,
            input_frequency: output_frequencies[0],
            output_attenuations: [0, 1].map(|index| get_number(OUTPUT_ATTENUATION, index)),
            output_offsets: self.get_output_offsets(),
            input_attenuation: get_number(INPUT_ATTENUATION, 0),
            input_gains: [0, 1].map(|index| get_number(INPUT_GAIN, index)),
            scope: self.settings.get_scope_setup(),
        }
    }

    /// The setup of each sequencer that is ready for a run.
    fn get_ready_setups(&self, is_any_awaited: bool) -> Vec<SequencerSetup> {
        let mut setups = Vec::new();
        for (index, sequencer) in self.sequencers.iter().enumerate() {
            if sequencer.is_ready(is_any_awaited) {
                setups.push(sequencer.get_setup(index));
            }
        }
        setups
    }

    /// The offset of each baseband output, as a fraction of its full scale.
    fn get_output_offsets(&self) -> [f64; 4] {
        let full_scale = match self.module_type {
            ModuleType::Qcm => QCM_FULL_SCALE,
            ModuleType::Qrm => QRM_FULL_SCALE,
            _ => return [0.0; 4],
        };
        [0, 1, 2, 3].map(|index| self.settings.get_number(OUTPUT_OFFSET, index) / full_scale)
    }

    /// The frequency of the local oscillator of each RF output, in Hz.
    fn get_output_frequencies(&self) -> [f64; 2] {
        let get_frequency = |index: u32| self.settings.get_number(LO_FREQUENCY, index);
        match self.module_type {
            // The output and the input of an RF readout module share its second oscillator.
            ModuleType::QrmRf => [get_frequency(1), 0.0],
            _ => [get_frequency(0), get_frequency(1)],
        }
    }

    /// Takes what a run did: the states of its sequencers, what they acquired, and the trace
    /// of the scope.
    pub(crate) fn finish_run(&mut self, result: ModuleResult, is_any_awaited: bool) {
        for (index, sequencer) in self.sequencers.iter_mut().enumerate() {
            if !sequencer.is_ready(is_any_awaited) {
                continue;
            }
            let played = result.sequencers.get(&index).cloned().unwrap_or_default();
            sequencer.finish_run(&played);
        }
        if result.scope.is_some() {
            self.scope = result.scope;
        }
    }

    /// Acts on a command addressed to this module, its `SLOT#:` prefix removed.
    ///
    /// `numbers` are the numbers that stood where `header` has a `#`.
    pub(crate) fn handle(
        &mut self,
        header: &str,
        numbers: &[u32],
        arguments: &[String],
        block: Option<&[u8]>,
        errors: &mut Vec<String>,
    ) -> Reply {
        match header {
            "STATus:ASSEMbler:SUCCess?" => {
                return Reply::Line(u8::from(self.has_assembled).to_string());
            }
            "STATus:ASSEMbler:LOG?" => {
                return Reply::Blocks(get_block(self.assembler_log.as_bytes()));
            }
            "MIXer:LO:CALIB" | "MIXer:SIDEbands:CALIB" => {
                self.calibrate(header, arguments, errors);
                return Reply::None;
            }
            _ => {}
        }
        // Without a sequencer, a command is for every sequencer of the module.
        if let Some(command @ ("ARM" | "START" | "STOP" | CLEAR_FLAGS)) =
            header.strip_prefix("SEQuencer:")
        {
            self.handle_for_all_sequencers(command);
            return Reply::None;
        }
        if let Some(command) = header.strip_prefix("IO:CHANnel#:") {
            return self.handle_io_channel(header, command, numbers, block, errors);
        }
        if let Some(command) = header.strip_prefix("QUAD#:") {
            return self.handle_quad(header, command, numbers, block, errors);
        }
        if let Some(command) = header.strip_prefix("SEQuencer#:") {
            let message = SequencerMessage {
                header,
                command,
                arguments,
                block,
            };
            return self.handle_sequencer(&message, numbers, errors);
        }
        match self
            .settings
            .handle(header, numbers, arguments, block, errors)
        {
            Some(reply) => reply,
            None => get_unknown_reply(header, errors),
        }
    }

    /// Acts on a command for one channel of a QTM.
    fn handle_io_channel(
        &mut self,
        header: &str,
        command: &str,
        numbers: &[u32],
        block: Option<&[u8]>,
        errors: &mut Vec<String>,
    ) -> Reply {
        let index = get_index(numbers);
        let Some(channel) = self.io_channels.get_mut(index) else {
            errors.push(match self.module_type {
                ModuleType::Qtm => format!("IO channel index {index} is out of range."),
                _ => "This module has no IO channels.".to_owned(),
            });
            return get_default_reply(header);
        };
        match channel.handle(command, block, errors) {
            Some(reply) => reply,
            None => get_unknown_reply(header, errors),
        }
    }

    /// Acts on a command for one quad of a QTM.
    fn handle_quad(
        &mut self,
        header: &str,
        command: &str,
        numbers: &[u32],
        block: Option<&[u8]>,
        errors: &mut Vec<String>,
    ) -> Reply {
        let index = get_index(numbers);
        let Some(quad) = self.quads.get_mut(index) else {
            errors.push(match self.module_type {
                ModuleType::Qtm => format!("Quad index {index} is out of range."),
                _ => "This module has no quads.".to_owned(),
            });
            return get_default_reply(header);
        };
        match quad.handle(command, block, errors) {
            Some(reply) => reply,
            None => get_unknown_reply(header, errors),
        }
    }

    /// Acts on a command for one sequencer: its program, its settings, or else what it holds.
    fn handle_sequencer(
        &mut self,
        message: &SequencerMessage<'_>,
        numbers: &[u32],
        errors: &mut Vec<String>,
    ) -> Reply {
        let SequencerMessage {
            header,
            command,
            block,
            ..
        } = *message;
        let index = get_index(numbers);
        if index >= self.sequencers.len() {
            errors.push(format!("Sequencer index {index} is out of range."));
            return get_default_reply(header);
        }
        if command == "PROGram" {
            self.assemble(index, block.unwrap_or_default(), errors);
            return Reply::None;
        }
        let can_acquire = is_acquiring(self.module_type);
        if command.starts_with("ACQ:CHANnelmap") && !can_acquire {
            errors.push("This module does not acquire.".to_owned());
            return get_default_reply(header);
        }
        if let Some(reply) = self.sequencers[index]
            .settings
            .handle(command, block, errors)
        {
            return reply;
        }
        self.sequencers[index].handle(message, can_acquire, self.scope.as_ref(), errors)
    }

    /// Notes a calibration of a mixer. The emulator's mixer is ideal, so its offsets and corrections
    /// stay as they are.
    fn calibrate(&mut self, header: &str, arguments: &[String], errors: &mut Vec<String>) {
        let lo_indices: &[u32] = match self.module_type {
            ModuleType::QcmRf => &[0, 1],
            // The output and the input of an RF readout module share its second oscillator.
            ModuleType::QrmRf => &[1],
            ModuleType::Qcm | ModuleType::Qrm | ModuleType::Qtm => {
                errors.push("This module has no mixer to calibrate.".to_owned());
                return;
            }
        };
        let Some(Ok(index)) = arguments.first().map(|argument| argument.parse::<u32>()) else {
            errors.push(format!("{header} takes a number."));
            return;
        };
        if header == "MIXer:LO:CALIB" {
            if lo_indices.contains(&index) {
                self.calibrations.push(MixerCalibration::Lo(index));
            } else {
                errors.push(format!("This module has no local oscillator {index}."));
            }
        } else if (index as usize) < self.sequencers.len() {
            self.calibrations.push(MixerCalibration::Sidebands(index));
        } else {
            errors.push(format!("Sequencer index {index} is out of range."));
        }
    }

    /// Arms, starts, stops or clears the flags of every sequencer. Only armed sequencers start.
    pub(crate) fn handle_for_all_sequencers(&mut self, command: &str) {
        let can_acquire = is_acquiring(self.module_type);
        for sequencer in &mut self.sequencers {
            if command == "START" && sequencer.status != ARMED_STATUS {
                continue;
            }
            let message = SequencerMessage {
                header: command,
                command,
                arguments: &[],
                block: None,
            };
            sequencer.handle(&message, can_acquire, None, &mut Vec::new());
        }
    }

    /// Sets what the scope of a channel of a QTM gives when it is next read.
    pub(crate) fn set_next_scope_data(&mut self, channel: usize, data: Value) {
        if let Some(channel) = self.io_channels.get_mut(channel) {
            channel.scope_data = data;
        }
    }

    /// Sets aside what an acquisition of a sequencer holds after its next start.
    pub(crate) fn set_next_bins(&mut self, sequencer: usize, name: &str, bins: Vec<RawBin>) {
        if let Some(sequencer) = self.sequencers.get_mut(sequencer) {
            sequencer.next_bins.insert(name.to_owned(), bins);
        }
    }

    /// Assembles a program for a sequencer, which keeps the one it had if this one is refused.
    fn assemble(&mut self, sequencer: usize, program: &[u8], errors: &mut Vec<String>) {
        let source = String::from_utf8_lossy(program);
        match q1asm::assemble(&source, get_max_instruction_count(self.module_type)) {
            Ok(program) => {
                self.sequencers[sequencer].program = program;
                self.has_assembled = true;
                self.assembler_log = String::new();
            }
            Err(problems) => {
                self.has_assembled = false;
                self.assembler_log = q1asm::get_log(&source, &problems);
                errors.push("Assembly failed.".to_owned());
            }
        }
    }
}

impl Sequencer {
    /// A sequencer before anything is given to it.
    fn new(module_type: ModuleType) -> Self {
        Self {
            status: IDLE_STATUS.to_owned(),
            program: Program::default(),
            is_pending: false,
            settings: SequencerSettings::new(module_type),
            waveforms: BTreeMap::new(),
            weights: BTreeMap::new(),
            acquisitions: BTreeMap::new(),
            next_bins: BTreeMap::new(),
            is_analog: module_type != ModuleType::Qtm,
        }
    }

    /// Acts on a command for what the sequencer holds, or one that arms, starts or stops it.
    fn handle(
        &mut self,
        message: &SequencerMessage<'_>,
        can_acquire: bool,
        scope: Option<&ScopeTrace>,
        errors: &mut Vec<String>,
    ) -> Reply {
        let SequencerMessage {
            header,
            command,
            arguments,
            block,
        } = *message;
        let is_list = command.starts_with("AWG:WLISt") || command.starts_with("ACQ:WLISt");
        if is_list && !self.is_analog {
            errors.push("This module has no waveforms or weights.".to_owned());
            return get_default_reply(header);
        }
        if let Some(action) = command.strip_prefix("AWG:WLISt:WAVeform:") {
            let waveforms = &mut self.waveforms;
            return handle_waveform_list(waveforms, "Waveform", action, arguments, block, errors);
        }
        if command.starts_with("ACQ:") && !can_acquire {
            errors.push("This module does not acquire.".to_owned());
            return get_default_reply(header);
        }
        if let Some(action) = command.strip_prefix("ACQ:WLISt:WEIght:") {
            let weights = &mut self.weights;
            return handle_waveform_list(weights, "Weight", action, arguments, block, errors);
        }
        if let Some(action) = command.strip_prefix("ACQ:ALISt:ACQuisition:") {
            self.handle_acquisition_list(action, arguments, scope, errors);
            return Reply::None;
        }
        match command {
            "AWG:WLISt?" => Reply::Blocks(get_waveform_list(&self.waveforms)),
            "ACQ:WLISt?" => Reply::Blocks(get_waveform_list(&self.weights)),
            CLEAR_FLAGS => self.clear_flags(),
            "ACQ:ALISt?" => Reply::Blocks(self.get_acquisition_list()),
            "STATE?" => Reply::Line(self.status.clone()),
            "ARM" => {
                self.is_pending = false;
                self.set_status(ARMED_STATUS)
            }
            "START" => self.start(can_acquire),
            "STOP" => {
                self.is_pending = false;
                self.set_status(STOPPED_STATUS)
            }
            _ => get_unknown_reply(header, errors),
        }
    }

    /// Starts the sequencer. A program that is played waits for the run; with another, it stops
    /// at once, with what was set aside for this start.
    fn start(&mut self, can_acquire: bool) -> Reply {
        self.is_pending = self.is_played();
        if self.is_pending {
            return self.set_status(RUNNING_STATUS);
        }
        let is_set = can_acquire && self.acquire_next_bins();
        let flags = if is_set { "ACQ_BINNING_DONE," } else { "" };
        let log = self.get_unplayed_reason();
        self.set_status(&format!("OKAY;STOPPED;{flags};;;{log}"))
    }

    /// Whether a start plays the program. One of a QTM is not played, nor one with an
    /// instruction the emulator does not run: those stop at once, and acquire what was set
    /// aside for them.
    fn is_played(&self) -> bool {
        let is_empty = self.program.instructions.is_empty();
        self.is_analog && !is_empty && get_unplayed_mnemonic(&self.program).is_none()
    }

    /// Whether it is armed and synchronizes, so that the others wait for its start.
    fn is_awaited(&self) -> bool {
        self.status == ARMED_STATUS && self.settings.is_synchronized()
    }

    /// Whether it was started and can play: one that synchronizes does not get past its
    /// `wait_sync` while another is awaited.
    fn is_ready(&self, is_any_awaited: bool) -> bool {
        self.is_pending && !(is_any_awaited && self.is_synchronizing())
    }

    /// Whether it has `sync_en` set and its program has a `wait_sync`.
    fn is_synchronizing(&self) -> bool {
        let mut instructions = self.program.instructions.iter();
        self.settings.is_synchronized()
            && instructions.any(|instruction| instruction.mnemonic == "wait_sync")
    }

    /// The sequencer as a run starts.
    fn get_setup(&self, index: usize) -> SequencerSetup {
        let acquisitions = self.acquisitions.values();
        let mut setup = SequencerSetup {
            index,
            program: self.program.clone(),
            waveforms: get_samples(&self.waveforms),
            weights: get_samples(&self.weights),
            bin_counts: acquisitions
                .map(|stored| (stored.index, stored.bins.len()))
                .collect(),
            ..SequencerSetup::default()
        };
        self.settings.fill_setup(&mut setup);
        setup
    }

    /// Takes what the run did: its state, and what it acquired on top of what its bins hold.
    fn finish_run(&mut self, result: &SequencerResult) {
        self.is_pending = false;
        self.status = get_status(result);
        for stored in self.acquisitions.values_mut() {
            let Some(bins) = result.bins.get(&stored.index) else {
                continue;
            };
            for (kept, acquired) in stored.bins.iter_mut().zip(bins) {
                kept.is_valid |= acquired.is_valid;
                kept.path0 += acquired.path0;
                kept.path1 += acquired.path1;
                kept.threshold += acquired.threshold;
                kept.avg_cnt += acquired.avg_cnt;
            }
        }
        self.acquire_next_bins();
    }

    /// Acts on a command about the list of acquisitions.
    fn handle_acquisition_list(
        &mut self,
        action: &str,
        arguments: &[String],
        scope: Option<&ScopeTrace>,
        errors: &mut Vec<String>,
    ) {
        let name = arguments.first().cloned().unwrap_or_default();
        match action {
            "NEW" if self.acquisitions.contains_key(&name) => {
                errors.push(format!("Acquisition {name} already in acquisition list."));
            }
            "NEW" => self.add_acquisition(name, get_number(arguments, 1) as usize),
            "DELete" if name.eq_ignore_ascii_case(ALL_NAMES) => self.acquisitions.clear(),
            "DATA:DELete"
                if name.eq_ignore_ascii_case(ALL_NAMES)
                    || self.acquisitions.contains_key(&name) =>
            {
                self.delete_acquired(&name);
            }
            "DELete" | "INDex" | "DATA" | "DATA:DELete"
                if !self.acquisitions.contains_key(&name) =>
            {
                errors.push(format!(
                    "Acquisition {name} does not exist in acquisition list."
                ));
            }
            "DELete" => {
                self.acquisitions.remove(&name);
            }
            // The trace the scope recorded is moved into the acquisition.
            "DATA" => {
                if let Some(stored) = self.acquisitions.get_mut(&name) {
                    stored.scope = scope.cloned();
                }
            }
            "INDex" => {
                let index = get_number(arguments, 1);
                if let Err(other) = self.set_acquisition_index(&name, index) {
                    errors.push(format!(
                        "Acquisition index {name} already in use by {other}."
                    ));
                }
            }
            _ => errors.push(format!("Unknown acquisition command {action}.")),
        }
    }

    /// Adds an acquisition of empty bins to the list, at the lowest free index.
    fn add_acquisition(&mut self, name: String, bin_count: usize) {
        let index = get_free_index(self.acquisitions.values().map(|stored| stored.index));
        let stored = StoredAcquisition {
            index,
            bins: vec![RawBin::default(); bin_count],
            scope: None,
        };
        self.acquisitions.insert(name, stored);
    }

    /// Empties the bins and forgets the trace of the acquisition of a name, or of every one
    /// for the name `all`.
    fn delete_acquired(&mut self, name: &str) {
        let is_every = name.eq_ignore_ascii_case(ALL_NAMES);
        for (other, stored) in &mut self.acquisitions {
            if is_every || other == name {
                stored.bins.fill(RawBin::default());
                stored.scope = None;
            }
        }
    }

    /// Gives an acquisition an index, unless another has it: the error is that one's name.
    fn set_acquisition_index(&mut self, name: &str, index: u32) -> Result<(), String> {
        let taken_by = self
            .acquisitions
            .iter()
            .find(|(other, stored)| stored.index == index && *other != name);
        if let Some((other, _)) = taken_by {
            return Err(other.clone());
        }
        if let Some(stored) = self.acquisitions.get_mut(name) {
            stored.index = index;
        }
        Ok(())
    }

    /// The count, then per acquisition: name, index, the two paths of the scope, and the bins.
    /// A path of the scope is its samples, whether one was out of range, and how many traces
    /// were summed.
    fn get_acquisition_list(&self) -> Vec<u8> {
        let mut blocks = get_block(&(self.acquisitions.len() as u32).to_le_bytes());
        let no_trace = ScopeTrace::default();
        for (name, stored) in &self.acquisitions {
            blocks.extend(get_block(name.as_bytes()));
            blocks.extend(get_block(&stored.index.to_le_bytes()));
            let scope = stored.scope.as_ref().unwrap_or(&no_trace);
            add_scope_blocks(&mut blocks, scope);
            blocks.extend(get_block(&get_bin_records(&stored.bins)));
        }
        blocks
    }

    /// Acquires whatever a test set aside for this start, in place of what was played, and
    /// tells whether anything was. What was set is then forgotten.
    fn acquire_next_bins(&mut self) -> bool {
        let mut is_set = false;
        let mut next_bins = std::mem::take(&mut self.next_bins);
        for (name, stored) in &mut self.acquisitions {
            if let Some(bins) = next_bins.remove(name) {
                stored.bins = bins;
                is_set = true;
            }
        }
        is_set
    }

    /// Why a start does not play the program, for the log of its sequencer.
    fn get_unplayed_reason(&self) -> String {
        let reason = if !self.is_analog {
            "a program of a QTM".to_owned()
        } else if self.program.instructions.is_empty() {
            "an empty program".to_owned()
        } else {
            let mnemonic = get_unplayed_mnemonic(&self.program).unwrap_or_default();
            format!("a program with {mnemonic}")
        };
        format!("not played: the emulator does not play {reason}")
    }

    /// Forgets the flags and the log of the sequencer, which stays in the state it is in.
    fn clear_flags(&mut self) -> Reply {
        let state = self.status.split(';').nth(1).unwrap_or_default();
        self.status = format!("OKAY;{state};;;;");
        Reply::None
    }

    /// Takes a new state, which a command is not answered with.
    fn set_status(&mut self, status: &str) -> Reply {
        status.clone_into(&mut self.status);
        Reply::None
    }
}

/// Whether the sequencers of a module of a type acquire.
fn is_acquiring(module_type: ModuleType) -> bool {
    matches!(
        module_type,
        ModuleType::Qrm | ModuleType::QrmRf | ModuleType::Qtm
    )
}

/// How many outputs a module has that a cable can take: its RF connectors, or its baseband
/// channels.
pub fn get_output_count(module_type: ModuleType) -> u32 {
    match module_type {
        ModuleType::Qcm => 4,
        ModuleType::QcmRf | ModuleType::Qrm => 2,
        ModuleType::QrmRf => 1,
        ModuleType::Qtm => 0,
    }
}

/// How many inputs a module has that a cable can reach.
pub fn get_input_count(module_type: ModuleType) -> u32 {
    match module_type {
        ModuleType::Qrm => 2,
        ModuleType::QrmRf => 1,
        ModuleType::Qcm | ModuleType::QcmRf | ModuleType::Qtm => 0,
    }
}

/// How many instructions a sequencer of a module holds. One that reads out holds fewer.
pub fn get_max_instruction_count(module_type: ModuleType) -> usize {
    match module_type {
        ModuleType::Qrm | ModuleType::QrmRf => MAX_READOUT_INSTRUCTION_COUNT,
        ModuleType::Qcm | ModuleType::QcmRf | ModuleType::Qtm => MAX_INSTRUCTION_COUNT,
    }
}

/// How many sequencers a module of a type has.
fn get_sequencer_count(module_type: ModuleType) -> usize {
    match module_type {
        ModuleType::Qtm => TIMETAG_CHANNEL_COUNT,
        _ => SEQUENCER_COUNT,
    }
}

/// What a sequencer is told: the whole header, the part of it after the sequencer, and what
/// came with it.
///
/// The `'a` says it borrows the text and the block of the command, and copies neither.
#[derive(Clone, Copy)]
struct SequencerMessage<'a> {
    header: &'a str,
    command: &'a str,
    arguments: &'a [String],
    block: Option<&'a [u8]>,
}

/// The waveforms or the weights of a sequencer as a cluster lists them: the count, then per
/// entry its name, its index and its samples.
fn get_waveform_list(waveforms: &BTreeMap<String, StoredWaveform>) -> Vec<u8> {
    let mut blocks = get_block(&(waveforms.len() as u32).to_le_bytes());
    for (name, stored) in waveforms {
        blocks.extend(get_block(name.as_bytes()));
        blocks.extend(get_block(&stored.index.to_le_bytes()));
        let mut bytes = Vec::with_capacity(stored.samples.len() * SAMPLE_LENGTH);
        for sample in &stored.samples {
            bytes.extend((*sample as f32).to_le_bytes());
        }
        blocks.extend(get_block(&bytes));
    }
    blocks
}

/// Adds the two paths of a trace of the scope: of each its samples, whether one was out of
/// range, and how many traces were summed.
fn add_scope_blocks(blocks: &mut Vec<u8>, scope: &ScopeTrace) {
    for path in 0..scope.samples.len() {
        let mut bytes = Vec::with_capacity(scope.samples[path].len() * SAMPLE_LENGTH);
        for sample in &scope.samples[path] {
            bytes.extend(sample.to_le_bytes());
        }
        blocks.extend(get_block(&bytes));
        blocks.extend(get_block(&[u8::from(scope.is_out_of_range[path])]));
        blocks.extend(get_block(&scope.trace_counts[path].to_le_bytes()));
    }
}

/// The state a sequencer reports after a run: its flags, and what went wrong.
fn get_status(result: &SequencerResult) -> String {
    let join_flags = |flags: &[&str]| {
        flags
            .iter()
            .map(|flag| format!("{flag},"))
            .collect::<String>()
    };
    let status = if result.error_flags.is_empty() {
        "OKAY"
    } else {
        "ERROR"
    };
    format!(
        "{status};STOPPED;{};;{};{}",
        join_flags(&result.info_flags),
        join_flags(&result.error_flags),
        result.log.replace(';', ",")
    )
}

/// Acts on a command about the waveforms or the weights of a sequencer; `kind` is which.
fn handle_waveform_list(
    waveforms: &mut BTreeMap<String, StoredWaveform>,
    kind: &str,
    action: &str,
    arguments: &[String],
    block: Option<&[u8]>,
    errors: &mut Vec<String>,
) -> Reply {
    let list = kind.to_ascii_lowercase();
    let name = arguments.first().cloned().unwrap_or_default();
    match action {
        "NEW" if waveforms.contains_key(&name) => {
            errors.push(format!("{kind} {name} already in {list} list."));
        }
        "NEW" => {
            let index = get_free_index(waveforms.values().map(|stored| stored.index));
            let samples = Vec::new();
            waveforms.insert(name, StoredWaveform { index, samples });
        }
        "DELete" if name.eq_ignore_ascii_case(ALL_NAMES) => waveforms.clear(),
        "DELete" | "DATA" | "INDex" if !waveforms.contains_key(&name) => {
            errors.push(format!("{kind} {name} does not exist in {list} list."));
        }
        "DELete" => {
            waveforms.remove(&name);
        }
        "DATA" => {
            let samples = get_uploaded_samples(block.unwrap_or_default());
            if let Err(problem) = set_samples(waveforms, &name, samples, &list) {
                errors.push(format!("{kind} {name} {problem}"));
            }
        }
        "INDex" => {
            let index = get_number(arguments, 1);
            if let Err(other) = set_waveform_index(waveforms, &name, index) {
                errors.push(format!("{kind} index {name} already in use by {other}."));
            }
        }
        _ => errors.push(format!("Unknown {list} command {action}.")),
    }
    Reply::None
}

/// The samples of the bytes a client uploads: 32-bit floats, little end first.
fn get_uploaded_samples(block: &[u8]) -> Vec<f64> {
    // An incomplete last sample is left out.
    let (samples, _) = block.as_chunks::<SAMPLE_LENGTH>();
    samples
        .iter()
        .map(|sample| f64::from(f32::from_le_bytes(*sample)))
        .collect()
}

/// Gives a waveform or a weight of the list of kind `list` its samples, unless one is out of
/// range or they do not fit beside the others: the error says which, after its name.
fn set_samples(
    waveforms: &mut BTreeMap<String, StoredWaveform>,
    name: &str,
    samples: Vec<f64>,
    list: &str,
) -> Result<(), String> {
    let others = waveforms.iter().filter(|(other, _)| *other != name);
    let held: usize = others.map(|(_, stored)| stored.samples.len()).sum();
    if samples.iter().any(|sample| !(-1.0..=1.0).contains(sample)) {
        return Err("has a sample outside -1 to 1.".to_owned());
    }
    if held + samples.len() > MAX_SAMPLE_COUNT {
        return Err(format!(
            "does not fit: the {list}s of a sequencer hold {MAX_SAMPLE_COUNT} samples."
        ));
    }
    if let Some(stored) = waveforms.get_mut(name) {
        stored.samples = samples;
    }
    Ok(())
}

/// Gives a waveform or a weight an index, unless another has it: the error is that one's name.
fn set_waveform_index(
    waveforms: &mut BTreeMap<String, StoredWaveform>,
    name: &str,
    index: u32,
) -> Result<(), String> {
    let taken_by = waveforms
        .iter()
        .find(|(other, stored)| stored.index == index && *other != name);
    if let Some((other, _)) = taken_by {
        return Err(other.clone());
    }
    if let Some(stored) = waveforms.get_mut(name) {
        stored.index = index;
    }
    Ok(())
}

/// Refuses a command that the emulator does not know.
fn get_unknown_reply(header: &str, errors: &mut Vec<String>) -> Reply {
    errors.push(format!("The emulator does not know the command {header}."));
    get_default_reply(header)
}

/// A query is always answered, or the client would wait for an answer that never comes.
pub(crate) fn get_default_reply(header: &str) -> Reply {
    if header.ends_with('?') {
        Reply::Line("0".to_owned())
    } else {
        Reply::None
    }
}

/// The number that stood first where the header has a `#`, or 0.
fn get_index(numbers: &[u32]) -> usize {
    numbers.first().copied().unwrap_or_default() as usize
}

/// The argument at a position as a number; 0 if there is none or it is no number.
fn get_number(arguments: &[String], position: usize) -> u32 {
    let Some(argument) = arguments.get(position) else {
        return 0;
    };
    argument.parse().unwrap_or_default()
}

/// The lowest index that is not used.
fn get_free_index(used: impl Iterator<Item = u32>) -> u32 {
    let used: Vec<u32> = used.collect();
    // The range has no end, so an index is always found.
    (0..)
        .find(|index| !used.contains(index))
        .unwrap_or_default()
}

/// The samples of each waveform or weight, by its index.
fn get_samples(waveforms: &BTreeMap<String, StoredWaveform>) -> BTreeMap<u32, Vec<f64>> {
    waveforms
        .values()
        .map(|stored| (stored.index, stored.samples.clone()))
        .collect()
}

/// The bins as a cluster sends them: a record of 32 bytes each, little end first.
fn get_bin_records(bins: &[RawBin]) -> Vec<u8> {
    let mut records = Vec::new();
    for bin in bins {
        records.extend(u64::from(bin.is_valid).to_le_bytes());
        records.extend(bin.path0.to_le_bytes());
        records.extend(bin.path1.to_le_bytes());
        records.extend(bin.threshold.to_le_bytes());
        records.extend(bin.avg_cnt.to_le_bytes());
    }
    records
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_offset_of_a_baseband_output_is_a_fraction_of_its_full_scale() {
        for (module_type, expected) in [
            (ModuleType::Qcm, 0.1),
            (ModuleType::Qrm, 0.5),
            (ModuleType::QcmRf, 0.0),
        ] {
            let mut module = Module::new(module_type);
            let arguments = ["0.25".to_owned()];

            module.handle("AFE:OFFSet:DAC#", &[1], &arguments, None, &mut Vec::new());

            assert_eq!(module.get_output_offsets(), [0.0, expected, 0.0, 0.0]);
        }
    }

    #[test]
    fn a_qtm_has_two_quads_and_an_input_that_reads_low() {
        let mut qtm = Module::new(ModuleType::Qtm);
        let mut errors = Vec::new();
        let mut ask = |header: &str, index: u32, errors: &mut Vec<String>| match qtm.handle(
            header,
            &[index],
            &[],
            None,
            errors,
        ) {
            Reply::Blocks(blocks) => String::from_utf8_lossy(&blocks).into_owned(),
            Reply::Line(line) => line,
            Reply::None => String::new(),
        };

        assert!(ask("QUAD#:CONFig?", 1, &mut errors).contains("timetag_oversampling"));
        assert!(ask("IO:CHANnel#:STATus?", 7, &mut errors).ends_with(r#"{"io_monitor":0}"#));
        ask("QUAD#:CONFig?", 2, &mut errors);

        assert_eq!(errors, ["Quad index 2 is out of range."]);
    }

    #[test]
    fn a_refused_program_leaves_the_one_before_it_and_a_log() {
        let mut module = Module::new(ModuleType::Qcm);
        let mut errors = Vec::new();

        module.assemble(0, b"wait 4\nstop\n", &mut errors);
        module.assemble(0, b"nop\nfly 3\nstop", &mut errors);

        assert_eq!(errors, ["Assembly failed."]);
        assert!(!module.has_assembled);
        assert!(
            module
                .assembler_log
                .contains("program.q1asm:2:0: Syntax error: instruction 'fly' not found")
        );
        assert_eq!(module.sequencers[0].program.instructions.len(), 2);
    }

    fn start(module: &mut Module) -> String {
        let sequencer = &mut module.sequencers[0];
        let message = SequencerMessage {
            header: "SLOT4:SEQuencer0:START",
            command: "START",
            arguments: &[],
            block: None,
        };
        sequencer.handle(&message, true, None, &mut Vec::new());
        sequencer.status.clone()
    }

    #[test]
    fn a_program_that_is_not_played_says_why_in_its_log() {
        let mut module = Module::new(ModuleType::Qrm);
        module.assemble(0, b"set_digital 1,1,4\nstop\n", &mut Vec::new());

        assert_eq!(
            start(&mut module),
            "OKAY;STOPPED;;;;not played: the emulator does not play a program with set_digital"
        );
        let mut qtm = Module::new(ModuleType::Qtm);
        qtm.assemble(0, b"wait 4\nstop\n", &mut Vec::new());
        assert!(
            start(&mut qtm)
                .ends_with(";;;not played: the emulator does not play a program of a QTM")
        );
    }

    #[test]
    fn a_waveform_out_of_range_or_beyond_the_memory_is_refused() {
        let mut waveforms = BTreeMap::new();
        let mut errors = Vec::new();
        let mut upload = |name: &str, samples: Vec<f32>, errors: &mut Vec<String>| {
            let name = [name.to_owned()];
            handle_waveform_list(&mut waveforms, "Waveform", "NEW", &name, None, errors);
            let block: Vec<u8> = samples
                .iter()
                .flat_map(|sample| sample.to_le_bytes())
                .collect();
            handle_waveform_list(
                &mut waveforms,
                "Waveform",
                "DATA",
                &name,
                Some(&block),
                errors,
            );
        };

        upload("full", vec![1.0; 10_000], &mut errors);
        upload("loud", vec![1.5], &mut errors);
        upload("unknown", vec![f32::NAN], &mut errors);
        upload("long", vec![0.5; 6_385], &mut errors);
        upload("fits", vec![-1.0; 6_384], &mut errors);

        assert_eq!(
            errors,
            [
                "Waveform loud has a sample outside -1 to 1.",
                "Waveform unknown has a sample outside -1 to 1.",
                "Waveform long does not fit: the waveforms of a sequencer hold 16384 samples.",
            ]
        );
        assert_eq!(waveforms["fits"].samples.len(), 6_384);
        assert!(waveforms["long"].samples.is_empty());
    }

    #[test]
    fn a_module_that_reads_out_holds_a_shorter_program() {
        let program = "nop\n".repeat(MAX_READOUT_INSTRUCTION_COUNT + 1);
        let mut errors = Vec::new();

        Module::new(ModuleType::Qcm).assemble(0, program.as_bytes(), &mut errors);
        assert!(errors.is_empty());
        let mut module = Module::new(ModuleType::QrmRf);
        module.assemble(0, program.as_bytes(), &mut errors);

        assert_eq!(
            module.assembler_log,
            "assembler failed with 1 errors:\nProgram too long (12289). Maximum 12288 instructions\n"
        );
    }

    #[test]
    fn the_lowest_unused_index_is_free() {
        assert_eq!(get_free_index([0, 1, 3].into_iter()), 2);
        assert_eq!(get_free_index(std::iter::empty()), 0);
    }

    #[test]
    fn a_bin_record_is_32_bytes() {
        let bin = RawBin {
            is_valid: true,
            path0: -1,
            path1: 2,
            threshold: 3,
            avg_cnt: 4,
        };

        let record = get_bin_records(&[bin]);

        assert_eq!(record.len(), 32);
        assert_eq!(record[0], 1);
        assert_eq!(&record[8..16], &[0xff; 8]);
        assert_eq!(record[28], 4);
    }
}
