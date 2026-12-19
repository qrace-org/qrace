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

//! One module of an emulated cluster: its sequencers and what they hold.

use std::collections::BTreeMap;

use super::message::{Reply, get_block};
use serde_json::Value;

use super::settings::{IoChannel, ModuleSettings, SequencerSettings};

const SEQUENCER_COUNT: usize = 6;
/// A QTM has a sequencer for each of its channels.
const TIMETAG_CHANNEL_COUNT: usize = 8;
const IDLE_STATUS: &str = "OKAY;IDLE;;;;";
const ARMED_STATUS: &str = "OKAY;ARMED;;;;";
const STOPPED_STATUS: &str = "OKAY;STOPPED;;;;";
const STOPPED_AFTER_ACQUIRING_STATUS: &str = "OKAY;STOPPED;ACQ_BINNING_DONE,;;;";
const ALL_NAMES: &str = "all";
const LABEL_END: char = ':';
const COMMENT_START: char = '#';
/// The mnemonics the Q1ASM assembler shipped with qblox-instruments 1.4.2 knows.
const INSTRUCTIONS: &[&str] = &[
    "acquire",
    "acquire_digital",
    "acquire_timetags",
    "acquire_ttl",
    "acquire_weighed",
    "acquire_weighted",
    "add",
    "and",
    "asl",
    "asr",
    "fb_acq_iq_id",
    "fb_acq_iq_shift",
    "fb_acq_tb_cfg",
    "fb_acq_tb_extra",
    "fb_acq_tb_id",
    "fb_acq_tb_mock",
    "fb_acq_tb_valid",
    "fb_cmd",
    "fb_com_cfg",
    "fb_com_data",
    "fb_com_extra",
    "fb_llp_tags_id",
    "fb_llp_ttls_id",
    "fb_pop_data",
    "fb_pull_data",
    "fb_tdc_tags_id",
    "fb_tdc_tdelta_id",
    "illegal",
    "jge",
    "jlt",
    "jmp",
    "latch_rst",
    "loop",
    "move",
    "nop",
    "not",
    "or",
    "play",
    "play_netzero",
    "play_pulse",
    "reset_netzero",
    "reset_ph",
    "set_awg_gain",
    "set_awg_offs",
    "set_cond",
    "set_digital",
    "set_freq",
    "set_latch_en",
    "set_mrk",
    "set_ph",
    "set_ph_delta",
    "set_scope_en",
    "set_time_ref",
    "stop",
    "stop_stat_imm",
    "stop_stat_reg",
    "sub",
    "sw_req",
    "upd_param",
    "upd_thres",
    "wait",
    "wait_sync",
    "wait_trigger",
    "xor",
];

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
}

#[derive(Clone)]
struct Sequencer {
    status: String,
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
}

#[derive(Clone)]
struct StoredAcquisition {
    index: u32,
    bins: Vec<RawBin>,
}

impl Module {
    pub(crate) fn new(module_type: ModuleType) -> Self {
        Self {
            module_type,
            calibrations: Vec::new(),
            has_assembled: false,
            assembler_log: String::new(),
            settings: ModuleSettings::new(),
            sequencers: vec![Sequencer::new(module_type); get_sequencer_count(module_type)],
            io_channels: match module_type {
                ModuleType::Qtm => vec![IoChannel::new(); TIMETAG_CHANNEL_COUNT],
                _ => Vec::new(),
            },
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
        if let Some(command) = header.strip_prefix("IO:CHANnel#:") {
            let index = numbers.first().copied().unwrap_or_default() as usize;
            let Some(channel) = self.io_channels.get_mut(index) else {
                errors.push(match self.module_type {
                    ModuleType::Qtm => format!("IO channel index {index} is out of range."),
                    _ => "This module has no IO channels.".to_owned(),
                });
                return get_default_reply(header);
            };
            return channel
                .handle(command, block, errors)
                .unwrap_or_else(|| get_unknown_reply(header, errors));
        }
        let Some(command) = header.strip_prefix("SEQuencer#:") else {
            return self
                .settings
                .handle(header, numbers, arguments, block, errors)
                .unwrap_or_else(|| get_unknown_reply(header, errors));
        };
        let index = numbers.first().copied().unwrap_or_default() as usize;
        if index >= self.sequencers.len() {
            errors.push(format!("Sequencer index {index} is out of range."));
            return get_default_reply(header);
        }
        if command == "PROGram" {
            self.assemble(block.unwrap_or_default(), errors);
            return Reply::None;
        }
        let acquires = is_acquiring(self.module_type);
        if command.starts_with("ACQ:CHANnelmap") && !acquires {
            errors.push("This module does not acquire.".to_owned());
            return get_default_reply(header);
        }
        if let Some(reply) = self.sequencers[index]
            .settings
            .handle(command, block, errors)
        {
            return reply;
        }
        self.sequencers[index].handle(header, command, arguments, acquires, errors)
    }

    /// Notes a calibration of a mixer. The emulator has no mixer: its offsets and corrections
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
        let Some(index) = arguments
            .first()
            .and_then(|index| index.parse::<u32>().ok())
        else {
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

    /// Arms, starts or stops every sequencer. Only armed sequencers start.
    pub(crate) fn handle_for_all_sequencers(&mut self, command: &str) {
        let acquires = is_acquiring(self.module_type);
        for sequencer in &mut self.sequencers {
            if command == "START" && sequencer.status != ARMED_STATUS {
                continue;
            }
            sequencer.handle(command, command, &[], acquires, &mut Vec::new());
        }
    }

    pub(crate) fn set_next_scope_data(&mut self, channel: usize, data: Value) {
        if let Some(channel) = self.io_channels.get_mut(channel) {
            channel.scope_data = data;
        }
    }

    pub(crate) fn set_next_bins(&mut self, sequencer: usize, name: &str, bins: Vec<RawBin>) {
        if let Some(sequencer) = self.sequencers.get_mut(sequencer) {
            sequencer.next_bins.insert(name.to_owned(), bins);
        }
    }

    fn assemble(&mut self, program: &[u8], errors: &mut Vec<String>) {
        match check_program(&String::from_utf8_lossy(program)) {
            Ok(()) => {
                self.has_assembled = true;
                self.assembler_log = String::new();
            }
            Err(log) => {
                self.has_assembled = false;
                self.assembler_log = log;
                errors.push("Assembly failed.".to_owned());
            }
        }
    }
}

impl Sequencer {
    fn new(module_type: ModuleType) -> Self {
        Self {
            status: IDLE_STATUS.to_owned(),
            settings: SequencerSettings::new(module_type),
            waveforms: BTreeMap::new(),
            weights: BTreeMap::new(),
            acquisitions: BTreeMap::new(),
            next_bins: BTreeMap::new(),
            is_analog: module_type != ModuleType::Qtm,
        }
    }

    fn handle(
        &mut self,
        header: &str,
        command: &str,
        arguments: &[String],
        acquires: bool,
        errors: &mut Vec<String>,
    ) -> Reply {
        let is_list = command.starts_with("AWG:WLISt:") || command.starts_with("ACQ:WLISt:");
        if is_list && !self.is_analog {
            errors.push("This module has no waveforms or weights.".to_owned());
            return get_default_reply(header);
        }
        if let Some(action) = command.strip_prefix("AWG:WLISt:WAVeform:") {
            return handle_waveform_list(
                &mut self.waveforms,
                "Waveform",
                action,
                arguments,
                errors,
            );
        }
        if command.starts_with("ACQ:") && !acquires {
            errors.push("This module does not acquire.".to_owned());
            return get_default_reply(header);
        }
        if let Some(action) = command.strip_prefix("ACQ:WLISt:WEIght:") {
            return handle_waveform_list(&mut self.weights, "Weight", action, arguments, errors);
        }
        if let Some(action) = command.strip_prefix("ACQ:ALISt:ACQuisition:") {
            self.handle_acquisition_list(action, arguments, errors);
            return Reply::None;
        }
        match command {
            "ACQ:ALISt?" => Reply::Blocks(self.get_acquisition_list()),
            "STATE?" => Reply::Line(self.status.clone()),
            "ARM" => self.set_status(ARMED_STATUS),
            "START" if acquires => {
                self.acquire();
                self.set_status(STOPPED_AFTER_ACQUIRING_STATUS)
            }
            "START" | "STOP" => self.set_status(STOPPED_STATUS),
            _ => get_unknown_reply(header, errors),
        }
    }

    fn handle_acquisition_list(
        &mut self,
        action: &str,
        arguments: &[String],
        errors: &mut Vec<String>,
    ) {
        let name = arguments.first().cloned().unwrap_or_default();
        match action {
            "NEW" if self.acquisitions.contains_key(&name) => {
                errors.push(format!("Acquisition {name} already in acquisition list."));
            }
            "NEW" => {
                let bin_count = get_number(arguments, 1) as usize;
                let index = get_free_index(self.acquisitions.values().map(|stored| stored.index));
                let bins = vec![RawBin::default(); bin_count];
                self.acquisitions
                    .insert(name, StoredAcquisition { index, bins });
            }
            "DELete" if name.eq_ignore_ascii_case(ALL_NAMES) => self.acquisitions.clear(),
            "DATA:DELete" if name.eq_ignore_ascii_case(ALL_NAMES) => {
                for stored in self.acquisitions.values_mut() {
                    stored.bins.fill(RawBin::default());
                }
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
            "DATA:DELete" => {
                if let Some(stored) = self.acquisitions.get_mut(&name) {
                    stored.bins.fill(RawBin::default());
                }
            }
            // No scope trace is recorded, so there is none to move into the acquisition.
            "DATA" => {}
            "INDex" => {
                let index = get_number(arguments, 1);
                let user = self
                    .acquisitions
                    .iter()
                    .find(|(other, stored)| stored.index == index && **other != name);
                if let Some((other, _)) = user {
                    errors.push(format!(
                        "Acquisition index {name} already in use by {other}."
                    ));
                } else if let Some(stored) = self.acquisitions.get_mut(&name) {
                    stored.index = index;
                }
            }
            _ => errors.push(format!("Unknown acquisition command {action}.")),
        }
    }

    /// The count, then per acquisition: name, index, two empty scope paths, and the bins.
    fn get_acquisition_list(&self) -> Vec<u8> {
        let mut blocks = get_block(&(self.acquisitions.len() as u32).to_le_bytes());
        for (name, stored) in &self.acquisitions {
            blocks.extend(get_block(name.as_bytes()));
            blocks.extend(get_block(&stored.index.to_le_bytes()));
            for _ in 0..2 {
                blocks.extend(get_block(&[]));
                blocks.extend(get_block(&[0]));
                blocks.extend(get_block(&0_u32.to_le_bytes()));
            }
            blocks.extend(get_block(&get_bin_records(&stored.bins)));
        }
        blocks
    }

    /// No program is played: a start acquires whatever was set aside for it.
    fn acquire(&mut self) {
        for (name, stored) in &mut self.acquisitions {
            if let Some(bins) = self.next_bins.get(name) {
                stored.bins.clone_from(bins);
            }
        }
    }

    fn set_status(&mut self, status: &str) -> Reply {
        status.clone_into(&mut self.status);
        Reply::None
    }
}

fn is_acquiring(module_type: ModuleType) -> bool {
    matches!(
        module_type,
        ModuleType::Qrm | ModuleType::QrmRf | ModuleType::Qtm
    )
}

fn get_sequencer_count(module_type: ModuleType) -> usize {
    match module_type {
        ModuleType::Qtm => TIMETAG_CHANNEL_COUNT,
        _ => SEQUENCER_COUNT,
    }
}

fn handle_waveform_list(
    waveforms: &mut BTreeMap<String, StoredWaveform>,
    kind: &str,
    action: &str,
    arguments: &[String],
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
            waveforms.insert(name, StoredWaveform { index });
        }
        "DELete" if name.eq_ignore_ascii_case(ALL_NAMES) => waveforms.clear(),
        "DELete" | "DATA" | "INDex" if !waveforms.contains_key(&name) => {
            errors.push(format!("{kind} {name} does not exist in {list} list."));
        }
        "DELete" => {
            waveforms.remove(&name);
        }
        // The samples are accepted and dropped: nothing plays them.
        "DATA" => {}
        "INDex" => {
            let index = get_number(arguments, 1);
            let user = waveforms
                .iter()
                .find(|(other, stored)| stored.index == index && **other != name);
            if let Some((other, _)) = user {
                errors.push(format!("{kind} index {name} already in use by {other}."));
            } else if let Some(stored) = waveforms.get_mut(&name) {
                stored.index = index;
            }
        }
        _ => errors.push(format!("Unknown {list} command {action}.")),
    }
    Reply::None
}

fn get_unknown_reply(header: &str, errors: &mut Vec<String>) -> Reply {
    errors.push(format!("The emulator does not know the command {header}."));
    get_default_reply(header)
}

/// A query is always answered, or the client would wait for an answer that never comes.
fn get_default_reply(header: &str) -> Reply {
    if header.ends_with('?') {
        Reply::Line("0".to_owned())
    } else {
        Reply::None
    }
}

fn get_number(arguments: &[String], position: usize) -> u32 {
    arguments
        .get(position)
        .and_then(|argument| argument.parse().ok())
        .unwrap_or_default()
}

fn get_free_index(used: impl Iterator<Item = u32>) -> u32 {
    let used: Vec<u32> = used.collect();
    (0..)
        .find(|index| !used.contains(index))
        .unwrap_or_default()
}

fn get_bin_records(bins: &[RawBin]) -> Vec<u8> {
    bins.iter()
        .flat_map(|bin| {
            [
                u64::from(bin.is_valid).to_le_bytes().as_slice(),
                &bin.path0.to_le_bytes(),
                &bin.path1.to_le_bytes(),
                &bin.threshold.to_le_bytes(),
                &bin.avg_cnt.to_le_bytes(),
            ]
            .concat()
        })
        .collect()
}

/// A stand-in for the assembler: it only checks that every instruction is one Q1ASM has.
fn check_program(program: &str) -> Result<(), String> {
    for (number, line) in program.lines().enumerate() {
        let code = line.split(COMMENT_START).next().unwrap_or_default();
        let instruction = code.rsplit(LABEL_END).next().unwrap_or_default();
        let Some(mnemonic) = instruction.split_whitespace().next() else {
            continue;
        };
        if !INSTRUCTIONS.contains(&mnemonic) {
            return Err(format!(
                "line {}: unknown instruction '{mnemonic}'",
                number + 1
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_of_known_instructions_assembles() {
        let program =
            "      move 10, R0  # shots\nstart: play 0,1,4\n      loop R0, @start\n      stop\n";

        assert_eq!(check_program(program), Ok(()));
    }

    #[test]
    fn an_unknown_instruction_is_named_with_its_line() {
        let log = check_program("nop\nfly 3\nstop").unwrap_err();

        assert_eq!(log, "line 2: unknown instruction 'fly'");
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
