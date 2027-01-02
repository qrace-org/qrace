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

//! Holding what a node plays and sets to the limits of its session.
//!
//! `program` checks one compiled program. Here is what spans several: a node's whole grid before any of it is
//! played, what its run has come to so far, and its currents. `hardware` refuses the corrections that would change
//! a program once it is checked.

mod hardware;
mod program;

use std::collections::BTreeMap;

use qrace_control::spirack::Span;

use crate::Error;
use crate::limits::{FrameKind, Limits};
use crate::nodes::Node;
use crate::state::Record;

pub(super) use self::hardware::check_hardware;
pub(super) use self::program::check_program;

use super::Session;
use super::measure::Prepared;
use super::sweeps::{get_point_count, get_sweeps};

/// How far beyond a limit a value may be from rounding, as a part of it.
const ROUNDING: f64 = 1e-9;

/// What programs come to, over their repetitions.
#[derive(Default)]
pub(super) struct Usage {
    /// The energy on each port.
    pub(super) energies: BTreeMap<String, f64>,
    /// How long they play, in seconds.
    pub(super) duration: f64,
}

/// What is measured together over its whole grid: qubits, or couplers with theirs, at a number of currents.
pub(super) struct Grid {
    pub(super) records: Vec<(String, Record)>,
    pub(super) couplers: Vec<(String, Record)>,
    pub(super) currents: usize,
    /// Whether a search chooses which of its points to measure, as it goes.
    pub(super) is_searched: bool,
}

impl Usage {
    /// Adds what the programs of `prepared` come to, each run `times` times.
    fn add(&mut self, prepared: &Prepared, times: usize) {
        for program in &prepared.compiled {
            for (port, energy) in &program.usage.energies {
                *self.energies.entry(port.clone()).or_default() += energy * times as f64;
            }
            self.duration += program.usage.duration * times as f64;
        }
    }

    /// That one run of a node may come to this much.
    fn check(&self, limits: &Limits) -> Result<(), Error> {
        check_energies(
            &self.energies,
            &limits.max_energy_per_run,
            "max_energy_per_run",
        )?;
        check_at_most(
            "max_run_duration",
            limits.max_run_duration,
            self.duration,
            "s",
            "the programs of the run together",
        )
    }
}

impl Session {
    /// That all of a node's `grids` is within the limits, before any of it is played. Of one that is searched only a
    /// part is measured, so what that comes to is known only as it goes.
    pub(super) fn check_grids(&mut self, node: &Node, grids: &[Grid]) -> Result<(), Error> {
        let Some(limits) = self.config.limits.clone() else {
            return Ok(());
        };
        let mut usage = Usage::default();
        for grid in grids {
            let sweeps = get_sweeps(node, &grid.records, &self.config)?;
            check_points(&limits, grid, get_point_count(&sweeps))?;
            let prepared = self.prepare(node, &grid.records, &grid.couplers, None)?;
            if !grid.is_searched {
                usage.add(&prepared, grid.currents);
            }
        }
        usage.check(&limits)
    }

    /// Adds to what the node's run has come to the programs of `prepared`, each run at each of `currents`
    /// currents, and fails if that is beyond a limit.
    pub(super) fn add_usage(&mut self, prepared: &Prepared, currents: usize) -> Result<(), Error> {
        let Some(limits) = &self.config.limits else {
            return Ok(());
        };
        self.usage.add(prepared, currents);
        self.usage.check(limits)
    }
}

/// That a program runs no more often than the limits allow.
fn check_repetitions(limits: &Limits, repetitions: u32) -> Result<(), Error> {
    check_at_most(
        "max_repetitions",
        limits.max_repetitions as f64,
        f64::from(repetitions),
        "",
        "the repetitions of its program",
    )
}

/// That a coupler may be at `current`, where the session has limits.
pub(super) fn check_current(
    limits: Option<&Limits>,
    coupler: &str,
    current: f64,
) -> Result<(), Error> {
    let Some(limits) = limits else {
        return Ok(());
    };
    check_at_most(
        "max_current",
        limits.max_current,
        current.abs(),
        "A",
        &format!("the current of {coupler}"),
    )
}

/// That a coupler that is at `current` may be put back there, where the session has limits.
pub(super) fn check_found_current(
    limits: Option<&Limits>,
    coupler: &str,
    current: f64,
) -> Result<(), Error> {
    // A DAC that was set to the limit itself may be up to a step beyond it, as it rounds down.
    let step = Span::RangeMaxBi.get_stepsize();
    if limits.is_some_and(|limits| current.abs() <= limits.max_current + step) {
        return Ok(());
    }
    check_current(limits, coupler, current)
}

/// That a grid has no more points, over its currents, than the limits allow.
fn check_points(limits: &Limits, grid: &Grid, points: usize) -> Result<(), Error> {
    let elements = if grid.couplers.is_empty() {
        &grid.records
    } else {
        &grid.couplers
    };
    let names: Vec<&str> = elements.iter().map(|(name, _)| name.as_str()).collect();
    check_at_most(
        "max_points",
        limits.max_points as f64,
        points as f64 * grid.currents as f64,
        "",
        &format!("the points of {}", names.join(", ")),
    )
}

/// That the energy on each port is at most the limit `name` of its kind.
fn check_energies(
    energies: &BTreeMap<String, f64>,
    limits: &BTreeMap<FrameKind, f64>,
    name: &str,
) -> Result<(), Error> {
    for (port, energy) in energies {
        let limit = get_limit_of(limits, name, port)?;
        check_at_most(name, limit, *energy, "s", &format!("the energy on {port}"))?;
    }
    Ok(())
}

/// The limit `name` of the kind of frame on `port`.
fn get_limit_of(limits: &BTreeMap<FrameKind, f64>, name: &str, port: &str) -> Result<f64, Error> {
    let Some(kind) = FrameKind::from_port(port) else {
        return Err(Error::invalid_input(format!(
            "{port} is the port of no qubit or coupler: with limits, a program plays on theirs only"
        )));
    };
    let Some(limit) = limits.get(&kind) else {
        return Err(Error::invalid_input(format!(
            "{port} may not be played on: {name} has no limit for {kind}"
        )));
    };
    Ok(*limit)
}

/// That `value`, which `what` is, is at most `limit`, the limit `name`.
fn check_at_most(name: &str, limit: f64, value: f64, unit: &str, what: &str) -> Result<(), Error> {
    // Not `>`, so that a value that is not a number is refused too.
    if value <= limit * (1.0 + ROUNDING) {
        return Ok(());
    }
    let value = format!("{value} {unit}");
    let limit = format!("{limit} {unit}");
    Err(Error::invalid_input(format!(
        "{what}, {}, is beyond {name}, {}",
        value.trim_end(),
        limit.trim_end()
    )))
}
