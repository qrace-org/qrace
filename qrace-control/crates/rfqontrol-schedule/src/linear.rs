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
    let mut pivots = Vec::new();
    for column in 0..unknowns {
        let rank = pivots.len();
        let largest = (rank..rows.len())
            .max_by(|&a, &b| rows[a][column].abs().total_cmp(&rows[b][column].abs()));
        let Some(largest) = largest.filter(|&row| rows[row][column].abs() > 1e-9) else {
            continue;
        };
        rows.swap(rank, largest);
        let factor = rows[rank][column];
        rows[rank].iter_mut().for_each(|value| *value /= factor);
        let pivot = rows[rank].clone();
        for (index, row) in rows.iter_mut().enumerate() {
            let times = row[column];
            if index != rank && times != 0.0 {
                for (value, of_pivot) in row.iter_mut().zip(&pivot) {
                    *value -= times * of_pivot;
                }
            }
        }
        pivots.push(column);
    }
    if rows[pivots.len()..]
        .iter()
        .any(|row| row[unknowns].abs() > TOLERANCE_NS)
    {
        return None;
    }
    let mut solution = vec![None; unknowns];
    for (row, &column) in rows.iter().zip(&pivots) {
        let is_open = (0..unknowns).any(|other| other != column && row[other].abs() > 1e-9);
        if !is_open {
            solution[column] = Some(row[unknowns]);
        }
    }
    Some(solution)
}
