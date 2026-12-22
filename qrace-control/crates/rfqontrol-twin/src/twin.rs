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

use crate::cell::{Cell, LEVELS, Populations, Pulse, get_digest};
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
    pub cluster: ClusterEmulator,
    /// Each SPI rack the wiring biases a coupler from, by name.
    pub racks: BTreeMap<String, Arc<TcpRackEmulator>>,
}

/// The transmons played together in a run, and the couplers that join them: their populations
/// at their last reading, which leaves them in the dressed state it drew, and the levels each
/// reading drew.
struct Group {
    transmons: Vec<String>,
    couplers: Vec<String>,
    populations: Option<Populations>,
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
}

impl Run {
    fn add_error(&mut self, error: &Error) {
        let message = format!("rfqontrol-twin: {error}");
        if !self.errors.contains(&message) {
            self.errors.push(message);
        }
    }
}

/// A chip wired to an emulated cluster, and to SPI racks.
///
/// A run starts the chip in its ground state, its couplers at the currents of their biases.
/// Each acquisition on a feedline's input reads the transmons on it that its tones probe: they
/// are played up to its start with the transmons a coupler joins them to, one dressed state of
/// them all is drawn from their populations, and the readout comes back through their
/// resonators in the levels it has them in. The shot is left in that state, as a measurement
/// leaves it: the transmons read in the levels they were found in, and the others in levels
/// drawn from their distribution given those, so that a transmon read later keeps its
/// correlation with those read before. Between readings the twin keeps populations of dressed
/// states, not their coherences, so this is what keeping the others' distribution gives, and
/// over the shots it is the mixture a measurement leaves the ensemble in; a superposition of a
/// transmon left unread does not outlast a reading of the transmons it is played with.
/// Transmons that a coupler joins are played together: by a coupler whose flux line plays in
/// the run, and by a parked coupler between two driven ones.
pub struct Twin {
    chip: TwinChip,
    wiring: Wiring,
    /// The wiring's feedlines, shared so that a reading can go through them as the twin changes.
    feedlines: Arc<[Feedline]>,
    racks: BTreeMap<String, SpiRack>,
    resonators: BTreeMap<String, DressedResonator>,
    run: Run,
    /// Drawn on from run to run, so that runs draw apart as on a chip.
    random: SmallRng,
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
        if let Some(slot) = config.modules.keys().find(|slot| !SLOTS.contains(*slot)) {
            return Err(Error::new(format!(
                "the cluster has a module in slot {slot}; a cluster's slots are 1 to 20"
            )));
        }
        chip.check()?;
        wiring.check(&chip, cluster, &config.modules)?;
        let modules = racks
            .iter()
            .map(|(name, rack)| (name.clone(), rack.modules.clone()))
            .collect();
        wiring.check_biases(&modules)?;
        let random = match chip.noise_seed {
            Some(seed) => SmallRng::seed_from_u64(seed),
            None => SmallRng::from_os_rng(),
        };
        let mut twin = Self {
            chip: TwinChip::new(chip),
            feedlines: wiring.feedlines.clone().into(),
            wiring,
            racks,
            resonators: BTreeMap::new(),
            run: Run::default(),
            random,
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
        chip.check()?;
        wiring.check(&chip, cluster, &config.modules)?;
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
        let twin = Self::new(chip, wiring, cluster, config, racks)?;
        let emulator = ClusterEmulator::start(config)
            .map_err(|error| Error::listening(format!("the cluster cannot listen: {error}")))?;
        emulator.set_link(Box::new(twin));
        Ok(Emulators {
            cluster: emulator,
            racks: emulators,
        })
    }

    /// Takes the current of each coupler's bias from its rack.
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
            get_level(levels, name)
        } else if time < group.time {
            let readings = self.run.readings.get(name);
            let before = readings.and_then(|levels| levels.range(..time).next_back());
            before.map_or(0, |(_, level)| *level)
        } else {
            let levels = self.read_group(outputs, index, time)?;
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
                && outputs.is_played(line.port.get_port(), 0, i64::MAX)
            {
                self.run.active.insert(coupler.clone());
                is_changed = true;
            }
        }
        for (transmon, drive) in &self.wiring.drives {
            if !self.run.driven.contains(transmon)
                && outputs.is_played(drive.get_port(), 0, i64::MAX)
            {
                self.run.driven.insert(transmon.clone());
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
                populations: None,
                time: 0,
                levels: BTreeMap::new(),
            })
            .collect();
    }

    /// Reads a group at a time: plays it there, again through the readings it had in another
    /// group, each leaving it in the levels it found, and draws one of its dressed states, which
    /// it is left in. Gives each transmon's level in that state.
    fn read_group(
        &mut self,
        outputs: &dyn Outputs,
        index: usize,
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
        }
        let group = &mut self.run.groups[index];
        group.replayed.retain(|replayed| *replayed > time);
        self.play_group(outputs, index, time)?;
        self.condition_on_readings(index, time)?;
        let group = &self.run.groups[index];
        let populations = group.populations.as_ref().expect("the group is played");
        let drawn = draw(&mut self.random, populations);
        let kept = self
            .chip
            .get_cell(&group.transmons, &group.couplers, &self.run.active)?;
        let levels: Vec<(String, usize)> = kept
            .cell
            .get_levels(drawn)
            .into_iter()
            .map(|(name, level)| (name.to_owned(), level))
            .collect();
        let group = &mut self.run.groups[index];
        group.levels.insert(time, levels.clone());
        group.populations = Some(Populations::from_fn(kept.cell.get_size(), 1, |row, _| {
            f64::from(u8::from(row == drawn))
        }));
        Ok(levels)
    }

    /// Gives a group's populations the levels its transmons were read in at a time, in the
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

    /// Gives a group's populations the levels some of its transmons were read in, at the time it
    /// was last played to.
    fn condition(&mut self, index: usize, read: &[(String, usize)]) -> Result<()> {
        let group = &self.run.groups[index];
        if read.is_empty() || group.populations.is_none() {
            return Ok(());
        }
        let kept = self
            .chip
            .get_cell(&group.transmons, &group.couplers, &self.run.active)?;
        if let Some(populations) = &mut self.run.groups[index].populations {
            condition(&kept.cell, populations, read);
        }
        Ok(())
    }

    /// Plays a group from its last reading to a time.
    fn play_group(&mut self, outputs: &dyn Outputs, index: usize, time: i64) -> Result<()> {
        let group = &self.run.groups[index];
        let from = group.time;
        let lines = self.get_lines(outputs, &group.transmons, &group.couplers, from, time);
        let kept = self
            .chip
            .get_cell(&group.transmons, &group.couplers, &self.run.active)?;
        let size = kept.cell.get_size();
        let before = group_populations(group, size);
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
        let populations = play_stretch(kept, &before, &pulses, from, time);
        let group = &mut self.run.groups[index];
        group.populations = Some(populations);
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
        for name in transmons {
            let Some(drive) = self.wiring.drives.get(name) else {
                continue;
            };
            let mut tones = get_scaled(outputs.get_tones(drive.get_port(), start, stop), drive);
            if chip.transmons[name].phase_direction == PhaseDirection::Behind {
                for tone in &mut tones {
                    tone.phase = (tone.phase - 2.0 * tone.set_phase).rem_euclid(1.0);
                }
            }
            lines.push((name.clone(), tones, false));
        }
        for name in couplers {
            let Some(line) = self.wiring.fluxes.get(name) else {
                continue;
            };
            let tones = get_scaled(
                outputs.get_tones(line.port.get_port(), start, stop),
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
        self.run = Run::default();
        if let Err(error) = self.take_currents() {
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
        if self.run.silenced.contains(&input) {
            return Vec::new();
        }
        let mut arriving = Vec::new();
        let feedlines = Arc::clone(&self.feedlines);
        for line in feedlines.iter() {
            if line.sink.get_port() != input {
                continue;
            }
            let sent = outputs.get_tones(
                line.source.get_port(),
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
            .find(|line| line.sink.get_port() == input);
        line.map_or(0.0, |line| line.noise * NOISE_INTEGRATION.sqrt())
    }

    fn draw_normal(&mut self) -> Complex64 {
        self.get_normal()
    }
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

/// A group's populations at its last reading: in its ground state before the first.
fn group_populations(group: &Group, size: usize) -> Populations {
    group.populations.clone().unwrap_or_else(|| {
        let mut ground = Populations::zeros(size, 1);
        ground[(0, 0)] = 1.0;
        ground
    })
}

/// Draws a dressed state from populations, by its index.
fn draw(random: &mut SmallRng, populations: &Populations) -> usize {
    let drawn: f64 = random.random();
    let mut cumulative = 0.0;
    for (index, population) in populations.column(0).iter().enumerate() {
        cumulative += population;
        if drawn < cumulative {
            return index;
        }
    }
    populations.nrows() - 1
}

/// Gives populations of the dressed states of a cell the levels that transmons of it were read
/// in, as a projective measurement leaves a shot: the states in which each is in its level keep
/// their populations, renormalised, and the others lose theirs. Populations in none of those
/// states, which a reading cannot have drawn, are left as they were.
fn condition(cell: &Cell, populations: &mut Populations, read: &[(String, usize)]) {
    let modes: Vec<(usize, usize)> = read
        .iter()
        .filter_map(|(name, level)| Some((cell.get_mode(name)?, *level)))
        .collect();
    let is_kept = |index: usize| {
        modes
            .iter()
            .all(|(mode, level)| cell.get_level(index, *mode) == *level)
    };
    let total: f64 = (0..populations.nrows())
        .filter(|index| is_kept(*index))
        .map(|index| populations[(index, 0)])
        .sum();
    if total <= 0.0 {
        return;
    }
    for index in 0..populations.nrows() {
        populations[(index, 0)] = if is_kept(index) {
            populations[(index, 0)] / total
        } else {
            0.0
        };
    }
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

/// Plays the pulses of a stretch between readings on the mixture of dressed states the first
/// reading left, and gives the populations at the second. What the stretch does to each dressed
/// state it is played on is kept, and what it does to a mixture is the sum of what it does to
/// its states, weighed by their populations.
///
/// A reading leaves one dressed state, so the repetitions of a program play each stretch on one
/// of the few states its readings find, and each of those is played once.
fn play_stretch(
    kept: &mut KeptCell,
    populations: &Populations,
    pulses: &[Pulse],
    from: i64,
    to: i64,
) -> Populations {
    let key = get_stretch_key(&kept.cell, pulses, from, to);
    let size = kept.cell.get_size();
    if kept.stretches.len() >= MAX_STRETCHES && !kept.stretches.contains_key(&key) {
        kept.stretches.clear();
    }
    let stretch = kept.stretches.entry(key).or_default();
    let mixed: Vec<usize> = (0..size)
        .filter(|index| populations[(*index, 0)] > 0.0)
        .collect();
    let unplayed: Vec<usize> = mixed
        .iter()
        .copied()
        .filter(|index| !stretch.contains_key(index))
        .collect();
    if !unplayed.is_empty() {
        let dressed = Populations::from_fn(size, unplayed.len(), |row, column| {
            f64::from(u8::from(row == unplayed[column]))
        });
        let mixture = kept.cell.get_mixture(&dressed);
        let played = play_through(&mut kept.cell, &mixture, pulses, from, to);
        for (column, index) in unplayed.iter().enumerate() {
            stretch.insert(*index, played.column(column).iter().copied().collect());
        }
    }
    let mut read = Populations::zeros(size, 1);
    for index in mixed {
        let weight = populations[(index, 0)];
        for (row, population) in stretch[&index].iter().enumerate() {
            read[(row, 0)] += weight * population;
        }
    }
    let total = read.sum();
    read /= total;
    read
}

/// What decides what a stretch between readings does to each dressed state: its length, and
/// its pulses, each from its start, with its phase on a drive line relative to the others that
/// a common phase leaves the populations as they are.
fn get_stretch_key(cell: &Cell, pulses: &[Pulse], from: i64, to: i64) -> StretchKey {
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
    (to - from, parts)
}

/// Plays pulses, in order of their starts, on states from a time to another, and gives their
/// populations then. A drive tone alone is played as one; pulses that overlap, and flux
/// pulses, step by step.
fn play_through(
    cell: &mut Cell,
    states: &DMatrix<Complex64>,
    pulses: &[Pulse],
    from: i64,
    to: i64,
) -> Populations {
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
    states = cell.idle(&states, to - now);
    cell.get_populations(&states)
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
    use super::*;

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
        play_through(cell, &mixture, &pulses, from, to)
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
                    populations = play_through(&mut cell, &mixture, &pulses, time, read);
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
        let populations = play_through(cell, &mixture, pulses, 0, 100);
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

    #[test]
    fn a_stretch_is_played_once_on_each_dressed_state_it_finds() {
        let mut kept = KeptCell {
            cell: get_pair_cell(true),
            stretches: std::collections::HashMap::new(),
        };
        let size = kept.cell.get_size();
        let half = vec![Complex64::new(0.25, 0.0); 40];
        let pulses = [get_drive(&half, 0.0)];
        let mut ground = Populations::zeros(size, 1);
        ground[(0, 0)] = 1.0;
        let first = play_stretch(&mut kept, &ground, &pulses, 0, 100);
        let mixture = kept.cell.get_mixture(&ground);
        assert_eq!(
            first,
            play_through(&mut kept.cell, &mixture, &pulses, 0, 100)
        );
        // Played again on the state it was played on: what it left, without playing it again.
        assert_eq!(play_stretch(&mut kept, &ground, &pulses, 0, 100), first);
        let played: Vec<usize> = kept
            .stretches
            .values()
            .next()
            .unwrap()
            .keys()
            .copied()
            .collect();
        assert_eq!(played, [0]);
        // On a mixture: the sum of what it does to each state, playing it only on the new one.
        let mut mixed = Populations::zeros(size, 1);
        (mixed[(0, 0)], mixed[(1, 0)]) = (0.9, 0.1);
        let read = play_stretch(&mut kept, &mixed, &pulses, 0, 100);
        let mixture = kept.cell.get_mixture(&mixed);
        let through = play_through(&mut kept.cell, &mixture, &pulses, 0, 100);
        assert!((read - through).amax() < 1e-12);
        let played: Vec<usize> = kept
            .stretches
            .values()
            .next()
            .unwrap()
            .keys()
            .copied()
            .collect();
        assert_eq!(played, [0, 1]);
    }

    #[test]
    fn a_reading_leaves_the_levels_it_read_and_those_they_are_found_with() {
        let cell = get_pair_cell(false);
        let size = cell.get_size();
        let index = |levels: [usize; 2]| {
            (0..size)
                .find(|index| {
                    let found = cell.get_levels(*index);
                    found[0].1 == levels[0] && found[1].1 == levels[1]
                })
                .unwrap()
        };
        // Half in |00> and half in |11>.
        let mut populations = Populations::zeros(size, 1);
        populations[(index([0, 0]), 0)] = 0.5;
        populations[(index([1, 1]), 0)] = 0.5;
        let names: Vec<String> = cell
            .get_levels(0)
            .iter()
            .map(|(name, _)| (*name).to_owned())
            .collect();
        let mut read = populations.clone();
        condition(&cell, &mut read, &[(names[0].clone(), 1)]);
        assert_eq!(read[(index([1, 1]), 0)], 1.0);
        assert_eq!(read.sum(), 1.0);
        // A level none of the states has leaves them as they were.
        let mut read = populations.clone();
        condition(
            &cell,
            &mut read,
            &[(names[0].clone(), 1), (names[1].clone(), 0)],
        );
        assert_eq!(read, populations);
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
