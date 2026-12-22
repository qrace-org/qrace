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

//! An emulated Qblox cluster, answering SCPI on a local TCP port.

use std::collections::BTreeMap;
use std::io::{self, BufReader, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};

use serde_json::{Map, Value, json};

use super::link::{Link, Silence};
use super::message::{Message, Reply, get_block, read_message};
use super::module::{MixerCalibration, Module, ModuleType, RawBin};
use super::run;
use super::settings::ClusterSettings;

/// What a cluster on firmware 1.0.0 answers to `*IDN?`.
pub const DEFAULT_IDN: &str = "Qblox,Cluster MM,00000_000_000,osVersion=0.0.0, fwVersion=0.0.0 \
    fwBuild=01/01/2026-00:00:00 fwHash=0x00000000 fwDirty=0 kmodVersion=0.0.0 swVersion=1.0.0 \
    swVersionFull=1.0.0 swBuild=01/01/2026-00:00:00 swHash=0x00000000 swDirty=0 swSCPIVersion=1.2 \
    cfgManVersion=1.0.0 cfgManSCPIVersion=1.2";
const RESPONSE_END: &[u8] = b"\r\n";
const NO_ERROR: &str = "0,\"No error\"";
const SLOT_PREFIX: &str = "SLOT#:";
const REFERENCE_SOURCE: &str = "STATus:QUEStionable:FREQuency:REFerence:SRC";
const REFERENCE_SOURCE_QUERY: &str = "STATus:QUEStionable:FREQuency:REFerence:SRC?";
/// The port of a module is this plus its slot, on the address of the cluster: where the driver
/// of `qblox-instruments` connects for what it tells that module.
pub const MODULE_PORT_OFFSET: u16 = 25_000;
/// How the headers of the commands for the cluster itself start. Any other command that
/// arrives on the port of a module is for that module.
const SYSTEM_STATE_QUERY: &str = "STATus:GENeral:STATE?";
/// Nothing is ever wrong with the emulated hardware.
const SYSTEM_STATE: &str = "OKAY;";
const MODULES_PRESENT_QUERY: &str = "BP:MODules?";
const MODULE_LIST_QUERY: &str = "*MODS?";
const CLUSTER_HEADER_STARTS: [&str; 3] = ["*", "SYSTem:", SLOT_PREFIX];

/// What the emulated cluster is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClusterConfig {
    /// The local port to listen on; 0 picks a free one.
    pub port: u16,
    /// The answer to `*IDN?`.
    pub idn: String,
    /// The module in each occupied slot.
    pub modules: BTreeMap<u32, ModuleType>,
}

/// A running emulated cluster. It stops when dropped.
pub struct ClusterEmulator {
    address: SocketAddr,
    state: Arc<Mutex<State>>,
    is_stopping: Arc<AtomicBool>,
    /// The thread that accepts clients on each port, with the address of the port.
    listeners: Vec<(SocketAddr, JoinHandle<()>)>,
}

struct State {
    idn: String,
    modules: BTreeMap<u32, Module>,
    errors: Vec<String>,
    /// The error queue of the port of each module; `errors` is that of the port of the
    /// cluster.
    module_errors: BTreeMap<u32, Vec<String>>,
    has_internal_reference: bool,
    settings: ClusterSettings,
    /// What joins the outputs to the inputs.
    link: Box<dyn Link>,
}

impl Default for ClusterConfig {
    fn default() -> Self {
        Self {
            port: 0,
            idn: DEFAULT_IDN.to_owned(),
            modules: BTreeMap::new(),
        }
    }
}

impl ClusterEmulator {
    /// Starts listening on the local machine.
    pub fn start(config: &ClusterConfig) -> io::Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, config.port))?;
        let address = listener.local_addr()?;
        let state = Arc::new(Mutex::new(State {
            idn: config.idn.clone(),
            modules: config
                .modules
                .iter()
                .map(|(slot, module_type)| (*slot, Module::new(*module_type)))
                .collect(),
            errors: Vec::new(),
            module_errors: BTreeMap::new(),
            has_internal_reference: true,
            settings: ClusterSettings::default(),
            link: Box::new(Silence),
        }));
        let mut emulator = Self {
            address,
            state,
            is_stopping: Arc::new(AtomicBool::new(false)),
            listeners: Vec::new(),
        };
        emulator.listen(listener, address, None);

        Ok(emulator)
    }

    /// Also listens on the port of each module, [`MODULE_PORT_OFFSET`] plus its slot, which
    /// the driver of `qblox-instruments` needs. These ports are fixed, so one emulator of the
    /// local machine at a time has them.
    ///
    /// # Errors
    ///
    /// A port of a module is taken, or a slot is too high for its module to have one.
    pub fn open_module_ports(&mut self) -> io::Result<()> {
        let slots: Vec<u32> = lock(&self.state).modules.keys().copied().collect();
        // Every port is bound before any is served, so that a failure leaves none open.
        let mut bound = Vec::new();
        for slot in slots {
            let port = u16::try_from(slot)
                .ok()
                .and_then(|slot| MODULE_PORT_OFFSET.checked_add(slot))
                .ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::InvalidInput,
                        format!("slot {slot} is too high for a port"),
                    )
                })?;
            let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).map_err(|error| {
                io::Error::new(
                    error.kind(),
                    format!("port {port} of the module in slot {slot}: {error}"),
                )
            })?;
            let address = listener.local_addr()?;
            bound.push((listener, address, slot));
        }
        for (listener, address, slot) in bound {
            self.listen(listener, address, Some(slot));
        }
        Ok(())
    }

    /// Serves the clients of one port: that of a module, or of the cluster.
    fn listen(&mut self, listener: TcpListener, address: SocketAddr, slot: Option<u32>) {
        let state = Arc::clone(&self.state);
        let is_stopping = Arc::clone(&self.is_stopping);
        let thread = thread::spawn(move || accept_clients(&listener, slot, &state, &is_stopping));
        self.listeners.push((address, thread));
    }

    /// The `host:port` to connect to.
    pub fn get_address(&self) -> String {
        self.address.to_string()
    }

    /// Sets what joins the outputs to the inputs from the next run on. Until it is set, every
    /// input hears silence.
    pub fn set_link(&self, link: Box<dyn Link>) {
        lock(&self.state).link = link;
    }

    /// Sets what an acquisition holds after its sequencer is next started, in place of what the
    /// run acquires.
    pub fn set_next_bins(&self, slot: u32, sequencer: usize, acquisition: &str, bins: Vec<RawBin>) {
        if let Some(module) = lock(&self.state).modules.get_mut(&slot) {
            module.set_next_bins(sequencer, acquisition, bins);
        }
    }

    /// Sets what the scope of a channel of a QTM gives when it is next read: a list of levels,
    /// or of `[kind, time]` events.
    pub fn set_next_scope_data(&self, slot: u32, channel: usize, data: Value) {
        if let Some(module) = lock(&self.state).modules.get_mut(&slot) {
            module.set_next_scope_data(channel, data);
        }
    }

    /// The calibrations of its mixers that the module in a slot was told to do, in that order.
    pub fn get_mixer_calibrations(&self, slot: u32) -> Vec<MixerCalibration> {
        let state = lock(&self.state);
        let module = state.modules.get(&slot);
        module.map_or_else(Vec::new, |module| module.calibrations.clone())
    }

    /// Queues an error, as if the cluster had run into one.
    pub fn push_error(&self, message: &str) {
        lock(&self.state).errors.push(message.to_owned());
    }
}

impl Drop for ClusterEmulator {
    fn drop(&mut self) {
        self.is_stopping.store(true, Ordering::SeqCst);
        for (address, listener_thread) in self.listeners.drain(..) {
            // A listener only notices the flag once a client arrives.
            let _ = TcpStream::connect(address);
            let _ = listener_thread.join();
        }
    }
}

const ERROR_COUNT: &str = "SYSTem:ERRor:COUNt?";

impl State {
    /// Acts on a command that arrived on the port of the module in `slot`, or of the cluster.
    /// Each port has an error queue of its own.
    fn handle_from(&mut self, slot: Option<u32>, mut message: Message) -> Reply {
        let Some(slot) = slot else {
            return self.handle(&message);
        };
        let is_for_cluster = CLUSTER_HEADER_STARTS
            .iter()
            .any(|start| message.header.starts_with(start));
        if !is_for_cluster {
            message.header.insert_str(0, SLOT_PREFIX);
            message.numbers.insert(0, slot);
        }
        self.swap_errors(slot);
        let reply = self.handle(&message);
        self.swap_errors(slot);
        reply
    }

    fn swap_errors(&mut self, slot: u32) {
        std::mem::swap(
            &mut self.errors,
            self.module_errors.entry(slot).or_default(),
        );
    }

    fn handle(&mut self, message: &Message) -> Reply {
        // Sequencers that are started one by one still run from one start: the run waits for
        // the first command that is not one to arm or to start, or a client's check of the
        // error queue after each of them.
        let is_gathering = [":ARM", ":START"]
            .iter()
            .any(|end| message.header.ends_with(end))
            || message.header == ERROR_COUNT;
        if !is_gathering {
            self.run_pending();
        }
        if let Some(header) = message.header.strip_prefix(SLOT_PREFIX) {
            return self.handle_module_command(header, message);
        }
        match message.header.as_str() {
            "*IDN?" => Reply::Line(self.idn.clone()),
            "*DESCribe?" => Reply::Blocks(get_block(self.get_description().to_string().as_bytes())),
            ERROR_COUNT => Reply::Line(self.errors.len().to_string()),
            "SYSTem:ERRor:NEXT?" if self.errors.is_empty() => Reply::Line(NO_ERROR.to_owned()),
            "SYSTem:ERRor:NEXT?" => Reply::Line(format!("0,{}", self.errors.remove(0))),
            // A bit for each slot with a module in it, that of slot 1 the lowest.
            MODULES_PRESENT_QUERY => {
                let slots = self.modules.keys();
                let mask = slots.fold(0u64, |mask, slot| {
                    mask | 1u64.checked_shl(slot.wrapping_sub(1)).unwrap_or_default()
                });
                Reply::Line(mask.to_string())
            }
            MODULE_LIST_QUERY => {
                Reply::Blocks(get_block(self.get_module_list().to_string().as_bytes()))
            }
            SYSTEM_STATE_QUERY => Reply::Line(SYSTEM_STATE.to_owned()),
            REFERENCE_SOURCE => {
                self.has_internal_reference = message.arguments.first().is_none_or(|v| v != "0");
                Reply::None
            }
            REFERENCE_SOURCE_QUERY => {
                Reply::Line(u8::from(self.has_internal_reference).to_string())
            }
            // Without a slot or a sequencer, a command is for every sequencer of every module.
            header @ ("SLOT:SEQuencer:ARM"
            | "SLOT:SEQuencer:START"
            | "SLOT:SEQuencer:STOP"
            | "SLOT:SEQuencer:CLR:FLAGS") => {
                let command = header.trim_start_matches("SLOT:SEQuencer:");
                for module in self.modules.values_mut() {
                    module.handle_for_all_sequencers(command);
                }
                Reply::None
            }
            "*CLS" | "*RST" => {
                self.errors.clear();
                Reply::None
            }
            header => {
                let setting = self
                    .settings
                    .handle(header, &message.arguments, &mut self.errors);
                if let Some(reply) = setting {
                    return reply;
                }
                self.errors
                    .push(format!("The emulator does not know the command {header}."));
                if header.ends_with('?') {
                    Reply::Line("0".to_owned())
                } else {
                    Reply::None
                }
            }
        }
    }

    /// Plays every sequencer that was started since the last run, all from one start. One that
    /// synchronizes waits at its `wait_sync`, as running, until every armed one that does so
    /// has been started.
    fn run_pending(&mut self) {
        let is_any_awaited = self.modules.values().any(Module::has_awaited_sequencer);
        let modules = self.modules.iter();
        let setups: Vec<_> = modules
            .filter_map(|(slot, module)| module.get_setup(*slot, is_any_awaited))
            .collect();
        if setups.is_empty() {
            return;
        }
        let mut results = run::run(&setups, self.link.as_mut());
        self.errors.extend(self.link.take_errors());
        for (slot, module) in &mut self.modules {
            if let Some(result) = results.remove(slot) {
                module.finish_run(result, is_any_awaited);
            }
        }
    }

    fn handle_module_command(&mut self, header: &str, message: &Message) -> Reply {
        let slot = message.numbers.first().copied().unwrap_or_default();
        let Some(module) = self.modules.get_mut(&slot) else {
            self.errors.push(format!("No module in slot {slot}."));
            return if header.ends_with('?') {
                Reply::Line("0".to_owned())
            } else {
                Reply::None
            };
        };
        module.handle(
            header,
            message.numbers.get(1..).unwrap_or_default(),
            &message.arguments,
            message.block.as_deref(),
            &mut self.errors,
        )
    }

    /// The modules as `*MODS?` lists them: what is in each occupied slot.
    fn get_module_list(&self) -> Value {
        let modules: Map<String, Value> = self
            .modules
            .iter()
            .map(|(slot, module)| {
                let description = get_module_description(module.module_type);
                (format!("SLOT {slot}"), description)
            })
            .collect();
        Value::Object(modules)
    }

    fn get_description(&self) -> Value {
        let modules: Map<String, Value> = self
            .modules
            .iter()
            .map(|(slot, module)| (slot.to_string(), get_module_description(module.module_type)))
            .collect();
        json!({
            "manufacturer": "qblox",
            "model": "cluster_mm",
            "sw_compat": {"scpi_version": [1, 2]},
            "modules": modules,
        })
    }
}

fn accept_clients(
    listener: &TcpListener,
    slot: Option<u32>,
    state: &Arc<Mutex<State>>,
    is_stopping: &AtomicBool,
) {
    for stream in listener.incoming() {
        if is_stopping.load(Ordering::SeqCst) {
            return;
        }
        let Ok(stream) = stream else { continue };
        let state = Arc::clone(state);
        thread::spawn(move || {
            // A client that goes away mid-command is not the emulator's problem.
            let _ = serve_client(stream, slot, &state);
        });
    }
}

fn serve_client(stream: TcpStream, slot: Option<u32>, state: &Mutex<State>) -> io::Result<()> {
    stream.set_nodelay(true)?;
    let mut writer = stream.try_clone()?;
    let mut reader = BufReader::new(stream);
    while let Some(message) = read_message(&mut reader)? {
        if message.header.is_empty() {
            continue;
        }
        let reply = lock(state).handle_from(slot, message);
        match reply {
            Reply::None => {}
            Reply::Line(line) => writer.write_all(&[line.as_bytes(), RESPONSE_END].concat())?,
            Reply::Blocks(blocks) => writer.write_all(&[&blocks, RESPONSE_END].concat())?,
        }
    }
    Ok(())
}

fn get_module_description(module_type: ModuleType) -> Value {
    let (model, is_rf) = match module_type {
        ModuleType::Qcm => ("cluster_qcm", false),
        ModuleType::QcmRf => ("cluster_qcm", true),
        ModuleType::Qrm => ("cluster_qrm", false),
        ModuleType::QrmRf => ("cluster_qrm", true),
        ModuleType::Qtm => ("cluster_qtm", false),
    };
    json!({
        "manufacturer": "qblox",
        "model": model,
        "is_rf": is_rf,
        "sw_compat": {"scpi_version": [1, 2]},
    })
}

/// A client thread that panicked mid-command leaves the state usable.
fn lock(state: &Mutex<State>) -> std::sync::MutexGuard<'_, State> {
    state.lock().unwrap_or_else(PoisonError::into_inner)
}
