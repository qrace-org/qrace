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
        // A body that has a box in it comes back here, so the copy it is tried in is not on
        // the stack.
        self.work.spend(self.get_fork_work(), span)?;
        let mut trial = self.fork_to_solve();
        let conditional_frames = trial.conditional_frames;
        trial.add_block(body)?;
        self.keep_reads(&trial);
        let entries = trial.recorder.take().unwrap_or_default();
        if entries.iter().all(|entry| entry.length.terms.is_empty()) {
            return self.add_plain_box(span, seconds, body);
        }
        if trial.conditional_frames != conditional_frames || trial.segment.is_some() {
            let message = "an 'if' on what is measured in a box with a stretch is not converted";
            return Err(get_error(ErrorKind::Unsupported, span, message));
        }
        drop(trial);
        let total = self.solve_box(span, seconds, entries)?;
        let was_filling = std::mem::replace(&mut self.stretches.is_filling, true);
        let result = self.add_timed(span, "box", total, |converter| converter.add_block(body));
        self.stretches.is_filling = was_filling;
        result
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
    let unsupported = |span: Span, message: &str| get_error(ErrorKind::Unsupported, span, message);
    let invalid = |message: &str| get_error(ErrorKind::InvalidInput, span, message);
    if let Some(fault) = entries.iter().find_map(|entry| entry.fault.clone()) {
        return Err(fault);
    }
    let all: BTreeSet<String> = entries
        .iter()
        .filter_map(|entry| entry.qubits.as_ref())
        .flatten()
        .cloned()
        .collect();
    let is_on_all = |entry: &Recorded| {
        entry.qubits.as_ref().is_none_or(|qubits| {
            let own: BTreeSet<&String> = qubits.iter().collect();
            all.iter().all(|qubit| own.contains(qubit))
        })
    };
    // Where nothing is on part of the qubits alone, there is nothing to synchronize.
    let has_parts = entries.iter().any(|entry| !is_on_all(entry));
    let mut cuts: Vec<Vec<Line>> = vec![Vec::new()];
    let mut held: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for entry in &entries {
        let qubits = match &entry.qubits {
            Some(qubits) if !is_on_all(entry) => qubits.iter().cloned().collect(),
            _ => all.clone(),
        };
        if qubits.is_empty() && !all.is_empty() {
            return Err(unsupported(
                entry.span,
                "what plays on frames alone in a box with a stretch is not converted",
            ));
        }
        for other in &entry.others {
            if held.entry(other.clone()).or_insert_with(|| qubits.clone()) != &qubits {
                return Err(unsupported(
                    entry.span,
                    "a frame or a bit that different qubits of a box with a stretch use is not \
                     converted",
                ));
            }
        }
        let length = Linear {
            constant: entry.length.constant * 1e9,
            terms: entry.length.terms.clone(),
        };
        let line = Line {
            qubits,
            length,
            span: entry.span,
        };
        if has_parts && is_on_all(entry) {
            cuts.push(vec![line]);
            cuts.push(Vec::new());
            continue;
        }
        let Some(cut) = cuts.last_mut() else {
            continue;
        };
        let same = cut.iter().position(|other| other.qubits == line.qubits);
        match same {
            Some(index) => {
                let other = &mut cut[index].length;
                *other = std::mem::take(other).add(&line.length, 1.0);
            }
            None if cut
                .iter()
                .any(|other| !other.qubits.is_disjoint(&line.qubits)) =>
            {
                return Err(unsupported(
                    line.span,
                    "a box with a stretch is converted where the statements between two \
                     synchronizations of all its qubits are on the same qubits or on none in \
                     common",
                ));
            }
            None => cut.push(line),
        }
    }

    // The unknowns: the stretches, then how long each cut with a stretch is.
    let stretches: Vec<usize> = entries
        .iter()
        .flat_map(|entry| entry.length.terms.keys().copied())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let is_stretchy = |cut: &Vec<Line>| cut.iter().any(|line| !line.length.terms.is_empty());
    let get_longest = |cut: &Vec<Line>| {
        cut.iter()
            .map(|line| line.length.constant)
            .fold(0.0, f64::max)
    };
    let free_cuts = match seconds {
        Some(_) => cuts.iter().filter(|cut| is_stretchy(cut)).count(),
        None => 0,
    };
    let unknowns = stretches.len() + free_cuts;
    let get_column = |stretch: &usize| stretches.binary_search(stretch).unwrap_or(0);
    let mut equations: Vec<Vec<f64>> = Vec::new();
    let mut shared: Vec<Vec<usize>> = Vec::new();
    let mut fixed = 0.0;
    let mut cut_column = stretches.len();
    for cut in &cuts {
        if !is_stretchy(cut) {
            fixed += get_longest(cut);
            continue;
        }
        for line in cut.iter().filter(|line| !line.length.terms.is_empty()) {
            let mut equation = vec![0.0; unknowns + 1];
            for (stretch, coefficient) in &line.length.terms {
                equation[get_column(stretch)] = *coefficient;
            }
            equation[unknowns] = -line.length.constant;
            match seconds {
                Some(_) => equation[cut_column] = -1.0,
                None => equation[unknowns] += get_longest(cut),
            }
            equations.push(equation);
            shared.push(line.length.terms.keys().map(get_column).collect());
        }
        if seconds.is_some() {
            cut_column += 1;
        }
    }
    if let Some(seconds) = seconds {
        let mut equation = vec![0.0; unknowns + 1];
        equation[stretches.len()..unknowns].fill(1.0);
        equation[unknowns] = seconds * 1e9 - fixed;
        equations.push(equation);
    }
    for (column, stretch) in stretches.iter().enumerate() {
        if let Some(value) = known.get(stretch) {
            let mut equation = vec![0.0; unknowns + 1];
            equation[column] = 1.0;
            equation[unknowns] = value * 1e9;
            equations.push(equation);
        }
    }

    let none = "no lengths of the stretches fill the box: what is on its qubits cannot all be \
                made to end together";
    let solution = solve_shared(equations, unknowns, &shared).ok_or_else(|| invalid(none))?;
    let Some(solution) = solution.into_iter().collect::<Option<Vec<f64>>>() else {
        return Err(unsupported(
            span,
            "the stretches of this box are not determined: more than one choice of lengths \
             fills it, such as stretches on both sides of a synchronization",
        ));
    };
    let mut values = BTreeMap::new();
    for (column, &stretch) in stretches.iter().enumerate() {
        if solution[column] < -TOLERANCE_NS {
            return Err(invalid(&format!(
                "a stretch of the box would be {} ns: what is on its qubits takes longer than \
                 the box",
                (solution[column] * 1e3).round() / 1e3
            )));
        }
        values.insert(stretch, get_rounded(solution[column].max(0.0) * 1e-9));
    }
    // Each cut is as long as its lines with a stretch, and none of the others is longer.
    let mut total = 0.0;
    let mut cut_column = stretches.len();
    for cut in &cuts {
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
        let too_long = cut.iter().any(|line| {
            line.length.terms.is_empty() && line.length.constant > length + TOLERANCE_NS
        });
        if too_long {
            return Err(invalid(none));
        }
        total += length;
    }
    let total = seconds.unwrap_or_else(|| get_rounded(total * 1e-9));
    Ok((total, values))
}
