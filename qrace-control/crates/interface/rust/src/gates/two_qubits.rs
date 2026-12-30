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

//! A matrix on two qubits as the fewest `CNOT`, three at most, and gates on one qubit: the
//! Cartan (KAK) decomposition.
//!
//! Every such matrix is, but for a phase, `(A1 ⊗ B1) N(a, b, c) (A2 ⊗ B2)` with
//! `N(a, b, c) = exp(i (a XX + b YY + c ZZ))`. In the magic basis the gates on one qubit are
//! the real orthogonal matrices and `N` is diagonal, so the parts are found from the
//! eigenvectors of `Vᵀ V`, for `V` the matrix in that basis. Each of `a`, `b` and `c` can be
//! moved to within π/4 of zero by gates on one qubit, and then says how many `CNOT` it takes:
//! none if all are zero, one if one is π/4 and the others zero, two if one is zero, and three
//! otherwise (Vidal and Dawson; Vatan and Williams; Shende, Markov and Bullock).

use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_4, PI};

use num_complex::Complex64;

use crate::gates::diagonal::make_diagonal;
use crate::gates::one_qubit::{self, Matrix};

/// A unitary on two qubits, by rows. The first qubit is bit 0 of the number of a state.
pub type TwoQubitMatrix = [[Complex64; 4]; 4];

/// A gate of a decomposition; a qubit is 0 or 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Step {
    Local { qubit: usize, matrix: Matrix },
    Cnot { control: usize, target: usize },
}

const ZERO: Complex64 = Complex64::new(0.0, 0.0);
const ONE: Complex64 = Complex64::new(1.0, 0.0);
/// A coordinate this close to zero, or to π/4, is it.
const COORDINATE_TOLERANCE: f64 = 1e-10;
/// The largest part off the diagonal of a matrix that is taken as diagonal.
const DIAGONAL_TOLERANCE: f64 = 1e-11;
/// How far the gates of a decomposition may be from the matrix.
const CLOSE: f64 = 1e-9;
/// The weights of the imaginary part against the real one, tried one after the other: with
/// one of them, eigenvalues that differ give sums that differ.
const WEIGHTS: [f64; 5] = [0.271, 1.732, -0.577, 4.669, -2.503];

/// The parts of a matrix: the gates `before`, then `N(a, b, c)` of the `coordinates`, then
/// the gates `after`, each of the outer two being one gate on each qubit.
struct CartanParts {
    before: TwoQubitMatrix,
    coordinates: [f64; 3],
    after: TwoQubitMatrix,
}

/// The fewest `CNOT`, with gates on one qubit, that do what `matrix` does but for a phase,
/// the first one first. None if they are not found, which is not expected of any unitary.
pub fn decompose(matrix: &TwoQubitMatrix) -> Option<Vec<Step>> {
    // `?` returns None from here if there are no parts.
    let parts = get_cartan_parts(matrix)?;
    let steps = get_steps(&parts);
    let is_found = is_same(&get_product(&steps), matrix);
    is_found.then_some(steps)
}

/// The inverse of a unitary: its conjugate transpose.
pub fn get_inverse(matrix: &TwoQubitMatrix) -> TwoQubitMatrix {
    transpose(matrix).map(|row| row.map(|entry| entry.conj()))
}

/// The Cartan parts of a unitary. None if the matrix is not made diagonal, as one that is no
/// unitary may not be.
fn get_cartan_parts(matrix: &TwoQubitMatrix) -> Option<CartanParts> {
    let basis = get_magic_basis();
    let back = get_inverse(&basis);
    let special = remove_phase(matrix);
    let magic = multiply(&back, &multiply(&special, &basis));
    let (vectors, halves) = find_magic_diagonal(&magic)?;

    // `magic` is `left · diag · vectorsᵀ`.
    let left = get_left_factor(&magic, &vectors, halves);
    let to_states = |matrix: &TwoQubitMatrix| multiply(&basis, &multiply(matrix, &back));
    Some(CartanParts {
        before: to_states(&transpose(&vectors)),
        coordinates: get_coordinates(halves),
        after: to_states(&left),
    })
}

/// The matrix with the phase that gives it a determinant of 1.
fn remove_phase(matrix: &TwoQubitMatrix) -> TwoQubitMatrix {
    let phase = Complex64::from_polar(1.0, -get_determinant(matrix).arg() / 4.0);
    matrix.map(|row| row.map(|entry| entry * phase))
}

/// The magic basis, one state in each column: `|00⟩ + |11⟩`, `i(|01⟩ + |10⟩)`,
/// `|01⟩ - |10⟩` and `i(|00⟩ - |11⟩)`, each over √2.
fn get_magic_basis() -> TwoQubitMatrix {
    let one = Complex64::new(FRAC_1_SQRT_2, 0.0);
    let i = Complex64::new(0.0, FRAC_1_SQRT_2);
    [
        [one, ZERO, ZERO, i],
        [ZERO, i, one, ZERO],
        [ZERO, i, -one, ZERO],
        [one, ZERO, ZERO, -i],
    ]
}

/// The turns that make `magicᵀ · magic` diagonal, as a real matrix of determinant 1, and half
/// the angle of each entry of that diagonal. None if it is not made diagonal.
fn find_magic_diagonal(magic: &TwoQubitMatrix) -> Option<(TwoQubitMatrix, [f64; 4])> {
    let square = multiply(&transpose(magic), magic);
    let (mut vectors, angles) = diagonalise_symmetric(&square)?;
    // Turns, not reflections.
    if get_determinant(&vectors).re < 0.0 {
        vectors.iter_mut().for_each(|row| row[0] = -row[0]);
    }
    Some((vectors, halve_angles(angles)))
}

/// A real orthogonal matrix that makes a symmetric unitary diagonal, and the phases of the
/// diagonal. None if none of the weights finds one.
fn diagonalise_symmetric(matrix: &TwoQubitMatrix) -> Option<(TwoQubitMatrix, [f64; 4])> {
    for weight in WEIGHTS {
        let vectors = get_eigenvectors(matrix, weight);
        let diagonal = multiply(&transpose(&vectors), &multiply(matrix, &vectors));
        if is_diagonal(&diagonal) {
            let angles = std::array::from_fn(|k| diagonal[k][k].arg());
            return Some((vectors, angles));
        }
    }
    None
}

/// The real eigenvectors, one in each column, of the real part of a matrix plus `weight`
/// times its imaginary part. The two parts of a symmetric unitary share them.
fn get_eigenvectors(matrix: &TwoQubitMatrix, weight: f64) -> TwoQubitMatrix {
    let mut sum: Vec<Vec<Complex64>> = matrix
        .iter()
        .map(|row| {
            row.iter()
                .map(|entry| Complex64::from(entry.re + weight * entry.im))
                .collect()
        })
        .collect();
    let found = make_diagonal(&mut sum);
    std::array::from_fn(|row| std::array::from_fn(|column| Complex64::from(found[row][column].re)))
}

/// Whether nothing but the diagonal of a matrix is more than [`DIAGONAL_TOLERANCE`].
fn is_diagonal(matrix: &TwoQubitMatrix) -> bool {
    for (row, entries) in matrix.iter().enumerate() {
        for (column, entry) in entries.iter().enumerate() {
            let is_off_diagonal = row != column;
            let is_negligible = entry.norm() < DIAGONAL_TOLERANCE;
            if is_off_diagonal && !is_negligible {
                return false;
            }
        }
    }
    true
}

/// Half of each angle, chosen so that the halves add up to whole turns, as a determinant of 1
/// needs.
fn halve_angles(angles: [f64; 4]) -> [f64; 4] {
    let mut halves = angles.map(|angle| angle / 2.0);
    let half_turns = (halves.iter().sum::<f64>() / PI).round();
    if half_turns.rem_euclid(2.0) > 0.5 {
        halves[0] += PI;
    }
    halves
}

/// `magic · vectors`, with each column turned back by its half angle.
fn get_left_factor(
    magic: &TwoQubitMatrix,
    vectors: &TwoQubitMatrix,
    halves: [f64; 4],
) -> TwoQubitMatrix {
    let mut left = multiply(magic, vectors);
    for row in &mut left {
        for (entry, half) in row.iter_mut().zip(halves) {
            *entry *= Complex64::from_polar(1.0, -half);
        }
    }
    left
}

/// The coordinates of `N(a, b, c)`, from half the angle of each entry of its diagonal in the
/// magic basis.
fn get_coordinates([first, second, third, fourth]: [f64; 4]) -> [f64; 3] {
    // The diagonal of `XX`, `YY` and `ZZ` in the magic basis.
    [
        (first + second - third - fourth) / 4.0,
        (-first + second - third + fourth) / 4.0,
        (first - second - third + fourth) / 4.0,
    ]
}

/// The `CNOT` and gates on one qubit that the Cartan parts of a matrix say it is.
fn get_steps(parts: &CartanParts) -> Vec<Step> {
    let mut coordinates = parts.coordinates;
    let mut steps = get_local_steps(&parts.before).to_vec();
    reduce_coordinates(&mut coordinates, &mut steps);
    steps.extend(get_core(coordinates));
    steps.extend(get_local_steps(&parts.after));
    steps
}

/// The gates on one qubit that a matrix that is one of each is, but for a phase.
fn get_local_steps(matrix: &TwoQubitMatrix) -> [Step; 2] {
    let (first, second) = split_into_factors(matrix);
    [
        Step::Local {
            qubit: 0,
            matrix: first,
        },
        Step::Local {
            qubit: 1,
            matrix: second,
        },
    ]
}

/// The gates on the first and the second qubit that a matrix that is one of each is, but for a
/// phase that the second one takes.
fn split_into_factors(matrix: &TwoQubitMatrix) -> (Matrix, Matrix) {
    // Each block is the first gate times one entry of the second; the largest one carries the
    // least rounding.
    let largest = find_largest_block(matrix);
    let determinant = largest[0][0] * largest[1][1] - largest[0][1] * largest[1][0];
    let root = determinant.sqrt();
    let first: Matrix = largest.map(|row| row.map(|entry| entry / root));
    let second = std::array::from_fn(|row| {
        std::array::from_fn(|column| {
            let block = get_block(matrix, row, column);
            get_overlap(&first, &block) / 2.0
        })
    });
    (first, second)
}

/// The 2 by 2 block of a matrix that is at `row` and `column` of the second qubit.
fn get_block(matrix: &TwoQubitMatrix, row: usize, column: usize) -> Matrix {
    std::array::from_fn(|r| std::array::from_fn(|c| matrix[2 * row + r][2 * column + c]))
}

/// The block with the largest sum of squares; the first of equal ones.
fn find_largest_block(matrix: &TwoQubitMatrix) -> Matrix {
    let get_size = |block: &Matrix| -> f64 { block.iter().flatten().map(|e| e.norm_sqr()).sum() };
    let mut largest = get_block(matrix, 0, 0);
    for (row, column) in [(0, 1), (1, 0), (1, 1)] {
        let block = get_block(matrix, row, column);
        if get_size(&block) > get_size(&largest) {
            largest = block;
        }
    }
    largest
}

/// The trace of the inverse of `lhs` times `rhs`.
fn get_overlap(lhs: &Matrix, rhs: &Matrix) -> Complex64 {
    let mut trace = ZERO;
    for row in 0..2 {
        for column in 0..2 {
            trace += lhs[row][column].conj() * rhs[row][column];
        }
    }
    trace
}

/// Moves each coordinate to within π/4 of zero, and adds to `steps` the gates that make up for
/// the moves.
fn reduce_coordinates(coordinates: &mut [f64; 3], steps: &mut Vec<Step>) {
    for (value, pauli) in coordinates.iter_mut().zip(["x", "y", "z"]) {
        let (reduced, is_pauli_needed) = reduce_coordinate(*value);
        *value = reduced;
        if is_pauli_needed {
            steps.extend([get_local(0, pauli, &[]), get_local(1, pauli, &[])]);
        }
    }
}

/// A coordinate moved to within π/4 of zero by quarter turns, and whether the move was by an
/// odd number of them. `exp(i π/2 XX)` is `X` on both qubits, but for a phase, and so for `Y`
/// and `Z`: an odd move is made up for by that pair of gates.
fn reduce_coordinate(value: f64) -> (f64, bool) {
    let mut shifts = (value / FRAC_PI_2).round();
    let mut reduced = value - shifts * FRAC_PI_2;
    // -π/4 is π/4.
    if reduced < COORDINATE_TOLERANCE - FRAC_PI_4 {
        reduced += FRAC_PI_2;
        shifts -= 1.0;
    }
    let is_odd = shifts.rem_euclid(2.0) > 0.5;
    (reduced, is_odd)
}

/// `N(a, b, c)` as `CNOT` and gates on one qubit, for coordinates within π/4 of zero.
fn get_core(coordinates: [f64; 3]) -> Vec<Step> {
    let is_zero = coordinates.map(|value| value.abs() < COORDINATE_TOLERANCE);
    let nonzero_count = is_zero.iter().filter(|is_zero| !**is_zero).count();
    if nonzero_count == 0 {
        return Vec::new();
    }
    let quarter_axis = coordinates
        .iter()
        .position(|value| (value - FRAC_PI_4).abs() < COORDINATE_TOLERANCE);
    if let (1, Some(axis)) = (nonzero_count, quarter_axis) {
        return get_one_cnot_core(axis);
    }
    let [a, b, c] = coordinates;
    match is_zero {
        [_, true, _] => get_two_cnot_core(a, c),
        [true, ..] => change_basis("s", &[], get_two_cnot_core(b, c)),
        [_, _, true] => change_basis("rx", &[FRAC_PI_2], get_two_cnot_core(a, b)),
        _ => get_three_cnot_core(a, b, c),
    }
}

/// `exp(i π/4 PP)` for the Pauli `P` of an axis: 0 for `X`, 1 for `Y`, 2 for `Z`.
fn get_one_cnot_core(axis: usize) -> Vec<Step> {
    // `exp(i π/4 XX)`.
    let steps = vec![
        get_local(0, "h", &[]),
        get_cnot(0),
        get_local(0, "rz", &[-FRAC_PI_2]),
        get_local(1, "rx", &[-FRAC_PI_2]),
        get_local(0, "h", &[]),
    ];
    match axis {
        0 => steps,
        1 => change_basis("s", &[], steps),
        _ => change_basis("h", &[], steps),
    }
}

/// `N(a, 0, c)`: between two `CNOT`, a turn of the first qubit about x is one of `XX`, and a
/// turn of the second about z is one of `ZZ`.
fn get_two_cnot_core(a: f64, c: f64) -> Vec<Step> {
    vec![
        get_cnot(0),
        get_local(0, "rx", &[-2.0 * a]),
        get_local(1, "rz", &[-2.0 * c]),
        get_cnot(0),
    ]
}

/// `N(a, b, c)` for any coordinates.
fn get_three_cnot_core(a: f64, b: f64, c: f64) -> Vec<Step> {
    vec![
        get_local(1, "rz", &[-FRAC_PI_2]),
        get_cnot(1),
        get_local(0, "rz", &[FRAC_PI_2 - 2.0 * c]),
        get_local(1, "ry", &[2.0 * a - FRAC_PI_2]),
        get_cnot(0),
        get_local(1, "ry", &[FRAC_PI_2 - 2.0 * b]),
        get_cnot(1),
        get_local(0, "rz", &[FRAC_PI_2]),
    ]
}

/// The steps with the same gate on both qubits before, and its inverse after, which puts one
/// coordinate in the place of another.
fn change_basis(name: &str, angles: &[f64], steps: Vec<Step>) -> Vec<Step> {
    let matrix = get_gate(name, angles);
    let inverse = one_qubit::get_inverse(&matrix);
    let get_on_both = |matrix: Matrix| [0, 1].map(|qubit| Step::Local { qubit, matrix });
    let mut all = get_on_both(matrix).to_vec();
    all.extend(steps);
    all.extend(get_on_both(inverse));
    all
}

/// The gate of a name, on one qubit.
fn get_local(qubit: usize, name: &str, angles: &[f64]) -> Step {
    let matrix = get_gate(name, angles);
    Step::Local { qubit, matrix }
}

/// The matrix of a gate that this module names.
fn get_gate(name: &str, angles: &[f64]) -> Matrix {
    // A name that is not of a gate does not get here.
    one_qubit::get_matrix(name, angles).unwrap_or(one_qubit::X)
}

/// A `CNOT` from `control` to the other qubit.
fn get_cnot(control: usize) -> Step {
    Step::Cnot {
        control,
        target: 1 - control,
    }
}

/// What gates do, one after the other.
fn get_product(steps: &[Step]) -> TwoQubitMatrix {
    let mut product: TwoQubitMatrix = std::array::from_fn(|row| {
        std::array::from_fn(|column| if row == column { ONE } else { ZERO })
    });
    for step in steps {
        let gate = get_step_matrix(step);
        product = multiply(&gate, &product);
    }
    product
}

/// What one gate does to the two qubits.
fn get_step_matrix(step: &Step) -> TwoQubitMatrix {
    std::array::from_fn(|row| {
        std::array::from_fn(|column| match *step {
            Step::Local { qubit, matrix } => {
                // The other qubit is left as it is.
                let other = 1 - qubit;
                if row >> other & 1 == column >> other & 1 {
                    matrix[row >> qubit & 1][column >> qubit & 1]
                } else {
                    ZERO
                }
            }
            Step::Cnot { control, target } => {
                let flipped = column ^ ((column >> control & 1) << target);
                if row == flipped { ONE } else { ZERO }
            }
        })
    })
}

/// Whether two matrices are the same but for a phase.
fn is_same(lhs: &TwoQubitMatrix, rhs: &TwoQubitMatrix) -> bool {
    let overlap: Complex64 = lhs
        .iter()
        .flatten()
        .zip(rhs.iter().flatten())
        .map(|(ours, theirs)| ours * theirs.conj())
        .sum();
    let phase = overlap / overlap.norm();
    let mut entries = lhs.iter().flatten().zip(rhs.iter().flatten());
    entries.all(|(ours, theirs)| (ours - theirs * phase).norm() < CLOSE)
}

/// `lhs` times `rhs`.
fn multiply(lhs: &TwoQubitMatrix, rhs: &TwoQubitMatrix) -> TwoQubitMatrix {
    std::array::from_fn(|row| {
        std::array::from_fn(|column| (0..4).map(|k| lhs[row][k] * rhs[k][column]).sum())
    })
}

/// The matrix with its rows as columns.
fn transpose(matrix: &TwoQubitMatrix) -> TwoQubitMatrix {
    std::array::from_fn(|row| std::array::from_fn(|column| matrix[column][row]))
}

/// The determinant, by Gaussian elimination.
fn get_determinant(matrix: &TwoQubitMatrix) -> Complex64 {
    // An array is copied when assigned: the caller's matrix stays as it is.
    let mut rows = *matrix;
    let mut determinant = ONE;
    for column in 0..4 {
        let pivot = find_pivot(&rows, column);
        if pivot != column {
            rows.swap(pivot, column);
            determinant = -determinant;
        }
        determinant *= rows[column][column];
        if rows[column][column].norm() == 0.0 {
            break;
        }
        for row in column + 1..4 {
            let factor = rows[row][column] / rows[column][column];
            for index in column..4 {
                let part = factor * rows[column][index];
                rows[row][index] -= part;
            }
        }
    }
    determinant
}

/// The row, from `column` down, whose entry in `column` is largest; the last of equal ones.
fn find_pivot(rows: &TwoQubitMatrix, column: usize) -> usize {
    let mut pivot = column;
    for row in column + 1..4 {
        let size = rows[row][column].norm();
        let largest = rows[pivot][column].norm();
        if size.total_cmp(&largest).is_ge() {
            pivot = row;
        }
    }
    pivot
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Numbers from -1 to 1 that are the same on every run (xorshift).
    struct Numbers(u64);

    impl Numbers {
        fn get(&mut self) -> f64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 11) as f64 / (1_u64 << 52) as f64 - 1.0
        }

        /// Random rows made at right angles to each other and of length 1.
        fn get_unitary(&mut self) -> TwoQubitMatrix {
            let mut rows = [[ZERO; 4]; 4];
            for index in 0..4 {
                let mut row: [Complex64; 4] =
                    std::array::from_fn(|_| Complex64::new(self.get(), self.get()));
                for other in &rows[..index] {
                    let overlap: Complex64 = (0..4).map(|k| other[k].conj() * row[k]).sum();
                    row = std::array::from_fn(|k| row[k] - overlap * other[k]);
                }
                let length = row.iter().map(|e| e.norm_sqr()).sum::<f64>().sqrt();
                rows[index] = row.map(|entry| entry / length);
            }
            rows
        }

        fn get_local(&mut self, qubit: usize) -> Step {
            let angles = [self.get() * PI, self.get() * PI, self.get() * PI];
            get_local(qubit, "U", &angles)
        }

        /// `count` `CNOT` between random gates on one qubit.
        fn get_circuit(&mut self, count: usize) -> Vec<Step> {
            let mut steps = vec![self.get_local(0), self.get_local(1)];
            for index in 0..count {
                steps.extend([get_cnot(index % 2), self.get_local(0), self.get_local(1)]);
            }
            steps
        }
    }

    /// The number of `CNOT` of the decomposition, which is checked to do what `matrix` does.
    fn count_cnots(matrix: &TwoQubitMatrix) -> usize {
        let steps = decompose(matrix).expect("a decomposition");
        assert!(is_same(&get_product(&steps), matrix), "{matrix:?}");
        let cnots = steps.iter().filter(|s| matches!(s, Step::Cnot { .. }));
        cnots.count()
    }

    fn get_interaction(a: f64, b: f64, c: f64) -> TwoQubitMatrix {
        let basis = get_magic_basis();
        let phases = [a - b + c, a + b - c, -a - b - c, -a + b + c];
        let diagonal = std::array::from_fn(|row| {
            std::array::from_fn(|column| {
                if row == column {
                    Complex64::from_polar(1.0, phases[row])
                } else {
                    ZERO
                }
            })
        });
        multiply(&basis, &multiply(&diagonal, &get_inverse(&basis)))
    }

    #[test]
    fn a_random_matrix_is_three_cnots() {
        let mut numbers = Numbers(0x9e37_79b9_7f4a_7c15);
        for _ in 0..500 {
            assert_eq!(count_cnots(&numbers.get_unitary()), 3);
        }
    }

    #[test]
    fn a_circuit_takes_no_more_cnots_than_it_has() {
        let mut numbers = Numbers(0x2545_f491_4f6c_dd1d);
        for count in 0..4 {
            for _ in 0..100 {
                let matrix = get_product(&numbers.get_circuit(count));
                assert_eq!(count_cnots(&matrix), count);
            }
        }
    }

    #[test]
    fn the_coordinates_say_how_many_cnots_there_are() {
        let mut numbers = Numbers(0x0123_4567_89ab_cdef);
        let quarter = FRAC_PI_4;
        let cases = [
            ((0.0, 0.0, 0.0), 0),
            ((FRAC_PI_2, 0.0, -PI), 0),
            ((quarter, 0.0, 0.0), 1),
            ((0.0, -quarter, 0.0), 1),
            ((0.0, 0.0, 3.0 * quarter), 1),
            ((0.3, 0.0, 0.0), 2),
            ((0.0, 0.3, 0.0), 2),
            ((0.0, 0.0, 0.3), 2),
            ((quarter, quarter, 0.0), 2),
            ((0.0, 0.7, -0.2), 2),
            ((0.5, 0.0, 0.2), 2),
            ((0.5, -0.2, 0.0), 2),
            ((quarter, quarter, quarter), 3),
            ((-quarter, quarter, -quarter), 3),
            ((0.1, 0.2, 0.3), 3),
            ((quarter, quarter, 0.1), 3),
            ((0.2, 0.2, -0.2), 3),
            ((1e-6, 2e-6, 3e-6), 3),
        ];
        for ((a, b, c), count) in cases {
            let core = get_interaction(a, b, c);
            assert_eq!(count_cnots(&core), count, "{a} {b} {c}");
            // Between gates on one qubit it is as many.
            let before = get_product(&numbers.get_circuit(0));
            let after = get_product(&numbers.get_circuit(0));
            let dressed = multiply(&after, &multiply(&core, &before));
            assert_eq!(count_cnots(&dressed), count, "{a} {b} {c}");
        }
    }

    #[test]
    fn the_known_gates_are_as_many_cnots_as_they_take() {
        let one = Complex64::new(1.0, 0.0);
        let i = Complex64::new(0.0, 1.0);
        let get_diagonal = |entries: [Complex64; 4]| -> TwoQubitMatrix {
            std::array::from_fn(|row| {
                std::array::from_fn(|column| if row == column { entries[row] } else { ZERO })
            })
        };
        let identity = get_diagonal([one; 4]);
        let swap = get_product(&[get_cnot(0), get_cnot(1), get_cnot(0)]);
        let iswap = [
            [one, ZERO, ZERO, ZERO],
            [ZERO, ZERO, i, ZERO],
            [ZERO, i, ZERO, ZERO],
            [ZERO, ZERO, ZERO, one],
        ];
        assert_eq!(count_cnots(&identity), 0);
        assert_eq!(count_cnots(&get_product(&[get_cnot(0)])), 1);
        assert_eq!(count_cnots(&get_product(&[get_cnot(1)])), 1);
        assert_eq!(count_cnots(&get_diagonal([one, one, one, -one])), 1);
        assert_eq!(count_cnots(&iswap), 2);
        assert_eq!(count_cnots(&swap), 3);
        for angle in [PI / 2.0, PI / 4.0, -0.3, 2.9, 1e-4] {
            let phase = Complex64::from_polar(1.0, angle);
            assert_eq!(count_cnots(&get_diagonal([one, one, one, phase])), 2);
        }
    }
}
