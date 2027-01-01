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

//! A search of the currents whose frequencies follow each qubit as the coupler pulls it.

use num_complex::Complex64;
use serde_json::json;

use crate::Error;
use crate::state::{Record, get_number, set_value};

use super::super::Session;
use super::round::Round;
use super::strategies::get_grid_step;

/// A qubit that was lost is looked for at another place only if that is further than this part of its sweep.
const NEW_PLACE: f64 = 0.25;
/// The most places a qubit is looked for at one current: where the signal rises without a peak, its highest point is at
/// an end of each.
const MAX_PLACES: usize = 10;
/// The value at a frequency that was not measured.
const NOT_MEASURED: Complex64 = Complex64::new(f64::NAN, f64::NAN);

impl Round<'_> {
    /// Measures the points at `indices`, one after the other, each qubit's frequencies around where it was found at
    /// the nearest current measured. `field` is what they are around at first.
    pub(super) fn measure_following(
        &mut self,
        session: &mut Session,
        field: &str,
        indices: &[usize],
    ) -> Result<(), Error> {
        for index in indices {
            let shifts = self.get_nearest_shifts(*index)?;
            self.measure_shifted(session, field, *index, &shifts)?;
        }
        Ok(())
    }

    /// Measures again each current at which a qubit was lost and a current beside it says where it may be: past a
    /// crossing the qubit is on the other side, where only the currents after it lead. So too where it was found at an
    /// end of its frequencies, which may be the tail of a peak outside them.
    pub(super) fn search_lost(&mut self, session: &mut Session, field: &str) -> Result<(), Error> {
        // "Which of you men, if you had one hundred sheep, and lost one of them, wouldn't leave the ninety-nine in the
        // wilderness, and go after the one that was lost, until he found it?" (Luke 15:4)
        let mut tried: Vec<(usize, Vec<isize>)> = Vec::new();
        while let Some((index, shifts)) = self.find_new_place(&tried)? {
            self.measure_shifted(session, field, index, &shifts)?;
            tried.push((index, shifts));
        }
        Ok(())
    }

    /// One qubit's points and its values over them: its frequencies are all those measured at any current, and a value
    /// is NaN where its own current did not measure it.
    pub(super) fn get_followed_values(&self, element: usize) -> (Vec<Vec<f64>>, Vec<Complex64>) {
        let shifts = &self.shifts[element];
        let lowest = shifts.values().copied().min().unwrap_or(0);
        let highest = shifts.values().copied().max().unwrap_or(0);
        let mut points = vec![self.plans[element / 2].currents.clone()];
        points.extend_from_slice(&self.sweeps[element].1);
        points[0] = (shifts.keys()).map(|index| points[0][*index]).collect();
        let last = points.len() - 1;
        points[last] = get_moved_frequencies(&points[last], lowest, highest);

        let mut values = Vec::new();
        for (index, block) in &self.blocks[element] {
            let shift = shifts[index];
            values.extend(vec![NOT_MEASURED; (shift - lowest) as usize]);
            values.extend_from_slice(block);
            values.extend(vec![NOT_MEASURED; (highest - shift) as usize]);
        }
        (points, values)
    }

    /// Measures the point at `index` with each qubit's frequencies moved by its steps of `shifts`.
    fn measure_shifted(
        &mut self,
        session: &mut Session,
        field: &str,
        index: usize,
        shifts: &[isize],
    ) -> Result<(), Error> {
        let records = self.get_shifted_records(field, shifts)?;
        let biases = self.get_biases(&[index]);
        let measured = session.measure(self.node, &records, &self.couplers, &biases, None)?;
        self.device_file.get_or_insert(measured.device_file);
        self.keep_blocks(&[index], measured.values);
        for (kept, shift) in self.shifts.iter_mut().zip(shifts) {
            kept.insert(index, *shift);
        }
        Ok(())
    }

    /// The qubits' records with what their frequencies are around moved.
    fn get_shifted_records(
        &self,
        field: &str,
        shifts: &[isize],
    ) -> Result<Vec<(String, Record)>, Error> {
        let mut records = self.records.clone();
        for (element, (qubit, record)) in records.iter_mut().enumerate() {
            let centre = get_number(record, qubit, field)?;
            let moved = shifts[element] as f64 * get_grid_step(self.get_frequencies(element));
            set_value(record, field, json!(centre + moved));
        }
        Ok(records)
    }

    /// For each qubit, how far its frequencies are to be moved at `index`: to where it was at the nearest current
    /// measured, or not at all if it was lost there.
    fn get_nearest_shifts(&self, index: usize) -> Result<Vec<isize>, Error> {
        let measured = self.get_measured();
        // The levels are read of two currents or more.
        if measured.len() < 2 {
            return Ok(vec![0; self.records.len()]);
        }
        let mut nearest = 0;
        for (slot, other) in measured.iter().enumerate() {
            if other.abs_diff(index) < measured[nearest].abs_diff(index) {
                nearest = slot;
            }
        }
        let mut shifts = Vec::new();
        for places in self.get_places()? {
            shifts.push(places[nearest].unwrap_or(0));
        }
        Ok(shifts)
    }

    /// A current at which a qubit was lost, or found at an end of its frequencies, and shifts not `tried` that the
    /// currents beside it, or that end, suggest.
    fn find_new_place(
        &self,
        tried: &[(usize, Vec<isize>)],
    ) -> Result<Option<(usize, Vec<isize>)>, Error> {
        let measured = self.get_measured();
        for (element, places) in self.get_places()?.iter().enumerate() {
            let reach = NEW_PLACE * self.get_frequencies(element).len() as f64;
            for (slot, index) in measured.iter().enumerate() {
                let known = self.get_known_shifts(element, *index, tried);
                if known.len() == MAX_PLACES {
                    continue;
                }
                let is_new = |place: &isize| {
                    (known.iter()).all(|shift| shift.abs_diff(*place) as f64 > reach)
                };
                let suggested = self.suggest_places(element, places, slot, *index);
                if let Some(place) = suggested.into_iter().find(is_new) {
                    let mut shifts: Vec<isize> =
                        self.shifts.iter().map(|kept| kept[index]).collect();
                    shifts[element] = place;
                    return Ok(Some((*index, shifts)));
                }
            }
        }
        Ok(None)
    }

    /// The shifts an element was measured with at `index`.
    fn get_known_shifts(
        &self,
        element: usize,
        index: usize,
        tried: &[(usize, Vec<isize>)],
    ) -> Vec<isize> {
        let mut known = vec![self.shifts[element][&index]];
        for (other, shifts) in tried {
            if *other == index {
                known.push(shifts[element]);
            }
        }
        known
    }

    /// Where a qubit may be at the current measured `slot`-th, which is at `index` of the sweep: where the currents
    /// beside it found it, if it was lost, or about the end of its frequencies that it was found at.
    fn suggest_places(
        &self,
        element: usize,
        places: &[Option<isize>],
        slot: usize,
        index: usize,
    ) -> Vec<isize> {
        let Some(place) = places[slot] else {
            let before = slot.checked_sub(1).and_then(|slot| places[slot]);
            let after = places.get(slot + 1).copied().flatten();
            return before.into_iter().chain(after).collect();
        };
        let to_end = (self.get_frequencies(element).len() - 1) / 2;
        if place.abs_diff(self.shifts[element][&index]) < to_end {
            return Vec::new();
        }
        vec![place]
    }

    /// Where each qubit was found at each current measured, in steps of its frequencies from the middle of its first
    /// sweep; `None` where it was lost.
    fn get_places(&self) -> Result<Vec<Vec<Option<isize>>>, Error> {
        let search = self.search.expect("only a search follows the qubits");
        let dataset = self.get_dataset();
        let mut places = Vec::new();
        for plan in self.plans {
            // Of the coupler's control and its target, as the round's elements are.
            for levels in (search.get_levels)(&dataset, &plan.coupler)? {
                let frequencies = self.get_frequencies(places.len());
                let middle = (frequencies[0] + frequencies[frequencies.len() - 1]) / 2.0;
                let step = get_grid_step(frequencies);
                let found = (levels.found.iter())
                    .map(|level| {
                        (!level.is_nan()).then(|| ((level - middle) / step).round() as isize)
                    })
                    .collect();
                places.push(found);
            }
        }
        Ok(places)
    }

    /// An element's frequencies before they are moved.
    fn get_frequencies(&self, element: usize) -> &[f64] {
        let points = &self.sweeps[element].1;
        &points[points.len() - 1]
    }
}

/// `frequencies` with those that moving them by `lowest` to `highest` steps adds.
fn get_moved_frequencies(frequencies: &[f64], lowest: isize, highest: isize) -> Vec<f64> {
    let step = get_grid_step(frequencies);
    (lowest..frequencies.len() as isize + highest)
        .map(|place| match usize::try_from(place) {
            Ok(place) if place < frequencies.len() => frequencies[place],
            _ => frequencies[0] + step * place as f64,
        })
        .collect()
}
