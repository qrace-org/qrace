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

use crate::convert::power::make_diagonal;
use crate::convert::unitary::{self, Matrix};

/// A unitary on two qubits, by rows. The first qubit is bit 0 of the number of a state.
pub(crate) type TwoQubitMatrix = [[Complex64; 4]; 4];

/// A gate of a decomposition; a qubit is 0 or 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Step {
    Local { qubit: usize, matrix: Matrix },
    Cnot { control: usize, target: usize },
}

const ZERO: Complex64 = Complex64::new(0.0, 0.0);
/// A coordinate this close to zero, or to π/4, is it.
const COORDINATE_TOLERANCE: f64 = 1e-10;
/// The largest part off the diagonal of a matrix that is taken as diagonal.
const DIAGONAL_TOLERANCE: f64 = 1e-11;
/// How far the gates of a decomposition may be from the matrix.
const CLOSE: f64 = 1e-9;
/// The weights of the imaginary part against the real one, tried one after the other: with
/// one of them, eigenvalues that differ give sums that differ.
const WEIGHTS: [f64; 5] = [0.271, 1.732, -0.577, 4.669, -2.503];

fn multiply(lhs: &TwoQubitMatrix, rhs: &TwoQubitMatrix) -> TwoQubitMatrix {
    std::array::from_fn(|row| {
        std::array::from_fn(|column| (0..4).map(|k| lhs[row][k] * rhs[k][column]).sum())
    })
}

fn transpose(matrix: &TwoQubitMatrix) -> TwoQubitMatrix {
    std::array::from_fn(|row| std::array::from_fn(|column| matrix[column][row]))
}

/// The inverse of a unitary: its conjugate transpose.
pub(crate) fn get_inverse(matrix: &TwoQubitMatrix) -> TwoQubitMatrix {
    transpose(matrix).map(|row| row.map(|entry| entry.conj()))
}

fn get_determinant(matrix: &TwoQubitMatrix) -> Complex64 {
    let mut rows = *matrix;
    let mut determinant = Complex64::new(1.0, 0.0);
    for column in 0..4 {
        let size = |row: &usize| rows[*row][column].norm();
        let pivot = (column..4)
            .max_by(|a, b| size(a).total_cmp(&size(b)))
            .unwrap_or(column);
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

/// A real orthogonal matrix that makes a symmetric unitary diagonal, and the phases of the
/// diagonal. The real and imaginary parts of such a matrix have the same real eigenvectors.
fn diagonalise_symmetric(matrix: &TwoQubitMatrix) -> Option<(TwoQubitMatrix, [f64; 4])> {
    WEIGHTS.iter().find_map(|weight| {
        let mut sum: Vec<Vec<Complex64>> = matrix
            .iter()
            .map(|row| {
                row.iter()
                    .map(|entry| Complex64::from(entry.re + weight * entry.im))
                    .collect()
            })
            .collect();
        let found = make_diagonal(&mut sum);
        let vectors: TwoQubitMatrix = std::array::from_fn(|row| {
            std::array::from_fn(|column| Complex64::from(found[row][column].re))
        });
        let diagonal = multiply(&transpose(&vectors), &multiply(matrix, &vectors));
        let is_diagonal = (0..4).all(|row| {
            (0..4).all(|column| row == column || diagonal[row][column].norm() < DIAGONAL_TOLERANCE)
        });
        is_diagonal.then(|| (vectors, std::array::from_fn(|k| diagonal[k][k].arg())))
    })
}

/// The gates on the first and the second qubit that a matrix that is one of each is, but for a
/// phase that the second one takes.
fn split(matrix: &TwoQubitMatrix) -> (Matrix, Matrix) {
    let get_block = |row: usize, column: usize| -> Matrix {
        std::array::from_fn(|r| std::array::from_fn(|c| matrix[2 * row + r][2 * column + c]))
    };
    let get_size = |block: &Matrix| -> f64 { block.iter().flatten().map(|e| e.norm_sqr()).sum() };
    let mut largest = get_block(0, 0);
    for (row, column) in [(0, 1), (1, 0), (1, 1)] {
        let block = get_block(row, column);
        if get_size(&block) > get_size(&largest) {
            largest = block;
        }
    }
    let determinant = largest[0][0] * largest[1][1] - largest[0][1] * largest[1][0];
    let root = determinant.sqrt();
    let first: Matrix = largest.map(|row| row.map(|entry| entry / root));
    let second = std::array::from_fn(|row| {
        std::array::from_fn(|column| {
            let block = get_block(row, column);
            let trace: Complex64 = (0..2)
                .flat_map(|r| (0..2).map(move |c| (r, c)))
                .map(|(r, c)| first[r][c].conj() * block[r][c])
                .sum();
            trace / 2.0
        })
    });
    (first, second)
}

fn get_local(qubit: usize, name: &str, angles: &[f64]) -> Step {
    // A name that is not of a gate does not get here.
    let matrix = unitary::get_matrix(name, angles).unwrap_or(unitary::X);
    Step::Local { qubit, matrix }
}

fn get_cnot(control: usize) -> Step {
    Step::Cnot {
        control,
        target: 1 - control,
    }
}

/// `N(a, b, c)` as `CNOT` and gates on one qubit, for coordinates within π/4 of zero.
fn get_core(coordinates: [f64; 3]) -> Vec<Step> {
    let [a, b, c] = coordinates;
    let is_zero = coordinates.map(|value| value.abs() < COORDINATE_TOLERANCE);
    let count = is_zero.iter().filter(|is_zero| !**is_zero).count();
    // The same gate on both qubits before, and its inverse after, puts one coordinate in the
    // place of another.
    let in_basis = |name: &str, angles: &[f64], steps: Vec<Step>| {
        let matrix = unitary::get_matrix(name, angles).unwrap_or(unitary::X);
        let inverse = unitary::get_inverse(&matrix);
        let both = |matrix: Matrix| [0, 1].map(|qubit| Step::Local { qubit, matrix });
        let mut all = both(matrix).to_vec();
        all.extend(steps);
        all.extend(both(inverse));
        all
    };
    if count == 0 {
        return Vec::new();
    }
    let single = coordinates
        .iter()
        .position(|value| (value - FRAC_PI_4).abs() < COORDINATE_TOLERANCE);
    if let (1, Some(axis)) = (count, single) {
        // `exp(i π/4 XX)`.
        let steps = vec![
            get_local(0, "h", &[]),
            get_cnot(0),
            get_local(0, "rz", &[-FRAC_PI_2]),
            get_local(1, "rx", &[-FRAC_PI_2]),
            get_local(0, "h", &[]),
        ];
        return match axis {
            0 => steps,
            1 => in_basis("s", &[], steps),
            _ => in_basis("h", &[], steps),
        };
    }
    // Between two `CNOT`, a turn of the first qubit about x is one of `XX`, and a turn of the
    // second about z is one of `ZZ`.
    let pair = |a: f64, c: f64| {
        vec![
            get_cnot(0),
            get_local(0, "rx", &[-2.0 * a]),
            get_local(1, "rz", &[-2.0 * c]),
            get_cnot(0),
        ]
    };
    match is_zero {
        [_, true, _] => pair(a, c),
        [true, ..] => in_basis("s", &[], pair(b, c)),
        [_, _, true] => in_basis("rx", &[FRAC_PI_2], pair(a, b)),
        _ => vec![
            get_local(1, "rz", &[-FRAC_PI_2]),
            get_cnot(1),
            get_local(0, "rz", &[FRAC_PI_2 - 2.0 * c]),
            get_local(1, "ry", &[2.0 * a - FRAC_PI_2]),
            get_cnot(0),
            get_local(1, "ry", &[FRAC_PI_2 - 2.0 * b]),
            get_cnot(1),
            get_local(0, "rz", &[FRAC_PI_2]),
        ],
    }
}

/// What gates do, one after the other.
fn get_product(steps: &[Step]) -> TwoQubitMatrix {
    let identity: TwoQubitMatrix = std::array::from_fn(|row| {
        std::array::from_fn(|column| Complex64::from(f64::from(u8::from(row == column))))
    });
    steps.iter().fold(identity, |product, step| {
        let gate = std::array::from_fn(|row| {
            std::array::from_fn(|column| match *step {
                Step::Local { qubit, matrix } => {
                    let other = 1 - qubit;
                    if row >> other & 1 == column >> other & 1 {
                        matrix[row >> qubit & 1][column >> qubit & 1]
                    } else {
                        ZERO
                    }
                }
                Step::Cnot { control, target } => {
                    let flipped = column ^ ((column >> control & 1) << target);
                    Complex64::from(f64::from(u8::from(row == flipped)))
                }
            })
        });
        multiply(&gate, &product)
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

/// The fewest `CNOT`, with gates on one qubit, that do what `matrix` does but for a phase,
/// the first one first. None if they are not found, which is not expected of any unitary.
pub(crate) fn decompose(matrix: &TwoQubitMatrix) -> Option<Vec<Step>> {
    let basis = get_magic_basis();
    let back = get_inverse(&basis);
    // With a determinant of 1.
    let phase = Complex64::from_polar(1.0, -get_determinant(matrix).arg() / 4.0);
    let special = matrix.map(|row| row.map(|entry| entry * phase));
    let magic = multiply(&back, &multiply(&special, &basis));
    let (mut vectors, angles) = diagonalise_symmetric(&multiply(&transpose(&magic), &magic))?;
    // Turns, not reflections.
    if get_determinant(&vectors).re < 0.0 {
        vectors.iter_mut().for_each(|row| row[0] = -row[0]);
    }
    let mut halves = angles.map(|angle| angle / 2.0);
    let turns = (halves.iter().sum::<f64>() / PI).round();
    if turns.rem_euclid(2.0) > 0.5 {
        halves[0] += PI;
    }

    // `magic` is `left · diag · vectorsᵀ`.
    let mut left = multiply(&magic, &vectors);
    for row in &mut left {
        for (entry, half) in row.iter_mut().zip(halves) {
            *entry *= Complex64::from_polar(1.0, -half);
        }
    }
    let to_states = |matrix: &TwoQubitMatrix| multiply(&basis, &multiply(matrix, &back));
    let (before, after) = (to_states(&transpose(&vectors)), to_states(&left));

    // The diagonal of `XX`, `YY` and `ZZ` in the magic basis.
    let [first, second, third, fourth] = halves;
    let mut coordinates = [
        (first + second - third - fourth) / 4.0,
        (-first + second - third + fourth) / 4.0,
        (first - second - third + fourth) / 4.0,
    ];
    let locals = |matrix: &TwoQubitMatrix| {
        let (a, b) = split(matrix);
        [a, b]
            .into_iter()
            .enumerate()
            .map(|(qubit, matrix)| Step::Local { qubit, matrix })
            .collect::<Vec<Step>>()
    };
    let mut steps = locals(&before);
    for (value, name) in coordinates.iter_mut().zip(["x", "y", "z"]) {
        let mut shifts = (*value / FRAC_PI_2).round();
        *value -= shifts * FRAC_PI_2;
        // -π/4 is π/4.
        if *value < COORDINATE_TOLERANCE - FRAC_PI_4 {
            *value += FRAC_PI_2;
            shifts -= 1.0;
        }
        // `exp(i π/2 XX)` is `X` on both qubits, but for a phase; so for `Y` and `Z`.
        if shifts.rem_euclid(2.0) > 0.5 {
            steps.extend([get_local(0, name, &[]), get_local(1, name, &[])]);
        }
    }
    steps.extend(get_core(coordinates));
    steps.extend(locals(&after));
    is_same(&get_product(&steps), matrix).then_some(steps)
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
