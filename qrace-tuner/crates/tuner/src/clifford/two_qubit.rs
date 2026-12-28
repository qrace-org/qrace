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

/// The number of two-qubit Cliffords.
pub const COUNT: usize = SWAP_START + PAIRS;

/// The elements of one single-qubit Clifford on each qubit.
const PAIRS: usize = clifford::COUNT * clifford::COUNT;
/// The subgroup of three single-qubit Cliffords that turns x to y to z, PycQED's S1.
const S1: [usize; 3] = [0, 1, 2];
/// The elements of each class with an S1 Clifford on each qubit: the CNOT-like and the iSWAP-like.
const S1_CLASS: usize = S1.len() * S1.len() * PAIRS;
/// Where each class of elements starts, after the single-qubit-like.
const CNOT_START: usize = PAIRS;
const ISWAP_START: usize = CNOT_START + S1_CLASS;
const SWAP_START: usize = ISWAP_START + S1_CLASS;
/// How far from 0 an entry of a unitary must be for its phase to be taken.
const NOT_ZERO: f64 = 0.1;
/// What an entry is multiplied by before it is rounded: entries are compared to a millionth.
const KEY_SCALE: f64 = 1e6;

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

/// A unitary up to its global phase, rounded: its entries over the phase of its first entry that is not
/// zero.
type Key = [i64; 32];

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

/// The element's steps, in the order they are played.
///
/// # Panics
///
/// If `element` is not an element, 0 to 11,519; as each function of an element here.
pub fn get_steps(element: usize) -> &'static [Step] {
    // `'static`: the steps are the group's own, which lasts as long as the program.
    &GROUP.steps[element]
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
        // An `Option` extends by its value, if it has one.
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

/// Every element's steps and unitary, and the element of each unitary.
fn get_group() -> Group {
    let steps: Vec<Vec<Step>> = (0..COUNT).map(get_decomposition).collect();
    let unitaries: Vec<Unitary> = steps.iter().map(|steps| get_unitary(steps)).collect();
    let mut indices = HashMap::with_capacity(COUNT);
    for (index, unitary) in unitaries.iter().enumerate() {
        indices.insert(get_key(unitary), index);
    }
    Group {
        steps,
        unitaries,
        indices,
    }
}

/// The element of index `index`, as PycQED's `TwoQubitClifford`: the single-qubit-like first, then the
/// CNOT-like, the iSWAP-like and the SWAP-like.
fn get_decomposition(index: usize) -> Vec<Step> {
    // Every class starts with the same pair: each class starts at a multiple of `PAIRS`.
    let local = Step::Local(
        index % clifford::COUNT,
        (index / clifford::COUNT) % clifford::COUNT,
    );
    match index {
        0..CNOT_START => vec![local],
        CNOT_START..ISWAP_START => get_cnot_like(local, index - CNOT_START),
        ISWAP_START..SWAP_START => get_iswap_like(local, index - ISWAP_START),
        _ => get_swap_like(local),
    }
}

/// The steps of the CNOT-like element at `index` of its class, after its `local` pair.
fn get_cnot_like(local: Step, index: usize) -> Vec<Step> {
    let y90 = get_gate("Y90");
    let (first, second) = get_s1_pair(index);
    // PycQED's `C1[i] Y90` of transfer matrices: the gate, then the element.
    let last = Step::Local(first, clifford::get_product(second, y90));
    vec![local, Step::Cz, last]
}

/// The steps of the iSWAP-like element at `index` of its class, after its `local` pair.
fn get_iswap_like(local: Step, index: usize) -> Vec<Step> {
    let (x90, y90) = (get_gate("X90"), get_gate("Y90"));
    let minus_y90 = clifford::get_inverse(y90);
    let (first, second) = get_s1_pair(index);
    let last = Step::Local(
        clifford::get_product(first, y90),
        clifford::get_product(second, x90),
    );
    vec![local, Step::Cz, Step::Local(y90, minus_y90), Step::Cz, last]
}

/// The steps of the SWAP-like element with the `local` pair.
fn get_swap_like(local: Step) -> Vec<Step> {
    let y90 = get_gate("Y90");
    let minus_y90 = clifford::get_inverse(y90);
    vec![
        local,
        Step::Cz,
        Step::Local(minus_y90, y90),
        Step::Cz,
        Step::Local(y90, minus_y90),
        Step::Cz,
        Step::Local(0, y90),
    ]
}

/// A gate of the single-qubit group by its name in [`clifford::GATES`].
fn get_gate(name: &str) -> usize {
    for (gate, element) in clifford::GATES {
        if gate == name {
            return element;
        }
    }
    unreachable!("the gate is one of the group's")
}

/// The S1 Clifford of each qubit for the element at `index` of its class.
fn get_s1_pair(index: usize) -> (usize, usize) {
    (
        S1[(index / PAIRS) % S1.len()],
        S1[index / (S1.len() * PAIRS)],
    )
}

/// The unitary of steps played in order.
fn get_unitary(steps: &[Step]) -> Unitary {
    let mut net = get_identity();
    for step in steps {
        let gate = match step {
            Step::Cz => get_cz_unitary(),
            Step::Local(first, second) => get_local(*first, *second),
        };
        net = multiply(&gate, &net);
    }
    net
}

/// A unitary up to its global phase, to look its element up by.
fn get_key(unitary: &Unitary) -> Key {
    let entries = unitary.as_flattened();
    let first = (entries.iter())
        .find(|entry| entry.norm() > NOT_ZERO)
        .copied()
        .unwrap_or(Complex64::ONE);
    let phase = first.conj() / first.norm();
    let mut key = [0; 32];
    for (index, entry) in entries.iter().enumerate() {
        let entry = entry * phase;
        key[2 * index] = (entry.re * KEY_SCALE).round() as i64;
        key[2 * index + 1] = (entry.im * KEY_SCALE).round() as i64;
    }
    key
}

/// The element whose unitary this is, up to its global phase, if any is.
fn get_index(unitary: &Unitary) -> Option<usize> {
    GROUP.indices.get(&get_key(unitary)).copied()
}

/// The unitary that changes nothing.
fn get_identity() -> Unitary {
    let mut identity = [[Complex64::ZERO; 4]; 4];
    for (index, row) in identity.iter_mut().enumerate() {
        row[index] = Complex64::ONE;
    }
    identity
}

/// A CZ's unitary: the sign of `|11>` turned.
fn get_cz_unitary() -> Unitary {
    let mut cz = get_identity();
    cz[3][3] = -Complex64::ONE;
    cz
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

/// The unitary that is `right` followed by `left`.
fn multiply(left: &Unitary, right: &Unitary) -> Unitary {
    let mut product = [[Complex64::ZERO; 4]; 4];
    for row in 0..4 {
        for column in 0..4 {
            product[row][column] = (0..4).map(|k| left[row][k] * right[k][column]).sum();
        }
    }
    product
}

/// The unitary of a single-qubit element.
fn get_single(element: usize) -> [[Complex64; 2]; 2] {
    let mut net = [
        [Complex64::ONE, Complex64::ZERO],
        [Complex64::ZERO, Complex64::ONE],
    ];
    for (theta, phi) in clifford::get_turns(element) {
        let turn = get_single_turn(theta, phi);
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

/// The unitary of a turn by `theta` about the axis at `phi` from x.
fn get_single_turn(theta: f64, phi: f64) -> [[Complex64; 2]; 2] {
    let (cos, sin) = ((theta / 2.0).cos(), (theta / 2.0).sin());
    [
        [
            Complex64::new(cos, 0.0),
            Complex64::new(0.0, -sin) * Complex64::from_polar(1.0, -phi),
        ],
        [
            Complex64::new(0.0, -sin) * Complex64::from_polar(1.0, phi),
            Complex64::new(cos, 0.0),
        ],
    ]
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
