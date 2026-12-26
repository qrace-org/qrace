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

/// Makes a matrix that is its own conjugate transpose diagonal, by turning two of its rows
/// and columns at a time, and gives the turns as one matrix: its columns are the eigenvectors.
///
/// A part that is exactly zero is left alone, so states that are not mixed stay apart.
pub fn make_diagonal(matrix: &mut SquareMatrix) -> SquareMatrix {
    let size = matrix.len();
    let mut vectors = get_identity(size);
    for _ in 0..MAX_SWEEPS {
        let mut is_diagonal = true;
        for first in 0..size {
            for second in first + 1..size {
                let part = matrix[first][second];
                let length = part.norm();
                if length < 1e-15 {
                    continue;
                }
                is_diagonal = false;
                let phase = (part / length).conj();
                let tau = (matrix[second][second].re - matrix[first][first].re) / (2.0 * length);
                let tangent = tau.signum() / (tau.abs() + tau.hypot(1.0));
                let tangent = if tau == 0.0 { 1.0 } else { tangent };
                let cos = 1.0 / tangent.hypot(1.0);
                let sin = tangent * cos;
                // The turn, as the two columns of it that are not of the identity.
                let turn = [
                    [Complex64::from(cos), Complex64::from(sin)],
                    [-phase * sin, phase * cos],
                ];
                for rows in [&mut *matrix, &mut vectors] {
                    for row in rows.iter_mut() {
                        let (x, y) = (row[first], row[second]);
                        row[first] = x * turn[0][0] + y * turn[1][0];
                        row[second] = x * turn[0][1] + y * turn[1][1];
                    }
                }
                for column in 0..size {
                    let (x, y) = (matrix[first][column], matrix[second][column]);
                    matrix[first][column] = turn[0][0].conj() * x + turn[1][0].conj() * y;
                    matrix[second][column] = turn[0][1].conj() * x + turn[1][1].conj() * y;
                }
                matrix[first][second] = ZERO;
                matrix[second][first] = ZERO;
            }
        }
        if is_diagonal {
            break;
        }
    }
    vectors
}

fn get_identity(size: usize) -> SquareMatrix {
    let get_row = |row: usize| (0..size).map(move |column| if column == row { ONE } else { ZERO });
    (0..size).map(|row| get_row(row).collect()).collect()
}
