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

//! Chooses the qubit of the device that each qubit of a circuit starts on.

use std::collections::BTreeSet;

use crate::transpiler::couplings::Couplings;
use crate::transpiler::groups::Groups;
use crate::transpiler::routing::count_swaps;

/// How many placements of a qubit are tried in search of one that needs no swap.
const MAX_ATTEMPTS: usize = 100_000;
/// How many `cx` of a circuit a placement is judged by.
const MAX_JUDGED_PAIRS: usize = 2_000;

/// How often each two qubits of a circuit meet.
struct Meetings {
    /// The qubits each qubit meets, and how often.
    partners: Vec<Vec<(usize, usize)>>,
    /// The qubits in the order they are placed: each after one that it meets, if it meets any
    /// placed before it.
    order: Vec<usize>,
}

/// A place for each qubit such that the fewest swaps found are needed, of `num_trials` ways to
/// start. `free` are the qubits of the device. None if two qubits that meet cannot be joined.
pub(crate) fn choose_layout(
    pairs: &[(usize, usize)],
    num_qubits: usize,
    free: &[usize],
    couplings: &Couplings,
    num_trials: usize,
) -> Option<Vec<usize>> {
    let meetings = get_meetings(pairs, num_qubits);
    if let Some(places) = find_layout_without_swaps(&meetings, free, couplings) {
        return Some(places);
    }
    let judged = &pairs[..pairs.len().min(MAX_JUDGED_PAIRS)];
    let mut best = None;
    let mut fewest_swaps = usize::MAX;
    for places in get_trials(&meetings, free, couplings, num_trials) {
        let places = settle(judged, places, couplings);
        let (swap_count, _) = count_swaps(judged, &places, couplings);
        if swap_count < fewest_swaps {
            fewest_swaps = swap_count;
            best = Some(places);
        }
    }
    best
}

fn get_meetings(pairs: &[(usize, usize)], num_qubits: usize) -> Meetings {
    let mut partners: Vec<Vec<(usize, usize)>> = vec![Vec::new(); num_qubits];
    for (qubit1, qubit2) in pairs {
        count_meeting(&mut partners[*qubit1], *qubit2);
        count_meeting(&mut partners[*qubit2], *qubit1);
    }
    let order = get_order(&partners);
    Meetings { partners, order }
}

fn count_meeting(partners: &mut Vec<(usize, usize)>, qubit: usize) {
    for (partner, count) in partners.iter_mut() {
        if *partner == qubit {
            *count += 1;
            return;
        }
    }
    partners.push((qubit, 1));
}

/// The qubit with the most partners first, and then always the one that meets those before it
/// the most.
fn get_order(partners: &[Vec<(usize, usize)>]) -> Vec<usize> {
    let mut order = Vec::with_capacity(partners.len());
    let mut met_counts = vec![0; partners.len()];
    let mut left: Vec<usize> = (0..partners.len()).collect();
    while !left.is_empty() {
        let mut next = 0;
        for index in 1..left.len() {
            let (qubit, best) = (left[index], left[next]);
            let rank = (met_counts[qubit], partners[qubit].len());
            if rank > (met_counts[best], partners[best].len()) {
                next = index;
            }
        }
        let qubit = left.remove(next);
        order.push(qubit);
        for (partner, count) in &partners[qubit] {
            met_counts[*partner] += count;
        }
    }
    order
}

/// A placement with every two qubits that meet next to one another, if one is found.
fn find_layout_without_swaps(
    meetings: &Meetings,
    free: &[usize],
    couplings: &Couplings,
) -> Option<Vec<usize>> {
    let mut search = Search {
        meetings,
        free,
        couplings,
        places: vec![None; meetings.order.len()],
        is_taken: vec![false; couplings.neighbors.len()],
        attempts_left: MAX_ATTEMPTS,
    };
    if search.place_from(0) {
        search.places.into_iter().collect()
    } else {
        None
    }
}

/// A search that places one qubit after the other, and goes back where one has no place left.
// `'a`: what the search reads is borrowed for as long as it runs, not copied.
struct Search<'a> {
    meetings: &'a Meetings,
    free: &'a [usize],
    couplings: &'a Couplings,
    places: Vec<Option<usize>>,
    is_taken: Vec<bool>,
    attempts_left: usize,
}

impl Search<'_> {
    /// Places the qubits from the `index`th in order on, and says whether all have a place.
    fn place_from(&mut self, index: usize) -> bool {
        let Some(qubit) = self.meetings.order.get(index).copied() else {
            return true;
        };
        for place in self.get_candidates(qubit) {
            if self.attempts_left == 0 {
                return false;
            }
            self.attempts_left -= 1;
            self.places[qubit] = Some(place);
            self.is_taken[place] = true;
            if self.place_from(index + 1) {
                return true;
            }
            self.places[qubit] = None;
            self.is_taken[place] = false;
        }
        false
    }

    /// The free places next to all the partners of a qubit that have a place.
    fn get_candidates(&self, qubit: usize) -> Vec<usize> {
        let mut partner_places = Vec::new();
        for (partner, _) in &self.meetings.partners[qubit] {
            if let Some(place) = self.places[*partner] {
                partner_places.push(place);
            }
        }
        let nearby = match partner_places.first() {
            Some(place) => &self.couplings.neighbors[*place],
            None => self.free,
        };
        let mut candidates = Vec::new();
        for place in nearby {
            let is_next_to_all = partner_places
                .iter()
                .all(|other| self.couplings.are_coupled(*place, *other));
            if !self.is_taken[*place] && is_next_to_all {
                candidates.push(*place);
            }
        }
        candidates
    }
}

/// Placements that start on at most `num_trials` qubits spread evenly over the device, or if
/// none of those has room for the qubits that meet, on the first that has.
fn get_trials(
    meetings: &Meetings,
    free: &[usize],
    couplings: &Couplings,
    num_trials: usize,
) -> Vec<Vec<usize>> {
    let stride = free.len().div_ceil(num_trials).max(1);
    let groups = Groups::new(&meetings.partners, free, couplings);
    let mut trials = Vec::new();
    for start in free.iter().step_by(stride) {
        trials.extend(place_near(*start, meetings, free, couplings, &groups));
    }
    if trials.is_empty() {
        trials.extend(place_from_any_group(meetings, free, couplings, &groups));
    }
    trials
}

/// A placement from the first qubit that gives one. Whether the qubits that meet fit depends on
/// how large the group is that the first is in, so one qubit is tried of each size of group.
fn place_from_any_group(
    meetings: &Meetings,
    free: &[usize],
    couplings: &Couplings,
    groups: &Groups,
) -> Option<Vec<usize>> {
    let mut tried_sizes = BTreeSet::new();
    for start in free {
        if tried_sizes.insert(groups.get_size(*start)) {
            let places = place_near(*start, meetings, free, couplings, groups);
            if places.is_some() {
                return places;
            }
        }
    }
    None
}

/// Each qubit in order as close as can be to the partners that have a place, the first at
/// `start`. None if the qubits that meet do not fit in the groups of the device from there.
fn place_near(
    start: usize,
    meetings: &Meetings,
    free: &[usize],
    couplings: &Couplings,
    groups: &Groups,
) -> Option<Vec<usize>> {
    let Some(first) = meetings.order.first() else {
        return Some(Vec::new());
    };
    let group_of_qubit = groups.share_out(*first, groups.group_of[start])?;
    let mut places = vec![None; meetings.order.len()];
    let mut left = free.to_vec();
    for (index, qubit) in meetings.order.iter().enumerate() {
        let place = if index == 0 {
            start
        } else {
            let mut reachable = left.clone();
            reachable.retain(|place| groups.group_of[*place] == group_of_qubit[*qubit]);
            get_closest(&meetings.partners[*qubit], &places, &reachable, couplings)?
        };
        places[*qubit] = Some(place);
        left.retain(|other| *other != place);
    }
    places.into_iter().collect()
}

/// The place that is the closest to the partners of a qubit, a partner counting as often as the
/// two meet.
fn get_closest(
    partners: &[(usize, usize)],
    places: &[Option<usize>],
    left: &[usize],
    couplings: &Couplings,
) -> Option<usize> {
    let mut best = None;
    let mut lowest_cost = usize::MAX;
    for place in left {
        let mut cost: usize = 0;
        for (partner, count) in partners {
            if let Some(partner_place) = places[*partner] {
                let distance = couplings.distances[*place][partner_place];
                cost = cost.saturating_add(distance.saturating_mul(*count));
            }
        }
        if cost < lowest_cost {
            lowest_cost = cost;
            best = Some(*place);
        }
    }
    best
}

/// Where the qubits are after the circuit is done forwards and then backwards: a start that
/// already suits the first `cx`.
fn settle(pairs: &[(usize, usize)], places: Vec<usize>, couplings: &Couplings) -> Vec<usize> {
    let backwards: Vec<(usize, usize)> = pairs.iter().rev().copied().collect();
    let (_, end) = count_swaps(pairs, &places, couplings);
    let (_, start) = count_swaps(&backwards, &end, couplings);
    start
}
