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
// Modified from tergite_twin/chip/twin_chip.py of tergite-twin,
// (C) Copyright Chalmers Next Labs AB 2026, licensed under the Apache License, Version 2.0.

//! The chip with its couplers parked: its transmons, its resonators, and the cells its
//! transmons are played in.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::f64::consts::TAU;

use nalgebra::DMatrix;
use num_complex::Complex64;

use crate::Result;
use crate::cell::{Cell, LEVELS, get_parked_energies, get_static_energies};
use crate::config::{Chip, Transmon};
use crate::flux::get_coupler_frequency;
use crate::resonator::{DressedResonator, ParkedCoupler, get_dressed_resonator};

/// What each stretch between readings does to the dressed states of a cell it was played on, by
/// what decides it.
pub(crate) type Stretches = HashMap<StretchKey, Stretch>;

/// What a stretch between readings does to the operators |k><l| of dressed states of a cell, k
/// not after l, it was played on: the operator it leaves of each, in the dressed basis, its drive
/// tones' common phase taken off. A density matrix is played as the sum of what it does to its
/// elements.
pub(crate) type Stretch = HashMap<(usize, usize), DMatrix<Complex64>>;
/// Its length, and each pulse's line, start, the digest of its samples, frequency and phase.
pub(crate) type StretchKey = (i64, Vec<(usize, i64, [u64; 2], i64, u64)>);

/// What tells a cell apart.
#[derive(Clone, PartialEq, Eq, Hash)]
struct CellKey {
    transmons: Vec<String>,
    /// The couplers whose flux lines play, which are modes of the cell.
    played: Vec<String>,
    /// The couplers parked between its transmons.
    statics: Vec<String>,
    /// The couplers parked anywhere, which move its transmons.
    parked: Vec<String>,
}

/// A cell, and the stretches it has played.
pub(crate) struct KeptCell {
    pub(crate) cell: Cell,
    pub(crate) stretches: Stretches,
    /// How many operators the stretches keep in all.
    pub(crate) operators: usize,
}

/// A chip, and what its couplers' biases and flux lines hold.
pub(crate) struct TwinChip {
    chip: Chip,
    /// Each transmon's frequency as the chip's file gives it, before it drifts.
    frequencies: BTreeMap<String, f64>,
    currents: BTreeMap<String, f64>,
    /// The constant amplitude that each coupler's flux line holds.
    flux_line_offsets: BTreeMap<String, f64>,
    cells: HashMap<CellKey, KeptCell>,
    parked: HashMap<(String, u64), [[f64; LEVELS]; LEVELS]>,
}

impl TwinChip {
    pub(crate) fn new(chip: Chip) -> Self {
        Self {
            frequencies: chip
                .transmons
                .iter()
                .map(|(name, transmon)| (name.clone(), transmon.frequency))
                .collect(),
            chip,
            currents: BTreeMap::new(),
            flux_line_offsets: BTreeMap::new(),
            cells: HashMap::new(),
            parked: HashMap::new(),
        }
    }

    pub(crate) fn get_chip(&self) -> &Chip {
        &self.chip
    }

    /// Sets the DC current through a coupler's bias, in amperes, which moves its flux; its
    /// frequency moves with it, and so do those of its transmons and their resonators. Whether
    /// it changed.
    pub(crate) fn set_current(&mut self, coupler: &str, current: f64) -> bool {
        let before = self.currents.insert(coupler.to_owned(), current);
        let is_changed = before.unwrap_or(0.0) != current;
        if is_changed {
            self.cells.clear();
        }
        is_changed
    }

    /// Sets the constant amplitude that a coupler's flux line holds, which moves its flux as a
    /// current does. Whether it changed.
    pub(crate) fn set_flux_line_offset(&mut self, coupler: &str, amplitude: f64) -> bool {
        let before = self.flux_line_offsets.insert(coupler.to_owned(), amplitude);
        let is_changed = before.unwrap_or(0.0) != amplitude;
        if is_changed {
            self.cells.clear();
        }
        is_changed
    }

    /// Moves a transmon's frequency by an offset from the one the chip's file gives it, as it
    /// drifts; its cells are made again. Whether it changed.
    pub(crate) fn set_drift(&mut self, transmon: &str, offset: f64) -> bool {
        let frequency = self.frequencies[transmon] + offset;
        let kept = self
            .chip
            .transmons
            .get_mut(transmon)
            .expect("the transmon is on the chip");
        let is_changed = kept.frequency != frequency;
        if is_changed {
            kept.frequency = frequency;
            self.cells.clear();
            self.parked.clear();
        }
        is_changed
    }

    /// The transmons joined by the linking couplers, each group with its linking couplers, in
    /// the order of the transmons.
    pub(crate) fn get_groups(&self, links: &BTreeSet<String>) -> Vec<(Vec<String>, Vec<String>)> {
        let names: Vec<&String> = self.chip.transmons.keys().collect();
        let group_of = self.join_linked(&names, links);
        let mut groups: Vec<(Vec<String>, Vec<String>)> = Vec::new();
        let mut seen = Vec::new();
        for group in &group_of {
            if seen.contains(group) {
                continue;
            }
            seen.push(*group);
            let members: Vec<String> = (0..names.len())
                .filter(|other| group_of[*other] == *group)
                .map(|other| names[other].clone())
                .collect();
            let joining = links
                .iter()
                .filter(|link| members.contains(&self.chip.couplers[*link].transmons[0]))
                .cloned()
                .collect();
            groups.push((members, joining));
        }
        groups
    }

    /// A number for the group of each transmon, the same for those that linking couplers join.
    fn join_linked(&self, names: &[&String], links: &BTreeSet<String>) -> Vec<usize> {
        let mut group_of: Vec<usize> = (0..names.len()).collect();
        let find_index = |name: &String| names.iter().position(|other| *other == name);
        for link in links {
            let [first, second] = &self.chip.couplers[link].transmons;
            let (Some(first), Some(second)) = (find_index(first), find_index(second)) else {
                continue;
            };
            let (keep, merge) = (group_of[first], group_of[second]);
            for group in &mut group_of {
                if *group == merge {
                    *group = keep;
                }
            }
        }
        group_of
    }

    /// The cell of transmons, of the couplers that join them those whose flux lines play its
    /// modes and the rest static.
    pub(crate) fn get_cell(
        &mut self,
        transmons: &[String],
        couplers: &[String],
        active: &BTreeSet<String>,
    ) -> Result<&mut KeptCell> {
        let key = self.get_cell_key(transmons, couplers, active);
        if !self.cells.contains_key(&key) {
            let cell = self.get_new_cell(&key)?;
            let kept = KeptCell {
                cell,
                stretches: HashMap::new(),
                operators: 0,
            };
            self.cells.insert(key.clone(), kept);
        }
        Ok(self.cells.get_mut(&key).expect("the cell was just kept"))
    }

    /// What a cell is kept by: its transmons, which of its couplers play and which are static, and
    /// the couplers of the chip that are parked.
    fn get_cell_key(
        &self,
        transmons: &[String],
        couplers: &[String],
        active: &BTreeSet<String>,
    ) -> CellKey {
        let played = couplers
            .iter()
            .filter(|name| active.contains(*name))
            .cloned()
            .collect();
        let statics = couplers
            .iter()
            .filter(|name| !active.contains(*name))
            .cloned()
            .collect();
        let parked = self
            .chip
            .couplers
            .keys()
            .filter(|name| !active.contains(*name))
            .cloned()
            .collect();
        CellKey {
            transmons: transmons.to_vec(),
            played,
            statics,
            parked,
        }
    }

    /// The cell of a key, as the chip is now.
    fn get_new_cell(&mut self, key: &CellKey) -> Result<Cell> {
        let mut transmons = Vec::new();
        for name in &key.transmons {
            transmons.push((name.clone(), self.get_shifted(name, &key.parked)?));
        }
        let mut couplers = Vec::new();
        for name in &key.played {
            let coupler = self.chip.couplers[name].clone();
            couplers.push((name.clone(), coupler, self.get_flux(name)));
        }
        let mut statics = Vec::new();
        for name in &key.statics {
            let parked = self.get_parked_energies(name, None)?;
            let pair = self.chip.couplers[name].transmons.clone();
            statics.push((pair, get_static_energies(&parked)));
        }
        let mut cell = Cell::new(&transmons, &couplers, &statics)?;
        cell.set_flux_bins(self.chip.flux_phase_bins);
        Ok(cell)
    }

    /// A transmon's resonator as the transmon and its parked couplers leave it, a coupler
    /// whose flux line plays as it is between its pulses.
    pub(crate) fn get_resonator(&mut self, name: &str) -> Result<DressedResonator> {
        let resonator = self.chip.resonators[name];
        let transmon = self.chip.transmons[name];
        let parked = self.get_couplers_of(name);
        if parked.is_empty() {
            return Ok(DressedResonator::from(resonator));
        }
        let couplers: Vec<ParkedCoupler> = parked
            .iter()
            .map(|coupler| self.get_parked_coupler(coupler, name))
            .collect();
        let moved = self.get_shifted(name, &parked)?;
        Ok(get_dressed_resonator(
            &resonator, &transmon, &moved, &couplers,
        ))
    }

    /// The names of the couplers that couple a transmon.
    fn get_couplers_of(&self, transmon: &str) -> Vec<String> {
        self.chip
            .couplers
            .iter()
            .filter(|(_, coupler)| coupler.transmons.iter().any(|coupled| coupled == transmon))
            .map(|(name, _)| name.clone())
            .collect()
    }

    /// A parked coupler as the resonator of one of its transmons meets it.
    fn get_parked_coupler(&self, name: &str, transmon: &str) -> ParkedCoupler {
        let coupler = &self.chip.couplers[name];
        let side = usize::from(coupler.transmons[0] != transmon);
        let other = &self.chip.transmons[&coupler.transmons[1 - side]];
        let linewidth = match coupler.t2 {
            Some(t2) => 1.0 / (TAU * t2),
            None => 0.0,
        };
        ParkedCoupler {
            frequency: get_coupler_frequency(coupler, self.get_flux(name)),
            offset_frequency: get_coupler_frequency(coupler, coupler.flux_offset),
            coupling: coupler.couplings[side],
            other_coupling: coupler.couplings[1 - side],
            other_frequency: other.frequency,
            linewidth,
        }
    }

    /// A transmon as its couplers move it, parked away from their flux offsets.
    pub(crate) fn get_shifted(&mut self, name: &str, parked: &[String]) -> Result<Transmon> {
        let mut transmon = self.chip.transmons[name];
        let mut frequency = transmon.frequency;
        // The frequency from |0> to |2>.
        let mut second = 2.0 * transmon.frequency + transmon.anharmonicity;
        for coupler in parked {
            // A copy, as `get_parked_energies` changes the chip.
            let config = self.chip.couplers[coupler].clone();
            let flux = self.get_flux(coupler);
            if !config.transmons.iter().any(|transmon| transmon == name)
                || flux == config.flux_offset
            {
                continue;
            }
            // The levels of the coupler's pair with this transmon alone excited.
            let levels = if config.transmons[0] == name {
                [1, 0]
            } else {
                [0, 1]
            };
            let now = self.get_parked_energies(coupler, None)?;
            let at_offset = self.get_parked_energies(coupler, Some(config.flux_offset))?;
            frequency += now[levels[0]][levels[1]] - at_offset[levels[0]][levels[1]];
            second += now[2 * levels[0]][2 * levels[1]] - at_offset[2 * levels[0]][2 * levels[1]];
        }
        transmon.frequency = frequency;
        transmon.anharmonicity = second - 2.0 * frequency;
        Ok(transmon)
    }

    /// A parked coupler's transmons' energies, at its flux or another.
    pub(crate) fn get_parked_energies(
        &mut self,
        name: &str,
        flux: Option<f64>,
    ) -> Result<[[f64; LEVELS]; LEVELS]> {
        let flux = flux.unwrap_or_else(|| self.get_flux(name));
        let key = (name.to_owned(), flux.to_bits());
        if let Some(energies) = self.parked.get(&key) {
            return Ok(*energies);
        }
        let coupler = &self.chip.couplers[name];
        let [first, second] = &coupler.transmons;
        let energies = get_parked_energies(
            &self.chip.transmons[first],
            &self.chip.transmons[second],
            coupler,
            flux,
        )?;
        self.parked.insert(key, energies);
        Ok(energies)
    }

    /// A coupler's flux between pulses, in flux quanta: its offset, and what its bias's current and
    /// the offset of its flux line add.
    pub(crate) fn get_flux(&self, name: &str) -> f64 {
        let coupler = &self.chip.couplers[name];
        let current = self.currents.get(name).copied().unwrap_or_default();
        let amplitude = self
            .flux_line_offsets
            .get(name)
            .copied()
            .unwrap_or_default();
        coupler.flux_offset
            + coupler.flux_per_current * current
            + coupler.flux_per_amplitude * amplitude
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use num_complex::Complex64;
    use serde_json::Value;

    use super::*;
    use crate::cell::Populations;
    use crate::resonator::get_transmission;
    use crate::twin::tests::play_lines;

    const FIXTURE: &str = include_str!("../tests/fixtures/coupler_chip.json");
    /// How far a population may be from tergite-twin's, which steps a flux pulse more coarsely.
    const TOLERANCE: f64 = 5e-5;

    fn get_fixture() -> (Value, TwinChip) {
        let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
        let chip: Chip = serde_json::from_value(fixture["chip"].clone()).unwrap();
        chip.check().unwrap();
        (fixture, TwinChip::new(chip))
    }

    fn get_f64(value: &Value) -> f64 {
        value.as_f64().unwrap()
    }

    #[test]
    fn a_coupler_and_the_pair_it_parks_are_as_in_tergite_twin() {
        let (fixture, mut chip) = get_fixture();
        let coupler = chip.get_chip().couplers["c01"].clone();
        for case in fixture["coupler_frequencies"].as_array().unwrap() {
            let found = get_coupler_frequency(&coupler, get_f64(&case[0]));
            assert!((found - get_f64(&case[1])).abs() < 1e-3, "{case}: {found}");
        }
        for case in fixture["parked"].as_array().unwrap() {
            let found = chip
                .get_parked_energies("c01", Some(get_f64(&case[0])))
                .unwrap();
            for (first, row) in case[1].as_array().unwrap().iter().enumerate() {
                for (second, expected) in row.as_array().unwrap().iter().enumerate() {
                    let difference = (found[first][second] - get_f64(expected)).abs();
                    assert!(difference < 1e-3, "{case}: {found:?}");
                }
            }
        }
    }

    #[test]
    fn a_current_moves_the_transmons_and_resonators_as_in_tergite_twin() {
        let (fixture, mut chip) = get_fixture();
        for case in fixture["currents"].as_array().unwrap() {
            chip.set_current("c01", get_f64(&case["current"]));
            for (name, expected) in case["shifted"].as_object().unwrap() {
                let shifted = chip.get_shifted(name, &["c01".to_owned()]).unwrap();
                assert!(
                    (shifted.frequency - get_f64(&expected[0])).abs() < 1e-3,
                    "{case}"
                );
                assert!(
                    (shifted.anharmonicity - get_f64(&expected[1])).abs() < 1e-3,
                    "{case}"
                );
            }
            for transmission in case["transmissions"].as_array().unwrap() {
                let name = transmission["transmon"].as_str().unwrap();
                let resonator = chip.get_resonator(name).unwrap();
                let found = get_transmission(
                    &resonator,
                    get_f64(&transmission["frequency"]),
                    transmission["level"].as_u64().unwrap() as usize,
                    get_f64(&transmission["amplitude"]),
                );
                let expected = &transmission["value"];
                let expected = Complex64::new(get_f64(&expected[0]), get_f64(&expected[1]));
                assert!((found - expected).norm() < 1e-9, "{transmission}: {found}");
            }
        }
    }

    #[test]
    fn a_coupled_pair_is_played_as_in_tergite_twin() {
        let (fixture, mut chip) = get_fixture();
        let names = ["q0".to_owned(), "q1".to_owned()];
        for case in fixture["evolutions"].as_array().unwrap() {
            let active: BTreeSet<String> = if case["active"].as_bool().unwrap() {
                BTreeSet::from(["c01".to_owned()])
            } else {
                BTreeSet::new()
            };
            let kept = chip.get_cell(&names, &["c01".to_owned()], &active).unwrap();
            let basis: Vec<Vec<usize>> = serde_json::from_value(case["basis"].clone()).unwrap();
            assert_eq!(kept.cell.get_basis(), basis);
            let mut populations = Populations::zeros(basis.len(), 1);
            populations[(0, 0)] = 1.0;
            let mut time = 0;
            for reading in case["populations"].as_array().unwrap() {
                let read = reading[0].as_i64().unwrap();
                populations = play_lines(&mut kept.cell, &populations, &case["tones"], time, read);
                time = read;
                for (index, expected) in reading[1].as_array().unwrap().iter().enumerate() {
                    let difference = (populations[(index, 0)] - get_f64(expected)).abs();
                    assert!(
                        difference < TOLERANCE,
                        "at {read}, state {:?}: {} against {expected}",
                        basis[index],
                        populations[(index, 0)]
                    );
                }
            }
        }
    }
}
