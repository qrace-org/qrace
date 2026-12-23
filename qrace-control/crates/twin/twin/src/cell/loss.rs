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

//! Loss: the relaxation and dephasing of the modes, as superoperators on the cell's state.

use std::f64::consts::TAU;
use std::sync::Arc;

use nalgebra::DMatrix;
use num_complex::Complex64;

use super::{Blocked, Cell, MIN_ELEMENT, Matrix, Sparse, States, keep};

impl Cell {
    /// The superoperator of the cell's loss alone over a duration in seconds.
    /// The cell's loss over a duration in seconds, which is so close to nothing over a
    /// nanosecond that it is kept by its elements above `MIN_ELEMENT`.
    pub(super) fn get_damping(&mut self, duration: f64) -> Arc<Sparse> {
        let key = (duration * 1e15).round() as i64;
        if !self.dampings.contains_key(&key) {
            let size = self.get_size();
            let liouvillian = get_liouvillian(&Matrix::zeros(size, size), &self.collapses);
            let blocked = self.get_blocked(&liouvillian, duration);
            let mut sparse: Sparse = vec![Vec::new(); size * size];
            for (block, elements) in blocked.iter().zip(&self.differences) {
                for (row, element) in elements.iter().enumerate() {
                    for (column, other) in elements.iter().enumerate() {
                        let value = block[(row, column)];
                        if value.norm() > MIN_ELEMENT {
                            sparse[*element].push((*other, value));
                        }
                    }
                }
            }
            keep(&mut self.dampings, key, Arc::new(sparse));
        }
        Arc::clone(&self.dampings[&key])
    }

    /// The exponential of a superoperator over a duration in seconds, block by block, for one
    /// that keeps the differences of excitations apart.
    pub(super) fn get_blocked(&self, liouvillian: &Matrix, duration: f64) -> Blocked {
        self.differences
            .iter()
            .map(|elements| {
                let block = DMatrix::from_fn(elements.len(), elements.len(), |row, column| {
                    liouvillian[(elements[row], elements[column])]
                });
                (block * Complex64::new(duration, 0.0)).exp()
            })
            .collect()
    }
}

/// The Lindblad superoperator, the Hamiltonian in Hz, on density matrices flattened by rows.
pub(super) fn get_liouvillian(hamiltonian: &Matrix, collapses: &[DMatrix<f64>]) -> Matrix {
    let size = hamiltonian.nrows();
    let identity = Matrix::identity(size, size);
    let commutator =
        hamiltonian.kronecker(&identity) - identity.kronecker(&hamiltonian.transpose());
    let mut liouvillian = commutator * Complex64::new(0.0, -TAU);
    for collapse in collapses {
        let collapse = collapse.map(|value| Complex64::new(value, 0.0));
        let decay = collapse.adjoint() * &collapse;
        liouvillian += collapse.kronecker(&collapse.conjugate());
        liouvillian -= (decay.kronecker(&identity) + identity.kronecker(&decay.transpose()))
            * Complex64::new(0.5, 0.0);
    }
    liouvillian
}

/// Applies a superoperator split by differences of excitations to states.
pub(super) fn apply_sparse(sparse: &Sparse, states: &States) -> States {
    let mut applied = States::zeros(states.nrows(), states.ncols());
    for column in 0..states.ncols() {
        let state = states.column(column);
        for (row, elements) in sparse.iter().enumerate() {
            applied[(row, column)] = elements
                .iter()
                .map(|(other, value)| value * state[*other])
                .sum();
        }
    }
    applied
}

pub(super) fn apply_blocked(
    blocked: &Blocked,
    differences: &[Vec<usize>],
    states: &States,
) -> States {
    let mut applied = States::zeros(states.nrows(), states.ncols());
    for (block, elements) in blocked.iter().zip(differences) {
        let part = DMatrix::from_fn(elements.len(), states.ncols(), |row, column| {
            states[(elements[row], column)]
        });
        let moved = block * part;
        for (row, element) in elements.iter().enumerate() {
            for column in 0..states.ncols() {
                applied[(*element, column)] = moved[(row, column)];
            }
        }
    }
    applied
}

/// Turns each element of states by its difference of excitations times a phase, in turns.
pub(super) fn get_turned(states: &States, coherences: &[f64], phase: f64) -> States {
    let mut turned = states.clone();
    for (row, coherence) in coherences.iter().enumerate() {
        let factor = Complex64::cis(TAU * phase * coherence);
        for value in turned.row_mut(row).iter_mut() {
            *value *= factor;
        }
    }
    turned
}

/// U rho U' of each state; block by block where U keeps the total number of excitations, which
/// each state's elements are given by.
pub(super) fn get_turned_by(states: &States, unitary: &Matrix, totals: &[usize]) -> States {
    let size = unitary.nrows();
    let is_kept = (0..size).all(|row| {
        (0..size).all(|column| {
            totals[row] == totals[column] || unitary[(row, column)] == Complex64::ZERO
        })
    });
    let mut turned = States::zeros(states.nrows(), states.ncols());
    if is_kept {
        let most = totals.iter().copied().max().unwrap_or_default();
        let blocks: Vec<Vec<usize>> = (0..=most)
            .map(|total| (0..size).filter(|index| totals[*index] == total).collect())
            .filter(|block: &Vec<usize>| !block.is_empty())
            .collect();
        let widest = blocks.iter().map(Vec::len).max().unwrap_or_default();
        let mut middle = vec![Complex64::ZERO; widest * widest];
        for (column, state) in states.column_iter().enumerate() {
            for rows in &blocks {
                for others in &blocks {
                    // The block of the state, times the adjoint of the unitary's block of its
                    // columns: `middle[row][other] = sum(state[row][k] * conj(U[other][k]))`.
                    for (row, first) in rows.iter().enumerate() {
                        for (other, second) in others.iter().enumerate() {
                            middle[row * others.len() + other] = (others.iter())
                                .map(|k| state[first * size + k] * unitary[(*second, *k)].conj())
                                .sum();
                        }
                    }
                    // Then the unitary's block of the rows times that.
                    for first in rows {
                        for (other, second) in others.iter().enumerate() {
                            turned[(first * size + second, column)] = (rows.iter().enumerate())
                                .map(|(row, k)| {
                                    unitary[(*first, *k)] * middle[row * others.len() + other]
                                })
                                .sum();
                        }
                    }
                }
            }
        }
        return turned;
    }
    let adjoint = unitary.adjoint();
    for (column, state) in states.column_iter().enumerate() {
        let density = Matrix::from_fn(size, size, |row, other| state[row * size + other]);
        let moved = unitary * density * &adjoint;
        for row in 0..size {
            for other in 0..size {
                turned[(row * size + other, column)] = moved[(row, other)];
            }
        }
    }
    turned
}
