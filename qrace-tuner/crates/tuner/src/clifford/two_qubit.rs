// This code is part of rfqontrol-tuner.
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

//! The Clifford group on two qubits, as tergite-tuner's after PycQED: 11,520 elements, each single-qubit
//! Cliffords on both qubits and up to three CZs between them, and random sequences of them that end in the
//! element that inverts the rest.

use std::collections::HashMap;
use std::sync::LazyLock;

use num_complex::Complex64;

use crate::clifford::{self, Random};

/// The number of elements.
pub const COUNT: usize = 11_520;

/// One step of an element, as it is played.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// A single-qubit Clifford on each qubit, played together: an element of [`clifford`] on the first and
    /// one on the second.
    Local(usize, usize),
    /// A CZ between the two.
    Cz,
}

/// A two-qubit unitary, the first qubit's state the more significant: `|q0 q1>`.
type Unitary = [[Complex64; 4]; 4];

/// The group's elements.
struct Group {
    /// Each element's steps.
    steps: Vec<Vec<Step>>,
    /// Each element's unitary.
    unitaries: Vec<Unitary>,
    /// The element of each unitary, up to its global phase.
    indices: HashMap<Key, usize>,
}

// `LazyLock`: the group is worked out once, when first used, and then shared by every thread.
static GROUP: LazyLock<Group> = LazyLock::new(get_group);

fn get_group() -> Group {
    let steps: Vec<Vec<Step>> = (0..COUNT).map(get_decomposition).collect();
    let unitaries: Vec<Unitary> = steps.iter().map(|steps| get_unitary(steps)).collect();
    let indices = (unitaries.iter().enumerate())
        .map(|(index, unitary)| (get_key(unitary), index))
        .collect();
    Group {
        steps,
        unitaries,
        indices,
    }
}

/// A unitary up to its global phase, rounded: its entries over the phase of its first entry that is not
/// zero, to a millionth.
type Key = [i64; 32];

/// A gate of the single-qubit group by its name in [`clifford::GATES`].
fn get_gate(name: &str) -> usize {
    (clifford::GATES.iter())
        .find(|(gate, _)| *gate == name)
        .map(|(_, element)| *element)
        .expect("the gate is one of the group's")
}

/// The element of index `index`, as PycQED's `TwoQubitClifford`: the single-qubit-like first, then the
/// CNOT-like, the iSWAP-like and the SWAP-like.
fn get_decomposition(index: usize) -> Vec<Step> {
    let (x90, y90) = (get_gate("X90"), get_gate("Y90"));
    let minus_y90 = clifford::get_inverse(y90);
    // The subgroup of three that turns x to y to z, PycQED's S1: the group's first three elements.
    let s1 = [0, 1, 2];
    // PycQED's `C1[i] Y90` of transfer matrices: the gate, then the element.
    let after = |gate: usize, element: usize| clifford::get_product(element, gate);
    let local = Step::Local(index % 24, (index / 24) % 24);
    match index {
        0..576 => vec![local],
        576..5760 => {
            let index = index - 576;
            let (first, second) = ((index / 576) % 3, index / 1728);
            vec![
                Step::Local(index % 24, (index / 24) % 24),
                Step::Cz,
                Step::Local(s1[first], after(y90, s1[second])),
            ]
        }
        5760..10944 => {
            let index = index - 5760;
            let (first, second) = ((index / 576) % 3, index / 1728);
            vec![
                Step::Local(index % 24, (index / 24) % 24),
                Step::Cz,
                Step::Local(y90, minus_y90),
                Step::Cz,
                Step::Local(after(y90, s1[first]), after(x90, s1[second])),
            ]
        }
        _ => {
            let index = index - 10944;
            vec![
                Step::Local(index % 24, (index / 24) % 24),
                Step::Cz,
                Step::Local(minus_y90, y90),
                Step::Cz,
                Step::Local(y90, minus_y90),
                Step::Cz,
                Step::Local(0, y90),
            ]
        }
    }
}

/// The unitary of a single-qubit element.
fn get_single(element: usize) -> [[Complex64; 2]; 2] {
    let identity = [
        [Complex64::ONE, Complex64::ZERO],
        [Complex64::ZERO, Complex64::ONE],
    ];
    let mut net = identity;
    for (theta, phi) in clifford::get_turns(element) {
        let (cos, sin) = ((theta / 2.0).cos(), (theta / 2.0).sin());
        let turn = [
            [
                Complex64::new(cos, 0.0),
                Complex64::new(0.0, -sin) * Complex64::from_polar(1.0, -phi),
            ],
            [
                Complex64::new(0.0, -sin) * Complex64::from_polar(1.0, phi),
                Complex64::new(cos, 0.0),
            ],
        ];
        let mut product = [[Complex64::ZERO; 2]; 2];
        for row in 0..2 {
            for column in 0..2 {
                product[row][column] = (0..2).map(|k| turn[row][k] * net[k][column]).sum();
            }
        }
        net = product;
    }
    net
}

fn multiply(left: &Unitary, right: &Unitary) -> Unitary {
    let mut product = [[Complex64::ZERO; 4]; 4];
    for row in 0..4 {
        for column in 0..4 {
            product[row][column] = (0..4).map(|k| left[row][k] * right[k][column]).sum();
        }
    }
    product
}

/// The unitary of steps played in order.
fn get_unitary(steps: &[Step]) -> Unitary {
    let mut identity = [[Complex64::ZERO; 4]; 4];
    for (index, row) in identity.iter_mut().enumerate() {
        row[index] = Complex64::ONE;
    }
    let mut net = identity;
    for step in steps {
        let gate = match step {
            Step::Cz => {
                let mut cz = identity;
                cz[3][3] = -Complex64::ONE;
                cz
            }
            Step::Local(first, second) => get_local(*first, *second),
        };
        net = multiply(&gate, &net);
    }
    net
}

/// The unitary of a single-qubit element on each qubit, played together.
fn get_local(first: usize, second: usize) -> Unitary {
    let (first, second) = (get_single(first), get_single(second));
    let mut gate = [[Complex64::ZERO; 4]; 4];
    for row in 0..4 {
        for column in 0..4 {
            gate[row][column] = first[row / 2][column / 2] * second[row % 2][column % 2];
        }
    }
    gate
}

fn get_key(unitary: &Unitary) -> Key {
    let entries = unitary.iter().flatten();
    let first = (entries.clone())
        .find(|entry| entry.norm() > 0.1)
        .copied()
        .unwrap_or(Complex64::ONE);
    let phase = first.conj() / first.norm();
    let mut key = [0; 32];
    for (index, entry) in entries.enumerate() {
        let entry = entry * phase;
        key[2 * index] = (entry.re * 1e6).round() as i64;
        key[2 * index + 1] = (entry.im * 1e6).round() as i64;
    }
    key
}

/// The element's steps, in the order they are played.
///
/// # Panics
///
/// If `element` is not an element, 0 to 11,519; as each function of an element here.
pub fn get_steps(element: usize) -> &'static [Step] {
    &GROUP.steps[element]
}

/// The element whose unitary this is, up to its global phase, if any is.
fn get_index(unitary: &Unitary) -> Option<usize> {
    GROUP.indices.get(&get_key(unitary)).copied()
}

/// The element that is `first` followed by `then`.
pub fn get_product(then: usize, first: usize) -> usize {
    let product = multiply(&GROUP.unitaries[then], &GROUP.unitaries[first]);
    get_index(&product).expect("the group is closed")
}

/// The element that undoes `element`.
pub fn get_inverse(element: usize) -> usize {
    let inverse = get_adjoint(&GROUP.unitaries[element]);
    get_index(&inverse).expect("every element has an inverse")
}

/// The element that is one CZ.
pub fn get_cz() -> usize {
    get_index(&get_unitary(&[Step::Cz])).expect("a CZ is an element")
}

/// A sequence of `length` random elements, each followed by `interleaved` if there is one, and with
/// `inverted` the element that inverts the rest after them, as tergite-tuner's two-qubit
/// `randomized_benchmarking_sequence`. The elements are drawn from `random`.
///
/// # Panics
///
/// If `interleaved` is not an element, or the sequence would not fit in memory.
pub fn get_sequence(
    length: usize,
    interleaved: Option<usize>,
    inverted: bool,
    random: &mut Random,
) -> Vec<usize> {
    let mut sequence = Vec::with_capacity(2 * length + 1);
    for _ in 0..length {
        sequence.push(random.get_below(COUNT as u64) as usize);
        sequence.extend(interleaved);
    }
    if inverted {
        let mut net = get_unitary(&[]);
        for element in &sequence {
            net = multiply(&GROUP.unitaries[*element], &net);
        }
        sequence.push(get_index(&get_adjoint(&net)).expect("every element has an inverse"));
    }
    sequence
}

/// The conjugate transpose, a unitary's inverse.
fn get_adjoint(unitary: &Unitary) -> Unitary {
    let mut adjoint = [[Complex64::ZERO; 4]; 4];
    for row in 0..4 {
        for column in 0..4 {
            adjoint[row][column] = unitary[column][row].conj();
        }
    }
    adjoint
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every 97th element and those that start each class, as tergite-tuner's `TwoQubitClifford`'s
    /// `gate_decomposition` gives them, each unitary's entries as real and imaginary parts, with `|q0 q1>`.
    const REFERENCE: &str = include_str!("../../tests/data/two_qubit_cliffords.json");

    #[test]
    fn each_element_is_tergite_tuner_s_of_its_index() {
        let reference: HashMap<String, Vec<Vec<[f64; 2]>>> =
            serde_json::from_str(REFERENCE).unwrap();
        assert!(reference.len() > 100);
        for (index, rows) in reference {
            let index: usize = index.parse().unwrap();
            let mut unitary = [[Complex64::ZERO; 4]; 4];
            for (row, entries) in rows.iter().enumerate() {
                for (column, [re, im]) in entries.iter().enumerate() {
                    unitary[row][column] = Complex64::new(*re, *im);
                }
            }
            // The same up to a global phase: the overlap of the two, a 4 at most, is 4.
            let mine = &GROUP.unitaries[index];
            let overlap: Complex64 = (0..4)
                .flat_map(|row| (0..4).map(move |column| (row, column)))
                .map(|(row, column)| mine[row][column].conj() * unitary[row][column])
                .sum();
            assert!((overlap.norm() - 4.0).abs() < 1e-4, "element {index}");
        }
        // tergite-tuner's CZ_CLIFFORD_INDEX.
        assert_eq!(get_cz(), 4368);
    }

    #[test]
    fn the_elements_are_11520_cliffords_each_once() {
        assert_eq!(
            GROUP.indices.len(),
            COUNT,
            "elements whose unitaries are equal"
        );
        // Each maps the Paulis to Paulis: X and Z of each qubit to a product of Paulis, up to a phase.
        let paulis: [[[Complex64; 2]; 2]; 4] = {
            let (zero, one, i) = (Complex64::ZERO, Complex64::ONE, Complex64::I);
            [
                [[one, zero], [zero, one]],
                [[zero, one], [one, zero]],
                [[zero, -i], [i, zero]],
                [[one, zero], [zero, -one]],
            ]
        };
        let get_pauli = |first: usize, second: usize| {
            let mut pauli = [[Complex64::ZERO; 4]; 4];
            for row in 0..4 {
                for column in 0..4 {
                    pauli[row][column] =
                        paulis[first][row / 2][column / 2] * paulis[second][row % 2][column % 2];
                }
            }
            pauli
        };
        let keys: HashMap<Key, ()> = (0..16)
            .map(|index| (get_key(&get_pauli(index / 4, index % 4)), ()))
            .collect();
        for element in (0..COUNT).step_by(7) {
            let unitary = GROUP.unitaries[element];
            let mut adjoint = [[Complex64::ZERO; 4]; 4];
            for row in 0..4 {
                for column in 0..4 {
                    adjoint[row][column] = unitary[column][row].conj();
                }
            }
            for generator in [(1, 0), (3, 0), (0, 1), (0, 3)] {
                let image = multiply(
                    &multiply(&unitary, &get_pauli(generator.0, generator.1)),
                    &adjoint,
                );
                assert!(
                    keys.contains_key(&get_key(&image)),
                    "{element} maps {generator:?} to no Pauli"
                );
            }
        }
    }

    #[test]
    fn a_cz_and_the_classes_have_their_cz_counts() {
        let count = |element: usize| {
            get_steps(element)
                .iter()
                .filter(|step| **step == Step::Cz)
                .count()
        };
        assert_eq!(count(0), 0);
        assert_eq!(count(576), 1);
        assert_eq!(count(5760), 2);
        assert_eq!(count(10944), 3);
        let cz = get_cz();
        assert_eq!(get_product(cz, cz), 0);
        let mean = (0..COUNT).map(count).sum::<usize>() as f64 / COUNT as f64;
        assert!((mean - 1.5).abs() < 1e-9, "{mean}");
    }

    #[test]
    fn a_sequence_with_its_inverse_is_the_identity() {
        let mut random = Random::new(4);
        for (length, interleaved) in [(0, None), (1, None), (20, None), (20, Some(get_cz()))] {
            let sequence = get_sequence(length, interleaved, true, &mut random);
            let net = sequence
                .iter()
                .fold(0, |net, element| get_product(*element, net));
            assert_eq!(net, 0, "{length} {interleaved:?}");
        }
    }
}
