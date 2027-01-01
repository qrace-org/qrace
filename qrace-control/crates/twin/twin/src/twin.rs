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
//
// Modified from tergite_twin/twin.py and tergite_twin/chip/twin_chip.py of tergite-twin,
// (C) Copyright Chalmers Next Labs AB 2026, licensed under the Apache License, Version 2.0.

//! The chip behind emulated instruments: what reaches each input of a cluster, given what its
//! outputs played and the currents of the SPI racks.

mod play;
mod readout;

use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::TAU;
use std::sync::Arc;

use crate::emulator::qblox::{ClusterConfig, ClusterEmulator, Link, Outputs, Port, Tone};
use crate::emulator::spirack::{
    DacState, ModuleType as RackModuleType, RackConfig, TcpRackEmulator,
};
use nalgebra::DMatrix;
use num_complex::Complex64;
use rand::rngs::SmallRng;
use rand::{Rng, SeedableRng};

use crate::chip::TwinChip;
use crate::config::Chip;
use crate::resonator::DressedResonator;
use crate::wiring::{BiasLine, Clusters, Feedline, Wiring};
use crate::{Error, Result};

/// The slots of a cluster.
const SLOTS: std::ops::RangeInclusive<u32> = 1..=20;
/// The integration over which the noise of a feedline is given, in ns.
const NOISE_INTEGRATION: f64 = 1000.0;
/// The least difference in what a resonator passes between two levels of its transmon at which a
/// tone reads that transmon: a tone far from its dips leaves it unmeasured.
const LEAST_CONTRAST: f64 = 1e-3;
/// The bins of a turn within which stretches between readings take their tones' phases as
/// alike.
const STRETCH_PHASE_BINS: f64 = 1_048_576.0;
/// How many stretches a cell keeps before it forgets them all.
const MAX_STRETCHES: usize = 50_000;
/// How many elements of the operators its stretches leave a cell keeps before it forgets them
/// all: 2^25 complex numbers, 512 MiB.
const MAX_STRETCH_ELEMENTS: usize = 1 << 25;
/// The least magnitude of a coherence between two dressed states that a shot keeps, and that a
/// stretch is played on: far below what a population is told apart by, and above what a wait
/// between shots leaves of one.
const LEAST_COHERENCE: f64 = 1e-5;
/// What the seed of the draws of mixtures differs from the noise seed by.
const MIXTURE_SEED: u64 = 0x9e37_79b9_7f4a_7c15;
/// What the drifts of a seeded twin draw from, apart from its readings and mixtures.
const DRIFT_SEED: u64 = 0x2545_f491_4f6c_dd1d;
/// The codes of a DAC of an SPI rack.
const CODES: f64 = 262_144.0;

/// The outputs of an SPI rack, read as a run starts.
pub trait Dacs: Send + Sync {
    /// The span and code of an output of a module, if the rack has it.
    fn get_dac(&self, module: u8, dac: u8) -> Option<DacState>;
}

impl Dacs for TcpRackEmulator {
    fn get_dac(&self, module: u8, dac: u8) -> Option<DacState> {
        TcpRackEmulator::get_dac(self, module, dac)
    }
}

#[cfg(unix)]
impl Dacs for crate::emulator::spirack::RackEmulator {
    fn get_dac(&self, module: u8, dac: u8) -> Option<DacState> {
        crate::emulator::spirack::RackEmulator::get_dac(self, module, dac)
    }
}

/// An SPI rack the twin takes its couplers' currents from.
#[derive(Clone)]
pub struct SpiRack {
    /// Its modules, by address.
    pub modules: BTreeMap<u8, RackModuleType>,
    /// What gives the currents: an emulator on a pseudo-terminal or on TCP (`dyn Dacs` is
    /// either), which its owner shares with the twin (`Arc`).
    pub dacs: Arc<dyn Dacs>,
}

/// The emulated instruments a twin is behind.
pub struct Emulators {
    /// The cluster a twin of one has, or the first of several.
    pub cluster: ClusterEmulator,
    /// The other clusters of a twin of several, by name.
    pub others: BTreeMap<String, ClusterEmulator>,
    /// Each SPI rack the wiring biases a coupler from, by name. `Arc`: the twin reads the
    /// currents of the same emulator.
    pub racks: BTreeMap<String, Arc<TcpRackEmulator>>,
}

/// A density matrix of a cell, in the basis of its dressed states.
type Dressed = DMatrix<Complex64>;

/// The transmons played together in a run, and the couplers that join them: their state as their
/// last reading left it, and the levels each reading drew.
struct Group {
    transmons: Vec<String>,
    couplers: Vec<String>,
    /// At rest, undriven, before the first reading: in its ground state but for its transmons'
    /// residual populations.
    state: Option<Dressed>,
    time: i64,
    /// The times they were read at before they were grouped so, which are played again.
    replayed: BTreeSet<i64>,
    levels: BTreeMap<i64, Vec<(String, usize)>>,
}

/// What a run has shown so far: the couplers whose flux lines play, the transmons that are
/// driven, the groups they make, and each transmon's readings.
#[derive(Default)]
struct Run {
    active: BTreeSet<String>,
    driven: BTreeSet<String>,
    groups: Vec<Group>,
    readings: BTreeMap<String, BTreeMap<i64, usize>>,
    /// The inputs of feedlines whose chip the twin could not play, which hear nothing.
    silenced: BTreeSet<Port>,
    /// Why, and anything else the run could not do, each once.
    errors: Vec<String>,
    /// The latest time an input was heard until, in ns: how long the run played.
    end: i64,
}

impl Run {
    fn add_error(&mut self, error: &Error) {
        let message = format!("qrace-twin: {error}");
        if !self.errors.contains(&message) {
            self.errors.push(message);
        }
    }
}

/// A chip wired to emulated clusters, and to SPI racks.
///
/// A run starts the chip in its ground state, its couplers where their biases and the
/// offsets of their flux lines park them.
/// Each acquisition on a feedline's input reads the transmons on it that its tones probe: they
/// are played up to its start with the transmons a coupler joins them to, one dressed state of
/// them all is drawn from their populations, and the readout comes back through their
/// resonators in the levels it has them in. The shot is left as a projective measurement leaves
/// it: its density matrix projected onto the dressed states in which the transmons read, and the
/// couplers, are in the levels drawn, and renormalised. A transmon left unread keeps its
/// coherences, and its correlations with those read. Transmons that a coupler joins are played
/// together: by a coupler whose flux line plays in the run, and by a parked coupler between two
/// driven ones.
pub struct Twin {
    chip: TwinChip,
    wiring: Wiring,
    /// The names of its clusters, in the order their ports are numbered in.
    clusters: Vec<String>,
    /// The wiring's feedlines, shared so that a reading can go through them as the twin changes.
    feedlines: Arc<[Feedline]>,
    racks: BTreeMap<String, SpiRack>,
    resonators: BTreeMap<String, DressedResonator>,
    run: Run,
    /// Drawn on from run to run, so that runs draw apart as on a chip.
    random: SmallRng,
    /// Draws which of the mixtures a state is the sum of a shot goes on in, where no reading
    /// tells: apart from `random`, so that it draws readings and noise as it did before.
    mixtures: SmallRng,
    /// Draws how far the transmons' frequencies drift, apart from the rest.
    drifts: SmallRng,
    /// How far each transmon that drifts has drifted from its frequency, in Hz.
    offsets: BTreeMap<String, f64>,
    /// How long the chip has played since its frequencies last drifted, in ns.
    played: i64,
}

impl Twin {
    /// Wires a chip to the cluster of a name, with modules in the slots given, and to SPI racks
    /// by name.
    ///
    /// # Errors
    ///
    /// The chip or the wiring is refused, or they do not match each other or the instruments.
    pub fn new(
        chip: Chip,
        wiring: Wiring,
        cluster: &str,
        config: &ClusterConfig,
        racks: BTreeMap<String, SpiRack>,
    ) -> Result<Self> {
        Self::new_with_clusters(chip, wiring, &[(cluster, config)], racks)
    }

    /// Wires a chip to clusters, each by its name and with modules in the slots given, as
    /// [`Twin::new`] wires it to one. The twin is the [`Link`] of the clusters that
    /// [`ClusterEmulator::start_together`] starts of those, in this order, with the clusters
    /// that the wiring's `synq` names joined.
    ///
    /// # Errors
    ///
    /// As for [`Twin::new`], or two clusters have one name, or there is none.
    pub fn new_with_clusters(
        chip: Chip,
        wiring: Wiring,
        clusters: &[(&str, &ClusterConfig)],
        racks: BTreeMap<String, SpiRack>,
    ) -> Result<Self> {
        check_clusters(&chip, &wiring, clusters)?;
        check_rack_modules(&wiring, &racks)?;
        let [random, mixtures, drifts] = get_generators(chip.noise_seed);
        let offsets = get_starting_offsets(&chip);
        let names = clusters.iter().map(|(name, _)| (*name).to_owned());
        let mut twin = Self {
            chip: TwinChip::new(chip),
            feedlines: wiring.feedlines.clone().into(),
            wiring,
            clusters: names.collect(),
            racks,
            resonators: BTreeMap::new(),
            run: Run::default(),
            random,
            mixtures,
            drifts,
            offsets,
            played: 0,
        };
        twin.dress_resonators()?;
        Ok(twin)
    }

    /// Starts an emulated cluster with the chip behind it, and an emulated SPI rack, on a free
    /// local port, for each rack the wiring biases a coupler from: an S4g or, for a bias
    /// through a resistance, a D5a at each address it names.
    ///
    /// # Errors
    ///
    /// The twin is refused, as [`Twin::new`] refuses it, or an instrument cannot listen.
    pub fn start(
        chip: Chip,
        wiring: Wiring,
        cluster: &str,
        config: &ClusterConfig,
    ) -> Result<Emulators> {
        Self::start_clusters(chip, wiring, &[(cluster, config)])
    }

    /// Starts emulated clusters with the chip behind them, as [`Twin::start`] starts one. Each
    /// is on the port of its config; the first is [`Emulators::cluster`] and the others are in
    /// [`Emulators::others`]. Those the wiring's `synq` names play from one start, as
    /// [`ClusterEmulator::start_together`] says, and every other cluster on its own.
    ///
    /// # Errors
    ///
    /// The twin is refused, as [`Twin::new_with_clusters`] refuses it, or an instrument cannot
    /// listen.
    pub fn start_clusters(
        chip: Chip,
        wiring: Wiring,
        clusters: &[(&str, &ClusterConfig)],
    ) -> Result<Emulators> {
        check_clusters(&chip, &wiring, clusters)?;
        wiring.check_biases(&wiring.get_racks())?;
        let (racks, emulators) = start_racks(&wiring)?;
        let synq = get_synq_indices(&wiring, clusters);
        let twin = Self::new_with_clusters(chip, wiring, clusters, racks)?;
        let mut started = start_cluster_emulators(clusters, &synq)?;
        // `Box`: the cluster owns the twin from here on, as any kind of `Link`.
        started[0].set_link(Box::new(twin));
        let cluster = started.remove(0);
        let names = clusters.iter().skip(1).map(|(name, _)| (*name).to_owned());
        Ok(Emulators {
            cluster,
            others: names.zip(started).collect(),
            racks: emulators,
        })
    }

    /// Moves the frequency of each transmon that drifts by a step of a random walk over the time
    /// the chip played since the last step: of a standard deviation of its drift times the
    /// square root of that time in seconds.
    fn drift(&mut self) -> Result<()> {
        let seconds = std::mem::take(&mut self.played) as f64 * 1e-9;
        if seconds == 0.0 {
            return Ok(());
        }
        let mut is_changed = false;
        // A copy of the names, as `offsets` is changed in the loop.
        let names: Vec<String> = self.offsets.keys().cloned().collect();
        for name in names {
            let drift = self.chip.get_chip().transmons[&name].frequency_drift;
            let (radius, angle) = draw_box_muller(&mut self.drifts);
            let normal = radius * angle.cos();
            let offset = self.offsets[&name] + drift * seconds.sqrt() * normal;
            self.offsets.insert(name.clone(), offset);
            is_changed |= self.chip.set_drift(&name, offset);
        }
        if is_changed {
            self.dress_resonators()?;
        }
        Ok(())
    }

    /// Parks each coupler where the current of its bias and the offset of its flux line put it.
    fn park_couplers(&mut self, outputs: &dyn Outputs) -> Result<()> {
        let mut is_changed = false;
        for (coupler, line) in &self.wiring.biases {
            let Some(rack) = self.racks.get(&line.component) else {
                continue;
            };
            let current = get_current(rack, line);
            is_changed |= self.chip.set_current(coupler, current);
        }
        for (coupler, line) in &self.wiring.fluxes {
            let offset = outputs.get_offset(line.port.get_port(&self.clusters));
            let amplitude = offset * line.port.get_amplitude_gain();
            is_changed |= self.chip.set_flux_line_offset(coupler, amplitude);
        }
        if is_changed {
            self.dress_resonators()?;
        }
        Ok(())
    }

    fn dress_resonators(&mut self) -> Result<()> {
        let names: Vec<String> = self.chip.get_chip().resonators.keys().cloned().collect();
        for name in names {
            let resonator = self.chip.get_resonator(&name)?;
            self.resonators.insert(name, resonator);
        }
        Ok(())
    }

    /// Learns which flux lines and drive lines play in the run, as far as it is known, and
    /// groups the transmons again if they changed.
    fn update_groups(&mut self, outputs: &dyn Outputs) {
        let is_first = self.run.groups.is_empty();
        let has_new_flux = self.note_played_fluxes(outputs);
        let has_new_drive = self.note_played_drives(outputs);
        if is_first || has_new_flux || has_new_drive {
            let links = self.get_links();
            self.run.groups = self.get_new_groups(&links);
        }
    }

    /// Marks the couplers whose flux lines play as active. Whether any was not before.
    fn note_played_fluxes(&mut self, outputs: &dyn Outputs) -> bool {
        let mut is_changed = false;
        for (coupler, line) in &self.wiring.fluxes {
            if !self.run.active.contains(coupler)
                && outputs.is_played(line.port.get_port(&self.clusters), 0, i64::MAX)
            {
                self.run.active.insert(coupler.clone());
                is_changed = true;
            }
        }
        is_changed
    }

    /// Marks the transmons that a drive line reaches, its own or by crosstalk, as driven.
    /// Whether any was not before.
    fn note_played_drives(&mut self, outputs: &dyn Outputs) -> bool {
        let mut is_changed = false;
        for (transmon, drive) in &self.wiring.drives {
            if !self.run.driven.contains(transmon)
                && outputs.is_played(drive.get_port(&self.clusters), 0, i64::MAX)
            {
                self.run.driven.insert(transmon.clone());
                is_changed = true;
            }
        }
        for crosstalk in &self.wiring.crosstalk {
            let drive = &self.wiring.drives[&crosstalk.line];
            if !self.run.driven.contains(&crosstalk.transmon)
                && outputs.is_played(drive.get_port(&self.clusters), 0, i64::MAX)
            {
                self.run.driven.insert(crosstalk.transmon.clone());
                is_changed = true;
            }
        }
        is_changed
    }

    /// The couplers that join transmons into groups: those whose flux lines play, and, with a
    /// static ZZ, those parked between two driven transmons.
    fn get_links(&self) -> BTreeSet<String> {
        let chip = self.chip.get_chip();
        let mut links = self.run.active.clone();
        if !chip.static_zz {
            return links;
        }
        // The transmons of an active coupler count as driven.
        let mut driven = self.run.driven.clone();
        for coupler in &self.run.active {
            driven.extend(chip.couplers[coupler].transmons.iter().cloned());
        }
        for (name, coupler) in &chip.couplers {
            let is_between_driven = coupler
                .transmons
                .iter()
                .all(|transmon| driven.contains(transmon));
            if !self.run.active.contains(name) && is_between_driven {
                links.insert(name.clone());
            }
        }
        links
    }

    /// The groups the linking couplers make, none of them played yet.
    fn get_new_groups(&self, links: &BTreeSet<String>) -> Vec<Group> {
        let mut groups = Vec::new();
        for (transmons, couplers) in self.chip.get_groups(links) {
            groups.push(Group {
                replayed: self.get_read_times(&transmons),
                transmons,
                couplers,
                state: None,
                time: 0,
                levels: BTreeMap::new(),
            });
        }
        groups
    }

    /// The times any of some transmons was read at in the run.
    fn get_read_times(&self, transmons: &[String]) -> BTreeSet<i64> {
        let mut times = BTreeSet::new();
        for name in transmons {
            if let Some(levels) = self.run.readings.get(name) {
                times.extend(levels.keys().copied());
            }
        }
        times
    }

    /// What a feedline brings back to its input from `start` until `stop`, reading the
    /// transmons its tones probe.
    fn get_returned(
        &mut self,
        outputs: &dyn Outputs,
        line: &Feedline,
        start: i64,
        stop: i64,
    ) -> Result<Vec<Tone>> {
        let sent = outputs.get_tones(
            line.source.get_port(&self.clusters),
            start - line.delay,
            stop - line.delay,
        );
        let levels = self.read_levels(outputs, line, &sent, start)?;
        Ok(self.get_passed(line, &levels, sent))
    }

    /// The level of each transmon of a feedline at a time: a new reading of those the tones
    /// probe, the last one of the others.
    fn read_levels(
        &mut self,
        outputs: &dyn Outputs,
        line: &Feedline,
        sent: &[Tone],
        time: i64,
    ) -> Result<Vec<usize>> {
        let probed = self.get_probed(line, sent);
        let mut levels = Vec::with_capacity(probed.len());
        for (name, is_probed) in line.transmons.iter().zip(probed) {
            let level = if is_probed {
                self.read(outputs, name, time)?
            } else {
                self.get_last_level(name, time)
            };
            levels.push(level);
        }
        Ok(levels)
    }
}

impl Link for Twin {
    fn start_run(&mut self, outputs: &dyn Outputs) {
        self.played += self.run.end;
        self.run = Run::default();
        if let Err(error) = self.drift().and_then(|()| self.park_couplers(outputs)) {
            self.run.add_error(&error);
        }
    }

    fn take_errors(&mut self) -> Vec<String> {
        std::mem::take(&mut self.run.errors)
    }

    fn get_arriving(
        &mut self,
        outputs: &dyn Outputs,
        input: Port,
        start: i64,
        stop: i64,
    ) -> Vec<Tone> {
        self.run.end = self.run.end.max(stop);
        if self.run.silenced.contains(&input) {
            return Vec::new();
        }
        let mut arriving = Vec::new();
        // A second handle (`Arc`) to the feedlines, as a reading changes the twin while the loop
        // goes through them.
        let feedlines = Arc::clone(&self.feedlines);
        for line in feedlines.iter() {
            if line.sink.get_port(&self.clusters) != input {
                continue;
            }
            match self.get_returned(outputs, line, start, stop) {
                Ok(returned) => arriving.extend(returned),
                // The input hears nothing of a chip the twin cannot play.
                Err(error) => {
                    self.run.add_error(&error);
                    self.run.silenced.insert(input);
                }
            }
        }
        arriving
    }

    fn get_noise(&self, input: Port) -> f64 {
        // The light shines in the darkness, and the darkness hasn't overcome it. (John 1:5)
        if self.run.silenced.contains(&input) {
            return 0.0;
        }
        for line in self.feedlines.iter() {
            if line.sink.get_port(&self.clusters) == input {
                return line.noise * NOISE_INTEGRATION.sqrt();
            }
        }
        0.0
    }

    /// A complex number whose real and imaginary parts are each drawn from the normal
    /// distribution.
    fn draw_normal(&mut self) -> Complex64 {
        let (radius, angle) = draw_box_muller(&mut self.random);
        Complex64::from_polar(radius, angle)
    }
}

/// Requires clusters of names of their own, their modules in slots of a cluster, a chip, and a
/// wiring that fits both.
fn check_clusters(chip: &Chip, wiring: &Wiring, clusters: &[(&str, &ClusterConfig)]) -> Result<()> {
    let modules = get_named_modules(clusters)?;
    chip.check()?;
    wiring.check_clusters(chip, &modules)
}

/// The modules of each cluster by its name, refusing a slot no cluster has, a name given
/// twice, or no cluster at all.
///
/// The `'a` says the map borrows the names and modules of the configs rather than copying them.
fn get_named_modules<'a>(clusters: &[(&'a str, &'a ClusterConfig)]) -> Result<Clusters<'a>> {
    let mut modules = BTreeMap::new();
    for (name, config) in clusters {
        if let Some(slot) = config.modules.keys().find(|slot| !SLOTS.contains(*slot)) {
            return Err(Error::new(format!(
                "the cluster {name} has a module in slot {slot}; a cluster's slots are 1 to 20"
            )));
        }
        if modules.insert(*name, &config.modules).is_some() {
            return Err(Error::new(format!("two clusters are named {name}")));
        }
    }
    if modules.is_empty() {
        return Err(Error::new("a twin has at least one cluster"));
    }
    Ok(modules)
}

/// Requires each bias of the wiring on an output that the racks have.
fn check_rack_modules(wiring: &Wiring, racks: &BTreeMap<String, SpiRack>) -> Result<()> {
    let modules = racks
        .iter()
        .map(|(name, rack)| (name.clone(), rack.modules.clone()))
        .collect();
    wiring.check_biases(&modules)
}

/// The generators of the readings, the mixtures and the drifts: the same for the same seed,
/// fresh without one.
fn get_generators(noise_seed: Option<u64>) -> [SmallRng; 3] {
    let Some(seed) = noise_seed else {
        return [
            SmallRng::from_os_rng(),
            SmallRng::from_os_rng(),
            SmallRng::from_os_rng(),
        ];
    };
    [
        SmallRng::seed_from_u64(seed),
        SmallRng::seed_from_u64(seed ^ MIXTURE_SEED),
        SmallRng::seed_from_u64(seed ^ DRIFT_SEED),
    ]
}

/// The offset of each transmon that drifts, before it has.
fn get_starting_offsets(chip: &Chip) -> BTreeMap<String, f64> {
    let mut offsets = BTreeMap::new();
    for (name, transmon) in &chip.transmons {
        if transmon.frequency_drift > 0.0 {
            offsets.insert(name.clone(), 0.0);
        }
    }
    offsets
}

/// The racks of a twin that owns its own: what the twin reads each by, and the emulators.
type StartedRacks = (
    BTreeMap<String, SpiRack>,
    BTreeMap<String, Arc<TcpRackEmulator>>,
);

/// Starts an emulated SPI rack, on a free local port, for each rack the wiring biases a
/// coupler from.
fn start_racks(wiring: &Wiring) -> Result<StartedRacks> {
    let mut racks = BTreeMap::new();
    let mut emulators = BTreeMap::new();
    for (name, modules) in wiring.get_racks() {
        let rack_config = RackConfig {
            modules: modules.clone(),
            ..RackConfig::default()
        };
        let started = TcpRackEmulator::start(&rack_config, 0);
        let emulator = started.map_err(|error| {
            Error::listening(format!("the SPI rack {name} cannot listen: {error}"))
        })?;
        let emulator = Arc::new(emulator);
        // The same emulator, shared (`Arc`) and seen only as something that has outputs.
        let dacs: Arc<dyn Dacs> = emulator.clone();
        racks.insert(name.clone(), SpiRack { modules, dacs });
        emulators.insert(name, emulator);
    }
    Ok((racks, emulators))
}

/// The indices, among the clusters, of those the wiring's `synq` names.
fn get_synq_indices(wiring: &Wiring, clusters: &[(&str, &ClusterConfig)]) -> Vec<usize> {
    let mut indices = Vec::new();
    for joined in &wiring.synq {
        if let Some(index) = clusters.iter().position(|(name, _)| name == joined) {
            indices.push(index);
        }
    }
    indices
}

/// Starts an emulated cluster for each config, those at the `synq` indices from one start.
fn start_cluster_emulators(
    clusters: &[(&str, &ClusterConfig)],
    synq: &[usize],
) -> Result<Vec<ClusterEmulator>> {
    let configs: Vec<ClusterConfig> = clusters
        .iter()
        .map(|(_, config)| (*config).clone())
        .collect();
    ClusterEmulator::start_together(&configs, synq)
        .map_err(|error| Error::listening(format!("the cluster cannot listen: {error}")))
}

/// The current a bias line takes from its rack, in amperes: 0 if the rack has no such output.
fn get_current(rack: &SpiRack, line: &BiasLine) -> f64 {
    let Some(state) = rack.dacs.get_dac(line.module, line.dac) else {
        return 0.0;
    };
    let Some(module_type) = rack.modules.get(&line.module) else {
        return 0.0;
    };
    let Some(value) = get_value(module_type, state) else {
        return 0.0;
    };
    value / line.resistance.unwrap_or(1.0)
}

/// The radius and angle, by the method of Box and Muller, of a point whose coordinates are each
/// drawn from the normal distribution.
fn draw_box_muller(random: &mut SmallRng) -> (f64, f64) {
    // In (0, 1], so that its logarithm is finite.
    let first: f64 = 1.0 - random.random::<f64>();
    let second: f64 = random.random();
    ((-2.0 * first.ln()).sqrt(), TAU * second)
}

/// The value of a DAC of a module of a type: the current of an S4g, in amperes, or the voltage
/// of a D5a, in volts. None for a span the module does not have.
fn get_value(module_type: &RackModuleType, state: DacState) -> Option<f64> {
    let (low, high) = match (module_type, state.span) {
        (RackModuleType::S4g, 0) => (0.0, 50e-3),
        (RackModuleType::S4g, 2) => (-50e-3, 50e-3),
        (RackModuleType::S4g, 4) => (-25e-3, 25e-3),
        (RackModuleType::D5a, 0) => (0.0, 4.0),
        (RackModuleType::D5a, 1) => (0.0, 8.0),
        (RackModuleType::D5a, 2) => (-4.0, 4.0),
        (RackModuleType::D5a, 3) => (-8.0, 8.0),
        (RackModuleType::D5a, 4) => (-2.0, 2.0),
        _ => return None,
    };
    Some(f64::from(state.code) * (high - low) / CODES + low)
}

#[cfg(test)]
pub(crate) mod tests {
    use std::collections::BTreeMap;
    use std::path::Path;

    use crate::emulator::qblox::{ClusterConfig, ModuleType, Tone};
    use num_complex::Complex64;

    use super::play::{Cut, get_cut, get_played, get_pulses, play_stretch, play_through};
    use super::readout::{condition, keep_coherent};
    use super::*;
    use crate::cell::{Cell, Populations, Pulse, States};
    use crate::chip::KeptCell;
    use crate::config::{Chip, PhaseDirection};
    use crate::resonator::{DressedResonator, get_transmission};
    use crate::wiring::Wiring;

    /// A transmon's frequency takes a random walk over the time the chip plays: its steps over a
    /// second have its drift for their standard deviation, a seeded twin takes the same walk, and
    /// a transmon that does not drift stays.
    #[test]
    fn a_frequency_drifts_by_its_drift_over_a_second_played() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
        let mut chip = Chip::read(&data.join("chip.toml")).unwrap();
        chip.transmons.get_mut("q0").unwrap().frequency_drift = 1e5;
        chip.noise_seed = Some(5);
        let wiring = Wiring::read(&data.join("wiring.toml")).unwrap();
        let config = ClusterConfig {
            port: 0,
            idn: String::new(),
            modules: BTreeMap::from([(2, ModuleType::QcmRf), (4, ModuleType::QrmRf)]),
        };
        let walk = || {
            let mut twin = Twin::new(
                chip.clone(),
                wiring.clone(),
                "cluster",
                &config,
                BTreeMap::new(),
            )
            .unwrap();
            let mut frequencies = Vec::new();
            for _ in 0..2000 {
                twin.played = 250_000_000;
                twin.drift().unwrap();
                frequencies.push(twin.chip.get_chip().transmons["q0"].frequency);
            }
            frequencies
        };

        let frequencies = walk();

        let steps: Vec<f64> = frequencies
            .windows(2)
            .map(|pair| pair[1] - pair[0])
            .collect();
        let variance = steps.iter().map(|step| step * step).sum::<f64>() / steps.len() as f64;
        // Steps of a quarter of a second: half the drift, within the spread of 2000 of them.
        assert!(
            (variance.sqrt() - 0.5e5).abs() < 0.05 * 0.5e5,
            "{}",
            variance.sqrt()
        );
        assert_eq!(frequencies, walk());
        let mut twin = Twin::new(
            chip.clone(),
            wiring.clone(),
            "cluster",
            &config,
            BTreeMap::new(),
        )
        .unwrap();
        twin.drift().unwrap();
        assert_eq!(
            twin.chip.get_chip().transmons["q0"].frequency,
            chip.transmons["q0"].frequency
        );
    }

    /// Plays the tones of a fixture, each on a line of a cell by name, from a time to another,
    /// and gives the populations then.
    pub(crate) fn play_lines(
        cell: &mut Cell,
        populations: &Populations,
        tones: &Value,
        from: i64,
        to: i64,
    ) -> Populations {
        let frame = cell.get_frame_frequency();
        let mut played = Vec::new();
        for tone in tones.as_array().unwrap() {
            let mode = cell.get_mode(tone["line"].as_str().unwrap()).unwrap();
            let frame = (!cell.is_coupler(mode)).then_some(frame);
            let tone = get_tone(tone);
            played.extend(
                get_cut(&[tone], from, to, frame)
                    .into_iter()
                    .map(|cut| (mode, cut)),
            );
        }
        let pulses = get_pulses(&mut played);
        let mixture = cell.get_mixture(populations);
        let played = play_through(cell, &mixture, &pulses, from, to);
        cell.get_populations(&played)
    }

    fn get_tone(tone: &Value) -> Tone {
        Tone {
            start: tone["start"].as_i64().unwrap(),
            envelope: tone["envelope"]
                .as_array()
                .unwrap()
                .iter()
                .map(get_complex)
                .collect(),
            frequency: tone["frequency"].as_f64().unwrap(),
            phase: tone["phase"].as_f64().unwrap(),
            set_phase: 0.0,
        }
    }

    use serde_json::Value;

    use crate::config::Transmon;

    const FIXTURE: &str = include_str!("../tests/fixtures/twin_chip.json");
    /// How far a population may be from tergite-twin's.
    const TOLERANCE: f64 = 1e-9;

    fn get_complex(pair: &Value) -> Complex64 {
        Complex64::new(pair[0].as_f64().unwrap(), pair[1].as_f64().unwrap())
    }

    #[test]
    fn a_transmon_is_read_as_tergite_twin_reads_it() {
        let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
        let mut transmon: Transmon = serde_json::from_value(fixture["transmon"].clone()).unwrap();
        transmon.phase_direction = PhaseDirection::Ahead;
        for (name, cases) in fixture["evolutions"].as_object().unwrap() {
            for case in cases.as_array().unwrap() {
                let tones: Vec<Tone> = case["tones"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|tone| Tone {
                        start: tone["start"].as_i64().unwrap(),
                        envelope: tone["envelope"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(get_complex)
                            .collect(),
                        frequency: tone["frequency"].as_f64().unwrap(),
                        phase: tone["phase"].as_f64().unwrap(),
                        set_phase: 0.0,
                    })
                    .collect();
                let mut cell = Cell::new(&[("q0".into(), transmon)], &[], &[]).unwrap();
                let frame = cell.get_frame_frequency();
                let mut populations = Populations::from_column_slice(3, 1, &[1.0, 0.0, 0.0]);
                let mut time = 0;
                for reading in case["populations"].as_array().unwrap() {
                    let read = reading[0].as_i64().unwrap();
                    let mut played: Vec<(usize, Cut)> = get_cut(&tones, time, read, Some(frame))
                        .into_iter()
                        .map(|cut| (0, cut))
                        .collect();
                    let pulses = get_pulses(&mut played);
                    let mixture = cell.get_mixture(&populations);
                    let played = play_through(&mut cell, &mixture, &pulses, time, read);
                    populations = cell.get_populations(&played);
                    time = read;
                    for (level, expected) in reading[1].as_array().unwrap().iter().enumerate() {
                        let expected = expected.as_f64().unwrap();
                        assert!(
                            (populations[(level, 0)] - expected).abs() < TOLERANCE,
                            "{name} at {read}: {populations:?} against {expected} of level {level}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_resonator_transmits_as_in_tergite_twin() {
        let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
        let resonator: crate::config::Resonator =
            serde_json::from_value(fixture["resonator"].clone()).unwrap();
        let resonator = DressedResonator::from(resonator);
        for case in fixture["transmissions"].as_array().unwrap() {
            let value = get_transmission(
                &resonator,
                case["frequency"].as_f64().unwrap(),
                case["level"].as_u64().unwrap() as usize,
                case["amplitude"].as_f64().unwrap(),
            );
            assert!(
                (value - get_complex(&case["value"])).norm() < 1e-12,
                "{case}"
            );
        }
    }

    fn get_pair_cell(is_active: bool) -> Cell {
        let fixture: Value =
            serde_json::from_str(include_str!("../tests/fixtures/coupler_chip.json")).unwrap();
        let chip: Chip = serde_json::from_value(fixture["chip"].clone()).unwrap();
        let transmons: Vec<_> = chip
            .transmons
            .iter()
            .map(|(name, t)| (name.clone(), *t))
            .collect();
        let couplers: Vec<_> = chip
            .couplers
            .iter()
            .filter(|_| is_active)
            .map(|(name, coupler)| (name.clone(), coupler.clone(), coupler.flux_offset))
            .collect();
        Cell::new(&transmons, &couplers, &[]).unwrap()
    }

    fn get_excited(cell: &mut Cell, pulses: &[Pulse], level: [usize; 2]) -> f64 {
        let size = cell.get_size();
        let mut ground = Populations::zeros(size, 1);
        ground[(0, 0)] = 1.0;
        let mixture = cell.get_mixture(&ground);
        let played = play_through(cell, &mixture, pulses, 0, 100);
        let populations = cell.get_populations(&played);
        (0..size)
            .filter(|index| {
                let levels = cell.get_levels(*index);
                levels[0].1 == level[0] && levels[1].1 == level[1]
            })
            .map(|index| populations[(index, 0)])
            .sum()
    }

    /// Of a pi pulse on q0 of the coupled pair: 40 ns at 1/(2 x 25 MHz x 40 ns), at its phase.
    fn get_drive(envelope: &[Complex64], phase: f64) -> Pulse<'_> {
        Pulse {
            mode: 0,
            start: 10,
            envelope,
            frequency: 4.8e9,
            phase,
        }
    }

    #[test]
    fn two_tones_that_overlap_on_a_line_are_played_together() {
        let mut cell = get_pair_cell(false);
        let whole = vec![Complex64::new(0.5, 0.0); 40];
        let half = vec![Complex64::new(0.25, 0.0); 40];
        let alone = get_excited(&mut cell, &[get_drive(&whole, 0.0)], [1, 0]);
        let together = get_excited(
            &mut cell,
            &[get_drive(&half, 0.0), get_drive(&half, 0.0)],
            [1, 0],
        );
        let opposed = get_excited(
            &mut cell,
            &[get_drive(&half, 0.0), get_drive(&half, 0.5)],
            [1, 0],
        );
        assert!(alone > 0.95, "{alone}");
        assert!((together - alone).abs() < 1e-4, "{together} {alone}");
        assert!(opposed < 1e-4, "{opposed}");
    }

    /// A density matrix of dressed states flattened by rows in the cell's basis, as it plays it.
    fn get_bare(cell: &Cell, state: &Dressed) -> States {
        let size = cell.get_size();
        let dressed = cell.get_dressed().map(|value| Complex64::new(value, 0.0));
        let bare = &dressed * state * dressed.transpose();
        States::from_fn(size * size, 1, |element, _| {
            bare[(element / size, element % size)]
        })
    }

    /// A state the cell played, flattened by rows in its basis, as a density matrix of dressed
    /// states.
    fn get_in_dressed(cell: &Cell, states: &States) -> Dressed {
        let size = cell.get_size();
        let dressed = cell.get_dressed().map(|value| Complex64::new(value, 0.0));
        let bare = Dressed::from_fn(size, size, |row, other| states[(row * size + other, 0)]);
        dressed.transpose() * bare * dressed
    }

    /// The index of the dressed state of the levels of a cell's transmons.
    fn get_index(cell: &Cell, levels: &[usize]) -> usize {
        (0..cell.get_size())
            .find(|index| {
                let found = cell.get_levels(*index);
                (0..cell.get_mode_count()).all(|mode| {
                    cell.get_level(*index, mode) == levels.get(mode).copied().unwrap_or(0)
                }) && found.len() <= levels.len()
            })
            .unwrap()
    }

    /// The pure state of amplitudes of dressed states, by their indices, normalised.
    fn get_pure(size: usize, amplitudes: &[(usize, f64)]) -> Dressed {
        let norm: f64 = amplitudes.iter().map(|(_, value)| value * value).sum();
        let vector = Dressed::from_fn(size, 1, |row, _| {
            let value = amplitudes.iter().find(|(index, _)| *index == row);
            Complex64::new(value.map_or(0.0, |(_, value)| value / norm.sqrt()), 0.0)
        });
        &vector * vector.adjoint()
    }

    fn get_kept(cell: Cell) -> KeptCell {
        KeptCell {
            cell,
            stretches: std::collections::HashMap::new(),
            operators: 0,
        }
    }

    fn get_operators(kept: &KeptCell) -> Vec<(usize, usize)> {
        let mut played: Vec<(usize, usize)> = kept
            .stretches
            .values()
            .flat_map(|stretch| stretch.keys().copied())
            .collect();
        played.sort_unstable();
        played
    }

    #[test]
    fn a_stretch_is_played_once_on_each_operator_it_finds() {
        let mut kept = get_kept(get_pair_cell(true));
        let size = kept.cell.get_size();
        let half = vec![Complex64::new(0.25, 0.0); 40];
        let pulses = [get_drive(&half, 0.0)];
        let ground = get_pure(size, &[(0, 1.0)]);
        let first = play_stretch(&mut kept, &ground, &pulses, 0, 100);
        let bare = get_bare(&kept.cell, &ground);
        let through = play_through(&mut kept.cell, &bare, &pulses, 0, 100);
        assert!((&first - get_in_dressed(&kept.cell, &through)).camax() < 1e-12);
        // Played again on the state it was played on: what it left, without playing it again.
        assert_eq!(play_stretch(&mut kept, &ground, &pulses, 0, 100), first);
        assert_eq!(get_operators(&kept), [(0, 0)]);
        // On a superposition: the sum of what it does to each element, playing it only on the
        // new ones.
        let excited = get_index(&kept.cell, &[1, 0]);
        let plus = get_pure(size, &[(0, 1.0), (excited, 1.0)]);
        let read = play_stretch(&mut kept, &plus, &pulses, 0, 100);
        let bare = get_bare(&kept.cell, &plus);
        let through = play_through(&mut kept.cell, &bare, &pulses, 0, 100);
        assert!((read - get_in_dressed(&kept.cell, &through)).camax() < 1e-12);
        assert_eq!(
            get_operators(&kept),
            [(0, 0), (0, excited), (excited, excited)]
        );
    }

    /// What a stretch kept at one common phase of its drives leaves at another, in a cell whose
    /// drives share one, and in one whose modes each keep their excitations and each have one.
    #[test]
    fn a_stretch_kept_at_one_phase_is_turned_to_another() {
        let half = vec![Complex64::new(0.25, 0.0); 40];
        for is_active in [true, false] {
            let mut kept = get_kept(get_pair_cell(is_active));
            let size = kept.cell.get_size();
            let second = |phase| Pulse {
                mode: 1,
                start: 60,
                ..get_drive(&half, phase)
            };
            let (first, other) = (
                get_index(&kept.cell, &[1, 0]),
                get_index(&kept.cell, &[0, 1]),
            );
            let state = get_pure(size, &[(0, 1.0), (first, 0.6), (other, -0.3)]);
            let kept_at = [get_drive(&half, 0.3), second(0.45)];
            play_stretch(&mut kept, &state, &kept_at, 0, 120);
            let played = get_operators(&kept);
            let shifts: &[f64] = if is_active { &[0.0] } else { &[0.0, -0.2] };
            for shift in shifts {
                let pulses = [get_drive(&half, 0.1), second(0.25 + shift)];
                let found = play_stretch(&mut kept, &state, &pulses, 0, 120);
                let bare = get_bare(&kept.cell, &state);
                let through = play_through(&mut kept.cell, &bare, &pulses, 0, 120);
                let difference = (&found - get_in_dressed(&kept.cell, &through)).camax();
                assert!(difference < 1e-9, "{is_active} {shift}: {difference}");
                assert_eq!(get_operators(&kept), played, "{is_active} {shift}");
            }
        }
    }

    /// In a cell that rounds phases to bins, a stretch whose second line is a little ahead of
    /// where it was is played as the one kept, within a bin of playing it exactly; a shift on one
    /// line between its own pulses is kept exact.
    #[test]
    fn a_stretch_is_kept_for_a_bin_of_the_phase_between_its_lines() {
        let half = vec![Complex64::new(0.25, 0.0); 40];
        let mut cell = get_pair_cell(true);
        cell.set_flux_bins(Some(64));
        let mut kept = get_kept(cell);
        let size = kept.cell.get_size();
        let on = |mode, start, phase| Pulse {
            mode,
            start,
            ..get_drive(&half, phase)
        };
        let state = get_pure(size, &[(0, 1.0)]);
        let at = |offset: f64, own: f64| {
            [
                on(0, 0, 0.1),
                on(1, 60, 0.1 + offset),
                on(1, 120, 0.1 + offset + own),
            ]
        };
        let first = play_stretch(&mut kept, &state, &at(0.25, 0.3), 0, 200);
        let stretches = kept.stretches.len();

        // A third of a bin ahead: the stretch kept.
        let near = play_stretch(&mut kept, &state, &at(0.25 + 1.0 / 192.0, 0.3), 0, 200);
        assert_eq!(kept.stretches.len(), stretches);
        assert_eq!(near, first);
        let bare = get_bare(&kept.cell, &state);
        let exact = play_through(&mut kept.cell, &bare, &at(0.25 + 1.0 / 192.0, 0.3), 0, 200);
        assert!((&near - get_in_dressed(&kept.cell, &exact)).camax() < 1e-2);
        // A shift between the second line's own pulses is a stretch of its own.
        play_stretch(&mut kept, &state, &at(0.25, 0.3 + 1.0 / 192.0), 0, 200);
        assert_eq!(kept.stretches.len(), stretches + 1);
    }

    #[test]
    fn a_reading_leaves_the_levels_it_read_and_those_they_are_found_with() {
        let cell = get_pair_cell(false);
        let size = cell.get_size();
        let (ground, both) = (get_index(&cell, &[0, 0]), get_index(&cell, &[1, 1]));
        let names: Vec<String> = cell
            .get_levels(0)
            .iter()
            .map(|(name, _)| (*name).to_owned())
            .collect();
        // Half in |00> and half in |11>, as a mixture and as a Bell pair.
        let bell = get_pure(size, &[(ground, 1.0), (both, 1.0)]);
        let mut mixed = Dressed::zeros(size, size);
        mixed[(ground, ground)] = Complex64::new(0.5, 0.0);
        mixed[(both, both)] = Complex64::new(0.5, 0.0);
        for state in [&bell, &mixed] {
            let mut read = state.clone();
            condition(&cell, &mut read, &[(names[0].clone(), 1)]);
            assert_eq!(read, get_pure(size, &[(both, 1.0)]));
            // A level none of the states has leaves them as they were.
            let mut read = state.clone();
            condition(
                &cell,
                &mut read,
                &[(names[0].clone(), 1), (names[1].clone(), 0)],
            );
            assert_eq!(&read, state);
        }
        // Of the mixture, a shot keeps the state drawn; of the Bell pair, both.
        let mut kept = mixed.clone();
        keep_coherent(&mut kept, both);
        assert_eq!(kept, get_pure(size, &[(both, 1.0)]));
        let mut kept = bell.clone();
        keep_coherent(&mut kept, both);
        assert!((kept - bell).camax() < 1e-15);
    }

    /// Reading one of three transmons leaves the other two as entangled as they were, and the one
    /// read in the level found.
    #[test]
    fn a_reading_keeps_the_coherences_of_the_transmons_it_does_not_read() {
        let fixture: Value =
            serde_json::from_str(include_str!("../tests/fixtures/coupler_chip.json")).unwrap();
        let chip: Chip = serde_json::from_value(fixture["chip"].clone()).unwrap();
        let transmon = chip.transmons["q0"];
        let transmons: Vec<(String, Transmon)> = (0..3)
            .map(|index| {
                let frequency = transmon.frequency + 0.2e9 * f64::from(index);
                (
                    format!("q{index}"),
                    Transmon {
                        frequency,
                        ..transmon
                    },
                )
            })
            .collect();
        let cell = Cell::new(&transmons, &[], &[]).unwrap();
        let size = cell.get_size();
        let index = |levels: [usize; 3]| get_index(&cell, &levels);
        // q0 in |+>, and q1 and q2 a Bell pair.
        let state = get_pure(
            size,
            &[
                (index([0, 0, 0]), 1.0),
                (index([0, 1, 1]), 1.0),
                (index([1, 0, 0]), 1.0),
                (index([1, 1, 1]), 1.0),
            ],
        );
        let mut read = state.clone();
        condition(&cell, &mut read, &[("q0".to_owned(), 1)]);
        keep_coherent(&mut read, index([1, 1, 1]));
        let pair = get_pure(size, &[(index([1, 0, 0]), 1.0), (index([1, 1, 1]), 1.0)]);
        assert!((read - pair).camax() < 1e-15);
        // Reading q1 then leaves q2 in the level it is paired with.
        let mut read = state;
        condition(&cell, &mut read, &[("q1".to_owned(), 1)]);
        let plus = get_pure(size, &[(index([0, 1, 1]), 1.0), (index([1, 1, 1]), 1.0)]);
        assert!((read - plus).camax() < 1e-15);
    }

    #[test]
    fn a_flux_pulse_moves_a_transmon_that_is_driven_through_it() {
        let mut cell = get_pair_cell(true);
        let drive = vec![Complex64::new(0.5, 0.0); 40];
        let still = get_excited(&mut cell, &[get_drive(&drive, 0.0)], [1, 0]);
        // A strong DC flux pulse takes the coupler near q0, which moves off the drive.
        let flux = vec![Complex64::new(0.4, 0.0); 60];
        let pulse = Pulse {
            mode: 2,
            start: 0,
            envelope: &flux,
            frequency: 0.0,
            phase: 0.0,
        };
        let moved = get_excited(&mut cell, &[pulse, get_drive(&drive, 0.0)], [1, 0]);
        assert!(still > 0.95, "{still}");
        assert!(moved < still - 0.1, "{moved} {still}");
    }

    #[test]
    fn a_tone_is_played_without_its_silence() {
        let tone = Tone {
            start: 10,
            envelope: [0.0, 0.0, 1.0, 2.0, 0.0]
                .map(|sample| Complex64::new(sample, 0.0))
                .to_vec(),
            frequency: 1e9,
            phase: 0.0,
            set_phase: 0.0,
        };
        let (start, samples) = get_played(&tone, 0).unwrap();
        assert_eq!((start, samples.len()), (12, 2));
        let (start, samples) = get_played(&tone, 13).unwrap();
        assert_eq!((start, samples.len()), (13, 1));
        assert!(get_played(&tone, 14).is_none());
    }
}
