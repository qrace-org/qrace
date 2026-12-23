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

//! The Hamiltonian of a cell: its basis, its energies, and their fit to the frequencies given.

use nalgebra::{DMatrix, SymmetricEigen};
use num_complex::Complex64;

use super::{Cell, FIT_ITERATIONS, LEVELS, MAX_EXCITATIONS, MAX_MODES, Matrix};
use crate::config::{Coupler, Transmon};
use crate::flux::get_coupler_frequency;
use crate::{Error, Result};

impl Cell {
    /// The Hamiltonian in a frame that turns every excitation at a frequency, in Hz.
    pub(super) fn get_frame_hamiltonian(&self, frequency: f64) -> Matrix {
        let mut frame = self.hamiltonian.map(|value| Complex64::new(value, 0.0));
        for (index, total) in self.totals.iter().enumerate() {
            frame[(index, index)] -= Complex64::new(frequency * *total as f64, 0.0);
        }
        frame
    }

    /// Finds each transmon's bare frequency and anharmonicity, so that the cell, its couplers
    /// at their flux offsets, gives the transmons theirs.
    pub(super) fn fit_bare(
        &self,
        transmons: &[(String, Transmon)],
        statics: &Vec<([usize; 2], [[f64; LEVELS]; LEVELS])>,
    ) -> Vec<(f64, f64)> {
        let offsets: Vec<f64> = self
            .couplers
            .iter()
            .map(|coupler| coupler.flux_offset)
            .collect();
        let targets: Vec<(f64, f64)> = transmons
            .iter()
            .map(|(_, transmon)| {
                (
                    transmon.frequency,
                    transmon.frequency + transmon.anharmonicity,
                )
            })
            .collect();
        let mut bare: Vec<(f64, f64)> = targets
            .iter()
            .map(|(first, second)| (*first, second - first))
            .collect();
        for _ in 0..FIT_ITERATIONS {
            let found = self.get_transitions(&self.get_hamiltonian(&bare, &offsets, statics));
            bare = bare
                .iter()
                .zip(&targets)
                .zip(&found)
                .map(
                    |(
                        ((frequency, anharmonicity), (first, second)),
                        (found_first, found_second),
                    )| {
                        (
                            frequency + first - found_first,
                            anharmonicity + (second - found_second) - (first - found_first),
                        )
                    },
                )
                .collect();
        }
        bare
    }

    /// Each transmon's dressed transitions from |0> to |1> and |1> to |2>, in Hz.
    pub(super) fn get_transitions(&self, hamiltonian: &DMatrix<f64>) -> Vec<(f64, f64)> {
        let eigen = SymmetricEigen::new(hamiltonian.clone());
        let assignment = get_assignment(&eigen.eigenvectors);
        let energies: Vec<f64> = assignment
            .iter()
            .map(|column| eigen.eigenvalues[*column])
            .collect();
        let ground = energies[0];
        (0..self.transmon_count)
            .map(|mode| {
                let first = energies[self.get_index(&get_label(self.modes.len(), mode, 1))];
                let second = energies[self.get_index(&get_label(self.modes.len(), mode, 2))];
                (first - ground, second - first)
            })
            .collect()
    }

    pub(super) fn get_index(&self, state: &[usize]) -> usize {
        self.basis
            .iter()
            .position(|other| other == state)
            .expect("a state of one excitation or two of one mode is in the basis")
    }

    /// The Hamiltonian in Hz, from the transmons' bare parameters and the couplers' fluxes.
    pub(super) fn get_hamiltonian(
        &self,
        bare: &[(f64, f64)],
        fluxes: &[f64],
        statics: &Vec<([usize; 2], [[f64; LEVELS]; LEVELS])>,
    ) -> DMatrix<f64> {
        let parameters: Vec<(f64, f64)> = bare
            .iter()
            .copied()
            .chain(self.couplers.iter().zip(fluxes).map(|(coupler, flux)| {
                (get_coupler_frequency(coupler, *flux), coupler.anharmonicity)
            }))
            .collect();
        let size = self.get_size();
        let mut hamiltonian = DMatrix::zeros(size, size);
        for (index, state) in self.basis.iter().enumerate() {
            let mut energy = 0.0;
            for (mode, (frequency, anharmonicity)) in parameters.iter().enumerate() {
                let level = state[mode] as f64;
                energy += frequency * level + anharmonicity / 2.0 * level * (level - 1.0);
            }
            for ([first, second], energies) in statics {
                energy += energies[state[*first]][state[*second]];
            }
            hamiltonian[(index, index)] = energy;
        }
        for (offset, coupler) in self.couplers.iter().enumerate() {
            let mode = self.transmon_count + offset;
            for (transmon, coupling) in coupler.transmons.iter().zip(coupler.couplings) {
                let Some(other) = self.get_mode(transmon) else {
                    continue;
                };
                let exchange = self.lowerings[other].transpose() * &self.lowerings[mode];
                hamiltonian += (&exchange + exchange.transpose()) * coupling;
            }
            let [Some(first), Some(second)] =
                coupler.transmons.each_ref().map(|t| self.get_mode(t))
            else {
                continue;
            };
            let exchange = self.lowerings[first].transpose() * &self.lowerings[second];
            hamiltonian += (&exchange + exchange.transpose()) * coupler.direct_coupling;
        }
        hamiltonian
    }
}

/// The energies of two transmons with a coupler between them parked in its ground state at a
/// flux: of each pair of their levels above their ground state, in Hz.
pub(crate) fn get_parked_energies(
    first: &Transmon,
    second: &Transmon,
    coupler: &Coupler,
    flux: f64,
) -> Result<[[f64; LEVELS]; LEVELS]> {
    let [one, other] = &coupler.transmons;
    let cell = Cell::new(
        &[(one.clone(), *first), (other.clone(), *second)],
        &[("coupler".to_owned(), coupler.clone(), flux)],
        &[],
    )?;
    let energies = cell.get_dressed_energies();
    let mut found = [[None; LEVELS]; LEVELS];
    for (index, state) in cell.basis.iter().enumerate() {
        if state[2] == 0 {
            found[state[0]][state[1]] = Some(energies[index] - energies[0]);
        }
    }
    let singles = |level: usize, side: usize| {
        let pair = if side == 0 { [level, 0] } else { [0, level] };
        found[pair[0]][pair[1]].expect("single excitations are in the basis")
    };
    // The levels the cell's basis leaves out pick up no energy of the pair's own.
    let mut table = [[0.0; LEVELS]; LEVELS];
    for (first_level, row) in table.iter_mut().enumerate() {
        for (second_level, energy) in row.iter_mut().enumerate() {
            *energy = found[first_level][second_level]
                .unwrap_or_else(|| singles(first_level, 0) + singles(second_level, 1));
        }
    }
    Ok(table)
}

/// What a parked coupler adds to its transmons' pair beyond each transmon's own energies, from
/// the pair's energies: nought where either is in |0>.
pub(crate) fn get_static_energies(parked: &[[f64; LEVELS]; LEVELS]) -> [[f64; LEVELS]; LEVELS] {
    let mut table = [[0.0; LEVELS]; LEVELS];
    for (first, row) in table.iter_mut().enumerate() {
        for (second, energy) in row.iter_mut().enumerate() {
            *energy = parked[first][second] - parked[first][0] - parked[0][second];
        }
    }
    table
}

pub(super) fn check_modes(
    modes: &[String],
    transmon_count: usize,
    couplers: &[(String, Coupler, f64)],
) -> Result<()> {
    if modes.len() > MAX_MODES {
        return Err(Error::new(format!(
            "the twin plays at most {MAX_MODES} coupled transmons and couplers at once, not {modes:?}"
        )));
    }
    if transmon_count > MAX_EXCITATIONS {
        return Err(Error::new(format!(
            "the twin plays at most {MAX_EXCITATIONS} coupled transmons at once, not those of \
             {modes:?}; a chip with static_zz = false plays driven transmons apart"
        )));
    }
    for (name, coupler, _) in couplers {
        if let Some(outside) = coupler
            .transmons
            .iter()
            .find(|transmon| !modes.contains(transmon))
        {
            return Err(Error::new(format!(
                "the coupler {name} couples transmon {outside} outside its cell"
            )));
        }
    }
    Ok(())
}

/// The states of the modes, each of three levels, with at most a number of excitations in all,
/// in the order of their levels, the first mode's the slowest.
pub(super) fn get_basis(modes: usize, excitations: usize) -> Vec<Vec<usize>> {
    (0..LEVELS.pow(modes as u32))
        .map(|number| {
            (0..modes)
                .map(|mode| number / LEVELS.pow((modes - 1 - mode) as u32) % LEVELS)
                .collect::<Vec<usize>>()
        })
        .filter(|state| state.iter().sum::<usize>() <= excitations)
        .collect()
}

/// A mode's lowering operator on the basis.
pub(super) fn get_lowering(basis: &[Vec<usize>], mode: usize) -> DMatrix<f64> {
    let mut lowering = DMatrix::zeros(basis.len(), basis.len());
    for (column, state) in basis.iter().enumerate() {
        if state[mode] > 0 {
            let mut lower = state.clone();
            lower[mode] -= 1;
            let row = basis
                .iter()
                .position(|other| *other == lower)
                .expect("a state with one excitation less is in the basis");
            lowering[(row, column)] = (state[mode] as f64).sqrt();
        }
    }
    lowering
}

/// The basis state of one mode at a level and the rest in their ground states.
pub(super) fn get_label(modes: usize, mode: usize, level: usize) -> Vec<usize> {
    (0..modes)
        .map(|index| if index == mode { level } else { 0 })
        .collect()
}

/// The elements of a flattened density matrix by how many more excitations their row has than
/// their column.
pub(super) fn get_differences(totals: &[usize]) -> Vec<Vec<usize>> {
    let size = totals.len();
    let most = totals.iter().copied().max().unwrap_or(0) as i64;
    (-most..=most)
        .map(|difference| {
            (0..size * size)
                .filter(|element| {
                    totals[element / size] as i64 - totals[element % size] as i64 == difference
                })
                .collect::<Vec<usize>>()
        })
        .filter(|elements| !elements.is_empty())
        .collect()
}

/// The collapse operators of each mode's relaxation, its excitation by its bath, and its pure
/// dephasing. A transmon's residual population p splits its relaxation rate 1/t1 into (1 - p)/t1
/// down and p/t1 up, so that t1 is still the time it relaxes in.
pub(super) fn get_collapses(
    transmons: &[(String, Transmon)],
    couplers: &[(String, Coupler, f64)],
    lowerings: &[DMatrix<f64>],
) -> Vec<DMatrix<f64>> {
    let times = transmons
        .iter()
        .map(|(_, transmon)| Some((transmon.t1, transmon.t2, transmon.residual_population)))
        .chain(
            couplers
                .iter()
                .map(|(_, coupler, _)| coupler.t1.zip(coupler.t2).map(|(t1, t2)| (t1, t2, 0.0))),
        );
    let mut collapses = Vec::new();
    for (lowering, times) in lowerings.iter().zip(times) {
        let Some((t1, t2, residual)) = times else {
            continue;
        };
        let number = lowering.transpose() * lowering;
        let dephasing = 1.0 / t2 - 1.0 / (2.0 * t1);
        collapses.push(lowering * ((1.0 - residual) / t1).sqrt());
        if residual > 0.0 {
            collapses.push(lowering.transpose() * (residual / t1).sqrt());
        }
        if dephasing > 0.0 {
            collapses.push(number * (2.0 * dephasing).sqrt());
        }
    }
    collapses
}

/// The Hamiltonian's eigenvectors, each in the column of the basis state it is most of.
pub(super) fn get_dressed(hamiltonian: &DMatrix<f64>) -> DMatrix<f64> {
    let eigen = SymmetricEigen::new(hamiltonian.clone());
    let assignment = get_assignment(&eigen.eigenvectors);
    DMatrix::from_fn(hamiltonian.nrows(), hamiltonian.ncols(), |row, column| {
        eigen.eigenvectors[(row, assignment[column])]
    })
}

/// The eigenvector each basis state is most of, so that each is given one: by the Hungarian
/// method, on the squares of the vectors' components.
pub(crate) fn get_assignment(vectors: &DMatrix<f64>) -> Vec<usize> {
    let size = vectors.nrows();
    let cost = |row: usize, column: usize| -vectors[(row, column)].powi(2);
    let mut row_potentials = vec![0.0; size + 1];
    let mut column_potentials = vec![0.0; size + 1];
    let mut matched = vec![0; size + 1];
    let mut way = vec![0; size + 1];
    for row in 1..=size {
        matched[0] = row;
        let mut column = 0;
        let mut least = vec![f64::INFINITY; size + 1];
        let mut used = vec![false; size + 1];
        loop {
            used[column] = true;
            let current = matched[column];
            let mut delta = f64::INFINITY;
            let mut next = 0;
            for other in 1..=size {
                if used[other] {
                    continue;
                }
                let reduced = cost(current - 1, other - 1)
                    - row_potentials[current]
                    - column_potentials[other];
                if reduced < least[other] {
                    least[other] = reduced;
                    way[other] = column;
                }
                if least[other] < delta {
                    delta = least[other];
                    next = other;
                }
            }
            for other in 0..=size {
                if used[other] {
                    row_potentials[matched[other]] += delta;
                    column_potentials[other] -= delta;
                } else {
                    least[other] -= delta;
                }
            }
            column = next;
            if matched[column] == 0 {
                break;
            }
        }
        loop {
            let previous = way[column];
            matched[column] = matched[previous];
            column = previous;
            if column == 0 {
                break;
            }
        }
    }
    let mut assignment = vec![0; size];
    for column in 1..=size {
        if matched[column] != 0 {
            assignment[matched[column] - 1] = column - 1;
        }
    }
    assignment
}
