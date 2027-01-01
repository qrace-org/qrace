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

//! A connection to a Qblox cluster: upload sequences, run them, fetch what they acquired.

use std::collections::BTreeMap;
use std::thread;
use std::time::{Duration, Instant};

use crate::error::{Error, ErrorKind, Result};

use super::acquisition::{
    Acquisition, AcquisitionData, Scope, ScopePath, decode_bins, decode_scope_path, decode_u32,
};
use super::identity::{
    Identity, Module, check_is_supported, has_acquisitions, has_waveforms, is_timetag,
    parse_identity, parse_modules,
};
use super::run_control::RunControl;
use super::scpi::ScpiConnection;
use super::sequence::{
    AcquisitionSpec, Sequence, Waveform, check_name, get_clean_program, get_sample_bytes,
};
use super::status::{SequencerStatus, is_running, parse_sequencer_status};

const STATUS_POLL_INTERVAL: Duration = Duration::from_millis(20);
const ALL_NAMES: &str = "all";
/// Waveform samples are sent as floating-point numbers, not as integers.
const FLOAT_SAMPLES: u8 = 0;

/// An open connection to a cluster. One thread uses it at a time.
pub struct Cluster {
    pub(super) connection: ScpiConnection,
    identity: Identity,
    modules: BTreeMap<u32, Module>,
    /// The frequencies this connection set last, in hertz: a mixer is calibrated by itself
    /// when one is set to another.
    pub(crate) frequencies: BTreeMap<Oscillator, f64>,
    pub(crate) run_control: RunControl,
}

/// An oscillator whose frequency is set: a local oscillator of the module in a slot, or the
/// oscillator of one of its sequencers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Oscillator {
    Local { slot: u32, index: u32 },
    Sequencer { slot: u32, index: u32 },
}

impl Cluster {
    /// Connects to the cluster at `address`, a host or a `host:port` (the port defaults to 5025).
    ///
    /// `timeout` bounds the connection attempt and every later exchange with the cluster.
    /// Fails with `Unsupported` if the instrument is not a Qblox cluster qrace-control can drive.
    pub fn connect(address: &str, timeout: Duration) -> Result<Self> {
        let mut connection = ScpiConnection::open(address, timeout)?;
        let identity = parse_identity(&connection.query_line("*IDN?")?)?;
        check_is_supported(&identity)?;
        let modules = parse_modules(&connection.query_block("*DESCribe?")?)?;

        Ok(Self {
            connection,
            identity,
            modules,
            frequencies: BTreeMap::new(),
            run_control: RunControl::default(),
        })
    }

    /// What stops the run of this cluster from another thread, while one waits for it.
    pub fn get_run_control(&self) -> RunControl {
        self.run_control.clone()
    }

    pub fn get_identity(&self) -> &Identity {
        &self.identity
    }

    /// The modules that were in the cluster when it was connected to, by slot.
    pub fn get_modules(&self) -> &BTreeMap<u32, Module> {
        &self.modules
    }

    /// Empties the cluster's error queue, failing with `Instrument` if it held anything.
    pub fn check_error_queue(&mut self) -> Result<()> {
        let mut messages = Vec::new();
        while self.get_error_count()? > 0 {
            messages.push(self.get_next_error()?);
        }
        if messages.is_empty() {
            Ok(())
        } else {
            Err(Error::new(ErrorKind::Instrument, messages.join("\n")))
        }
    }

    /// Replaces the sequence of a sequencer: its program, waveforms, weights and acquisitions.
    pub fn upload_sequence(
        &mut self,
        slot: u32,
        sequencer: u32,
        sequence: &Sequence,
    ) -> Result<()> {
        sequence.check()?;
        let module = self.get_module(slot)?.clone();
        check_fits_module(&module, sequence)?;
        let prefix = get_sequencer_prefix(slot, sequencer);

        self.upload_program(slot, &prefix, &sequence.program)?;
        if has_waveforms(&module) {
            self.replace_waveforms(&format!("{prefix}:AWG:WLISt:WAVeform"), &sequence.waveforms)?;
        }
        if has_acquisitions(&module) {
            self.replace_waveforms(&format!("{prefix}:ACQ:WLISt:WEIght"), &sequence.weights)?;
        }
        if has_acquisitions(&module) || is_timetag(&module) {
            self.replace_acquisitions(&prefix, &sequence.acquisitions)?;
        }
        Ok(())
    }

    /// Readies a sequencer to start. What it acquired before is kept until `delete_acquisition_data`.
    pub fn arm_sequencer(&mut self, slot: u32, sequencer: u32) -> Result<()> {
        self.run_control.reset();
        self.send_arm(slot, sequencer)
    }

    /// Readies one of the sequencers of a run, without forgetting that the run was stopped meanwhile.
    pub(crate) fn send_arm(&mut self, slot: u32, sequencer: u32) -> Result<()> {
        self.run_sequencer_command(slot, sequencer, "ARM")
    }

    /// Starts an armed sequencer.
    pub fn start_sequencer(&mut self, slot: u32, sequencer: u32) -> Result<()> {
        self.run_sequencer_command(slot, sequencer, "START")
    }

    pub fn stop_sequencer(&mut self, slot: u32, sequencer: u32) -> Result<()> {
        self.run_sequencer_command(slot, sequencer, "STOP")
    }

    /// Starts every armed sequencer of every module together.
    pub fn start_all_sequencers(&mut self) -> Result<()> {
        // God said, "Let there be light," and there was light. (Genesis 1:3)
        self.run("SLOT:SEQuencer:START")
    }

    /// Stops every sequencer of every module, armed ones included.
    pub fn stop_all_sequencers(&mut self) -> Result<()> {
        self.run("SLOT:SEQuencer:STOP")
    }

    /// Clears what a sequencer acquired, keeping its acquisitions.
    pub fn delete_acquisition_data(&mut self, slot: u32, sequencer: u32) -> Result<()> {
        self.check_keeps_bins(slot)?;
        let prefix = get_sequencer_prefix(slot, sequencer);
        self.run(&format!(
            "{prefix}:ACQ:ALISt:ACQuisition:DATA:DELete \"all\""
        ))
    }

    /// Moves the trace the module's scope recorded into an acquisition of a sequencer, where
    /// [`Cluster::get_acquisitions`] finds it.
    pub fn store_scope_acquisition(&mut self, slot: u32, sequencer: u32, name: &str) -> Result<()> {
        self.check_acquires(slot)?;
        check_name(name)?;
        let prefix = get_sequencer_prefix(slot, sequencer);
        self.run(&format!("{prefix}:ACQ:ALISt:ACQuisition:DATA \"{name}\""))
    }

    pub fn get_sequencer_status(&mut self, slot: u32, sequencer: u32) -> Result<SequencerStatus> {
        self.get_module(slot)?;
        let prefix = get_sequencer_prefix(slot, sequencer);
        let text = self.connection.query_line(&format!("{prefix}:STATE?"))?;
        self.check_error_queue()?;
        parse_sequencer_status(&text)
    }

    /// Waits until a sequencer is no longer running, and returns its status then.
    ///
    /// Fails with `Timeout` if it is still running after `timeout`, and with `Stopped` if the run
    /// was [stopped](RunControl::stop).
    pub fn wait_for_sequencer(
        &mut self,
        slot: u32,
        sequencer: u32,
        timeout: Duration,
    ) -> Result<SequencerStatus> {
        let deadline = Instant::now() + timeout;
        loop {
            if self.run_control.is_stopping() {
                // "Come to me, all you who labor and are heavily burdened, and I will give you
                // rest." (Matthew 11:28)
                self.stop_all_sequencers()?;
                return Err(Error::new(
                    ErrorKind::Stopped,
                    "the run was stopped before it was done",
                ));
            }
            let status = self.get_sequencer_status(slot, sequencer)?;
            if !is_running(status.state) {
                return Ok(status);
            }
            if Instant::now() >= deadline {
                return Err(Error::new(
                    ErrorKind::Timeout,
                    format!(
                        "sequencer {sequencer} of the module in slot {slot} was still running after {timeout:?}"
                    ),
                ));
            }
            thread::sleep(STATUS_POLL_INTERVAL);
        }
    }

    /// Fetches everything a sequencer acquired, by acquisition name.
    pub fn get_acquisitions(
        &mut self,
        slot: u32,
        sequencer: u32,
    ) -> Result<BTreeMap<String, Acquisition>> {
        self.check_keeps_bins(slot)?;
        let is_integration = !is_timetag(self.get_module(slot)?);
        let prefix = get_sequencer_prefix(slot, sequencer);
        self.connection
            .write_command(&format!("{prefix}:ACQ:ALISt?"))?;
        let count = decode_u32(&self.connection.read_block()?)?;

        let mut acquisitions = BTreeMap::new();
        for _ in 0..count {
            let (name, acquisition) = self.read_acquisition(is_integration)?;
            acquisitions.insert(name, acquisition);
        }
        self.connection.read_response_end()?;
        self.check_error_queue()?;
        Ok(acquisitions)
    }

    fn get_error_count(&mut self) -> Result<u32> {
        let count = self.connection.query_line("SYSTem:ERRor:COUNt?")?;
        count.parse().map_err(|_| {
            Error::new(
                ErrorKind::Protocol,
                format!("'{count}' is not a number of errors"),
            )
        })
    }

    fn get_next_error(&mut self) -> Result<String> {
        let error = self.connection.query_line("SYSTem:ERRor:NEXT?")?;
        // The answer is `code,message`; the code says nothing the message does not.
        let message = match error.split_once(',') {
            Some((_, message)) => message,
            None => &error,
        };
        Ok(message.trim().trim_matches('"').to_owned())
    }

    pub(super) fn get_module(&self, slot: u32) -> Result<&Module> {
        self.modules.get(&slot).ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "the cluster has no module in slot {slot}; it has modules in slots {:?}",
                    self.modules.keys().collect::<Vec<_>>()
                ),
            )
        })
    }

    fn upload_program(&mut self, slot: u32, prefix: &str, program: &str) -> Result<()> {
        let program = get_clean_program(program)?;
        self.connection
            .write_block(&format!("{prefix}:PROGram"), program.as_bytes())?;
        self.check_is_assembled(slot)
    }

    /// Checks that the module in a slot could assemble the program it was last sent.
    fn check_is_assembled(&mut self, slot: u32) -> Result<()> {
        let is_assembled = self
            .connection
            .query_line(&format!("SLOT{slot}:STATus:ASSEMbler:SUCCess?"))?;
        if is_assembled.trim() == "1" {
            return self.check_error_queue();
        }
        let log = self
            .connection
            .query_block(&format!("SLOT{slot}:STATus:ASSEMbler:LOG?"))?;
        // The failure is also queued as an error; the log says more, so the queue is only emptied.
        let _ = self.check_error_queue();
        Err(Error::new(
            ErrorKind::Instrument,
            format!(
                "the cluster could not assemble the program:\n{}",
                String::from_utf8_lossy(&log).trim()
            ),
        ))
    }

    /// Waveforms and weights are lists of the same kind, each under its own command.
    fn replace_waveforms(
        &mut self,
        command: &str,
        waveforms: &BTreeMap<String, Waveform>,
    ) -> Result<()> {
        self.run(&format!("{command}:DELete \"{ALL_NAMES}\""))?;
        for (name, waveform) in waveforms {
            self.add_waveform(command, name, waveform)?;
        }
        Ok(())
    }

    /// Adds a waveform to a list: its name and length, then its samples.
    fn add_waveform(&mut self, command: &str, name: &str, waveform: &Waveform) -> Result<()> {
        check_name(name)?;
        self.run(&format!(
            "{command}:NEW \"{name}\",{},{FLOAT_SAMPLES}",
            waveform.data.len()
        ))?;
        self.connection.write_block(
            &format!("{command}:DATA \"{name}\","),
            &get_sample_bytes(&waveform.data),
        )?;
        self.check_error_queue()?;
        if let Some(index) = waveform.index {
            self.run(&format!("{command}:INDex \"{name}\",{index}"))?;
        }
        Ok(())
    }

    fn replace_acquisitions(
        &mut self,
        prefix: &str,
        acquisitions: &BTreeMap<String, AcquisitionSpec>,
    ) -> Result<()> {
        let command = format!("{prefix}:ACQ:ALISt:ACQuisition");
        self.run(&format!("{command}:DELete \"{ALL_NAMES}\""))?;
        for (name, acquisition) in acquisitions {
            check_name(name)?;
            self.run(&format!(
                "{command}:NEW \"{name}\",{}",
                acquisition.num_bins
            ))?;
            if let Some(index) = acquisition.index {
                self.run(&format!("{command}:INDex \"{name}\",{index}"))?;
            }
        }
        Ok(())
    }

    /// Checks that the sequencers of a module hold acquisitions.
    fn check_keeps_bins(&self, slot: u32) -> Result<()> {
        let module = self.get_module(slot)?;
        if has_acquisitions(module) || is_timetag(module) {
            Ok(())
        } else {
            Err(get_no_acquisitions_error(module))
        }
    }

    fn run_sequencer_command(&mut self, slot: u32, sequencer: u32, command: &str) -> Result<()> {
        self.get_module(slot)?;
        self.run(&format!(
            "{}:{command}",
            get_sequencer_prefix(slot, sequencer)
        ))
    }

    pub(super) fn run(&mut self, command: &str) -> Result<()> {
        self.connection.write_command(command)?;
        self.check_error_queue()
    }

    /// Reads one entry of the acquisition list: name, index, both scope paths, then the bins.
    fn read_acquisition(&mut self, is_integration: bool) -> Result<(String, Acquisition)> {
        let name = String::from_utf8_lossy(&self.connection.read_block()?).into_owned();
        let index = decode_u32(&self.connection.read_block()?)?;
        let path0 = self.read_scope_path()?;
        let path1 = self.read_scope_path()?;
        let bins = decode_bins(&self.connection.read_block()?, is_integration)?;

        Ok((
            name,
            Acquisition {
                index,
                acquisition: AcquisitionData {
                    scope: Scope { path0, path1 },
                    bins,
                },
            },
        ))
    }

    fn read_scope_path(&mut self) -> Result<ScopePath> {
        let samples = self.connection.read_block()?;
        let out_of_range = self.connection.read_block()?;
        let avg_cnt = self.connection.read_block()?;
        decode_scope_path(&samples, &out_of_range, &avg_cnt)
    }
}

fn check_fits_module(module: &Module, sequence: &Sequence) -> Result<()> {
    if is_timetag(module) {
        if sequence.waveforms.is_empty() && sequence.weights.is_empty() {
            return Ok(());
        }
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "the module in slot {} is a '{}', which has no waveforms or weights",
                module.slot, module.model
            ),
        ));
    }
    if !has_waveforms(module) {
        return Err(Error::new(
            ErrorKind::Unsupported,
            format!(
                "the module in slot {} is a '{}'; only QCM, QRM and QTM modules are supported",
                module.slot, module.model
            ),
        ));
    }
    let is_acquiring = !sequence.weights.is_empty() || !sequence.acquisitions.is_empty();
    if is_acquiring && !has_acquisitions(module) {
        return Err(get_no_acquisitions_error(module));
    }
    Ok(())
}

pub(super) fn get_no_acquisitions_error(module: &Module) -> Error {
    Error::new(
        ErrorKind::InvalidInput,
        format!(
            "the module in slot {} is a '{}', which does not acquire",
            module.slot, module.model
        ),
    )
}

pub(super) fn get_sequencer_prefix(slot: u32, sequencer: u32) -> String {
    format!("SLOT{slot}:SEQuencer{sequencer}")
}
