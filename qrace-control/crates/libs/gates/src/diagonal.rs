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

//! The eigenvectors of a matrix that is its own conjugate transpose, by Jacobi's method.

use num_complex::Complex64;

/// A square matrix of any size: its rows.
pub type SquareMatrix = Vec<Vec<Complex64>>;

const ZERO: Complex64 = Complex64::new(0.0, 0.0);
const ONE: Complex64 = Complex64::new(1.0, 0.0);
const MAX_SWEEPS: usize = 100;
/// A part off the diagonal that is shorter than this is left as it is.
const NEGLIGIBLE: f64 = 1e-15;

/// The two columns of a turn that are not of the identity, by rows.
type Turn = [[Complex64; 2]; 2];

/// Makes a matrix that is its own conjugate transpose diagonal, by turning two of its rows
/// and columns at a time, and gives the turns as one matrix: its columns are the eigenvectors.
///
/// A part that is exactly zero is left alone, so states that are not mixed stay apart.
// `&mut` lends the caller's matrix to be changed in place: it is diagonal afterwards.
pub fn make_diagonal(matrix: &mut SquareMatrix) -> SquareMatrix {
    let mut vectors = get_identity(matrix.len());
    for _ in 0..MAX_SWEEPS {
        let was_diagonal = sweep(matrix, &mut vectors);
        if was_diagonal {
            break;
        }
    }
    vectors
}

/// Turns away each part above the diagonal once, and adds the turns to `vectors`. Returns
/// whether there was no part to turn away.
fn sweep(matrix: &mut SquareMatrix, vectors: &mut SquareMatrix) -> bool {
    let size = matrix.len();
    let mut was_diagonal = true;
    for first in 0..size {
        for second in first + 1..size {
            let part = matrix[first][second];
            let length = part.norm();
            if length < NEGLIGIBLE {
                continue;
            }
            was_diagonal = false;

            let phase = (part / length).conj();
            let difference = matrix[second][second].re - matrix[first][first].re;
            let turn = get_turn(phase, length, difference);
            turn_columns(matrix, first, second, &turn);
            turn_columns(vectors, first, second, &turn);
            turn_rows_back(matrix, first, second, &turn);
            matrix[first][second] = ZERO;
            matrix[second][first] = ZERO;
        }
    }
    was_diagonal
}

/// The turn that makes a part off the diagonal zero. The part has the length `length` and
/// the conjugate of `phase` as its phase; `difference` is that of the two diagonal entries.
fn get_turn(phase: Complex64, length: f64, difference: f64) -> Turn {
    let tau = difference / (2.0 * length);
    let tangent = if tau == 0.0 {
        1.0
    } else {
        tau.signum() / (tau.abs() + tau.hypot(1.0))
    };
    let cos = 1.0 / tangent.hypot(1.0);
    let sin = tangent * cos;
    [
        [Complex64::from(cos), Complex64::from(sin)],
        [-phase * sin, phase * cos],
    ]
}

/// Multiplies a matrix by a turn from the right, which mixes two of its columns.
fn turn_columns(matrix: &mut SquareMatrix, first: usize, second: usize, turn: &Turn) {
    for row in matrix {
        let (x, y) = (row[first], row[second]);
        row[first] = x * turn[0][0] + y * turn[1][0];
        row[second] = x * turn[0][1] + y * turn[1][1];
    }
}

/// Multiplies a matrix by the inverse of a turn from the left, which mixes two of its rows.
fn turn_rows_back(matrix: &mut SquareMatrix, first: usize, second: usize, turn: &Turn) {
    for column in 0..matrix.len() {
        let (x, y) = (matrix[first][column], matrix[second][column]);
        matrix[first][column] = turn[0][0].conj() * x + turn[1][0].conj() * y;
        matrix[second][column] = turn[0][1].conj() * x + turn[1][1].conj() * y;
    }
}

/// The matrix with ones on its diagonal and zeros off it.
fn get_identity(size: usize) -> SquareMatrix {
    let mut identity = vec![vec![ZERO; size]; size];
    for (index, row) in identity.iter_mut().enumerate() {
        row[index] = ONE;
    }
    identity
}
