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

//! The chip behind an emulated cluster: what reaches each input of the cluster, given what its
//! outputs played.

use std::collections::BTreeMap;
use std::f64::consts::TAU;

use num_complex::Complex64;
use rand::rngs::SmallRng;
use rand::{Rng, SeedableRng};
use rfqontrol_emulator::qblox::link::get_turns;
use rfqontrol_emulator::qblox::{ClusterConfig, ClusterEmulator, Link, Outputs, Port, Tone};

use crate::cell::{Cell, LEVELS};
use crate::config::{Chip, PhaseDirection};
use crate::resonator::get_transmission;
use crate::wiring::{Connector, Feedline, Wiring};
use crate::{Error, Result};

/// The integration over which the noise of a feedline is given, in ns.
const NOISE_INTEGRATION: f64 = 1000.0;

/// A transmon through a run: its populations at its last reading, and the level each reading
/// found, by its time.
struct Reader {
    cell: Cell,
    populations: [f64; LEVELS],
    time: i64,
    readings: BTreeMap<i64, usize>,
}

/// A chip wired to one emulated cluster.
///
/// A run starts the chip in its ground state. Each acquisition on a feedline's input reads the
/// transmons on it: they are played up to its start, a level is drawn for each from their
/// populations, and the readout comes back through their resonators as those levels leave them.
/// A reading clears the coherences, as a measurement does to the ensemble.
pub struct Twin {
    chip: Chip,
    wiring: Wiring,
    readers: BTreeMap<String, Reader>,
    cells: BTreeMap<String, Cell>,
    random: SmallRng,
}

impl Twin {
    /// Wires a chip to the cluster of a name, with modules in the slots given.
    ///
    /// # Errors
    ///
    /// The chip or the wiring is refused, or they do not match each other or the cluster.
    pub fn new(chip: Chip, wiring: Wiring, cluster: &str, config: &ClusterConfig) -> Result<Self> {
        chip.check()?;
        wiring.check(&chip, cluster, &config.modules)?;
        let random = match chip.noise_seed {
            Some(seed) => SmallRng::seed_from_u64(seed),
            None => SmallRng::from_os_rng(),
        };
        let cells = chip
            .transmons
            .iter()
            .map(|(name, transmon)| (name.clone(), Cell::new(transmon)))
            .collect();
        Ok(Self {
            chip,
            wiring,
            readers: BTreeMap::new(),
            cells,
            random,
        })
    }

    /// Starts an emulated cluster with the chip behind it.
    ///
    /// # Errors
    ///
    /// The twin is refused, as [`Twin::new`] refuses it, or the cluster cannot listen.
    pub fn start(
        chip: Chip,
        wiring: Wiring,
        cluster: &str,
        config: &ClusterConfig,
    ) -> Result<ClusterEmulator> {
        let twin = Self::new(chip, wiring, cluster, config)?;
        let emulator = ClusterEmulator::start(config)
            .map_err(|error| Error::new(format!("the cluster cannot listen: {error}")))?;
        emulator.set_link(Box::new(twin));
        Ok(emulator)
    }

    /// Reads a transmon at a time: the level it is found in. A time read before gives the
    /// level it found; one before the last reading, which a run does not ask for, the level of
    /// the reading before it.
    fn read(&mut self, outputs: &dyn Outputs, name: &str, time: i64) -> usize {
        let mut reader = self.readers.remove(name).unwrap_or_else(|| Reader {
            cell: self
                .cells
                .remove(name)
                .expect("a transmon of the chip has a cell"),
            populations: [1.0, 0.0, 0.0],
            time: 0,
            readings: BTreeMap::new(),
        });
        let level = match reader.readings.get(&time) {
            Some(level) => *level,
            None if time < reader.time => {
                let before = reader.readings.range(..time).next_back();
                before.map_or(0, |(_, level)| *level)
            }
            None => {
                let populations = self.play(outputs, name, &mut reader, time);
                let level = self.draw(&populations);
                reader.populations = populations;
                reader.time = time;
                reader.readings.insert(time, level);
                level
            }
        };
        self.readers.insert(name.to_owned(), reader);
        level
    }

    /// Plays what the drive line of a transmon carried from its last reading to a time, and
    /// gives its populations then.
    fn play(
        &self,
        outputs: &dyn Outputs,
        name: &str,
        reader: &mut Reader,
        time: i64,
    ) -> [f64; LEVELS] {
        let transmon = self.chip.transmons[name];
        let mut tones = match self.wiring.drives.get(name) {
            Some(drive) => get_scaled(
                outputs.get_tones(drive.get_port(), reader.time, time),
                drive,
            ),
            None => Vec::new(),
        };
        if transmon.phase_direction == PhaseDirection::Behind {
            for tone in &mut tones {
                tone.phase = (tone.phase - 2.0 * tone.set_phase).rem_euclid(1.0);
            }
        }
        let from = reader.time;
        play_tones(&mut reader.cell, &reader.populations, &tones, from, time)
    }

    fn draw(&mut self, populations: &[f64; LEVELS]) -> usize {
        let drawn: f64 = self.random.random();
        let mut cumulative = 0.0;
        for (level, population) in populations.iter().enumerate() {
            cumulative += population;
            if drawn < cumulative {
                return level;
            }
        }
        LEVELS - 1
    }

    /// What comes back to a feedline's input of what its output sent, from `start` until
    /// `stop`, its transmons in their levels, with its noise.
    fn get_passed(
        &mut self,
        outputs: &dyn Outputs,
        line: &Feedline,
        levels: &[usize],
        start: i64,
        stop: i64,
    ) -> Vec<Tone> {
        let resonators: Vec<_> = line
            .transmons
            .iter()
            .map(|name| self.chip.resonators[name])
            .collect();
        let sent = outputs.get_tones(
            line.source.get_port(),
            start - line.delay,
            stop - line.delay,
        );
        let source = line.source.get_amplitude_gain();
        let sink = line.sink.get_amplitude_gain();
        let mut passed: Vec<Tone> = sent
            .into_iter()
            .map(|tone| {
                // A pulse is mostly runs of equal samples: each run's transmission is worked
                // out once.
                let mut last: Option<(Complex64, Complex64)> = None;
                let envelope = tone.envelope.iter().map(|sample| {
                    let at_chip = sample * source;
                    let factor = match last {
                        Some((before, factor)) if before == at_chip => factor,
                        _ => {
                            let amplitude = at_chip.norm();
                            let factor = resonators
                                .iter()
                                .zip(levels)
                                .map(|(resonator, level)| {
                                    get_transmission(resonator, tone.frequency, *level, amplitude)
                                })
                                .product();
                            last = Some((at_chip, factor));
                            factor
                        }
                    };
                    at_chip * factor * sink
                });
                Tone {
                    start: tone.start + line.delay,
                    envelope: envelope.collect(),
                    ..tone
                }
            })
            .collect();
        if line.noise > 0.0 && stop > start {
            let deviation = line.noise * NOISE_INTEGRATION.sqrt();
            let envelope = (start..stop)
                .map(|_| self.get_normal() * deviation)
                .collect();
            passed.push(Tone {
                start,
                envelope,
                frequency: 0.0,
                phase: 0.0,
                set_phase: 0.0,
            });
        }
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
        for (name, reader) in std::mem::take(&mut self.readers) {
            self.cells.insert(name, reader.cell);
        }
    }

    fn get_arriving(
        &mut self,
        outputs: &dyn Outputs,
        input: Port,
        start: i64,
        stop: i64,
    ) -> Vec<Tone> {
        let lines: Vec<Feedline> = self
            .wiring
            .feedlines
            .iter()
            .filter(|line| line.sink.get_port() == input)
            .cloned()
            .collect();
        let mut arriving = Vec::new();
        for line in lines {
            let levels: Vec<usize> = line
                .transmons
                .iter()
                .map(|name| self.read(outputs, name, start))
                .collect();
            arriving.extend(self.get_passed(outputs, &line, &levels, start, stop));
        }
        arriving
    }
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

/// Plays tones on a transmon from a time, its populations then, to another, and gives its
/// populations at that. A tone's phase is the turns its carrier has made at its start; one that
/// overlaps the tone before it is played after it.
fn play_tones(
    cell: &mut Cell,
    populations: &[f64; LEVELS],
    tones: &[Tone],
    from: i64,
    to: i64,
) -> [f64; LEVELS] {
    let mut tones: Vec<&Tone> = tones.iter().collect();
    tones.sort_by_key(|tone| tone.start);
    let mut state = Cell::get_mixture(populations);
    let mut now = from;
    for tone in tones {
        let Some((start, envelope)) = get_played(tone, now) else {
            continue;
        };
        let start = start.min(to);
        let envelope = &envelope[..envelope.len().min((to - start) as usize)];
        if envelope.is_empty() {
            continue;
        }
        let phase = tone.phase + get_turns(tone.frequency, start - tone.start)
            - get_turns(cell.get_frame_frequency(), start);
        state = cell.idle(&state, start - now);
        state = cell.play_tone(&state, envelope, tone.frequency, phase);
        now = start + envelope.len() as i64;
    }
    state = cell.idle(&state, to - now);
    Cell::get_populations(&state)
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
mod tests {
    use super::*;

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
                let mut cell = Cell::new(&transmon);
                let mut populations = [1.0, 0.0, 0.0];
                let mut time = 0;
                for reading in case["populations"].as_array().unwrap() {
                    let read = reading[0].as_i64().unwrap();
                    populations = play_tones(&mut cell, &populations, &tones, time, read);
                    time = read;
                    for (level, expected) in reading[1].as_array().unwrap().iter().enumerate() {
                        let expected = expected.as_f64().unwrap();
                        assert!(
                            (populations[level] - expected).abs() < TOLERANCE,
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
        let resonator = serde_json::from_value(fixture["resonator"].clone()).unwrap();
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
