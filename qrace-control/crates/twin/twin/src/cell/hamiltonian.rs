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

/// The modes of two transmons of a cell, and the energies in Hz, by their levels, that a parked
/// coupler outside the cell adds to them.
pub(super) type StaticPair = ([usize; 2], [[f64; LEVELS]; LEVELS]);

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
        statics: &[StaticPair],
    ) -> Vec<(f64, f64)> {
        let offsets: Vec<f64> = self
            .couplers
            .iter()
            .map(|coupler| coupler.flux_offset)
            .collect();
        // Of each transmon, the transitions from |0> to |1> and from |1> to |2> it is to have.
        let targets: Vec<(f64, f64)> = transmons
            .iter()
            .map(|(_, transmon)| {
                (
                    transmon.frequency,
                    transmon.frequency + transmon.anharmonicity,
                )
            })
            .collect();
        // Of each transmon, a bare frequency and anharmonicity: first those of the targets.
        let mut bare: Vec<(f64, f64)> = targets
            .iter()
            .map(|(first, second)| (*first, second - first))
            .collect();
        for _ in 0..FIT_ITERATIONS {
            let found = self.get_transitions(&self.get_hamiltonian(&bare, &offsets, statics));
            for (index, (found_first, found_second)) in found.into_iter().enumerate() {
                let (frequency, anharmonicity) = bare[index];
                let (first, second) = targets[index];
                bare[index] = (
                    frequency + first - found_first,
                    anharmonicity + (second - found_second) - (first - found_first),
                );
            }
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
        statics: &[StaticPair],
    ) -> DMatrix<f64> {
        let parameters = self.get_mode_parameters(bare, fluxes);
        let size = self.get_size();
        let mut hamiltonian = DMatrix::zeros(size, size);
        for (index, state) in self.basis.iter().enumerate() {
            hamiltonian[(index, index)] = get_energy(state, &parameters, statics);
        }
        self.add_exchanges(&mut hamiltonian);
        hamiltonian
    }

    /// The frequency and anharmonicity of each mode: the transmons' bare ones, then those of
    /// the couplers at their fluxes.
    fn get_mode_parameters(&self, bare: &[(f64, f64)], fluxes: &[f64]) -> Vec<(f64, f64)> {
        let mut parameters = bare.to_vec();
        for (coupler, flux) in self.couplers.iter().zip(fluxes) {
            let frequency = get_coupler_frequency(coupler, *flux);
            parameters.push((frequency, coupler.anharmonicity));
        }
        parameters
    }

    /// Adds each coupler's exchange with its transmons, and between them.
    fn add_exchanges(&self, hamiltonian: &mut DMatrix<f64>) {
        for (offset, coupler) in self.couplers.iter().enumerate() {
            let mode = self.transmon_count + offset;
            for (transmon, coupling) in coupler.transmons.iter().zip(coupler.couplings) {
                let Some(other) = self.get_mode(transmon) else {
                    continue;
                };
                self.add_exchange(hamiltonian, other, mode, coupling);
            }
            let [first, second] = &coupler.transmons;
            let (Some(first), Some(second)) = (self.get_mode(first), self.get_mode(second)) else {
                continue;
            };
            self.add_exchange(hamiltonian, first, second, coupler.direct_coupling);
        }
    }

    /// Adds `strength * (a_i' a_j + a_j' a_i)` of the modes `i` and `j`.
    fn add_exchange(
        &self,
        hamiltonian: &mut DMatrix<f64>,
        first: usize,
        second: usize,
        strength: f64,
    ) {
        let exchange = self.lowerings[first].transpose() * &self.lowerings[second];
        *hamiltonian += (&exchange + exchange.transpose()) * strength;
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
    Ok(get_pair_energies(&cell))
}

/// The energies above the ground state of each pair of levels of the two transmons of a cell
/// whose coupler is in its ground state, in Hz.
fn get_pair_energies(cell: &Cell) -> [[f64; LEVELS]; LEVELS] {
    let energies = cell.get_dressed_energies();
    // `None` for a pair of levels the cell's basis leaves out.
    let mut found = [[None; LEVELS]; LEVELS];
    for (index, state) in cell.basis.iter().enumerate() {
        if state[2] == 0 {
            found[state[0]][state[1]] = Some(energies[index] - energies[0]);
        }
    }
    let get_single = |level: usize, side: usize| {
        let pair = if side == 0 { [level, 0] } else { [0, level] };
        found[pair[0]][pair[1]].expect("single excitations are in the basis")
    };
    let mut table = [[0.0; LEVELS]; LEVELS];
    for (first_level, row) in table.iter_mut().enumerate() {
        for (second_level, energy) in row.iter_mut().enumerate() {
            // A pair the basis leaves out picks up no energy of the pair's own.
            *energy = match found[first_level][second_level] {
                Some(found_energy) => found_energy,
                None => get_single(first_level, 0) + get_single(second_level, 1),
            };
        }
    }
    table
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
        .map(|number| get_state(number, modes))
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
    let mut differences = Vec::new();
    for difference in -most..=most {
        let elements: Vec<usize> = (0..size * size)
            .filter(|element| get_difference(totals, *element) == difference)
            .collect();
        if !elements.is_empty() {
            differences.push(elements);
        }
    }
    differences
}

/// How many more excitations the row has than the column, for each element of a flattened
/// density matrix.
pub(super) fn get_coherences(totals: &[usize]) -> Vec<f64> {
    let size = totals.len();
    (0..size * size)
        .map(|element| get_difference(totals, element) as f64)
        .collect()
}

/// The basis states by their numbers of excitations, fewest first.
pub(super) fn get_blocks(totals: &[usize]) -> Vec<Vec<usize>> {
    let size = totals.len();
    let most = totals.iter().copied().max().unwrap_or(0);
    let mut blocks = Vec::new();
    for total in 0..=most {
        let block: Vec<usize> = (0..size).filter(|index| totals[*index] == total).collect();
        if !block.is_empty() {
            blocks.push(block);
        }
    }
    blocks
}

/// The collapse operators of each mode's relaxation, its excitation by its bath, and its pure
/// dephasing. A transmon's residual population p splits its relaxation rate 1/t1 into (1 - p)/t1
/// down and p/t1 up, so that t1 is still the time it relaxes in.
pub(super) fn get_collapses(
    transmons: &[(String, Transmon)],
    couplers: &[(String, Coupler, f64)],
    lowerings: &[DMatrix<f64>],
) -> Vec<DMatrix<f64>> {
    let times = get_mode_times(transmons, couplers);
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
    let mut matching = Matching::new(size);
    for row in 1..=size {
        let free_column = find_augmenting_path(&mut matching, vectors, row);
        flip_path(&mut matching, free_column);
    }
    let mut assignment = vec![0; size];
    for column in 1..=size {
        if matching.rows[column] != 0 {
            assignment[matching.rows[column] - 1] = column - 1;
        }
    }
    assignment
}

/// The state of the Hungarian method. Rows and columns are counted from 1: index 0 stands for
/// none.
struct Matching {
    row_potentials: Vec<f64>,
    column_potentials: Vec<f64>,
    /// The row matched to each column.
    rows: Vec<usize>,
    /// The column before each column on the path that reaches it.
    previous_columns: Vec<usize>,
}

impl Matching {
    fn new(size: usize) -> Self {
        Self {
            row_potentials: vec![0.0; size + 1],
            column_potentials: vec![0.0; size + 1],
            rows: vec![0; size + 1],
            previous_columns: vec![0; size + 1],
        }
    }
}

/// Searches from an unmatched row for the cheapest path to a column with no row, and gives that
/// column. The cost of a match is minus the square of the vector's component.
fn find_augmenting_path(matching: &mut Matching, vectors: &DMatrix<f64>, row: usize) -> usize {
    let size = vectors.nrows();
    matching.rows[0] = row;
    let mut column = 0;
    let mut least_costs = vec![f64::INFINITY; size + 1];
    let mut is_visited = vec![false; size + 1];
    loop {
        is_visited[column] = true;
        let current = matching.rows[column];
        let mut step = f64::INFINITY;
        let mut next_column = 0;
        for other in 1..=size {
            if is_visited[other] {
                continue;
            }
            let cost = -vectors[(current - 1, other - 1)].powi(2);
            let reduced_cost =
                cost - matching.row_potentials[current] - matching.column_potentials[other];
            if reduced_cost < least_costs[other] {
                least_costs[other] = reduced_cost;
                matching.previous_columns[other] = column;
            }
            if least_costs[other] < step {
                step = least_costs[other];
                next_column = other;
            }
        }
        for other in 0..=size {
            if is_visited[other] {
                matching.row_potentials[matching.rows[other]] += step;
                matching.column_potentials[other] -= step;
            } else {
                least_costs[other] -= step;
            }
        }
        column = next_column;
        if matching.rows[column] == 0 {
            return column;
        }
    }
}

/// Matches each column on the path that ends at a column to the row of the column before it.
fn flip_path(matching: &mut Matching, mut column: usize) {
    loop {
        let previous = matching.previous_columns[column];
        matching.rows[column] = matching.rows[previous];
        column = previous;
        if column == 0 {
            break;
        }
    }
}

/// The levels of the modes in the state of a number: its digits in base `LEVELS`, the first
/// mode's the highest.
fn get_state(number: usize, modes: usize) -> Vec<usize> {
    (0..modes)
        .map(|mode| number / LEVELS.pow((modes - 1 - mode) as u32) % LEVELS)
        .collect()
}

/// The energy in Hz of a basis state, without the exchanges.
fn get_energy(state: &[usize], parameters: &[(f64, f64)], statics: &[StaticPair]) -> f64 {
    let mut energy = 0.0;
    for (mode, (frequency, anharmonicity)) in parameters.iter().enumerate() {
        let level = state[mode] as f64;
        energy += frequency * level + anharmonicity / 2.0 * level * (level - 1.0);
    }
    for ([first, second], energies) in statics {
        energy += energies[state[*first]][state[*second]];
    }
    energy
}

/// How many more excitations the row of an element of a flattened density matrix has than its
/// column.
fn get_difference(totals: &[usize], element: usize) -> i64 {
    let size = totals.len();
    totals[element / size] as i64 - totals[element % size] as i64
}

/// Of each mode that decays, its t1, t2 and residual population.
fn get_mode_times(
    transmons: &[(String, Transmon)],
    couplers: &[(String, Coupler, f64)],
) -> Vec<Option<(f64, f64, f64)>> {
    let mut times = Vec::new();
    for (_, transmon) in transmons {
        times.push(Some((
            transmon.t1,
            transmon.t2,
            transmon.residual_population,
        )));
    }
    for (_, coupler, _) in couplers {
        times.push(match (coupler.t1, coupler.t2) {
            (Some(t1), Some(t2)) => Some((t1, t2, 0.0)),
            _ => None,
        });
    }
    times
}
