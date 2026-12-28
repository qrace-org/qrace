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

//! The solving of the linear equations that the stretches of a box or of a schedule give.

/// Below this many nanoseconds a length is nothing.
pub(crate) const TOLERANCE_NS: f64 = 1e-5;
/// A factor this small is one that elimination left of a zero by rounding.
const TOLERANCE_FACTOR: f64 = 1e-9;

/// What the linear equations, each the factors of the unknowns and then what they add up to,
/// make of each unknown: none of one they leave open. None at all if they contradict.
///
/// What is left open is then shared equally: the unknowns of one of `lines` that are open
/// are the same.
pub(crate) fn solve_shared(
    mut equations: Vec<Vec<f64>>,
    unknowns: usize,
    lines: &[Vec<usize>],
) -> Option<Vec<Option<f64>>> {
    let solution = reduce(&equations, unknowns)?;
    if solution.iter().all(Option::is_some) {
        return Some(solution);
    }
    for columns in lines {
        let open: Vec<usize> = columns
            .iter()
            .copied()
            .filter(|&column| solution[column].is_none())
            .collect();
        for pair in open.windows(2) {
            let mut equation = vec![0.0; unknowns + 1];
            equation[pair[0]] = 1.0;
            equation[pair[1]] = -1.0;
            equations.push(equation);
        }
    }
    reduce(&equations, unknowns)
}

/// What the equations make of each unknown, without sharing what they leave open.
fn reduce(equations: &[Vec<f64>], unknowns: usize) -> Option<Vec<Option<f64>>> {
    let mut rows = equations.to_vec();
    let pivot_columns = eliminate(&mut rows, unknowns);
    // A row below the pivots has no unknown left: its last number must be nothing.
    for row in &rows[pivot_columns.len()..] {
        if row[unknowns].abs() > TOLERANCE_NS {
            return None;
        }
    }
    Some(get_determined(&rows, &pivot_columns, unknowns))
}

/// Gauss-Jordan elimination in place. Returns the column of the pivot of each of the first
/// rows.
fn eliminate(rows: &mut [Vec<f64>], unknowns: usize) -> Vec<usize> {
    let mut pivot_columns = Vec::new();
    for column in 0..unknowns {
        let rank = pivot_columns.len();
        // The row with the largest factor, for the least rounding.
        let largest = (rank..rows.len())
            .max_by(|&a, &b| rows[a][column].abs().total_cmp(&rows[b][column].abs()));
        let Some(largest) = largest else {
            continue;
        };
        let is_pivot = rows[largest][column].abs() > TOLERANCE_FACTOR;
        if !is_pivot {
            continue;
        }
        rows.swap(rank, largest);
        let factor = rows[rank][column];
        for value in &mut rows[rank] {
            *value /= factor;
        }
        // A copy, as the other rows are changed while it is read.
        let pivot = rows[rank].clone();
        for (index, row) in rows.iter_mut().enumerate() {
            let times = row[column];
            if index != rank && times != 0.0 {
                for (value, of_pivot) in row.iter_mut().zip(&pivot) {
                    *value -= times * of_pivot;
                }
            }
        }
        pivot_columns.push(column);
    }
    pivot_columns
}

/// The value of each unknown whose row names no other.
fn get_determined(rows: &[Vec<f64>], pivot_columns: &[usize], unknowns: usize) -> Vec<Option<f64>> {
    let mut solution = vec![None; unknowns];
    for (row, &column) in rows.iter().zip(pivot_columns) {
        let is_open =
            (0..unknowns).any(|other| other != column && row[other].abs() > TOLERANCE_FACTOR);
        if !is_open {
            solution[column] = Some(row[unknowns]);
        }
    }
    solution
}
