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
//
// Modified from tergite_twin/twin.py and tergite_twin/chip/twin_chip.py of tergite-twin,
// (C) Copyright Chalmers Next Labs AB 2026, licensed under the Apache License, Version 2.0.

//! The chip behind emulated instruments: what reaches each input of a cluster, given what its
//! outputs played and the currents of the SPI racks.

use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::TAU;
use std::sync::Arc;

use nalgebra::DMatrix;
use num_complex::Complex64;
use rand::rngs::SmallRng;
use rand::{Rng, SeedableRng};
use rfqontrol_emulator::qblox::link::get_turns;
use rfqontrol_emulator::qblox::{ClusterConfig, ClusterEmulator, Link, Outputs, Port, Tone};
use rfqontrol_emulator::spirack::{
    DacState, ModuleType as RackModuleType, RackConfig, TcpRackEmulator,
};

use crate::cell::{Cell, LEVELS, Pulse, States, get_digest};
use crate::chip::{KeptCell, StretchKey, TwinChip};
use crate::config::{Chip, PhaseDirection};
use crate::resonator::{DressedResonator, get_transmission};
use crate::wiring::{Connector, Feedline, Wiring};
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
impl Dacs for rfqontrol_emulator::spirack::RackEmulator {
    fn get_dac(&self, module: u8, dac: u8) -> Option<DacState> {
        rfqontrol_emulator::spirack::RackEmulator::get_dac(self, module, dac)
    }
}

/// An SPI rack the twin takes its couplers' currents from.
#[derive(Clone)]
pub struct SpiRack {
    /// Its modules, by address.
    pub modules: BTreeMap<u8, RackModuleType>,
    pub dacs: Arc<dyn Dacs>,
}

/// The emulated instruments a twin is behind.
pub struct Emulators {
    /// The cluster a twin of one has, or the first of several.
    pub cluster: ClusterEmulator,
    /// The other clusters of a twin of several, by name.
    pub others: BTreeMap<String, ClusterEmulator>,
    /// Each SPI rack the wiring biases a coupler from, by name.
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
        let message = format!("rfqontrol-twin: {error}");
        if !self.errors.contains(&message) {
            self.errors.push(message);
        }
    }
}

/// A chip wired to emulated clusters, and to SPI racks.
///
/// A run starts the chip in its ground state, its couplers at the currents of their biases.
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
        let modules = racks
            .iter()
            .map(|(name, rack)| (name.clone(), rack.modules.clone()))
            .collect();
        wiring.check_biases(&modules)?;
        let (random, mixtures, drifts) = match chip.noise_seed {
            Some(seed) => (
                SmallRng::seed_from_u64(seed),
                SmallRng::seed_from_u64(seed ^ MIXTURE_SEED),
                SmallRng::seed_from_u64(seed ^ DRIFT_SEED),
            ),
            None => (
                SmallRng::from_os_rng(),
                SmallRng::from_os_rng(),
                SmallRng::from_os_rng(),
            ),
        };
        let offsets = chip
            .transmons
            .iter()
            .filter(|(_, transmon)| transmon.frequency_drift > 0.0)
            .map(|(name, _)| (name.clone(), 0.0))
            .collect();
        let mut twin = Self {
            chip: TwinChip::new(chip),
            feedlines: wiring.feedlines.clone().into(),
            wiring,
            clusters: clusters
                .iter()
                .map(|(name, _)| (*name).to_owned())
                .collect(),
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
        let mut racks = BTreeMap::new();
        let mut emulators = BTreeMap::new();
        for (name, modules) in wiring.get_racks() {
            let rack_config = RackConfig {
                modules: modules.clone(),
                ..RackConfig::default()
            };
            let emulator = Arc::new(TcpRackEmulator::start(&rack_config, 0).map_err(|error| {
                Error::listening(format!("the SPI rack {name} cannot listen: {error}"))
            })?);
            let dacs: Arc<dyn Dacs> = emulator.clone();
            racks.insert(name.clone(), SpiRack { modules, dacs });
            emulators.insert(name, emulator);
        }
        let synq: Vec<usize> = wiring
            .synq
            .iter()
            .filter_map(|joined| clusters.iter().position(|(name, _)| name == joined))
            .collect();
        let twin = Self::new_with_clusters(chip, wiring, clusters, racks)?;
        let configs: Vec<ClusterConfig> = clusters
            .iter()
            .map(|(_, config)| (*config).clone())
            .collect();
        let mut started = ClusterEmulator::start_together(&configs, &synq)
            .map_err(|error| Error::listening(format!("the cluster cannot listen: {error}")))?;
        started[0].set_link(Box::new(twin));
        let cluster = started.remove(0);
        let names = clusters.iter().skip(1).map(|(name, _)| (*name).to_owned());
        Ok(Emulators {
            cluster,
            others: names.zip(started).collect(),
            racks: emulators,
        })
    }

    /// Takes the current of each coupler's bias from its rack.
    /// Moves the frequency of each transmon that drifts by a step of a random walk over the time
    /// the chip played since the last step: of a standard deviation of its drift times the
    /// square root of that time in seconds.
    fn drift(&mut self) -> Result<()> {
        let seconds = std::mem::take(&mut self.played) as f64 * 1e-9;
        if seconds == 0.0 {
            return Ok(());
        }
        let mut is_changed = false;
        let names: Vec<String> = self.offsets.keys().cloned().collect();
        for name in names {
            let drift = self.chip.get_chip().transmons[&name].frequency_drift;
            let first: f64 = 1.0 - self.drifts.random::<f64>();
            let second: f64 = self.drifts.random();
            let normal = (-2.0 * first.ln()).sqrt() * (TAU * second).cos();
            let offset = self.offsets[&name] + drift * seconds.sqrt() * normal;
            self.offsets.insert(name.clone(), offset);
            is_changed |= self.chip.set_drift(&name, offset);
        }
        if is_changed {
            self.dress_resonators()?;
        }
        Ok(())
    }

    fn take_currents(&mut self) -> Result<()> {
        let mut is_changed = false;
        for (coupler, line) in &self.wiring.biases {
            let Some(rack) = self.racks.get(&line.component) else {
                continue;
            };
            let current = rack
                .dacs
                .get_dac(line.module, line.dac)
                .and_then(|state| get_value(rack.modules.get(&line.module)?, state))
                .map_or(0.0, |value| value / line.resistance.unwrap_or(1.0));
            is_changed |= self.chip.set_current(coupler, current);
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

    /// Reads a transmon at a time: the level it is found in. A time read before gives the
    /// level it found; one before the last reading of its group, which a run does not ask for,
    /// the level of the reading before it.
    fn read(&mut self, outputs: &dyn Outputs, name: &str, time: i64) -> Result<usize> {
        if let Some(level) = self
            .run
            .readings
            .get(name)
            .and_then(|levels| levels.get(&time))
        {
            return Ok(*level);
        }
        self.update_groups(outputs);
        let index = self
            .run
            .groups
            .iter()
            .position(|group| group.transmons.iter().any(|transmon| transmon == name))
            .expect("each transmon is in a group");
        let group = &self.run.groups[index];
        let level = if let Some(levels) = group.levels.get(&time) {
            let level = get_level(levels, name);
            if time == group.time {
                self.condition(index, &[(name.to_owned(), level)])?;
            }
            level
        } else if time < group.time {
            let readings = self.run.readings.get(name);
            let before = readings.and_then(|levels| levels.range(..time).next_back());
            before.map_or(0, |(_, level)| *level)
        } else {
            let levels = self.read_group(outputs, index, name, time)?;
            get_level(&levels, name)
        };
        self.run
            .readings
            .entry(name.to_owned())
            .or_default()
            .insert(time, level);
        Ok(level)
    }

    /// Learns which flux lines and drive lines play in the run, as far as it is known, and
    /// groups the transmons again if they changed.
    fn update_groups(&mut self, outputs: &dyn Outputs) {
        let mut is_changed = self.run.groups.is_empty();
        for (coupler, line) in &self.wiring.fluxes {
            if !self.run.active.contains(coupler)
                && outputs.is_played(line.port.get_port(&self.clusters), 0, i64::MAX)
            {
                self.run.active.insert(coupler.clone());
                is_changed = true;
            }
        }
        for (transmon, drive) in &self.wiring.drives {
            if !self.run.driven.contains(transmon)
                && outputs.is_played(drive.get_port(&self.clusters), 0, i64::MAX)
            {
                self.run.driven.insert(transmon.clone());
                is_changed = true;
            }
        }
        for crosstalk in &self.wiring.crosstalk {
            if !self.run.driven.contains(&crosstalk.transmon)
                && outputs.is_played(
                    self.wiring.drives[&crosstalk.line].get_port(&self.clusters),
                    0,
                    i64::MAX,
                )
            {
                self.run.driven.insert(crosstalk.transmon.clone());
                is_changed = true;
            }
        }
        if !is_changed {
            return;
        }
        let chip = self.chip.get_chip();
        let mut driven = self.run.driven.clone();
        for coupler in &self.run.active {
            driven.extend(chip.couplers[coupler].transmons.iter().cloned());
        }
        let mut links = self.run.active.clone();
        if chip.static_zz {
            links.extend(
                chip.couplers
                    .iter()
                    .filter(|(name, coupler)| {
                        !self.run.active.contains(*name)
                            && coupler
                                .transmons
                                .iter()
                                .all(|transmon| driven.contains(transmon))
                    })
                    .map(|(name, _)| name.clone()),
            );
        }
        self.run.groups = self
            .chip
            .get_groups(&links)
            .into_iter()
            .map(|(transmons, couplers)| Group {
                replayed: transmons
                    .iter()
                    .filter_map(|name| self.run.readings.get(name))
                    .flat_map(|levels| levels.keys().copied())
                    .collect(),
                transmons,
                couplers,
                state: None,
                time: 0,
                levels: BTreeMap::new(),
            })
            .collect();
    }

    /// Reads a transmon of a group at a time: plays the group there, again through the readings
    /// it had in another group, each leaving it as it found it, and draws one of its dressed
    /// states. The group is left projected onto the transmon's level in that state, and its
    /// couplers' levels; a transmon of it read at the same time projects it onto its own. Gives
    /// each transmon's level in that state.
    ///
    /// A coupler is not read, but is left in its level: what it would keep of coherences is of
    /// the order of its small excitation, and would cost the stretch after the reading a play for
    /// each operator it adds.
    fn read_group(
        &mut self,
        outputs: &dyn Outputs,
        index: usize,
        name: &str,
        time: i64,
    ) -> Result<Vec<(String, usize)>> {
        let replayed: Vec<i64> = self.run.groups[index]
            .replayed
            .range(..time)
            .copied()
            .collect();
        for earlier in replayed {
            self.play_group(outputs, index, earlier)?;
            self.condition_on_readings(index, earlier)?;
            let state = self.run.groups[index].state.as_mut();
            let state = state.expect("the group is played");
            let drawn = draw(&mut self.mixtures, &get_populations(state));
            keep_coherent(state, drawn);
        }
        let group = &mut self.run.groups[index];
        group.replayed.retain(|replayed| *replayed > time);
        self.play_group(outputs, index, time)?;
        self.condition_on_readings(index, time)?;
        let group = &mut self.run.groups[index];
        let state = group.state.as_mut().expect("the group is played");
        let drawn = draw(&mut self.random, &get_populations(state));
        let cell = &self
            .chip
            .get_cell(&group.transmons, &group.couplers, &self.run.active)?
            .cell;
        let levels: Vec<(String, usize)> = cell
            .get_levels(drawn)
            .into_iter()
            .map(|(name, level)| (name.to_owned(), level))
            .collect();
        let modes: Vec<usize> = (0..cell.get_mode_count())
            .filter(|mode| cell.is_coupler(*mode) || cell.get_mode(name) == Some(*mode))
            .collect();
        project(state, |other| {
            modes
                .iter()
                .all(|mode| cell.get_level(other, *mode) == cell.get_level(drawn, *mode))
        });
        keep_coherent(state, drawn);
        group.levels.insert(time, levels.clone());
        Ok(levels)
    }

    /// Projects a group's state onto the levels its transmons were read in at a time, in the
    /// groups they were in before, where it was last played to.
    fn condition_on_readings(&mut self, index: usize, time: i64) -> Result<()> {
        let read: Vec<(String, usize)> = self.run.groups[index]
            .transmons
            .iter()
            .filter_map(|name| {
                let level = self.run.readings.get(name)?.get(&time)?;
                Some((name.clone(), *level))
            })
            .collect();
        self.condition(index, &read)
    }

    /// Projects a group's state onto the levels some of its transmons were read in, at the time
    /// it was last played to.
    fn condition(&mut self, index: usize, read: &[(String, usize)]) -> Result<()> {
        let group = &mut self.run.groups[index];
        if read.is_empty() {
            return Ok(());
        }
        let Some(state) = &mut group.state else {
            return Ok(());
        };
        let kept = self
            .chip
            .get_cell(&group.transmons, &group.couplers, &self.run.active)?;
        condition(&kept.cell, state, read);
        Ok(())
    }

    /// Plays a group from its last reading to a time: the wait before its first pulse, which
    /// leaves a mixture of what the reading left, then a mixture drawn from that, on through its
    /// pulses. A long wait, as between shots, leaves one state more often than a reading does,
    /// most often the ground state, so the pulses after it are played on fewer.
    fn play_group(&mut self, outputs: &dyn Outputs, index: usize, time: i64) -> Result<()> {
        let group = &self.run.groups[index];
        let from = group.time;
        let lines = self.get_lines(outputs, &group.transmons, &group.couplers, from, time);
        let kept = self
            .chip
            .get_cell(&group.transmons, &group.couplers, &self.run.active)?;
        let before = get_group_state(group, &kept.cell);
        let frame = kept.cell.get_frame_frequency();
        let mut played = Vec::new();
        for (name, tones, is_flux) in &lines {
            let Some(mode) = kept.cell.get_mode(name) else {
                continue;
            };
            let frame = if *is_flux { None } else { Some(frame) };
            played.extend(
                get_cut(tones, from, time, frame)
                    .into_iter()
                    .map(|cut| (mode, cut)),
            );
        }
        let pulses = get_pulses(&mut played);
        let start = pulses.first().map_or(time, |pulse| pulse.start);
        let state = if from < start && start < time {
            let mut waited = play_stretch(kept, &before, &[], from, start);
            let drawn = draw(&mut self.mixtures, &get_populations(&waited));
            keep_coherent(&mut waited, drawn);
            play_stretch(kept, &waited, &pulses, start, time)
        } else {
            play_stretch(kept, &before, &pulses, from, time)
        };
        let group = &mut self.run.groups[index];
        group.state = Some(state);
        group.time = time;
        Ok(())
    }

    /// The tones on the drive lines of transmons and the flux lines of couplers from `start`
    /// until `stop`, at the chip: each line's name, its tones, and whether it is a flux line.
    fn get_lines(
        &self,
        outputs: &dyn Outputs,
        transmons: &[String],
        couplers: &[String],
        start: i64,
        stop: i64,
    ) -> Vec<(String, Vec<Tone>, bool)> {
        let chip = self.chip.get_chip();
        let mut lines = Vec::new();
        // A drive line's tones at the chip, the way its transmon turns by a set phase.
        let get_drive = |line: &str| {
            let drive = &self.wiring.drives[line];
            let mut tones = get_scaled(
                outputs.get_tones(drive.get_port(&self.clusters), start, stop),
                drive,
            );
            if chip.transmons[line].phase_direction == PhaseDirection::Behind {
                for tone in &mut tones {
                    tone.phase = (tone.phase - 2.0 * tone.set_phase).rem_euclid(1.0);
                }
            }
            tones
        };
        for name in transmons {
            if self.wiring.drives.contains_key(name) {
                lines.push((name.clone(), get_drive(name), false));
            }
            for crosstalk in &self.wiring.crosstalk {
                if crosstalk.transmon != *name {
                    continue;
                }
                let mut tones = get_drive(&crosstalk.line);
                for tone in &mut tones {
                    for sample in &mut tone.envelope {
                        *sample *= crosstalk.gain;
                    }
                    tone.phase = (tone.phase + crosstalk.phase / 360.0).rem_euclid(1.0);
                }
                lines.push((name.clone(), tones, false));
            }
        }
        for name in couplers {
            let Some(line) = self.wiring.fluxes.get(name) else {
                continue;
            };
            let tones = get_scaled(
                outputs.get_tones(line.port.get_port(&self.clusters), start, stop),
                &line.port,
            );
            let tones = match line.mixer_frequency {
                Some(mixer) => tones
                    .into_iter()
                    .map(|tone| get_mixed_down(tone, mixer))
                    .collect(),
                None => tones,
            };
            lines.push((name.clone(), tones, true));
        }
        lines
    }

    /// Whether the tones a feedline's output sends tell the levels of each
    /// of its transmons apart: a transmon whose resonator passes it alike in every level is not
    /// read by it.
    fn get_probed(&self, line: &Feedline, sent: &[Tone]) -> Vec<bool> {
        let source = line.source.get_amplitude_gain();
        line.transmons
            .iter()
            .map(|name| {
                let resonator = &self.resonators[name];
                sent.iter().any(|tone| {
                    let amplitude = get_peak(&tone.envelope) * source;
                    if amplitude == 0.0 {
                        return false;
                    }
                    let ground = get_transmission(resonator, tone.frequency, 0, amplitude);
                    (1..LEVELS).any(|level| {
                        let passed = get_transmission(resonator, tone.frequency, level, amplitude);
                        (passed - ground).norm() > LEAST_CONTRAST
                    })
                })
            })
            .collect()
    }

    /// The level a transmon was last read in before a time: its ground state if it was not.
    fn get_last_level(&self, name: &str, time: i64) -> usize {
        self.run
            .readings
            .get(name)
            .and_then(|levels| levels.range(..=time).next_back())
            .map_or(0, |(_, level)| *level)
    }

    /// What comes back to a feedline's input of the tones its output sent, its transmons in their
    /// levels.
    fn get_passed(&self, line: &Feedline, levels: &[usize], sent: Vec<Tone>) -> Vec<Tone> {
        let resonators: Vec<&DressedResonator> = line
            .transmons
            .iter()
            .map(|name| &self.resonators[name])
            .collect();
        let source = line.source.get_amplitude_gain();
        let sink = line.sink.get_amplitude_gain();
        let passed: Vec<Tone> = sent
            .into_iter()
            .map(|tone| {
                // A pulse is mostly runs of equal samples: each run's transmission is worked
                // out once.
                let mut envelope = Vec::with_capacity(tone.envelope.len());
                for run in tone.envelope.chunk_by(|first, second| first == second) {
                    let at_chip = run[0] * source;
                    let amplitude = at_chip.norm();
                    let factor: Complex64 = resonators
                        .iter()
                        .zip(levels)
                        .map(|(resonator, level)| {
                            get_transmission(resonator, tone.frequency, *level, amplitude)
                        })
                        .product();
                    envelope.resize(envelope.len() + run.len(), at_chip * factor * sink);
                }
                Tone {
                    start: tone.start + line.delay,
                    envelope,
                    ..tone
                }
            })
            .collect();
        passed
    }

    /// A complex number whose real and imaginary parts are each drawn from the normal
    /// distribution, by the method of Box and Muller.
    fn get_normal(&mut self) -> Complex64 {
        let first: f64 = 1.0 - self.random.random::<f64>();
        let second: f64 = self.random.random();
        Complex64::from_polar((-2.0 * first.ln()).sqrt(), TAU * second)
    }
}

impl Link for Twin {
    fn start_run(&mut self) {
        self.played += self.run.end;
        self.run = Run::default();
        if let Err(error) = self.drift().and_then(|()| self.take_currents()) {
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
        let feedlines = Arc::clone(&self.feedlines);
        for line in feedlines.iter() {
            if line.sink.get_port(&self.clusters) != input {
                continue;
            }
            let sent = outputs.get_tones(
                line.source.get_port(&self.clusters),
                start - line.delay,
                stop - line.delay,
            );
            let probed = self.get_probed(line, &sent);
            let mut levels = Vec::with_capacity(probed.len());
            let mut result = Ok(());
            for (name, is_probed) in line.transmons.iter().zip(probed) {
                let level = if is_probed {
                    self.read(outputs, name, start)
                } else {
                    Ok(self.get_last_level(name, start))
                };
                match level {
                    Ok(level) => levels.push(level),
                    Err(error) => {
                        result = Err(error);
                        break;
                    }
                }
            }
            match result {
                Ok(()) => {
                    arriving.extend(self.get_passed(line, &levels, sent));
                }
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
        if self.run.silenced.contains(&input) {
            return 0.0;
        }
        let line = self
            .feedlines
            .iter()
            .find(|line| line.sink.get_port(&self.clusters) == input);
        line.map_or(0.0, |line| line.noise * NOISE_INTEGRATION.sqrt())
    }

    fn draw_normal(&mut self) -> Complex64 {
        self.get_normal()
    }
}

/// Requires clusters of names of their own, their modules in slots of a cluster, a chip, and a
/// wiring that fits both.
fn check_clusters(chip: &Chip, wiring: &Wiring, clusters: &[(&str, &ClusterConfig)]) -> Result<()> {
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
    chip.check()?;
    wiring.check_clusters(chip, &modules)
}

/// The greatest magnitude of samples.
fn get_peak(samples: &[Complex64]) -> f64 {
    samples
        .iter()
        .map(Complex64::norm_sqr)
        .fold(0.0, f64::max)
        .sqrt()
}

fn get_level(levels: &[(String, usize)], name: &str) -> usize {
    levels
        .iter()
        .find(|(transmon, _)| transmon == name)
        .map_or(0, |(_, level)| *level)
}

/// A group's state at its last reading: the state its cell rests in before the first.
fn get_group_state(group: &Group, cell: &Cell) -> Dressed {
    group.state.clone().unwrap_or_else(|| {
        let populations = cell.get_resting_populations();
        Dressed::from_fn(populations.len(), populations.len(), |row, column| {
            if row == column {
                Complex64::new(populations[row], 0.0)
            } else {
                Complex64::ZERO
            }
        })
    })
}

/// The population of each dressed state of a density matrix, clipped to be a distribution.
fn get_populations(state: &Dressed) -> Vec<f64> {
    let populations: Vec<f64> = state
        .diagonal()
        .iter()
        .map(|value| value.re.max(0.0))
        .collect();
    let total: f64 = populations.iter().sum();
    populations
        .iter()
        .map(|population| population / total)
        .collect()
}

/// Draws a dressed state from populations, by its index.
fn draw(random: &mut SmallRng, populations: &[f64]) -> usize {
    let drawn: f64 = random.random();
    let mut cumulative = 0.0;
    for (index, population) in populations.iter().enumerate() {
        cumulative += population;
        if drawn < cumulative {
            return index;
        }
    }
    populations.len() - 1
}

/// Projects a density matrix onto the dressed states kept, and renormalises it, as a projective
/// measurement that finds them leaves a shot. One with no population in them, which a reading
/// cannot have found, is left as it was.
fn project(state: &mut Dressed, is_kept: impl Fn(usize) -> bool) {
    let size = state.nrows();
    let kept: Vec<bool> = (0..size).map(is_kept).collect();
    let total: f64 = (0..size)
        .filter(|index| kept[*index])
        .map(|index| state[(index, index)].re)
        .sum();
    if total <= 0.0 {
        return;
    }
    for row in 0..size {
        for column in 0..size {
            state[(row, column)] = if kept[row] && kept[column] {
                state[(row, column)] / total
            } else {
                Complex64::ZERO
            };
        }
    }
}

/// Projects a density matrix of the dressed states of a cell onto the levels that transmons of it
/// were read in: the elements among the states in which each is in its level are kept,
/// renormalised, and the others lost, so the transmons not read keep their coherences. A matrix
/// with no population in those states, which a reading cannot have found, is left as it was.
///
/// The projection is onto dressed states, the states a reading is drawn from: those of the
/// cell's Hamiltonian, so what it leaves does not move between them as the cell idles, and the
/// chance of the levels is what it keeps of the populations.
fn condition(cell: &Cell, state: &mut Dressed, read: &[(String, usize)]) {
    let modes: Vec<(usize, usize)> = read
        .iter()
        .filter_map(|(name, level)| Some((cell.get_mode(name)?, *level)))
        .collect();
    project(state, |index| {
        modes
            .iter()
            .all(|(mode, level)| cell.get_level(index, *mode) == *level)
    });
}

/// Keeps of a density matrix the dressed states that a state drawn from it is coherent with,
/// through others or not, and renormalises it: one of the mixtures it is the sum of, drawn by its
/// weight when the state is drawn from the populations. Over the shots that is the same
/// ensemble, and a shot plays only the states it holds: one, when a reading leaves no
/// superposition.
fn keep_coherent(state: &mut Dressed, drawn: usize) {
    let size = state.nrows();
    let mut kept = vec![false; size];
    kept[drawn] = true;
    let mut next = vec![drawn];
    while let Some(index) = next.pop() {
        for other in 0..size {
            if !kept[other] && state[(index, other)].norm() > LEAST_COHERENCE {
                kept[other] = true;
                next.push(other);
            }
        }
    }
    project(state, |index| kept[index]);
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

/// A tone after a mixer of a local oscillator at a frequency in Hz brings it down: the tone at
/// the difference of the frequencies, which may be negative, with half its amplitude.
fn get_mixed_down(tone: Tone, mixer_frequency: f64) -> Tone {
    Tone {
        envelope: tone.envelope.iter().map(|sample| sample / 2.0).collect(),
        frequency: tone.frequency - mixer_frequency,
        phase: (tone.phase - get_turns(mixer_frequency, tone.start)).rem_euclid(1.0),
        ..tone
    }
}

/// Plays the pulses of a stretch between readings on the state the first reading left, and gives
/// the state at the second. What the stretch does to each operator |k><l| of dressed states it is
/// played on is kept, and what it does to a density matrix is the sum of what it does to its
/// elements, but for coherences smaller than `LEAST_COHERENCE`. A phase common to its drive
/// tones only turns what it leaves, so that is kept without it, and turned by it when used.
///
/// A reading leaves few dressed states, so the repetitions of a program play each stretch on few
/// operators: on one, for each state its readings find that holds no superposition, and on each
/// once.
fn play_stretch(
    kept: &mut KeptCell,
    state: &Dressed,
    pulses: &[Pulse],
    from: i64,
    to: i64,
) -> Dressed {
    let binned = get_binned(&kept.cell, pulses);
    let pulses = &binned[..];
    let (key, references) = get_stretch_key(&kept.cell, pulses, from, to);
    let size = kept.cell.get_size();
    if (kept.stretches.len() >= MAX_STRETCHES && !kept.stretches.contains_key(&key))
        || kept.operators * size * size > MAX_STRETCH_ELEMENTS
    {
        kept.stretches.clear();
        kept.operators = 0;
    }
    // The common phases turn each dressed state by its excitations, of all modes or of each.
    let factors: Vec<Complex64> = (0..size)
        .map(|index| {
            let turns: f64 = references
                .iter()
                .map(|(group, phase)| {
                    let excitations = if *group == usize::MAX {
                        kept.cell.get_total(index)
                    } else {
                        kept.cell.get_level(index, *group)
                    };
                    phase * excitations as f64
                })
                .sum();
            Complex64::cis(TAU * turns)
        })
        .collect();
    // What they do to an element of what the stretch leaves of |k><l|.
    let get_turn = |(first, second): (usize, usize), row: usize, column: usize| {
        factors[first] * factors[second].conj() * factors[row].conj() * factors[column]
    };
    let elements: Vec<(usize, usize)> = (0..size)
        .flat_map(|row| (row..size).map(move |column| (row, column)))
        .filter(|(row, column)| {
            let value = state[(*row, *column)];
            if row == column {
                value.re > 0.0
            } else {
                value.norm() > LEAST_COHERENCE
            }
        })
        .collect();
    let stretch = kept.stretches.entry(key).or_default();
    let unplayed: Vec<(usize, usize)> = elements
        .iter()
        .copied()
        .filter(|element| !stretch.contains_key(element))
        .collect();
    if !unplayed.is_empty() {
        let dressed = kept.cell.get_dressed();
        let operators = States::from_fn(size * size, unplayed.len(), |element, column| {
            let (first, second) = unplayed[column];
            let value = dressed[(element / size, first)] * dressed[(element % size, second)];
            Complex64::new(value, 0.0)
        });
        let dressed = dressed.map(|value| Complex64::new(value, 0.0));
        let played = play_through(&mut kept.cell, &operators, pulses, from, to);
        for (column, element) in unplayed.iter().enumerate() {
            let bare = Dressed::from_fn(size, size, |row, other| {
                played[(row * size + other, column)]
            });
            let mut left = dressed.transpose() * bare * &dressed;
            for row in 0..size {
                for other in 0..size {
                    left[(row, other)] /= get_turn(*element, row, other);
                }
            }
            stretch.insert(*element, left);
        }
        kept.operators += unplayed.len();
    }
    // The sum over the elements, each operator turned by the common phases of its k and l, and
    // then each element of the sum by those of its own.
    let mut populations = Dressed::zeros(size, size);
    let mut coherences = Dressed::zeros(size, size);
    for (first, second) in elements {
        let weight = state[(first, second)] * factors[first] * factors[second].conj();
        let operator = &stretch[&(first, second)];
        let sum = if first == second {
            &mut populations
        } else {
            &mut coherences
        };
        for (sum, value) in sum.iter_mut().zip(operator.iter()) {
            *sum += weight * value;
        }
    }
    let mut left = populations + coherences.adjoint() + coherences;
    if !references.is_empty() {
        for row in 0..size {
            for other in 0..size {
                left[(row, other)] *= factors[row].conj() * factors[other];
            }
        }
    }
    let total: f64 = left.diagonal().iter().map(|value| value.re).sum();
    left / Complex64::new(total, 0.0)
}

/// Pulses with each drive line's phase against the line the cell's drives are reckoned from
/// rounded to the cell's bins, if it rounds the phases of flux pulses: the phase between two
/// lines runs on from shot to shot, as their carriers' frequencies differ, and the stretch is then
/// played once for each bin of it. A line's pulses keep their phases against each other, which
/// repeat each shot. In a cell whose modes each keep their excitations, each line is reckoned
/// from itself, and nothing changes.
fn get_binned<'a>(cell: &Cell, pulses: &[Pulse<'a>]) -> Vec<Pulse<'a>> {
    if cell.is_each_number_kept() {
        return pulses.to_vec();
    }
    let mut reference = None;
    let mut shifts: BTreeMap<usize, f64> = BTreeMap::new();
    pulses
        .iter()
        .map(|pulse| {
            if cell.is_coupler(pulse.mode) {
                return *pulse;
            }
            let reference = *reference.get_or_insert(pulse.phase);
            let shift = *shifts.entry(pulse.mode).or_insert_with(|| {
                let offset = (pulse.phase - reference).rem_euclid(1.0);
                cell.get_flux_phase(offset) - offset
            });
            Pulse {
                phase: pulse.phase + shift,
                ..*pulse
            }
        })
        .collect()
}

/// What decides what a stretch between readings does to each operator of dressed states: its
/// length, and its pulses, each from its start, with its phase on a drive line relative to a
/// phase common to them that only turns what it leaves. And those common phases: of all the
/// drive lines, by `usize::MAX`, or in a cell whose modes each keep their excitations, of each
/// mode's.
fn get_stretch_key(
    cell: &Cell,
    pulses: &[Pulse],
    from: i64,
    to: i64,
) -> (StretchKey, BTreeMap<usize, f64>) {
    let mut references: BTreeMap<usize, f64> = BTreeMap::new();
    let parts = pulses
        .iter()
        .map(|pulse| {
            let turns = if cell.is_coupler(pulse.mode) {
                cell.get_flux_phase(pulse.phase)
            } else {
                let group = if cell.is_each_number_kept() {
                    pulse.mode
                } else {
                    usize::MAX
                };
                pulse.phase - *references.entry(group).or_insert(pulse.phase)
            };
            let bins = (turns.rem_euclid(1.0) * STRETCH_PHASE_BINS).round() as u64
                % STRETCH_PHASE_BINS as u64;
            (
                pulse.mode,
                pulse.start - from,
                get_digest(pulse.envelope),
                pulse.frequency.round() as i64,
                bins,
            )
        })
        .collect();
    ((to - from, parts), references)
}

/// Plays pulses, in order of their starts, on states from a time to another, and gives them
/// then. A drive tone alone is played as one; pulses that overlap, and flux pulses, step by
/// step.
fn play_through(cell: &mut Cell, states: &States, pulses: &[Pulse], from: i64, to: i64) -> States {
    let mut states = states.clone();
    let mut now = from;
    let mut index = 0;
    while index < pulses.len() {
        let start = pulses[index].start;
        let mut stop = pulses[index].get_stop();
        let mut last = index + 1;
        while last < pulses.len() && pulses[last].start < stop {
            stop = stop.max(pulses[last].get_stop());
            last += 1;
        }
        let cluster = &pulses[index..last];
        states = cell.idle(&states, start - now);
        states = if cluster.len() == 1 && !cell.is_coupler(cluster[0].mode) {
            cell.play_tone(&states, &cluster[0])
        } else {
            cell.play_stepped(&states, cluster, start, stop)
        };
        now = stop;
        index = last;
    }
    cell.idle(&states, to - now)
}

/// The tones of an output at the chip, scaled by the cable's gain.
fn get_scaled(tones: Vec<Tone>, connector: &Connector) -> Vec<Tone> {
    let gain = connector.get_amplitude_gain();
    tones
        .into_iter()
        .map(|tone| Tone {
            envelope: tone.envelope.iter().map(|sample| sample * gain).collect(),
            ..tone
        })
        .collect()
}

/// A tone cut to what is played of it from `from` until `to`, without its silence: its start,
/// samples, frequency and phase at its start.
type Cut = (i64, Vec<Complex64>, f64, f64);

/// The tones of a line cut to what is played of them from `from` until `to`, each its phase
/// at its start: on a drive line, by how far it leads a frame that turns at a frequency.
fn get_cut(tones: &[Tone], from: i64, to: i64, frame: Option<f64>) -> Vec<Cut> {
    let mut cut = Vec::new();
    for tone in tones {
        let Some((start, envelope)) = get_played(tone, from) else {
            continue;
        };
        let start = start.min(to);
        let envelope = &envelope[..envelope.len().min((to - start) as usize)];
        if envelope.is_empty() {
            continue;
        }
        let phase = tone.phase + get_turns(tone.frequency, start - tone.start)
            - frame.map_or(0.0, |frame| get_turns(frame, start));
        cut.push((start, envelope.to_vec(), tone.frequency, phase));
    }
    cut
}

/// The pulses of cut tones on lines of a cell, by their modes, in order of their starts.
fn get_pulses(played: &mut [(usize, Cut)]) -> Vec<Pulse<'_>> {
    played.sort_by_key(|(_, (start, ..))| *start);
    played
        .iter()
        .map(|(mode, (start, envelope, frequency, phase))| Pulse {
            mode: *mode,
            start: *start,
            envelope,
            frequency: *frequency,
            phase: *phase,
        })
        .collect()
}

/// What of a tone is played from a time on, without the silence before and after it: when it
/// starts, and its samples. None if nothing is.
fn get_played(tone: &Tone, from: i64) -> Option<(i64, &[Complex64])> {
    let skipped = (from - tone.start).clamp(0, tone.envelope.len() as i64) as usize;
    let samples = &tone.envelope[skipped..];
    let first = samples
        .iter()
        .position(|sample| *sample != Complex64::ZERO)?;
    let last = samples
        .iter()
        .rposition(|sample| *sample != Complex64::ZERO)?;
    Some((
        tone.start + (skipped + first) as i64,
        &samples[first..=last],
    ))
}

#[cfg(test)]
pub(crate) mod tests {
    use std::path::Path;

    use rfqontrol_emulator::qblox::ModuleType;

    use super::*;
    use crate::cell::Populations;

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
