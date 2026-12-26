// This code is part of alqontrol.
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

//! Which qubits of a device are next to one another, and how far apart the others are.

use std::collections::{BTreeSet, VecDeque};

use rfqontrol_error::{Error, ErrorKind, Result};

use crate::target::Target;

/// The highest number a qubit of a target has: a distance is kept for every pair of qubits, which
/// takes 32 MB.
const MAX_QUBIT: usize = 2047;
/// The distance of two qubits that no couplings join.
pub(crate) const UNREACHABLE: usize = usize::MAX;

#[derive(Debug)]
pub(crate) struct Couplings {
    /// The qubits next to each qubit, by its number, the lowest first.
    pub(crate) neighbors: Vec<Vec<usize>>,
    /// How many couplings are between two qubits, by their numbers.
    pub(crate) distances: Vec<Vec<usize>>,
}

impl Couplings {
    pub(crate) fn new(target: &Target) -> Result<Self> {
        let neighbors = get_neighbors(target)?;
        let mut distances = Vec::with_capacity(neighbors.len());
        for qubit in 0..neighbors.len() {
            distances.push(get_distances(&neighbors, qubit));
        }
        Ok(Self {
            neighbors,
            distances,
        })
    }

    pub(crate) fn are_coupled(&self, qubit1: usize, qubit2: usize) -> bool {
        self.distances[qubit1][qubit2] == 1
    }
}

fn get_neighbors(target: &Target) -> Result<Vec<Vec<usize>>> {
    let highest = target.qubits.iter().copied().max().unwrap_or(0);
    if highest > MAX_QUBIT {
        let message = format!("a target has qubits up to {MAX_QUBIT}, and not {highest}");
        return Err(Error::new(ErrorKind::Unsupported, message));
    }
    check_no_qubit_twice(&target.qubits)?;
    let mut neighbors = vec![Vec::new(); highest + 1];
    for (qubit1, qubit2) in &target.coupling_map {
        check_pair(target, *qubit1, *qubit2)?;
        neighbors[*qubit1].push(*qubit2);
        neighbors[*qubit2].push(*qubit1);
    }
    for list in &mut neighbors {
        list.sort_unstable();
        list.dedup();
    }
    Ok(neighbors)
}

fn check_no_qubit_twice(qubits: &[usize]) -> Result<()> {
    let mut seen = BTreeSet::new();
    for qubit in qubits {
        if !seen.insert(*qubit) {
            let message = format!("the target has qubit {qubit} twice");
            return Err(Error::new(ErrorKind::InvalidInput, message));
        }
    }
    Ok(())
}

fn check_pair(target: &Target, qubit1: usize, qubit2: usize) -> Result<()> {
    if qubit1 == qubit2 {
        let message = format!("the coupling map couples qubit {qubit1} to itself");
        return Err(Error::new(ErrorKind::InvalidInput, message));
    }
    for qubit in [qubit1, qubit2] {
        if !target.qubits.contains(&qubit) {
            let message = format!(
                "the coupling map couples {qubit1} and {qubit2}, and the target has no qubit \
                 {qubit}"
            );
            return Err(Error::new(ErrorKind::InvalidInput, message));
        }
    }
    Ok(())
}

/// How far every qubit is from one: its neighbors first, then theirs, and so on.
fn get_distances(neighbors: &[Vec<usize>], start: usize) -> Vec<usize> {
    let mut distances = vec![UNREACHABLE; neighbors.len()];
    distances[start] = 0;
    let mut waiting = VecDeque::from([start]);
    while let Some(qubit) = waiting.pop_front() {
        for neighbor in &neighbors[qubit] {
            if distances[*neighbor] == UNREACHABLE {
                distances[*neighbor] = distances[qubit] + 1;
                waiting.push_back(*neighbor);
            }
        }
    }
    distances
}
