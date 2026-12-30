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

//! When each statement of a program starts: as soon as what it is on is free.

use std::collections::BTreeMap;

use crate::schedule::deferred::DeferredOperation;
use crate::schedule::gate::GateOperation;
use crate::schedule::untimed::{
    Operation, ReferencePoint, Schedulable, Schedule, TimingConstraint,
};

/// What each qubit and bit is busy with.
#[derive(Clone, Default)]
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
    /// The calibration whose operations are being added, if one is.
    unit: Option<Unit>,
    /// Where lines meet, if the schedule says so with a `Synchronize`: it does where a
    /// program has a stretch outside a box. Each is what one is still to be added on: it is
    /// added when something else is, on any of the same, or at the end.
    syncs: Option<Vec<Option<Vec<String>>>>,
    /// The frames a device publishes, by the clock each is on or the elements of a coupler:
    /// a gate keeps those it plays on busy with its qubits, so that a `barrier` of a
    /// calibration on one waits for the gate.
    pub(super) gate_frames: BTreeMap<String, Vec<String>>,
}

/// The operations of a `cal` or of the body of a `defcal`, which keep their times against
/// each other however the schedule is compiled.
#[derive(Clone)]
struct Unit {
    /// The position in the schedule of its first operation.
    start: usize,
    /// By what each starts after, the first of its operations that starts after nothing of it.
    firsts: BTreeMap<Vec<usize>, usize>,
}

/// How many operations back it is looked whether one already waits for another. Looking no
/// further leaves a constraint that changes nothing.
const MAX_STEPS_BACK: usize = 64;

/// What a bit is called among the qubits: no qubit has a space in its name.
pub(super) fn get_bit_name(bit: &str) -> String {
    format!("bit {bit}")
}

/// What the frames of the coupler of two elements are kept under in `gate_frames`.
pub(super) fn get_coupler_key(first: &str, second: &str) -> String {
    if first <= second {
        format!("{first} {second}")
    } else {
        format!("{second} {first}")
    }
}

impl Tracks {
    /// Adds an operation that starts when all of `busy` are free, and keeps them busy until it
    /// ends. With no `busy`, it is on every qubit and bit.
    ///
    /// An operation that follows the one before it is left as it is. Another is placed against
    /// the label of what it follows, which is that operation's position in the schedule.
    ///
    /// In a calibration, an operation names its own point where it is placed against another of
    /// the calibration, and one that starts after nothing of it is placed against the first
    /// that starts when it does: they keep their times against each other, which compiling as
    /// late as possible then does not change.
    pub(super) fn add(
        &mut self,
        schedule: &mut Schedule,
        busy: Option<&[String]>,
        operation: impl Into<Operation>,
    ) {
        let operation = operation.into();
        let with_frames = self.get_with_frames(busy, &operation);
        let busy = with_frames.as_deref().or(busy);
        // What is on several qubits is where their lines meet, before it and after it.
        let is_on_several = is_on_several(busy);
        if is_on_several {
            self.note_sync(busy);
        }
        self.add_syncs(schedule, busy);
        self.add_operation(schedule, busy, operation);
        if is_on_several {
            self.note_sync(busy);
        }
    }

    /// What a gate keeps busy: `busy`, and the published frames it plays on. None if that
    /// is `busy` alone.
    fn get_with_frames(
        &self,
        busy: Option<&[String]>,
        operation: &Operation,
    ) -> Option<Vec<String>> {
        let (Some(busy), Operation::Gate(gate)) = (busy, operation) else {
            return None;
        };
        if self.gate_frames.is_empty() {
            return None;
        }
        let keys = get_frame_keys(gate)?;
        let mut frames = Vec::new();
        for key in &keys {
            if let Some(published) = self.gate_frames.get(key) {
                frames.extend(published);
            }
        }
        if frames.is_empty() {
            return None;
        }
        Some(busy.iter().chain(frames).cloned().collect())
    }

    /// Says where lines meet from here on, as a `Synchronize` in the schedule.
    pub(super) fn keep_syncs(&mut self) {
        self.syncs = Some(Vec::new());
    }

    /// Makes what comes next on any of `qubits` wait for all of them, as a `barrier` does,
    /// which is where their lines meet.
    pub(super) fn barrier(&mut self, qubits: Option<&[String]>) {
        self.align(qubits);
        self.note_sync(qubits);
    }

    /// Adds every `Synchronize` that is still to be added.
    pub(super) fn add_all_syncs(&mut self, schedule: &mut Schedule) {
        self.add_syncs(schedule, None);
    }

    fn note_sync(&mut self, qubits: Option<&[String]>) {
        if let Some(syncs) = &mut self.syncs {
            let sync = qubits.map(<[String]>::to_vec);
            if !syncs.contains(&sync) {
                syncs.push(sync);
            }
        }
    }

    /// Adds each `Synchronize` still to be added on any of `busy`, before what is on them.
    fn add_syncs(&mut self, schedule: &mut Schedule, busy: Option<&[String]>) {
        let Some(syncs) = &mut self.syncs else {
            return;
        };
        let is_on = |sync: &Option<Vec<String>>| match (sync, busy) {
            (Some(sync), Some(busy)) => sync.iter().any(|name| busy.contains(name)),
            _ => true,
        };
        let (due, later): (Vec<_>, Vec<_>) = std::mem::take(syncs).into_iter().partition(is_on);
        *syncs = later;
        for sync in due {
            let point = DeferredOperation::Synchronize {};
            self.add_operation(schedule, sync.as_deref(), point.into());
        }
    }

    fn add_operation(
        &mut self,
        schedule: &mut Schedule,
        busy: Option<&[String]>,
        operation: Operation,
    ) {
        let index = schedule.operations.len();
        let before = self.get_needed(self.get_last(busy));
        let mut schedulable = Schedulable::new(operation);
        self.place_after(schedule, &mut schedulable, &before, index);
        schedule.operations.push(schedulable);
        self.before.push(before);
        self.set_last(busy, vec![index]);
    }

    /// Places an operation that is added at `index` against those it starts after.
    fn place_after(
        &mut self,
        schedule: &mut Schedule,
        schedulable: &mut Schedulable,
        before: &[usize],
        index: usize,
    ) {
        let Some(unit) = &mut self.unit else {
            place(schedule, schedulable, before, index, None);
            return;
        };
        // What it follows in the calibration it stays as far from as it starts.
        if before.iter().any(|&position| position >= unit.start) {
            place(schedule, schedulable, before, index, Some(unit.start));
        } else if let Some(&first) = unit.firsts.get(before) {
            // It starts with the first that starts when it does, and stays with it.
            start_with_first(schedule, schedulable, first, before);
        } else {
            unit.firsts.insert(before.to_vec(), index);
            place(schedule, schedulable, before, index, None);
        }
    }

    /// The operations that the one at a position starts after.
    pub(super) fn get_before(&self, position: usize) -> &[usize] {
        match self.before.get(position) {
            Some(before) => before,
            None => &[],
        }
    }

    /// Makes one operation at `start` of all those from there on, which it has in place of.
    pub(super) fn join_from(&mut self, start: usize) {
        self.before.truncate(start + 1);
        for positions in (self.last.values_mut()).chain(std::iter::once(&mut self.others)) {
            for position in positions.iter_mut() {
                *position = (*position).min(start);
            }
            positions.dedup();
        }
    }

    /// Begins a calibration, unless one is begun already: its operations, from the next one
    /// added to the schedule at `start`, keep their times against each other. Says whether it
    /// began one, which [`Tracks::close_unit`] ends.
    pub(super) fn open_unit(&mut self, start: usize) -> bool {
        if self.unit.is_some() {
            return false;
        }
        self.unit = Some(Unit {
            start,
            firsts: BTreeMap::new(),
        });
        true
    }

    pub(super) fn close_unit(&mut self) {
        self.unit = None;
    }

    /// Whether a calibration is being added: what is added in a schedule inside it is of it too.
    pub(super) fn is_in_unit(&self) -> bool {
        self.unit.is_some()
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
        if qubits.is_some() && is_on_several(qubits) {
            self.note_sync(qubits);
        }
    }

    /// The operations that end before the next on all of `busy` starts, in the order they were
    /// added.
    fn get_last(&self, busy: Option<&[String]>) -> Vec<usize> {
        let mut last: Vec<usize> = Vec::new();
        match busy {
            Some(busy) => {
                for name in busy {
                    last.extend(self.last.get(name).unwrap_or(&self.others));
                }
            }
            None => {
                for positions in self.last.values() {
                    last.extend(positions);
                }
                last.extend(&self.others);
            }
        }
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
        if self.is_on_all {
            return None;
        }
        Some(self.last.keys().cloned().collect())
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

/// Whether something is on more than one qubit: a bit and a frame have a space in their
/// names, and no qubit does.
fn is_on_several(busy: Option<&[String]>) -> bool {
    busy.is_none_or(|busy| {
        let mut qubits = busy.iter().filter(|name| !name.contains(' '));
        let first = qubits.next();
        qubits.any(|name| Some(name) != first)
    })
}

/// The frames a gate may play on, by the keys of `gate_frames`; none for a gate that keeps
/// no published frame busy.
fn get_frame_keys(gate: &GateOperation) -> Option<Vec<String>> {
    let keys = match gate {
        GateOperation::Rxy { qubit, .. } | GateOperation::Rz { qubit, .. } => {
            vec![format!("{qubit}.01")]
        }
        GateOperation::Measure { qubits, .. } => {
            qubits.iter().map(|qubit| format!("{qubit}.ro")).collect()
        }
        GateOperation::Cz(pair) => vec![
            get_coupler_key(&pair.control, &pair.target),
            format!("{}.01", pair.control),
            format!("{}.01", pair.target),
        ],
        _ => return None,
    };
    Some(keys)
}

/// Places an operation so that it starts when the one at `first` does, which starts after the
/// same operations `before`, and after each of them too.
fn start_with_first(
    schedule: &mut Schedule,
    schedulable: &mut Schedulable,
    first: usize,
    before: &[usize],
) {
    schedulable.ref_op = Some(get_label(schedule, first));
    schedulable.ref_pt = Some(ReferencePoint::Start);
    schedulable.ref_pt_new = Some(ReferencePoint::Start);
    for &position in before {
        schedulable.timing_constraints.push(TimingConstraint {
            ref_schedulable: Some(get_label(schedule, position)),
            ..TimingConstraint::default()
        });
    }
}

/// Places an operation that starts at `index` against what it starts after: one that follows
/// the one before it alone is left as it is, and another is placed against the label of what
/// it follows, which is that operation's position in the schedule.
///
/// From the position `exact_from` on, if it is given, it is placed against each by label, and
/// names its own point: it then stays as far from it however the schedule is compiled.
fn place(
    schedule: &mut Schedule,
    schedulable: &mut Schedulable,
    before: &[usize],
    index: usize,
    exact_from: Option<usize>,
) {
    let get_point = |position: usize| {
        exact_from
            .filter(|&start| position >= start)
            .map(|_| ReferencePoint::Start)
    };
    match before {
        // The first operation starts the schedule, and so does one on what was not used.
        [] if index == 0 => {}
        [] => {
            schedulable.ref_op = Some(get_label(schedule, 0));
            schedulable.ref_pt = Some(ReferencePoint::Start);
        }
        [only] if only + 1 == index && get_point(*only).is_none() => {}
        [first, rest @ ..] => {
            schedulable.ref_op = Some(get_label(schedule, *first));
            schedulable.ref_pt_new = get_point(*first);
            for &position in rest {
                schedulable.timing_constraints.push(TimingConstraint {
                    ref_schedulable: Some(get_label(schedule, position)),
                    ref_pt_new: get_point(position),
                    ..TimingConstraint::default()
                });
            }
        }
    }
}

/// The label of the operation at a position of the schedule, which is the position: given to
/// it if it has none.
pub(super) fn get_label(schedule: &mut Schedule, position: usize) -> String {
    schedule.operations[position]
        .label
        .get_or_insert_with(|| position.to_string())
        .clone()
}
