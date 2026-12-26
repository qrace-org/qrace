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

//! Boxes, and the stretches in them solved as equations of their lines.

use std::collections::{BTreeMap, BTreeSet};

use rfqontrol_error::{Detail, Error, ErrorKind, Result};
use rfqontrol_qasm::ast::{Span, Statement};

use super::{Linear, MAX_SOLVING, Recorded, get_rounded};
use crate::convert::{Converter, get_error};
use crate::linear::{TOLERANCE_NS, solve_shared};

impl Converter<'_> {
    /// Converts a box, which lasts `seconds` if it is given a length.
    pub(crate) fn add_box(
        &mut self,
        span: Span,
        seconds: Option<f64>,
        body: &[Statement],
    ) -> Result<()> {
        // A box that has no stretch to solve is converted once, whatever is in it.
        if self.stretches.is_used && self.stretches.needs_solving(body) {
            return self.add_solved_box(span, seconds, body);
        }
        self.add_plain_box(span, seconds, body)
    }

    /// A box whose stretches, if it has any, need no solving.
    pub(super) fn add_plain_box(
        &mut self,
        span: Span,
        seconds: Option<f64>,
        body: &[Statement],
    ) -> Result<()> {
        match seconds {
            Some(seconds) => {
                self.add_timed(span, "box", seconds, |converter| converter.add_block(body))
            }
            None => self.add_block(body),
        }
    }

    /// A box that may have stretches to solve. It is converted twice, and what is in it
    /// more often where one such box is in another, so they nest only so deep.
    pub(super) fn add_solved_box(
        &mut self,
        span: Span,
        seconds: Option<f64>,
        body: &[Statement],
    ) -> Result<()> {
        if self.solving >= MAX_SOLVING {
            return Err(get_too_deep_to_solve(span));
        }
        self.solving += 1;
        let result = self.add_stretched_box(span, seconds, body);
        self.solving -= 1;
        result
    }

    /// The stretches of a box are solved, and it is converted with what they are.
    pub(super) fn add_stretched_box(
        &mut self,
        span: Span,
        seconds: Option<f64>,
        body: &[Statement],
    ) -> Result<()> {
        let (entries, is_conditional) = self.record_box(span, body)?;
        if entries.iter().all(|entry| entry.length.terms.is_empty()) {
            return self.add_plain_box(span, seconds, body);
        }
        if is_conditional {
            let message = "an 'if' on what is measured in a box with a stretch is not converted";
            return Err(get_error(ErrorKind::Unsupported, span, message));
        }
        let total = self.solve_box(span, seconds, entries)?;
        let was_filling = std::mem::replace(&mut self.stretches.is_filling, true);
        let result = self.add_timed(span, "box", total, |converter| converter.add_block(body));
        self.stretches.is_filling = was_filling;
        result
    }

    /// Converts the statements of a box apart, and gives what was recorded of each, and
    /// whether there is an `if` on what is measured among them.
    #[inline(never)]
    fn record_box(&mut self, span: Span, body: &[Statement]) -> Result<(Vec<Recorded>, bool)> {
        // A body that has a box in it comes back here, so the copy it is tried in is not on
        // the stack.
        self.work.spend(self.get_fork_work(), span)?;
        let mut trial = self.fork_to_solve();
        let conditional_frames = trial.conditional_frames;
        trial.add_block(body)?;
        self.keep_reads(&trial);
        let entries = trial.recorder.take().unwrap_or_default();
        let is_conditional =
            trial.conditional_frames != conditional_frames || trial.segment.is_some();
        Ok((entries, is_conditional))
    }

    /// A copy in which the statements of a box are recorded, and nothing of them filled in.
    #[inline(never)]
    pub(super) fn fork_to_solve(&mut self) -> Box<Self> {
        let mut trial = Box::new(self.fork());
        trial.recorder = Some(Vec::new());
        trial.stretches.is_filling = false;
        trial
    }

    /// Solves the stretches of a box from its statements, and gives how long it takes.
    #[inline(never)]
    pub(super) fn solve_box(
        &mut self,
        span: Span,
        seconds: Option<f64>,
        entries: Vec<Recorded>,
    ) -> Result<f64> {
        // The equations take the time of their number and that of the stretches, squared.
        let count = entries
            .iter()
            .filter(|entry| !entry.length.terms.is_empty())
            .count() as u64;
        let work = count.saturating_mul(count).saturating_mul(count) / 64;
        self.work.spend(work.max(entries.len() as u64), span)?;
        let (total, values) = solve(span, seconds, entries, &self.stretches.values)?;
        self.stretches.values.extend(values);
        // In a box whose stretches are solved, this one is one statement of the outer one.
        if self.recorder.is_some() {
            let message = "a box without a duration that has a stretch, in another box with one, \
                           is not converted: give it a duration";
            return Err(get_error(ErrorKind::Unsupported, span, message));
        }
        Ok(total)
    }
}

/// The error of a box with stretches inside too many others.
#[inline(never)]
pub(super) fn get_too_deep_to_solve(span: Span) -> Error {
    let message = format!(
        "boxes whose stretches are solved are inside one another more than {MAX_SOLVING} deep"
    );
    get_error(ErrorKind::Unsupported, span, &message).with_detail(Detail::TooDeep {
        max: MAX_SOLVING as u64,
    })
}

/// The qubits that are held together between two synchronizations, and how long what is on
/// them takes, in ns.
pub(super) struct Line {
    qubits: BTreeSet<String>,
    length: Linear,
    span: Span,
}

/// How long a box with stretches lasts, in seconds, and what each of its stretches is.
///
/// The box is cut where all its qubits are synchronized. In each cut, the qubits that are on
/// statements together make a line, and each line with a stretch fills the cut: it lasts as
/// long as the longest, or, in a box with a duration, what that leaves. Stretches that the
/// equations leave open are the same length where they are in one line.
pub(super) fn solve(
    span: Span,
    seconds: Option<f64>,
    entries: Vec<Recorded>,
    known: &BTreeMap<usize, f64>,
) -> Result<(f64, BTreeMap<usize, f64>)> {
    if let Some(fault) = entries.iter().find_map(|entry| entry.fault.clone()) {
        return Err(fault);
    }
    let cuts = get_cuts(&entries)?;
    let unknowns = Unknowns::new(&entries, &cuts, seconds);
    let (equations, shared) = get_equations(&cuts, &unknowns, seconds, known);

    let solution = solve_equations(span, equations, unknowns.count, &shared)?;
    let values = get_values(span, &unknowns.stretches, &solution)?;

    let Some(total) = get_total(&cuts, &unknowns, seconds, &solution) else {
        return Err(get_not_filled(span));
    };
    let total = seconds.unwrap_or_else(|| get_rounded(total * 1e-9));
    Ok((total, values))
}

/// The value of each unknown of the equations of a box.
fn solve_equations(
    span: Span,
    equations: Vec<Vec<f64>>,
    count: usize,
    shared: &[Vec<usize>],
) -> Result<Vec<f64>> {
    let solution = solve_shared(equations, count, shared).ok_or_else(|| get_not_filled(span))?;
    let Some(solution) = solution.into_iter().collect::<Option<Vec<f64>>>() else {
        return Err(get_error(
            ErrorKind::Unsupported,
            span,
            "the stretches of this box are not determined: more than one choice of lengths \
             fills it, such as stretches on both sides of a synchronization",
        ));
    };
    Ok(solution)
}

/// The error of a box that no lengths of its stretches fill.
fn get_not_filled(span: Span) -> Error {
    let message = "no lengths of the stretches fill the box: what is on its qubits cannot all be \
                   made to end together";
    get_error(ErrorKind::InvalidInput, span, message)
}

/// What the equations of a box are solved for: its stretches, and then, in a box with a
/// duration, how long each cut with a stretch is.
struct Unknowns {
    stretches: Vec<usize>,
    count: usize,
}

impl Unknowns {
    fn new(entries: &[Recorded], cuts: &[Vec<Line>], seconds: Option<f64>) -> Self {
        // Each stretch once, in the order of its number.
        let mut unique = BTreeSet::new();
        for entry in entries {
            unique.extend(entry.length.terms.keys().copied());
        }
        let stretches: Vec<usize> = unique.into_iter().collect();
        let free_cuts = match seconds {
            Some(_) => cuts.iter().filter(|cut| is_stretchy(cut)).count(),
            None => 0,
        };
        let count = stretches.len() + free_cuts;
        Self { stretches, count }
    }

    fn get_column(&self, stretch: &usize) -> usize {
        self.stretches.binary_search(stretch).unwrap_or(0)
    }
}

fn is_stretchy(cut: &[Line]) -> bool {
    cut.iter().any(|line| !line.length.terms.is_empty())
}

/// How long the longest line of a cut is with nothing waited for a stretch.
fn get_longest(cut: &[Line]) -> f64 {
    let mut longest = 0.0_f64;
    for line in cut {
        longest = longest.max(line.length.constant);
    }
    longest
}

/// Cuts the statements of a box where all its qubits are synchronized, into lines.
fn get_cuts(entries: &[Recorded]) -> Result<Vec<Vec<Line>>> {
    let mut all: BTreeSet<String> = BTreeSet::new();
    for entry in entries {
        all.extend(entry.qubits.iter().flatten().cloned());
    }
    // Where nothing is on part of the qubits alone, there is nothing to synchronize.
    let has_parts = entries.iter().any(|entry| !is_on_all(entry, &all));
    let mut cuts: Vec<Vec<Line>> = vec![Vec::new()];
    // The qubits that use each frame or bit.
    let mut held: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for entry in entries {
        let qubits = match &entry.qubits {
            Some(qubits) if !is_on_all(entry, &all) => qubits.iter().cloned().collect(),
            _ => all.clone(),
        };
        if qubits.is_empty() && !all.is_empty() {
            return Err(get_error(
                ErrorKind::Unsupported,
                entry.span,
                "what plays on frames alone in a box with a stretch is not converted",
            ));
        }
        note_held(&mut held, entry, &qubits)?;
        let line = get_line(entry, qubits);
        // What is on all qubits is a cut of its own.
        if has_parts && is_on_all(entry, &all) {
            cuts.push(vec![line]);
            cuts.push(Vec::new());
            continue;
        }
        if let Some(cut) = cuts.last_mut() {
            add_line(cut, line)?;
        }
    }
    Ok(cuts)
}

/// Whether a statement of a box is on all of the qubits of the box.
fn is_on_all(entry: &Recorded, all: &BTreeSet<String>) -> bool {
    let Some(qubits) = &entry.qubits else {
        return true;
    };
    let own: BTreeSet<&String> = qubits.iter().collect();
    all.iter().all(|qubit| own.contains(qubit))
}

/// Notes which qubits use each frame and bit of a statement, and refuses one that others use
/// too.
fn note_held(
    held: &mut BTreeMap<String, BTreeSet<String>>,
    entry: &Recorded,
    qubits: &BTreeSet<String>,
) -> Result<()> {
    for other in &entry.others {
        let users = held.entry(other.clone()).or_insert_with(|| qubits.clone());
        if users != qubits {
            return Err(get_error(
                ErrorKind::Unsupported,
                entry.span,
                "a frame or a bit that different qubits of a box with a stretch use is not \
                 converted",
            ));
        }
    }
    Ok(())
}

/// What a statement is as a line of its own, with its length in ns.
fn get_line(entry: &Recorded, qubits: BTreeSet<String>) -> Line {
    let length = Linear {
        constant: entry.length.constant * 1e9,
        terms: entry.length.terms.clone(),
    };
    Line {
        qubits,
        length,
        span: entry.span,
    }
}

/// Adds a line to a cut: to the line on the same qubits, or as a line of its own.
fn add_line(cut: &mut Vec<Line>, line: Line) -> Result<()> {
    for other in cut.iter_mut() {
        if other.qubits == line.qubits {
            other.length = std::mem::take(&mut other.length).add(&line.length, 1.0);
            return Ok(());
        }
    }
    if cut
        .iter()
        .any(|other| !other.qubits.is_disjoint(&line.qubits))
    {
        return Err(get_error(
            ErrorKind::Unsupported,
            line.span,
            "a box with a stretch is converted where the statements between two \
             synchronizations of all its qubits are on the same qubits or on none in common",
        ));
    }
    cut.push(line);
    Ok(())
}

/// The equations of a box, each a row, and for each the stretches that are one length where
/// the equations leave them open.
fn get_equations(
    cuts: &[Vec<Line>],
    unknowns: &Unknowns,
    seconds: Option<f64>,
    known: &BTreeMap<usize, f64>,
) -> (Vec<Vec<f64>>, Vec<Vec<usize>>) {
    let count = unknowns.count;
    let stretch_count = unknowns.stretches.len();
    let mut equations: Vec<Vec<f64>> = Vec::new();
    let mut shared: Vec<Vec<usize>> = Vec::new();
    // How long the cuts without a stretch are together.
    let mut fixed = 0.0;
    let mut cut_column = stretch_count;
    for cut in cuts {
        if !is_stretchy(cut) {
            fixed += get_longest(cut);
            continue;
        }
        for line in cut.iter().filter(|line| !line.length.terms.is_empty()) {
            let mut equation = vec![0.0; count + 1];
            for (stretch, coefficient) in &line.length.terms {
                equation[unknowns.get_column(stretch)] = *coefficient;
            }
            equation[count] = -line.length.constant;
            match seconds {
                Some(_) => equation[cut_column] = -1.0,
                None => equation[count] += get_longest(cut),
            }
            equations.push(equation);
            let stretches = line.length.terms.keys();
            let columns = stretches.map(|stretch| unknowns.get_column(stretch));
            shared.push(columns.collect());
        }
        if seconds.is_some() {
            cut_column += 1;
        }
    }
    // In a box with a duration, the cuts add up to it.
    if let Some(seconds) = seconds {
        let mut equation = vec![0.0; count + 1];
        equation[stretch_count..count].fill(1.0);
        equation[count] = seconds * 1e9 - fixed;
        equations.push(equation);
    }
    // A stretch that an earlier box solved is what it was there.
    for (column, stretch) in unknowns.stretches.iter().enumerate() {
        if let Some(value) = known.get(stretch) {
            let mut equation = vec![0.0; count + 1];
            equation[column] = 1.0;
            equation[count] = value * 1e9;
            equations.push(equation);
        }
    }
    (equations, shared)
}

/// The length of each stretch in seconds, none of which may be negative.
fn get_values(span: Span, stretches: &[usize], solution: &[f64]) -> Result<BTreeMap<usize, f64>> {
    let mut values = BTreeMap::new();
    for (column, &stretch) in stretches.iter().enumerate() {
        if solution[column] < -TOLERANCE_NS {
            let message = format!(
                "a stretch of the box would be {} ns: what is on its qubits takes longer than \
                 the box",
                (solution[column] * 1e3).round() / 1e3
            );
            return Err(get_error(ErrorKind::InvalidInput, span, &message));
        }
        values.insert(stretch, get_rounded(solution[column].max(0.0) * 1e-9));
    }
    Ok(values)
}

/// How long the cuts are together, in ns. Each is as long as its lines with a stretch; none
/// if one of the others is longer.
fn get_total(
    cuts: &[Vec<Line>],
    unknowns: &Unknowns,
    seconds: Option<f64>,
    solution: &[f64],
) -> Option<f64> {
    let mut total = 0.0;
    let mut cut_column = unknowns.stretches.len();
    for cut in cuts {
        if !is_stretchy(cut) {
            total += get_longest(cut);
            continue;
        }
        let length = match seconds {
            Some(_) => {
                cut_column += 1;
                solution[cut_column - 1]
            }
            None => get_longest(cut),
        };
        let is_too_long = cut.iter().any(|line| {
            line.length.terms.is_empty() && line.length.constant > length + TOLERANCE_NS
        });
        if is_too_long {
            return None;
        }
        total += length;
    }
    Some(total)
}
