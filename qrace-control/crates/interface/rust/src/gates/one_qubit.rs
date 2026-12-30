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

//! What a gate on one qubit does, as a matrix: what an inverse, a power and a controlled gate
//! are worked out from.
//!
//! ```
//! use qrace_control::gates::one_qubit::{get_matrix, get_power, is_close};
//!
//! let x = get_matrix("x", &[]).expect("a gate of stdgates.inc");
//! let sx = get_matrix("sx", &[]).expect("a gate of stdgates.inc");
//! assert!(is_close(&get_power(&x, 0.5), &sx));
//! ```

use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI};

use num_complex::Complex64;

/// A unitary on one qubit, by rows.
pub type Matrix = [[Complex64; 2]; 2];

const ZERO: Complex64 = Complex64::new(0.0, 0.0);
const ONE: Complex64 = Complex64::new(1.0, 0.0);
const I: Complex64 = Complex64::new(0.0, 1.0);
/// Below this, a number that comes of sines and cosines is zero.
const TOLERANCE: f64 = 1e-12;
/// How close to minus half a turn a phase is half a turn.
const HALF_TURN_CLOSE: f64 = 1e-9;
/// How far apart two entries may be and still be the same.
const CLOSE: f64 = 1e-9;

/// A matrix as a phase and three rotations: `e^(i alpha) Rz(beta) Ry(gamma) Rz(delta)`, in
/// radians.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rotations {
    pub alpha: f64,
    pub beta: f64,
    pub gamma: f64,
    pub delta: f64,
}

/// The gate `x`.
pub const X: Matrix = [[ZERO, ONE], [ONE, ZERO]];
/// The gate `z`.
pub const Z: Matrix = [[ONE, ZERO], [ZERO, Complex64::new(-1.0, 0.0)]];

/// `diag(1, e^(i lambda))`: the gate `p`.
pub fn get_phase_gate(lambda: f64) -> Matrix {
    [[ONE, ZERO], [ZERO, Complex64::from_polar(1.0, lambda)]]
}

/// A rotation by `theta` about the axis in the equator at `phi` from x, in degrees: the gate
/// `Rxy` of a schedule.
pub fn get_rxy(theta: f64, phi: f64) -> Matrix {
    let phi = phi.to_radians();
    get_zyz_matrix(theta.to_radians(), phi - FRAC_PI_2, FRAC_PI_2 - phi)
}

/// A rotation by `theta` about z, in degrees: the gate `Rz` of a schedule.
pub fn get_rz(theta: f64) -> Matrix {
    get_zyz_matrix(0.0, theta.to_radians(), 0.0)
}

/// The matrix of a gate on one qubit of `stdgates.inc`, or of `U`, with its phase as the
/// file defines it. `angles` are in radians and as many as the gate takes.
pub fn get_matrix(name: &str, angles: &[f64]) -> Option<Matrix> {
    let matrix = match (name, angles) {
        ("U", &[theta, phi, lambda]) => get_builtin_u(theta, phi, lambda),
        ("u3" | "u", &[theta, phi, lambda]) => get_zyz_matrix(theta, phi, lambda),
        ("u2", &[phi, lambda]) => get_zyz_matrix(FRAC_PI_2, phi, lambda),
        ("u1" | "p" | "phase", &[lambda]) => get_phase_gate(lambda),
        ("rz", &[lambda]) => get_zyz_matrix(0.0, lambda, 0.0),
        ("rx", &[theta]) => get_zyz_matrix(theta, -FRAC_PI_2, FRAC_PI_2),
        ("ry", &[theta]) => get_zyz_matrix(theta, 0.0, 0.0),
        ("x", []) => X,
        ("y", []) => [[ZERO, -I], [I, ZERO]],
        ("z", []) => Z,
        ("h", []) => {
            let part = Complex64::new(FRAC_1_SQRT_2, 0.0);
            [[part, part], [part, -part]]
        }
        ("s", []) => get_phase_gate(FRAC_PI_2),
        ("sdg", []) => get_phase_gate(-FRAC_PI_2),
        ("t", []) => get_phase_gate(PI / 4.0),
        ("tdg", []) => get_phase_gate(-PI / 4.0),
        ("sx", []) => get_power(&X, 0.5),
        ("sxdg", []) => get_power(&X, -0.5),
        ("id" | "i", []) | ("u0", [_]) => [[ONE, ZERO], [ZERO, ONE]],
        _ => return None,
    };
    Some(matrix)
}

/// `lhs` times `rhs`: the gate `rhs`, then the gate `lhs`.
pub fn multiply(lhs: &Matrix, rhs: &Matrix) -> Matrix {
    let get_entry =
        |row: usize, column: usize| lhs[row][0] * rhs[0][column] + lhs[row][1] * rhs[1][column];
    [
        [get_entry(0, 0), get_entry(0, 1)],
        [get_entry(1, 0), get_entry(1, 1)],
    ]
}

/// The inverse of a unitary: its conjugate transpose.
pub fn get_inverse(matrix: &Matrix) -> Matrix {
    [
        [matrix[0][0].conj(), matrix[1][0].conj()],
        [matrix[0][1].conj(), matrix[1][1].conj()],
    ]
}

/// A matrix with a phase of `angle` more.
pub fn scale(matrix: &Matrix, angle: f64) -> Matrix {
    let phase = Complex64::from_polar(1.0, angle);
    matrix.map(|row| row.map(|entry| entry * phase))
}

/// The principal power of a unitary: each of its two phases, taken from -pi to pi, times
/// `exponent`.
pub fn get_power(matrix: &Matrix, exponent: f64) -> Matrix {
    let (alpha, half_angle, axis) = get_axis_rotation(matrix);
    let first = get_principal_angle(alpha + half_angle);
    let second = get_principal_angle(alpha - half_angle);

    let alpha = exponent * (first + second) / 2.0;
    let half_angle = exponent * (first - second) / 2.0;
    let rotation = get_matrix_about(axis, half_angle);
    scale(&rotation, alpha)
}

/// The phase and the rotations about z, y and z that a unitary is.
pub fn get_rotations(matrix: &Matrix) -> Rotations {
    let (alpha, special) = split_phase(matrix);
    let (cos, sin) = (special[1][1].norm(), special[1][0].norm());
    let gamma = 2.0 * sin.atan2(cos);
    // The sum of the two angles about z shows where the cosine is, their difference where
    // the sine is; where either is nothing, so is its angle.
    let sum = if cos > TOLERANCE {
        2.0 * special[1][1].arg()
    } else {
        0.0
    };
    let difference = if sin > TOLERANCE {
        2.0 * special[1][0].arg()
    } else {
        0.0
    };
    Rotations {
        alpha,
        beta: (sum + difference) / 2.0,
        gamma,
        delta: (sum - difference) / 2.0,
    }
}

/// Whether two matrices are the same, to the precision angles are computed with.
pub fn is_close(lhs: &Matrix, rhs: &Matrix) -> bool {
    let mut entries = lhs.iter().flatten().zip(rhs.iter().flatten());
    entries.all(|(ours, theirs)| (ours - theirs).norm() < CLOSE)
}

/// The built-in `U`, as OpenQASM 3 defines it: `e^(i theta / 2)` times the `u3` of old.
fn get_builtin_u(theta: f64, phi: f64, lambda: f64) -> Matrix {
    let u3 = get_zyz_matrix(theta, phi, lambda);
    scale(&u3, (theta + phi + lambda) / 2.0)
}

/// `Rz(phi) Ry(theta) Rz(lambda)`.
fn get_zyz_matrix(theta: f64, phi: f64, lambda: f64) -> Matrix {
    let (sin, cos) = (theta / 2.0).sin_cos();
    [
        [
            Complex64::from_polar(cos, -(phi + lambda) / 2.0),
            -Complex64::from_polar(sin, -(phi - lambda) / 2.0),
        ],
        [
            Complex64::from_polar(sin, (phi - lambda) / 2.0),
            Complex64::from_polar(cos, (phi + lambda) / 2.0),
        ],
    ]
}

/// A unitary as a phase and a rotation by an angle about an axis, returned as
/// `(alpha, half_angle, [x, y, z])`:
/// `e^(i alpha) (cos(half_angle) - i sin(half_angle) (x X + y Y + z Z))`, with `half_angle`
/// from 0 to pi.
fn get_axis_rotation(matrix: &Matrix) -> (f64, f64, [f64; 3]) {
    let (alpha, special) = split_phase(matrix);
    let axis = [-special[0][1].im, -special[0][1].re, -special[0][0].im];
    let sin = axis.iter().map(|part| part * part).sum::<f64>().sqrt();
    let half_angle = sin.atan2(special[0][0].re);
    let axis = if sin > TOLERANCE {
        axis.map(|part| part / sin)
    } else {
        [0.0, 0.0, 1.0]
    };
    (alpha, half_angle, axis)
}

/// A phase from -pi to pi, where half a turn is pi, whichever side of it rounding left it on.
fn get_principal_angle(angle: f64) -> f64 {
    let angle = Complex64::from_polar(1.0, angle).arg();
    if angle < HALF_TURN_CLOSE - PI {
        -angle
    } else {
        angle
    }
}

/// The rotation by twice `half_angle` about an axis of length 1.
fn get_matrix_about(axis: [f64; 3], half_angle: f64) -> Matrix {
    let (sin, cos) = half_angle.sin_cos();
    let [x, y, z] = axis.map(|part| part * sin);
    [
        [Complex64::new(cos, -z), Complex64::new(-y, -x)],
        [Complex64::new(y, -x), Complex64::new(cos, z)],
    ]
}

/// A unitary as a phase `alpha` and a matrix of determinant 1, returned as
/// `(alpha, special)`.
fn split_phase(matrix: &Matrix) -> (f64, Matrix) {
    let determinant = matrix[0][0] * matrix[1][1] - matrix[0][1] * matrix[1][0];
    let alpha = determinant.arg() / 2.0;
    let special = scale(matrix, -alpha);
    (alpha, special)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NAMES: &[(&str, usize)] = &[
        ("U", 3),
        ("u3", 3),
        ("u2", 2),
        ("u1", 1),
        ("rx", 1),
        ("ry", 1),
        ("rz", 1),
        ("x", 0),
        ("y", 0),
        ("z", 0),
        ("h", 0),
        ("s", 0),
        ("sdg", 0),
        ("t", 0),
        ("tdg", 0),
        ("sx", 0),
        ("id", 0),
    ];
    const ANGLES: [f64; 3] = [0.7, -2.1, 3.3];

    fn get_all() -> Vec<Matrix> {
        NAMES
            .iter()
            .map(|(name, count)| get_matrix(name, &ANGLES[..*count]).expect("a gate"))
            .collect()
    }

    fn get_from_rotations(rotations: Rotations) -> Matrix {
        scale(
            &get_zyz_matrix(rotations.gamma, rotations.beta, rotations.delta),
            rotations.alpha,
        )
    }

    #[test]
    fn the_gates_are_what_the_standard_library_says() {
        let get = |name: &str, angles: &[f64]| get_matrix(name, angles).expect("a gate");
        // s is the root of z, t that of s and sx that of x.
        assert!(is_close(&get_power(&Z, 0.5), &get("s", &[])));
        assert!(is_close(&get_power(&get("s", &[]), 0.5), &get("t", &[])));
        let half = Complex64::new(0.5, 0.5);
        assert!(is_close(
            &get("sx", &[]),
            &[[half, half.conj()], [half.conj(), half]]
        ));
        // x is U(pi, 0, pi) with a phase of -pi/2, and h is U(pi/2, 0, pi) with one of -pi/4.
        assert!(is_close(&scale(&get("U", &[PI, 0.0, PI]), -FRAC_PI_2), &X));
        assert!(is_close(
            &scale(&get("U", &[FRAC_PI_2, 0.0, PI]), -PI / 4.0),
            &get("h", &[])
        ));
        // rz is U(0, 0, lambda) with a phase of -lambda/2, and p is U(0, 0, lambda).
        assert!(is_close(
            &scale(&get("U", &[0.0, 0.0, 0.7]), -0.35),
            &get("rz", &[0.7])
        ));
        assert!(is_close(&get("U", &[0.0, 0.0, 0.7]), &get("p", &[0.7])));
        assert!(is_close(&get("rx", &[PI]), &scale(&X, -FRAC_PI_2)));
    }

    #[test]
    fn a_matrix_is_the_rotations_it_is_taken_apart_into() {
        for matrix in get_all() {
            let rotations = get_rotations(&matrix);

            assert!(
                is_close(&get_from_rotations(rotations), &matrix),
                "{matrix:?} {rotations:?}"
            );
        }
    }

    #[test]
    fn a_power_is_as_many_of_the_gate() {
        for matrix in get_all() {
            let square = multiply(&matrix, &matrix);
            let root = get_power(&matrix, 0.5);
            let third = get_power(&matrix, 1.0 / 3.0);

            assert!(is_close(&multiply(&root, &root), &matrix), "{matrix:?}");
            assert!(is_close(
                &multiply(&third, &multiply(&third, &third)),
                &matrix
            ));
            assert!(is_close(&get_power(&matrix, 1.0), &matrix));
            assert!(is_close(
                &multiply(&get_power(&matrix, -1.0), &matrix),
                &get_matrix("id", &[]).expect("a gate")
            ));
            // A power of a power is not always the power of the product: the phases of the
            // square may have gone round. Twice the root of the square is the square.
            let root_of_square = get_power(&square, 0.5);
            assert!(is_close(
                &multiply(&root_of_square, &root_of_square),
                &square
            ));
        }
    }

    #[test]
    fn an_inverse_undoes_the_gate() {
        let identity = get_matrix("id", &[]).expect("a gate");
        for matrix in get_all() {
            assert!(is_close(
                &multiply(&get_inverse(&matrix), &matrix),
                &identity
            ));
        }
    }
}
