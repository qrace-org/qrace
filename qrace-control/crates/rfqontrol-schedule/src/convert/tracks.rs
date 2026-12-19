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

//! When each statement of a program starts: as soon as what it is on is free.

use std::collections::BTreeMap;
use std::ops::Not;

use crate::schedule::{Operation, ReferencePoint, Schedulable, Schedule, TimingConstraint};

/// What each qubit and bit is busy with.
#[derive(Default)]
pub(super) struct Tracks {
    /// By qubit or bit, the operations of the schedule that end before the next on it starts.
    last: BTreeMap<String, Vec<usize>>,
    /// The same for every qubit and bit that is not in `last`: nothing, until a statement is on
    /// all of them.
    others: Vec<usize>,
    /// For each operation of the schedule, the operations it starts after.
    before: Vec<Vec<usize>>,
    /// Whether anything was on every qubit and bit.
    is_on_all: bool,
}

/// How many operations back it is looked whether one already waits for another. Looking no
/// further leaves a constraint that changes nothing.
const MAX_STEPS_BACK: usize = 64;

/// What a bit is called among the qubits: no qubit has a space in its name.
pub(super) fn get_bit_name(bit: &str) -> String {
    format!("bit {bit}")
}

impl Tracks {
    /// Adds an operation that starts when all of `busy` are free, and keeps them busy until it
    /// ends. With no `busy`, it is on every qubit and bit.
    ///
    /// An operation that follows the one before it is left as it is. Another is placed against
    /// the label of what it follows, which is that operation's position in the schedule.
    pub(super) fn add(
        &mut self,
        schedule: &mut Schedule,
        busy: Option<&[String]>,
        operation: impl Into<Operation>,
    ) {
        let index = schedule.operations.len();
        let before = self.get_needed(self.get_last(busy));
        let mut schedulable = Schedulable::new(operation);
        let mut get_label = |position: usize| {
            schedule.operations[position]
                .label
                .get_or_insert_with(|| position.to_string())
                .clone()
        };
        match before.as_slice() {
            // The first operation starts the schedule, and so does one on what was not used.
            [] if index == 0 => {}
            [] => {
                schedulable.ref_op = Some(get_label(0));
                schedulable.ref_pt = Some(ReferencePoint::Start);
            }
            [only] if only + 1 == index => {}
            [first, rest @ ..] => {
                schedulable.ref_op = Some(get_label(*first));
                for position in rest {
                    schedulable.timing_constraints.push(TimingConstraint {
                        ref_schedulable: Some(get_label(*position)),
                        ..TimingConstraint::default()
                    });
                }
            }
        }
        schedule.operations.push(schedulable);
        self.before.push(before);
        self.set_last(busy, vec![index]);
    }

    /// Makes what comes next on `name` wait for what `other` is busy with, too.
    pub(super) fn start_with(&mut self, name: &str, other: &str) {
        let names = [name.to_owned(), other.to_owned()];
        let last = self.get_needed(self.get_last(Some(&names)));
        self.last.insert(name.to_owned(), last);
    }

    /// Counts `names` among what something was added on, and changes nothing else: a gate
    /// that is nothing, such as `id`, is still on its qubit.
    pub(super) fn touch(&mut self, names: &[String]) {
        for name in names {
            let last = self.get_needed(self.get_last(Some(std::slice::from_ref(name))));
            self.last.insert(name.clone(), last);
        }
    }

    /// Makes what comes next on any of `qubits` wait for all of them, as a barrier does. With
    /// no `qubits`, it is every qubit and bit.
    ///
    /// What a later operation of them already waits for is left out, so that what is waited
    /// for stays as short as the operations that are still the last on something.
    pub(super) fn align(&mut self, qubits: Option<&[String]>) {
        let last = self.get_needed(self.get_last(qubits));
        self.set_last(qubits, last);
    }

    /// The operations that end before the next on all of `busy` starts, in the order they were
    /// added.
    fn get_last(&self, busy: Option<&[String]>) -> Vec<usize> {
        let mut last: Vec<usize> = match busy {
            Some(busy) => busy
                .iter()
                .flat_map(|name| self.last.get(name).unwrap_or(&self.others))
                .copied()
                .collect(),
            None => self
                .last
                .values()
                .flatten()
                .chain(&self.others)
                .copied()
                .collect(),
        };
        last.sort_unstable();
        last.dedup();
        last
    }

    /// Leaves out the operations that a later one of the list already starts after.
    fn get_needed(&self, last: Vec<usize>) -> Vec<usize> {
        let Some(&latest) = last.last() else {
            return last;
        };
        // What the latest starts after, as far back as the earliest of the list.
        let mut found = vec![latest];
        let mut next = 0;
        while let Some(&position) = found.get(next)
            && found.len() < MAX_STEPS_BACK
        {
            for &earlier in &self.before[position] {
                if earlier >= last[0] && !found.contains(&earlier) {
                    found.push(earlier);
                }
            }
            next += 1;
        }
        last.into_iter()
            .filter(|position| *position == latest || !found.contains(position))
            .collect()
    }

    /// The qubits and bits that anything was added on or that were made to wait; none if it
    /// was every one of them.
    pub(super) fn get_touched(&self) -> Option<Vec<String>> {
        self.is_on_all
            .not()
            .then(|| self.last.keys().cloned().collect())
    }

    fn set_last(&mut self, busy: Option<&[String]>, last: Vec<usize>) {
        match busy {
            Some(busy) => {
                for name in busy {
                    self.last.insert(name.clone(), last.clone());
                }
            }
            None => {
                self.last.clear();
                self.others = last;
                self.is_on_all = true;
            }
        }
    }
}
