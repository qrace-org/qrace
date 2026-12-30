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

//! Shares out the parts of a circuit among the parts of a device that no couplings join.

use std::collections::BTreeSet;

use crate::transpiler::couplings::{Couplings, UNREACHABLE};

/// How many ways to share out are tried before the search gives up.
const MAX_ATTEMPTS: usize = 10_000;

/// The parts of a circuit, each of qubits that meet one another directly or through others, and
/// the groups of a device's qubits, each joined by couplings.
pub(crate) struct Groups {
    /// The qubits of each part of the circuit, the largest part first.
    parts: Vec<Vec<usize>>,
    /// The group of each qubit of the device, by its number: the lowest number in it.
    pub(crate) group_of: Vec<usize>,
    /// How many qubits each group has, by its number.
    sizes: Vec<usize>,
}

impl Groups {
    /// `partners` are the qubits each qubit of the circuit meets, and how often. `free` are the
    /// qubits of the device.
    pub(crate) fn new(
        partners: &[Vec<(usize, usize)>],
        free: &[usize],
        couplings: &Couplings,
    ) -> Self {
        let mut group_of = Vec::with_capacity(couplings.neighbors.len());
        for (qubit, distances) in couplings.distances.iter().enumerate() {
            let lowest = distances.iter().position(|other| *other != UNREACHABLE);
            group_of.push(lowest.unwrap_or(qubit));
        }
        let mut sizes = vec![0; group_of.len()];
        for qubit in free {
            sizes[group_of[*qubit]] += 1;
        }
        Self {
            parts: get_parts(partners),
            group_of,
            sizes,
        }
    }

    /// How many qubits the group of a qubit of the device has.
    pub(crate) fn get_size(&self, place: usize) -> usize {
        self.sizes[self.group_of[place]]
    }

    /// The group each qubit of the circuit is to be in, such that every part fits, with the part
    /// of `qubit` in `group`. None if no way is found.
    pub(crate) fn share_out(&self, qubit: usize, group: usize) -> Option<Vec<usize>> {
        let mut sharing = Sharing {
            parts: &self.parts,
            rooms: self.sizes.clone(),
            groups: vec![None; self.parts.len()],
            attempts_left: MAX_ATTEMPTS,
        };
        let first = self.parts.iter().position(|part| part.contains(&qubit))?;
        if !sharing.put(first, group) || !sharing.place_from(0) {
            return None;
        }
        let num_qubits = self.parts.iter().map(Vec::len).sum();
        let mut group_of_qubit = vec![0; num_qubits];
        for (part, group) in self.parts.iter().zip(sharing.groups) {
            for qubit in part {
                group_of_qubit[*qubit] = group?;
            }
        }
        Some(group_of_qubit)
    }
}

/// A search that puts one part after the other in a group, and goes back where one has no room.
// `'a`: the parts are borrowed for as long as the search runs, not copied.
struct Sharing<'a> {
    parts: &'a [Vec<usize>],
    /// How many qubits each group has left.
    rooms: Vec<usize>,
    /// The group of each part that is in one.
    groups: Vec<Option<usize>>,
    attempts_left: usize,
}

impl Sharing<'_> {
    /// Puts the parts from the `index`th on in groups, and says whether all have one.
    fn place_from(&mut self, index: usize) -> bool {
        if index == self.parts.len() {
            return true;
        }
        if self.groups[index].is_some() {
            return self.place_from(index + 1);
        }
        for group in self.get_candidates(self.parts[index].len()) {
            if self.attempts_left == 0 {
                return false;
            }
            self.attempts_left -= 1;
            self.put(index, group);
            if self.place_from(index + 1) {
                return true;
            }
            self.take_out(index, group);
        }
        false
    }

    /// The groups with room for a part, the fullest first. Of groups with as much room, one is
    /// given: the others would do no better.
    fn get_candidates(&self, size: usize) -> Vec<usize> {
        let mut rooms = BTreeSet::new();
        for room in &self.rooms {
            if *room >= size {
                rooms.insert(*room);
            }
        }
        let mut candidates = Vec::with_capacity(rooms.len());
        for room in rooms {
            candidates.extend(self.rooms.iter().position(|other| *other == room));
        }
        candidates
    }

    /// Puts a part in a group, and says whether it has room for it.
    fn put(&mut self, part: usize, group: usize) -> bool {
        let size = self.parts[part].len();
        if self.rooms[group] < size {
            return false;
        }
        self.rooms[group] -= size;
        self.groups[part] = Some(group);
        true
    }

    /// Takes a part out of a group again.
    fn take_out(&mut self, part: usize, group: usize) {
        self.rooms[group] += self.parts[part].len();
        self.groups[part] = None;
    }
}

/// The qubits that meet one another, directly or through others, together.
fn get_parts(partners: &[Vec<(usize, usize)>]) -> Vec<Vec<usize>> {
    let mut is_seen = vec![false; partners.len()];
    let mut parts = Vec::new();
    for qubit in 0..partners.len() {
        if is_seen[qubit] {
            continue;
        }
        is_seen[qubit] = true;
        let mut part = vec![qubit];
        let mut index = 0;
        while index < part.len() {
            for (partner, _) in &partners[part[index]] {
                if !is_seen[*partner] {
                    is_seen[*partner] = true;
                    part.push(*partner);
                }
            }
            index += 1;
        }
        parts.push(part);
    }
    parts.sort_by_key(|part| std::cmp::Reverse(part.len()));
    parts
}
