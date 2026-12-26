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

//! Crosstalk compensation: what a pulse would add to other ports and clocks is taken from
//! them, as qblox-scheduler does with the `crosstalk` of the hardware options.

use std::collections::BTreeSet;

use rfqontrol_error::{Error, ErrorKind, Result};
use rfqontrol_schedule::{Complex64, PulseOperation, TimedOperation, TimedSchedule};

use super::assign::get_port_clock;
use crate::config::HardwareOptions;

/// The inverse of the crosstalk matrix: what is played on each port and clock for one unit
/// asked of another.
#[derive(Debug, Default)]
pub(crate) struct Crosstalk {
    /// `port-clock`, in order. Empty if the configuration has no crosstalk.
    port_clocks: Vec<String>,
    /// By the port and clock a pulse is on, then by the one it is played on.
    inverse: Vec<Vec<Complex64>>,
}

impl Crosstalk {
    pub(crate) fn new(options: &HardwareOptions) -> Result<Self> {
        let port_clocks = get_named_port_clocks(options)?;
        let matrix = get_matrix(options, &port_clocks);
        let inverse = invert(matrix)
            .ok_or_else(|| get_error("the 'crosstalk' matrix cannot be inverted".to_owned()))?;
        Ok(Self {
            port_clocks,
            inverse,
        })
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.port_clocks.is_empty()
    }

    /// The factor a pulse asked of `source` is played with on `destination`, both
    /// `port-clock`; `None` if it plays nothing there.
    pub(crate) fn get_factor(&self, source: &str, destination: &str) -> Option<Complex64> {
        if self.is_empty() {
            if source != destination {
                return None;
            }
            return Some(Complex64::new(1.0, 0.0));
        }
        // A closure: the position of a port and clock in the matrix.
        let find = |name: &str| {
            self.port_clocks
                .binary_search_by(|known| known.as_str().cmp(name))
                .ok()
        };
        // Each `?` returns `None` from the function for a name that is not in the matrix.
        let factor = self.inverse[find(source)?][find(destination)?];
        // The pulse itself is scaled even by zero.
        if source != destination && factor == Complex64::new(0.0, 0.0) {
            return None;
        }
        Some(factor)
    }

    /// Adds the ports and clocks that only compensate others, after those that the schedule
    /// has, and checks that the crosstalk covers what the schedule plays.
    pub(crate) fn add_port_clocks(
        &self,
        schedule: &TimedSchedule,
        port_clocks: &mut Vec<(String, String)>,
    ) -> Result<()> {
        if self.is_empty() {
            return Ok(());
        }
        for timed in &schedule.operations {
            check_has_no_nested_pulse(&timed.operation)?;
            let Some((port, clock)) = get_pulse_port_clock(&timed.operation) else {
                continue;
            };
            let source = get_port_clock(port, clock);
            if self.port_clocks.binary_search(&source).is_err() {
                return Err(get_error(format!(
                    "a pulse is on '{source}', which 'crosstalk' does not name; it names every \
                     port and clock that pulses are played on"
                )));
            }
            self.add_destinations(&source, port_clocks);
        }
        Ok(())
    }

    /// The operations of a schedule as a port and clock plays them: its own with the pulses
    /// scaled, then the pulses of others that it compensates, moved to it. Each comes with
    /// its position in the schedule and the factor of its pulse.
    pub(crate) fn get_operations(
        &self,
        operations: &[TimedOperation],
        port: &str,
        clock: &str,
    ) -> Vec<(usize, TimedOperation, Complex64)> {
        let here = get_port_clock(port, clock);
        let one = Complex64::new(1.0, 0.0);
        let mut own = Vec::with_capacity(operations.len());
        let mut others = Vec::new();
        for (index, timed) in operations.iter().enumerate() {
            // The port and clock of a pulse that crosstalk may move or scale.
            let source = match get_pulse_port_clock(&timed.operation) {
                Some((port, clock)) if !self.is_empty() => Some(get_port_clock(port, clock)),
                _ => None,
            };
            match source {
                Some(source) if source != here => {
                    if let Some(factor) = self.get_factor(&source, &here) {
                        let mut moved = timed.clone();
                        move_pulse(&mut moved.operation, port, clock);
                        others.push((index, moved, factor));
                    }
                }
                Some(source) => {
                    let factor = self.get_factor(&source, &here).unwrap_or(one);
                    own.push((index, timed.clone(), factor));
                }
                None => own.push((index, timed.clone(), one)),
            }
        }
        own.extend(others);
        own
    }

    /// Adds the ports and clocks that a pulse on `source` is played on, if they are not there.
    fn add_destinations(&self, source: &str, port_clocks: &mut Vec<(String, String)>) {
        for destination in &self.port_clocks {
            if self.get_factor(source, destination).is_none() {
                continue;
            }
            let Some((port, clock)) = destination.split_once('-') else {
                continue;
            };
            if !port_clocks
                .iter()
                .any(|(known_port, known_clock)| known_port == port && known_clock == clock)
            {
                port_clocks.push((port.to_owned(), clock.to_owned()));
            }
        }
    }
}

/// The port and clock of a pulse: an operation that plays a waveform.
pub(crate) fn get_pulse_port_clock(operation: &PulseOperation) -> Option<(&str, &str)> {
    match operation {
        PulseOperation::SquarePulse { port, clock, .. }
        | PulseOperation::DragPulse { port, clock, .. }
        | PulseOperation::GaussPulse { port, clock, .. }
        | PulseOperation::RampPulse { port, clock, .. }
        | PulseOperation::SoftSquarePulse { port, clock, .. }
        | PulseOperation::NumericalPulse { port, clock, .. } => Some((port, clock)),
        _ => None,
    }
}

fn move_pulse(operation: &mut PulseOperation, new_port: &str, new_clock: &str) {
    match operation {
        PulseOperation::SquarePulse { port, clock, .. }
        | PulseOperation::DragPulse { port, clock, .. }
        | PulseOperation::GaussPulse { port, clock, .. }
        | PulseOperation::RampPulse { port, clock, .. }
        | PulseOperation::SoftSquarePulse { port, clock, .. }
        | PulseOperation::NumericalPulse { port, clock, .. } => {
            new_port.clone_into(port);
            new_clock.clone_into(clock);
        }
        _ => {}
    }
}

/// Every `port-clock` that `crosstalk` names, in order.
fn get_named_port_clocks(options: &HardwareOptions) -> Result<Vec<String>> {
    // A set, which keeps each name once and in order.
    let mut named: BTreeSet<&String> = BTreeSet::new();
    for (source, row) in &options.crosstalk {
        named.insert(source);
        named.extend(row.keys());
    }
    if let Some(name) = named.iter().find(|name| name.split('-').count() != 2) {
        return Err(get_error(format!(
            "'{name}' in 'crosstalk' is not a port and a clock, such as 'q0:fl-cl0.baseband'"
        )));
    }
    Ok(named.into_iter().cloned().collect())
}

/// The crosstalk matrix, by the port and clock a signal is on and the one it reaches. What
/// `crosstalk` does not say is as the identity has it.
fn get_matrix(options: &HardwareOptions, port_clocks: &[String]) -> Vec<Vec<Complex64>> {
    // A closure: the position of a name, all of which are in `port_clocks`.
    let get_index = |name: &String| port_clocks.binary_search(name).unwrap_or_default();
    let mut matrix = get_identity(port_clocks.len());
    for (source, row) in &options.crosstalk {
        for (destination, value) in row {
            matrix[get_index(source)][get_index(destination)] = value.0;
        }
    }
    matrix
}

/// Refuses a pulse in the body of a loop or a conditional.
fn check_has_no_nested_pulse(operation: &PulseOperation) -> Result<()> {
    let nested = match operation {
        PulseOperation::LoopOperation { operations, .. }
        | PulseOperation::ConditionalOperation { operations, .. } => operations.as_slice(),
        _ => &[],
    };
    if has_pulse(nested) {
        return Err(Error::new(
            ErrorKind::Unsupported,
            "a pulse in a LoopOperation or a ConditionalOperation with 'crosstalk' in \
             the hardware options, which qblox-scheduler does not compensate there"
                .to_owned(),
        ));
    }
    Ok(())
}

fn has_pulse(operations: &[TimedOperation]) -> bool {
    operations.iter().any(|timed| match &timed.operation {
        PulseOperation::LoopOperation { operations, .. }
        | PulseOperation::ConditionalOperation { operations, .. } => has_pulse(operations),
        operation => get_pulse_port_clock(operation).is_some(),
    })
}

/// The inverse of a square matrix, by LU factorisation with partial pivoting, choosing the
/// pivot as LAPACK does, so that the zeros of the inverse are those of numpy's. `None` if it
/// has none.
fn invert(mut matrix: Vec<Vec<Complex64>>) -> Option<Vec<Vec<Complex64>>> {
    let size = matrix.len();
    let zero = Complex64::new(0.0, 0.0);
    let mut inverse = get_identity(size);
    for column in 0..size {
        let pivot = find_pivot(&matrix, column);
        if matrix[pivot][column] == zero {
            return None;
        }
        matrix.swap(column, pivot);
        inverse.swap(column, pivot);
        eliminate_below(&mut matrix, &mut inverse, column);
    }
    substitute_back(&matrix, &mut inverse);
    Some(inverse)
}

/// The identity matrix of a size.
fn get_identity(size: usize) -> Vec<Vec<Complex64>> {
    let mut identity = vec![vec![Complex64::new(0.0, 0.0); size]; size];
    for (index, row) in identity.iter_mut().enumerate() {
        row[index] = Complex64::new(1.0, 0.0);
    }
    identity
}

/// The row, from the diagonal down, with the largest entry in a column: the first of equals.
fn find_pivot(matrix: &[Vec<Complex64>], column: usize) -> usize {
    // LAPACK's size of a complex number, not its absolute value.
    let get_magnitude = |value: Complex64| value.re.abs() + value.im.abs();
    let mut pivot = column;
    for row in column + 1..matrix.len() {
        if get_magnitude(matrix[row][column]) > get_magnitude(matrix[pivot][column]) {
            pivot = row;
        }
    }
    pivot
}

/// Subtracts the row of the pivot from those below it, so that the column is zero there, and
/// does the same to the inverse.
fn eliminate_below(matrix: &mut [Vec<Complex64>], inverse: &mut [Vec<Complex64>], column: usize) {
    let size = matrix.len();
    for row in column + 1..size {
        let factor = matrix[row][column] / matrix[column][column];
        if factor == Complex64::new(0.0, 0.0) {
            continue;
        }
        for other in column..size {
            let value = matrix[column][other];
            matrix[row][other] -= factor * value;
        }
        for other in 0..size {
            let value = inverse[column][other];
            inverse[row][other] -= factor * value;
        }
    }
}

/// Solves for the inverse, from the last row up, once `matrix` is zero below its diagonal.
fn substitute_back(matrix: &[Vec<Complex64>], inverse: &mut [Vec<Complex64>]) {
    let size = matrix.len();
    for row in (0..size).rev() {
        for other in 0..size {
            let mut value = inverse[row][other];
            for column in row + 1..size {
                value -= matrix[row][column] * inverse[column][other];
            }
            inverse[row][other] = value / matrix[row][row];
        }
    }
}

fn get_error(message: String) -> Error {
    Error::new(ErrorKind::InvalidInput, message)
}
