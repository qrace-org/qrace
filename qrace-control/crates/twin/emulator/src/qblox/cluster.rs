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
use super::module::{MixerCalibration, Module, ModuleType, RawBin, get_default_reply};
use super::run::setup::{CLUSTER_STRIDE, ModuleSetup};
use super::run::{self, ModuleResult};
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
const SYSTEM_STATE_QUERY: &str = "STATus:GENeral:STATE?";
/// Nothing is ever wrong with the emulated hardware.
const SYSTEM_STATE: &str = "OKAY;";
const MODULES_PRESENT_QUERY: &str = "BP:MODules?";
const MODULE_LIST_QUERY: &str = "*MODS?";
/// How the headers of the commands for the cluster itself start. Any other command that
/// arrives on the port of a module is for that module.
const CLUSTER_HEADER_STARTS: [&str; 3] = ["*", "SYSTem:", SLOT_PREFIX];
const ERROR_COUNT: &str = "SYSTem:ERRor:COUNt?";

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
    /// Shared with the other clusters that were started with it, if any.
    bench: Arc<Mutex<Bench>>,
    /// Which of the clusters of the bench it is.
    index: usize,
    /// Set to stop the threads that serve the ports, which each hold it (`Arc`). `bench`
    /// is held by them too, one thread at a time changing it (`Mutex`).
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
}

/// The clusters that share a link: one, unless they were started together.
struct Bench {
    clusters: Vec<State>,
    /// Those joined by SYNQ cables, by their indices.
    synq: Vec<usize>,
    /// What joins the outputs to the inputs: cables, or a chip behind them, which a caller
    /// gives (`Box<dyn Link>` holds either).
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
        let mut clusters = Self::start_together(std::slice::from_ref(config), &[])?;
        Ok(clusters.remove(0))
    }

    /// Starts clusters that share what joins their outputs to their inputs: [`Port::cluster`] is
    /// the index of a cluster in `configs`.
    ///
    /// Those whose indices are in `synq` are daisy-chained with SYNQ cables, and given the
    /// reference clock that each takes from its input once it is told to
    /// (`STATus:QUEStionable:FREQuency:REFerence:SRC 0`). A started sequencer of theirs that has
    /// `sync_en` set and a `wait_sync` in its program waits until every armed one of them with
    /// `sync_en` is started, and those then play from one start. Another cluster, one on its own
    /// clock, or one with no sequencer at a `wait_sync`, plays on its own, as soon as it is asked
    /// anything: what it plays is not in the run of the others.
    ///
    /// [`Port::cluster`]: super::Port::cluster
    ///
    /// # Errors
    ///
    /// A port is taken, `synq` names a cluster there is not, or a slot of several clusters is 100
    /// or more.
    pub fn start_together(configs: &[ClusterConfig], synq: &[usize]) -> io::Result<Vec<Self>> {
        check_together(configs, synq)?;
        let listeners = bind_clusters(configs)?;
        let bench = Arc::new(Mutex::new(Bench::new(configs, synq)));
        let mut emulators = Vec::new();
        for (index, (listener, address)) in listeners.into_iter().enumerate() {
            let mut emulator = Self {
                address,
                bench: Arc::clone(&bench),
                index,
                is_stopping: Arc::new(AtomicBool::new(false)),
                listeners: Vec::new(),
            };
            emulator.listen(listener, address, None);
            emulators.push(emulator);
        }
        Ok(emulators)
    }

    /// Also listens on the port of each module, [`MODULE_PORT_OFFSET`] plus its slot, which
    /// the driver of `qblox-instruments` needs. These ports are fixed, so one emulator of the
    /// local machine at a time has them.
    ///
    /// # Errors
    ///
    /// A port of a module is taken, or a slot is too high for its module to have one.
    pub fn open_module_ports(&mut self) -> io::Result<()> {
        let slots: Vec<u32> = {
            let bench = lock(&self.bench);
            bench.clusters[self.index].modules.keys().copied().collect()
        };
        // Every port is bound before any is served, so that a failure leaves none open.
        let mut bound = Vec::new();
        for slot in slots {
            let (listener, address) = bind_module_port(slot)?;
            bound.push((listener, address, slot));
        }
        for (listener, address, slot) in bound {
            self.listen(listener, address, Some(slot));
        }
        Ok(())
    }

    /// Serves the clients of one port: that of a module, or of the cluster.
    fn listen(&mut self, listener: TcpListener, address: SocketAddr, slot: Option<u32>) {
        let bench = Arc::clone(&self.bench);
        let index = self.index;
        let is_stopping = Arc::clone(&self.is_stopping);
        let thread =
            thread::spawn(move || accept_clients(&listener, index, slot, &bench, &is_stopping));
        self.listeners.push((address, thread));
    }

    /// The `host:port` to connect to.
    pub fn get_address(&self) -> String {
        self.address.to_string()
    }

    /// Sets what joins the outputs to the inputs from the next run on, of this cluster and of
    /// those started with it. Until it is set, every input hears silence.
    pub fn set_link(&self, link: Box<dyn Link>) {
        lock(&self.bench).link = link;
    }

    /// Sets what an acquisition holds after its sequencer is next started, in place of what the
    /// run acquires.
    pub fn set_next_bins(&self, slot: u32, sequencer: usize, acquisition: &str, bins: Vec<RawBin>) {
        let mut bench = lock(&self.bench);
        if let Some(module) = bench.clusters[self.index].modules.get_mut(&slot) {
            module.set_next_bins(sequencer, acquisition, bins);
        }
    }

    /// Sets what the scope of a channel of a QTM gives when it is next read: a list of levels,
    /// or of `[kind, time]` events.
    pub fn set_next_scope_data(&self, slot: u32, channel: usize, data: Value) {
        let mut bench = lock(&self.bench);
        if let Some(module) = bench.clusters[self.index].modules.get_mut(&slot) {
            module.set_next_scope_data(channel, data);
        }
    }

    /// The calibrations of its mixers that the module in a slot was told to do, in that order.
    pub fn get_mixer_calibrations(&self, slot: u32) -> Vec<MixerCalibration> {
        let bench = lock(&self.bench);
        match bench.clusters[self.index].modules.get(&slot) {
            Some(module) => module.calibrations.clone(),
            None => Vec::new(),
        }
    }

    /// Queues an error, as if the cluster had run into one.
    pub fn push_error(&self, message: &str) {
        let mut bench = lock(&self.bench);
        bench.clusters[self.index].errors.push(message.to_owned());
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

impl Bench {
    /// Clusters before any command, with nothing joining their outputs to their inputs.
    fn new(configs: &[ClusterConfig], synq: &[usize]) -> Self {
        Self {
            clusters: configs.iter().map(State::new).collect(),
            synq: synq.to_vec(),
            link: Box::new(Silence),
        }
    }

    /// Acts on a command that arrived on the port of the module in `slot`, or of a cluster.
    /// Each port has an error queue of its own.
    fn handle_from(&mut self, cluster: usize, slot: Option<u32>, mut message: Message) -> Reply {
        if let Some(slot) = slot {
            address_to_module(&mut message, slot);
            self.clusters[cluster].swap_errors(slot);
        }
        // Sequencers that are started one by one still run from one start: the run waits for
        // the first command that is not one to arm or to start, or a client's check of the
        // error queue after each of them.
        if !is_gathering(&message.header) {
            self.run_pending(cluster);
        }
        let reply = self.clusters[cluster].handle(&message);
        if let Some(slot) = slot {
            self.clusters[cluster].swap_errors(slot);
        }
        reply
    }

    /// Plays what is due as a cluster is asked something: its started sequencers, and those of
    /// the clusters SYNQ joins it with. One that synchronizes waits at its `wait_sync`, as
    /// running, until every armed one of those clusters that does so has been started.
    fn run_pending(&mut self, cluster: usize) {
        let members = self.get_members(cluster);
        let is_any_awaited = members
            .iter()
            .any(|member| self.clusters[*member].has_awaited_sequencer());
        // Those with a sequencer at a `wait_sync` play from one start; each other cluster, on
        // its own. `partition` puts those the test holds for first, and the rest second.
        let (joined, alone): (Vec<usize>, Vec<usize>) = members
            .into_iter()
            .partition(|member| self.clusters[*member].has_synchronizing_sequencer(is_any_awaited));
        self.play(&joined, is_any_awaited);
        for member in alone {
            self.play(&[member], is_any_awaited);
        }
    }

    /// The clusters that play with one: those SYNQ joins it with, or else only itself.
    fn get_members(&self, cluster: usize) -> Vec<usize> {
        if !self.is_linked(cluster) {
            return vec![cluster];
        }
        let joined = self.synq.iter().copied();
        joined.filter(|member| self.is_linked(*member)).collect()
    }

    /// Whether SYNQ joins a cluster to others, and it takes the reference they share.
    fn is_linked(&self, cluster: usize) -> bool {
        self.synq.len() > 1
            && self.synq.contains(&cluster)
            && !self.clusters[cluster].has_internal_reference
    }

    /// Plays every sequencer of some clusters that is ready for a run, all from one start.
    fn play(&mut self, members: &[usize], is_any_awaited: bool) {
        let setups = self.get_setups(members, is_any_awaited);
        if setups.is_empty() {
            return;
        }
        let mut results = run::run(&setups, self.link.as_mut());
        let errors = self.link.take_errors();
        for member in members {
            let state = &mut self.clusters[*member];
            state.errors.extend(errors.iter().cloned());
            state.finish_run(*member, &mut results, is_any_awaited);
        }
    }

    /// The modules of some clusters that have a sequencer ready for a run.
    fn get_setups(&self, members: &[usize], is_any_awaited: bool) -> Vec<ModuleSetup> {
        let mut setups = Vec::new();
        for member in members {
            for (slot, module) in &self.clusters[*member].modules {
                if let Some(mut setup) = module.get_setup(*slot, is_any_awaited) {
                    setup.cluster = *member;
                    setups.push(setup);
                }
            }
        }
        setups
    }
}

impl State {
    /// A cluster before any command.
    fn new(config: &ClusterConfig) -> Self {
        Self {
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
        }
    }

    /// Changes the error queue in use for that of the port of a module, and back.
    fn swap_errors(&mut self, slot: u32) {
        std::mem::swap(
            &mut self.errors,
            self.module_errors.entry(slot).or_default(),
        );
    }

    /// Whether a sequencer that synchronizes is armed and not yet started.
    fn has_awaited_sequencer(&self) -> bool {
        self.modules.values().any(Module::has_awaited_sequencer)
    }

    /// Whether a sequencer that can play does so from a `wait_sync`.
    fn has_synchronizing_sequencer(&self, is_any_awaited: bool) -> bool {
        let mut modules = self.modules.values();
        modules.any(|module| module.has_synchronizing_sequencer(is_any_awaited))
    }

    /// Gives each module what the run did with it.
    fn finish_run(
        &mut self,
        cluster: usize,
        results: &mut BTreeMap<u32, ModuleResult>,
        is_any_awaited: bool,
    ) {
        for (slot, module) in &mut self.modules {
            let id = run::get_module_id(cluster, *slot);
            if let Some(result) = results.remove(&id) {
                module.finish_run(result, is_any_awaited);
            }
        }
    }

    /// Acts on a command for the cluster, or passes it on to the module it names.
    fn handle(&mut self, message: &Message) -> Reply {
        if let Some(header) = message.header.strip_prefix(SLOT_PREFIX) {
            return self.handle_module_command(header, message);
        }
        match message.header.as_str() {
            "*IDN?" => Reply::Line(self.idn.clone()),
            "*DESCribe?" => Reply::Blocks(get_block(self.get_description().to_string().as_bytes())),
            ERROR_COUNT => Reply::Line(self.errors.len().to_string()),
            "SYSTem:ERRor:NEXT?" => Reply::Line(self.take_next_error()),
            MODULES_PRESENT_QUERY => Reply::Line(self.get_module_mask().to_string()),
            MODULE_LIST_QUERY => {
                Reply::Blocks(get_block(self.get_module_list().to_string().as_bytes()))
            }
            SYSTEM_STATE_QUERY => Reply::Line(SYSTEM_STATE.to_owned()),
            REFERENCE_SOURCE => {
                let source = message.arguments.first();
                self.has_internal_reference = source.is_none_or(|source| source != "0");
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
            header => self.handle_setting(header, &message.arguments),
        }
    }

    /// The oldest error, which leaves the queue.
    fn take_next_error(&mut self) -> String {
        if self.errors.is_empty() {
            return NO_ERROR.to_owned();
        }
        format!("0,{}", self.errors.remove(0))
    }

    /// A bit for each slot with a module in it, that of slot 1 the lowest.
    fn get_module_mask(&self) -> u64 {
        let mut mask = 0;
        for slot in self.modules.keys() {
            // A slot with no bit of its own, 0 or above 64, sets none.
            let bit = 1u64.checked_shl(slot.wrapping_sub(1)).unwrap_or_default();
            mask |= bit;
        }
        mask
    }

    /// Acts on a command that is a setting of the cluster, or refuses it.
    fn handle_setting(&mut self, header: &str, arguments: &[String]) -> Reply {
        if let Some(reply) = self.settings.handle(header, arguments, &mut self.errors) {
            return reply;
        }
        self.errors
            .push(format!("The emulator does not know the command {header}."));
        get_default_reply(header)
    }

    /// Acts on a command whose header started with `SLOT#:`.
    fn handle_module_command(&mut self, header: &str, message: &Message) -> Reply {
        let slot = message.numbers.first().copied().unwrap_or_default();
        let Some(module) = self.modules.get_mut(&slot) else {
            self.errors.push(format!("No module in slot {slot}."));
            return get_default_reply(header);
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

    /// The cluster as `*DESCribe?` gives it.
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

/// Refuses clusters that cannot be started together.
fn check_together(configs: &[ClusterConfig], synq: &[usize]) -> io::Result<()> {
    let invalid = |message: &str| io::Error::new(io::ErrorKind::InvalidInput, message);
    if synq.iter().any(|index| *index >= configs.len()) {
        return Err(invalid("SYNQ joins a cluster that is not started"));
    }
    if configs.len() == 1 {
        return Ok(());
    }
    // With several, a module is told apart by its cluster and a slot below the stride.
    for config in configs {
        if config.modules.keys().any(|slot| *slot >= CLUSTER_STRIDE) {
            return Err(invalid("a slot of a cluster is below 100"));
        }
    }
    Ok(())
}

/// Binds the port of each cluster, and gives each listener with its address.
fn bind_clusters(configs: &[ClusterConfig]) -> io::Result<Vec<(TcpListener, SocketAddr)>> {
    let mut listeners = Vec::new();
    for config in configs {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, config.port))?;
        let address = listener.local_addr()?;
        listeners.push((listener, address));
    }
    Ok(listeners)
}

/// Binds the port of the module in a slot.
fn bind_module_port(slot: u32) -> io::Result<(TcpListener, SocketAddr)> {
    let port = get_module_port(slot)?;
    // `map_err` adds which port it was to the error, and `?` returns it.
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("port {port} of the module in slot {slot}: {error}"),
        )
    })?;
    let address = listener.local_addr()?;
    Ok((listener, address))
}

/// The port of the module in a slot.
fn get_module_port(slot: u32) -> io::Result<u16> {
    if let Ok(offset) = u16::try_from(slot)
        && let Some(port) = MODULE_PORT_OFFSET.checked_add(offset)
    {
        return Ok(port);
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidInput,
        format!("slot {slot} is too high for a port"),
    ))
}

/// Names the module in a slot in a command that arrived on its port, unless the command is for
/// the cluster.
fn address_to_module(message: &mut Message, slot: u32) {
    let is_for_cluster = CLUSTER_HEADER_STARTS
        .iter()
        .any(|start| message.header.starts_with(start));
    if !is_for_cluster {
        message.header.insert_str(0, SLOT_PREFIX);
        message.numbers.insert(0, slot);
    }
}

/// Whether a command leaves the run waiting for more sequencers to be started.
fn is_gathering(header: &str) -> bool {
    header.ends_with(":ARM") || header.ends_with(":START") || header == ERROR_COUNT
}

/// Serves each client of a port on a thread of its own, until the emulator stops.
fn accept_clients(
    listener: &TcpListener,
    cluster: usize,
    slot: Option<u32>,
    bench: &Arc<Mutex<Bench>>,
    is_stopping: &AtomicBool,
) {
    for stream in listener.incoming() {
        if is_stopping.load(Ordering::SeqCst) {
            return;
        }
        let Ok(stream) = stream else { continue };
        let bench = Arc::clone(bench);
        thread::spawn(move || {
            // A client that goes away mid-command is not the emulator's problem.
            let _ = serve_client(stream, cluster, slot, &bench);
        });
    }
}

/// Answers the commands of one client until it goes.
fn serve_client(
    stream: TcpStream,
    cluster: usize,
    slot: Option<u32>,
    bench: &Mutex<Bench>,
) -> io::Result<()> {
    stream.set_nodelay(true)?;
    let mut writer = stream.try_clone()?;
    let mut reader = BufReader::new(stream);
    while let Some(message) = read_message(&mut reader)? {
        if message.header.is_empty() {
            continue;
        }
        let reply = lock(bench).handle_from(cluster, slot, message);
        match reply {
            Reply::None => {}
            Reply::Line(line) => writer.write_all(&[line.as_bytes(), RESPONSE_END].concat())?,
            Reply::Blocks(blocks) => writer.write_all(&[&blocks, RESPONSE_END].concat())?,
        }
    }
    Ok(())
}

/// A module as the cluster describes it.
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
fn lock(bench: &Mutex<Bench>) -> std::sync::MutexGuard<'_, Bench> {
    bench.lock().unwrap_or_else(PoisonError::into_inner)
}
