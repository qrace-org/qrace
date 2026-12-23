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

//! Gates on several qubits to a power that is not a whole number.
//!
//! The gates are worked out as one matrix. Its power is the matrix with the same eigenvectors
//! and each eigenvalue to the power. A matrix on two qubits is kept as it is, for
//! [`two_qubits`](crate::convert::two_qubits) to take apart once it is known whether it has
//! controls; a larger one is done as gates on one qubit, each with every other qubit as a
//! control: one for each pair of states that it mixes.

use num_complex::Complex64;

use crate::convert::expand::{Applied, Basic};
use crate::convert::two_qubits::TwoQubitMatrix;
use crate::convert::unitary::Matrix;

/// The most qubits the gates are on. A matrix of that many is a few hundred gates on one qubit
/// with controls, and each of those is many gates of a schedule.
pub(crate) const MAX_QUBITS: usize = 5;

/// A matrix of any size: its rows.
type Unitary = Vec<Vec<Complex64>>;

const ZERO: Complex64 = Complex64::new(0.0, 0.0);
const ONE: Complex64 = Complex64::new(1.0, 0.0);
/// A part of a matrix below this is nothing.
const NOTHING: f64 = 1e-11;
/// Two eigenvalues closer than this are one.
const SAME: f64 = 1e-7;
/// How far from what it should be a result may be.
const CLOSE: f64 = 1e-8;
const MAX_SWEEPS: usize = 100;

/// Why a power is not worked out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// The gates are on more qubits than [`MAX_QUBITS`].
    TooManyQubits,
    /// The matrix of the gates was not taken apart: this is not expected of any gates.
    NotWorkedOut,
}

/// `gates`, one after the other, to the power `exponent`: the principal one, which has each
/// phase of the gates, taken from -pi to pi, times the exponent.
pub(crate) fn get_power(gates: &[Applied], exponent: f64) -> Result<Vec<Applied>, Refusal> {
    let mut qubits: Vec<&String> = Vec::new();
    for gate in gates {
        let (controls, target) = match gate {
            Applied::Gate {
                controls, target, ..
            } => (controls, Some(std::slice::from_ref(target))),
            Applied::Phase { controls, .. } => (controls, None),
            Applied::TwoQubit {
                controls,
                qubits: pair,
                ..
            } => (controls, Some(pair.as_slice())),
        };
        for qubit in controls.iter().chain(target.into_iter().flatten()) {
            if !qubits.contains(&qubit) {
                qubits.push(qubit);
            }
        }
    }
    if qubits.len() > MAX_QUBITS {
        return Err(Refusal::TooManyQubits);
    }
    let unitary = get_unitary(gates, &qubits);
    let (values, vectors) = diagonalise(&unitary).ok_or(Refusal::NotWorkedOut)?;
    let powers: Vec<Complex64> = values
        .iter()
        .map(|value| {
            // A phase of half a turn is pi, whichever side of it rounding left it on.
            let angle = value.arg();
            let angle = if angle < CLOSE - std::f64::consts::PI {
                -angle
            } else {
                angle
            };
            Complex64::from_polar(1.0, angle * exponent)
        })
        .collect();
    let size = unitary.len();
    let mut power = vec![vec![ZERO; size]; size];
    for (row, entries) in power.iter_mut().enumerate() {
        for (column, entry) in entries.iter_mut().enumerate() {
            *entry = (0..size)
                .map(|index| vectors[row][index] * powers[index] * vectors[column][index].conj())
                .sum();
        }
    }
    if let [first, second] = qubits.as_slice() {
        let entry = |row: usize| std::array::from_fn(|column| power[row][column]);
        return Ok(vec![Applied::TwoQubit {
            matrix: Box::new(std::array::from_fn(entry)),
            controls: Vec::new(),
            qubits: [(*first).clone(), (*second).clone()],
        }]);
    }
    Ok(get_gates(power, &qubits))
}

/// A matrix on two qubits as gates on one qubit that each have the other as a control.
pub(crate) fn get_gates_of(matrix: &TwoQubitMatrix, qubits: &[String; 2]) -> Vec<Applied> {
    let matrix = matrix.iter().map(|row| row.to_vec()).collect();
    get_gates(matrix, &[&qubits[0], &qubits[1]])
}

fn get_identity(size: usize) -> Unitary {
    let get_row = |row: usize| (0..size).map(move |column| if column == row { ONE } else { ZERO });
    (0..size).map(|row| get_row(row).collect()).collect()
}

/// What gates do, one after the other, as a matrix. The qubit at position `k` of `qubits` is
/// bit `k` of the number of a state.
fn get_unitary(gates: &[Applied], qubits: &[&String]) -> Unitary {
    let get_bit = |qubit: &String| {
        let position = qubits.iter().position(|other| *other == qubit);
        1_usize << position.unwrap_or(0)
    };
    let mut unitary = get_identity(1 << qubits.len());
    for gate in gates {
        match gate {
            Applied::Gate {
                basic,
                controls,
                target,
            } => {
                let matrix = basic.get_matrix();
                let (mask, bit) = (controls.iter().map(get_bit).sum::<usize>(), get_bit(target));
                for low in 0..unitary.len() {
                    if low & bit != 0 || low & mask != mask {
                        continue;
                    }
                    for column in 0..unitary.len() {
                        let (zero, one) = (unitary[low][column], unitary[low | bit][column]);
                        unitary[low][column] = matrix[0][0] * zero + matrix[0][1] * one;
                        unitary[low | bit][column] = matrix[1][0] * zero + matrix[1][1] * one;
                    }
                }
            }
            Applied::Phase { angle, controls } => {
                let mask = controls.iter().map(get_bit).sum::<usize>();
                let phase = Complex64::from_polar(1.0, *angle);
                for (state, row) in unitary.iter_mut().enumerate() {
                    if state & mask == mask {
                        row.iter_mut().for_each(|entry| *entry *= phase);
                    }
                }
            }
            Applied::TwoQubit {
                matrix,
                controls,
                qubits,
            } => {
                let mask = controls.iter().map(get_bit).sum::<usize>();
                let (first, second) = (get_bit(&qubits[0]), get_bit(&qubits[1]));
                for low in 0..unitary.len() {
                    if low & (first | second) != 0 || low & mask != mask {
                        continue;
                    }
                    let rows = [low, low | first, low | second, low | first | second];
                    for column in 0..unitary.len() {
                        let before = rows.map(|row| unitary[row][column]);
                        for (row, entries) in rows.iter().zip(matrix.iter()) {
                            let terms = entries.iter().zip(&before);
                            unitary[*row][column] = terms.map(|(a, b)| a * b).sum();
                        }
                    }
                }
            }
        }
    }
    unitary
}

/// `lhs† · rhs · lhs`.
fn get_in_basis(basis: &Unitary, matrix: &Unitary) -> Unitary {
    let size = matrix.len();
    let mut half = vec![vec![ZERO; size]; size];
    for (row, entries) in half.iter_mut().enumerate() {
        for (column, entry) in entries.iter_mut().enumerate() {
            *entry = (0..size)
                .map(|index| matrix[row][index] * basis[index][column])
                .sum();
        }
    }
    let mut result = vec![vec![ZERO; size]; size];
    for (row, entries) in result.iter_mut().enumerate() {
        for (column, entry) in entries.iter_mut().enumerate() {
            *entry = (0..size)
                .map(|index| basis[index][row].conj() * half[index][column])
                .sum();
        }
    }
    result
}

/// Makes a matrix that is its own conjugate transpose diagonal, by turning two of its rows
/// and columns at a time, and gives the turns as one matrix: its columns are the eigenvectors.
///
/// A part that is exactly zero is left alone, so states that are not mixed stay apart.
pub(crate) fn make_diagonal(matrix: &mut Unitary) -> Unitary {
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

/// The eigenvalues of a unitary, and a matrix whose columns are its eigenvectors, each of
/// length 1 and at right angles to the others. None if they are not found.
fn diagonalise(unitary: &Unitary) -> Option<(Vec<Complex64>, Unitary)> {
    let size = unitary.len();
    // A unitary is `a + i b` for two matrices that are their own conjugate transposes and
    // that have the same eigenvectors. Those of `a` are found first, and where it has an
    // eigenvalue more than once, those of `b` among them.
    let mut real = vec![vec![ZERO; size]; size];
    let mut imaginary = vec![vec![ZERO; size]; size];
    for row in 0..size {
        for column in 0..size {
            let (entry, other) = (unitary[row][column], unitary[column][row].conj());
            real[row][column] = (entry + other) / 2.0;
            imaginary[row][column] = (entry - other) / Complex64::new(0.0, 2.0);
        }
    }
    let first = make_diagonal(&mut real);
    let mut rest = get_in_basis(&first, &imaginary);
    for row in 0..size {
        for column in 0..size {
            let is_apart = (real[row][row].re - real[column][column].re).abs() > SAME;
            if row != column && (is_apart || rest[row][column].norm() < NOTHING) {
                rest[row][column] = ZERO;
            }
        }
    }
    let second = make_diagonal(&mut rest);
    let mut vectors = vec![vec![ZERO; size]; size];
    for (row, entries) in vectors.iter_mut().enumerate() {
        for (column, entry) in entries.iter_mut().enumerate() {
            *entry = (0..size)
                .map(|index| first[row][index] * second[index][column])
                .sum();
        }
    }
    let diagonal = get_in_basis(&vectors, unitary);
    let mut values = Vec::with_capacity(size);
    for (row, entries) in diagonal.iter().enumerate() {
        for (column, entry) in entries.iter().enumerate() {
            if row != column && entry.norm() > CLOSE {
                return None;
            }
        }
        if (entries[row].norm() - 1.0).abs() > CLOSE {
            return None;
        }
        values.push(entries[row]);
    }
    Some((values, vectors))
}

/// The state at a position of the order in which each state differs from the one before it
/// in one qubit.
fn get_state(position: usize) -> usize {
    position ^ (position >> 1)
}

/// A unitary as gates on one qubit that are done if every other qubit is as a state has it.
///
/// A unitary that is diagonal is done first; then, last first, the turns of two states that
/// make the matrix diagonal, each undone. Two states that are turned differ in one qubit.
fn get_gates(matrix: Unitary, qubits: &[&String]) -> Vec<Applied> {
    let size = matrix.len();
    let mut ordered = vec![vec![ZERO; size]; size];
    for (row, entries) in ordered.iter_mut().enumerate() {
        for (column, entry) in entries.iter_mut().enumerate() {
            *entry = matrix[get_state(row)][get_state(column)];
        }
    }
    // Each turn is of a position and the one after it.
    let mut turns: Vec<(usize, Matrix)> = Vec::new();
    for column in 0..size.saturating_sub(1) {
        for row in (column + 1..size).rev() {
            let (above, below) = (ordered[row - 1][column], ordered[row][column]);
            if below.norm() < NOTHING {
                continue;
            }
            let length = above.norm().hypot(below.norm());
            let turn = [
                [above.conj() / length, below.conj() / length],
                [below / length, -above / length],
            ];
            for index in 0..size {
                let (x, y) = (ordered[row - 1][index], ordered[row][index]);
                ordered[row - 1][index] = turn[0][0] * x + turn[0][1] * y;
                ordered[row][index] = turn[1][0] * x + turn[1][1] * y;
            }
            turns.push((row - 1, turn));
        }
    }
    let mut steps: Vec<(usize, Matrix)> = Vec::new();
    for position in (0..size).step_by(2) {
        let phases = [
            [ordered[position][position], ZERO],
            [ZERO, ordered[position + 1][position + 1]],
        ];
        steps.push((position, phases));
    }
    let undone = turns.into_iter().rev().map(|(position, turn)| {
        let inverse = [
            [turn[0][0].conj(), turn[1][0].conj()],
            [turn[0][1].conj(), turn[1][1].conj()],
        ];
        (position, inverse)
    });
    steps.extend(undone);

    let mut gates = Vec::new();
    // The qubits that are flipped by now, so that a control that is 0 is one that is 1.
    let mut is_flipped = vec![false; qubits.len()];
    let mut set_flip = |index: usize, wanted: bool, gates: &mut Vec<Applied>| {
        if is_flipped[index] != wanted {
            is_flipped[index] = wanted;
            gates.push(get_gate(Basic::new("x", &[]), Vec::new(), qubits[index]));
        }
    };
    for (position, step) in steps {
        let is_identity = (0..2).all(|row| {
            (0..2).all(|column| {
                let expected = if row == column { ONE } else { ZERO };
                (step[row][column] - expected).norm() < NOTHING
            })
        });
        if is_identity {
            continue;
        }
        let (state, other) = (get_state(position), get_state(position + 1));
        let target = (state ^ other).trailing_zeros() as usize;
        // The gate is on the two states in the order the qubit has them.
        let step = if state >> target & 1 == 0 {
            step
        } else {
            [[step[1][1], step[1][0]], [step[0][1], step[0][0]]]
        };
        let mut controls = Vec::new();
        for (index, qubit) in qubits.iter().enumerate() {
            let is_zero = index != target && state >> index & 1 == 0;
            set_flip(index, is_zero, &mut gates);
            if index != target {
                controls.push((*qubit).clone());
            }
        }
        gates.push(get_gate(Basic::Matrix(step), controls, qubits[target]));
    }
    for index in 0..qubits.len() {
        set_flip(index, false, &mut gates);
    }
    gates
}

fn get_gate(basic: Basic, controls: Vec<String>, target: &str) -> Applied {
    Applied::Gate {
        basic,
        controls,
        target: target.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_qubits() -> Vec<String> {
        ["a", "b", "c"].map(str::to_owned).to_vec()
    }

    fn is_same(lhs: &Unitary, rhs: &Unitary) -> bool {
        let entries = lhs.iter().flatten().zip(rhs.iter().flatten());
        entries
            .into_iter()
            .all(|(ours, theirs)| (ours - theirs).norm() < 1e-9)
    }

    fn multiply(lhs: &Unitary, rhs: &Unitary) -> Unitary {
        let size = lhs.len();
        let get = |row: usize, column: usize| (0..size).map(|k| lhs[row][k] * rhs[k][column]).sum();
        (0..size)
            .map(|row| (0..size).map(|column| get(row, column)).collect())
            .collect()
    }

    /// Gates that mix every state of three qubits with every other.
    fn get_mixing_gates() -> Vec<Applied> {
        let qubits = get_qubits();
        let get = |name: &str, angles: &[f64], controls: &[usize], target: usize| {
            let controls = controls.iter().map(|index| qubits[*index].clone());
            get_gate(
                Basic::new(name, angles),
                controls.collect(),
                &qubits[target],
            )
        };
        vec![
            get("h", &[], &[], 0),
            get("rx", &[0.7], &[0], 1),
            get("ry", &[1.3], &[1], 2),
            get("x", &[], &[2, 0], 1),
            get("U", &[0.3, 0.5, 0.7], &[], 2),
            get("x", &[], &[1], 0),
            Applied::Phase {
                angle: 0.4,
                controls: vec![qubits[2].clone()],
            },
        ]
    }

    #[test]
    fn a_power_done_as_often_as_it_takes_is_the_gates() {
        let qubits = get_qubits();
        let names: Vec<&String> = qubits.iter().collect();
        let gates = get_mixing_gates();
        let expected = get_unitary(&gates, &names);
        for (exponent, times) in [(0.5, 2), (0.25, 4), (1.0 / 3.0, 3)] {
            let power = get_power(&gates, exponent).unwrap();
            let once = get_unitary(&power, &names);
            let mut product = get_identity(8);
            for _ in 0..times {
                product = multiply(&once, &product);
            }
            // With its phase: a control on the gates sees it.
            assert!(is_same(&product, &expected), "{exponent}");
        }
    }

    #[test]
    fn a_negative_power_undoes_the_positive_one() {
        let qubits = get_qubits();
        let names: Vec<&String> = qubits.iter().collect();
        let gates = get_mixing_gates();
        let forth = get_unitary(&get_power(&gates, 0.3).unwrap(), &names);
        let back = get_unitary(&get_power(&gates, -0.3).unwrap(), &names);
        assert!(is_same(&multiply(&back, &forth), &get_identity(8)));
    }

    #[test]
    fn the_root_of_a_swap_is_the_principal_one() {
        let qubits = get_qubits();
        let names: Vec<&String> = qubits.iter().take(2).collect();
        let flip = |control: usize, target: usize| {
            let controls = vec![qubits[control].clone()];
            get_gate(Basic::new("x", &[]), controls, &qubits[target])
        };
        let swap = [flip(0, 1), flip(1, 0), flip(0, 1)];

        let root = get_unitary(&get_power(&swap, 0.5).unwrap(), &names);

        let (same, other) = (Complex64::new(0.5, 0.5), Complex64::new(0.5, -0.5));
        let expected = vec![
            vec![ONE, ZERO, ZERO, ZERO],
            vec![ZERO, same, other, ZERO],
            vec![ZERO, other, same, ZERO],
            vec![ZERO, ZERO, ZERO, ONE],
        ];
        assert!(is_same(&root, &expected), "{root:?}");
    }

    #[test]
    fn gates_on_too_many_qubits_are_refused() {
        let qubits: Vec<String> = (0..=MAX_QUBITS).map(|index| format!("q{index}")).collect();
        let gate = get_gate(Basic::new("x", &[]), qubits[1..].to_vec(), &qubits[0]);
        assert_eq!(get_power(&[gate], 0.5), Err(Refusal::TooManyQubits));
    }
}
