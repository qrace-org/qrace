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

//! Gates on several qubits to a power that is not a whole number.
//!
//! The gates are worked out as one matrix. Its power is the matrix with the same eigenvectors
//! and each eigenvalue to the power. A matrix on two qubits is kept as it is, for
//! [`two_qubits`](qrace_control_gates::two_qubits) to take apart once it is known whether it has
//! controls; a larger one is done as gates on one qubit, each with every other qubit as a
//! control: one for each pair of states that it mixes.

use num_complex::Complex64;

use qrace_control_gates::diagonal::make_diagonal;
use qrace_control_gates::one_qubit::Matrix;
use qrace_control_gates::two_qubits::TwoQubitMatrix;

use crate::convert::expand::{Applied, Basic};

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
    let qubits = get_qubits_of(gates);
    if qubits.len() > MAX_QUBITS {
        return Err(Refusal::TooManyQubits);
    }
    let unitary = get_unitary(gates, &qubits);
    let power = get_matrix_power(&unitary, exponent)?;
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

/// The qubits that gates are on, their controls among them, each once, in the order they are
/// first named.
fn get_qubits_of(gates: &[Applied]) -> Vec<&String> {
    let mut qubits: Vec<&String> = Vec::new();
    for gate in gates {
        let (controls, targets) = match gate {
            Applied::Gate {
                controls, target, ..
            } => (controls, std::slice::from_ref(target)),
            Applied::Phase { controls, .. } => (controls, [].as_slice()),
            Applied::TwoQubit {
                controls,
                qubits: pair,
                ..
            } => (controls, pair.as_slice()),
        };
        for qubit in controls.iter().chain(targets) {
            if !qubits.contains(&qubit) {
                qubits.push(qubit);
            }
        }
    }
    qubits
}

/// The principal power of a unitary: the one with the same eigenvectors and each eigenvalue
/// to the power.
fn get_matrix_power(unitary: &Unitary, exponent: f64) -> Result<Unitary, Refusal> {
    let (values, vectors) = diagonalise(unitary).ok_or(Refusal::NotWorkedOut)?;
    let powers: Vec<Complex64> = values
        .iter()
        .map(|value| get_eigenvalue_power(*value, exponent))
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
    Ok(power)
}

/// An eigenvalue of a unitary to the power, with its phase taken from -pi to pi.
fn get_eigenvalue_power(value: Complex64, exponent: f64) -> Complex64 {
    let mut angle = value.arg();
    // A phase of half a turn is pi, whichever side of it rounding left it on.
    if angle < CLOSE - std::f64::consts::PI {
        angle = -angle;
    }
    Complex64::from_polar(1.0, angle * exponent)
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
                let mask = controls.iter().map(get_bit).sum::<usize>();
                apply_gate(&mut unitary, &basic.get_matrix(), mask, get_bit(target));
            }
            Applied::Phase { angle, controls } => {
                let mask = controls.iter().map(get_bit).sum::<usize>();
                apply_phase(&mut unitary, *angle, mask);
            }
            Applied::TwoQubit {
                matrix,
                controls,
                qubits,
            } => {
                let mask = controls.iter().map(get_bit).sum::<usize>();
                let bits = [get_bit(&qubits[0]), get_bit(&qubits[1])];
                apply_two_qubit_gate(&mut unitary, matrix, mask, bits);
            }
        }
    }
    unitary
}

/// Follows a unitary with a gate on the qubit of `bit` that is done in the states that have
/// all the bits of `mask`.
fn apply_gate(unitary: &mut Unitary, matrix: &Matrix, mask: usize, bit: usize) {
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

/// Follows a unitary with a phase that is given to the states that have all the bits of `mask`.
fn apply_phase(unitary: &mut Unitary, angle: f64, mask: usize) {
    let phase = Complex64::from_polar(1.0, angle);
    for (state, row) in unitary.iter_mut().enumerate() {
        if state & mask == mask {
            row.iter_mut().for_each(|entry| *entry *= phase);
        }
    }
}

/// Follows a unitary with a matrix on the qubits of two bits that is done in the states that
/// have all the bits of `mask`.
fn apply_two_qubit_gate(
    unitary: &mut Unitary,
    matrix: &TwoQubitMatrix,
    mask: usize,
    [first, second]: [usize; 2],
) {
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

/// `lhs · rhs`.
fn get_product(lhs: &Unitary, rhs: &Unitary) -> Unitary {
    let size = lhs.len();
    let mut product = vec![vec![ZERO; size]; size];
    for (row, entries) in product.iter_mut().enumerate() {
        for (column, entry) in entries.iter_mut().enumerate() {
            *entry = (0..size)
                .map(|index| lhs[row][index] * rhs[index][column])
                .sum();
        }
    }
    product
}

/// `lhs† · rhs · lhs`.
fn get_in_basis(basis: &Unitary, matrix: &Unitary) -> Unitary {
    let size = matrix.len();
    let half = get_product(matrix, basis);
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

/// The eigenvalues of a unitary, and a matrix whose columns are its eigenvectors, each of
/// length 1 and at right angles to the others. None if they are not found.
fn diagonalise(unitary: &Unitary) -> Option<(Vec<Complex64>, Unitary)> {
    let size = unitary.len();
    // A unitary is `a + i b` for two matrices that are their own conjugate transposes and
    // that have the same eigenvectors. Those of `a` are found first, and where it has an
    // eigenvalue more than once, those of `b` among them.
    let (mut real, imaginary) = get_hermitian_parts(unitary);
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
    let vectors = get_product(&first, &second);
    let values = get_diagonal(&get_in_basis(&vectors, unitary))?;
    Some((values, vectors))
}

/// The `a` and `b` of a matrix `a + i b`, each its own conjugate transpose.
fn get_hermitian_parts(matrix: &Unitary) -> (Unitary, Unitary) {
    let size = matrix.len();
    let mut real = vec![vec![ZERO; size]; size];
    let mut imaginary = vec![vec![ZERO; size]; size];
    for row in 0..size {
        for column in 0..size {
            let (entry, other) = (matrix[row][column], matrix[column][row].conj());
            real[row][column] = (entry + other) / 2.0;
            imaginary[row][column] = (entry - other) / Complex64::new(0.0, 2.0);
        }
    }
    (real, imaginary)
}

/// The diagonal of a matrix that is a diagonal one with entries of size 1; none for another.
fn get_diagonal(matrix: &Unitary) -> Option<Vec<Complex64>> {
    let mut diagonal = Vec::with_capacity(matrix.len());
    for (row, entries) in matrix.iter().enumerate() {
        for (column, entry) in entries.iter().enumerate() {
            if row != column && entry.norm() > CLOSE {
                return None;
            }
        }
        if (entries[row].norm() - 1.0).abs() > CLOSE {
            return None;
        }
        diagonal.push(entries[row]);
    }
    Some(diagonal)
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
    let mut ordered = reorder_by_state(&matrix);
    let turns = make_diagonal_by_turns(&mut ordered);
    let steps = get_steps(&ordered, turns);

    let mut gates = Vec::new();
    // The qubits that are flipped by now, so that a control that is 0 is one that is 1.
    let mut is_flipped = vec![false; qubits.len()];
    for (position, step) in steps {
        if is_identity(&step) {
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
            if is_flipped[index] != is_zero {
                is_flipped[index] = is_zero;
                gates.push(get_flip(qubit));
            }
            if index != target {
                controls.push((*qubit).clone());
            }
        }
        gates.push(get_gate(Basic::Matrix(step), controls, qubits[target]));
    }
    for (qubit, is_flipped) in qubits.iter().zip(is_flipped) {
        if is_flipped {
            gates.push(get_flip(qubit));
        }
    }
    gates
}

/// A matrix with its rows and columns in the order of [`get_state`].
fn reorder_by_state(matrix: &Unitary) -> Unitary {
    let size = matrix.len();
    let mut ordered = vec![vec![ZERO; size]; size];
    for (row, entries) in ordered.iter_mut().enumerate() {
        for (column, entry) in entries.iter_mut().enumerate() {
            *entry = matrix[get_state(row)][get_state(column)];
        }
    }
    ordered
}

/// Makes a unitary diagonal by turns of two states that follow one another, and gives the
/// turns, each with the position of the first of its two.
fn make_diagonal_by_turns(matrix: &mut Unitary) -> Vec<(usize, Matrix)> {
    let size = matrix.len();
    let mut turns: Vec<(usize, Matrix)> = Vec::new();
    for column in 0..size.saturating_sub(1) {
        for row in (column + 1..size).rev() {
            let (above, below) = (matrix[row - 1][column], matrix[row][column]);
            if below.norm() < NOTHING {
                continue;
            }
            let length = above.norm().hypot(below.norm());
            let turn = [
                [above.conj() / length, below.conj() / length],
                [below / length, -above / length],
            ];
            for index in 0..size {
                let (x, y) = (matrix[row - 1][index], matrix[row][index]);
                matrix[row - 1][index] = turn[0][0] * x + turn[0][1] * y;
                matrix[row][index] = turn[1][0] * x + turn[1][1] * y;
            }
            turns.push((row - 1, turn));
        }
    }
    turns
}

/// What the gates do in turn: the diagonal that is left, two states at a time, and then each
/// turn undone, last first.
fn get_steps(diagonal: &Unitary, turns: Vec<(usize, Matrix)>) -> Vec<(usize, Matrix)> {
    let mut steps: Vec<(usize, Matrix)> = Vec::new();
    for position in (0..diagonal.len()).step_by(2) {
        let phases = [
            [diagonal[position][position], ZERO],
            [ZERO, diagonal[position + 1][position + 1]],
        ];
        steps.push((position, phases));
    }
    for (position, turn) in turns.into_iter().rev() {
        let inverse = [
            [turn[0][0].conj(), turn[1][0].conj()],
            [turn[0][1].conj(), turn[1][1].conj()],
        ];
        steps.push((position, inverse));
    }
    steps
}

/// Whether a matrix does nothing.
fn is_identity(matrix: &Matrix) -> bool {
    for (row, entries) in matrix.iter().enumerate() {
        for (column, entry) in entries.iter().enumerate() {
            let expected = if row == column { ONE } else { ZERO };
            // Asked this way round, a NaN is not the identity.
            let is_close = (entry - expected).norm() < NOTHING;
            if !is_close {
                return false;
            }
        }
    }
    true
}

/// An `x` on a qubit.
fn get_flip(qubit: &str) -> Applied {
    get_gate(Basic::new("x", &[]), Vec::new(), qubit)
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
