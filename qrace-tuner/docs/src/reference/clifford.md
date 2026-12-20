# Cliffords

`rfqontrol_tuner::clifford` is the Clifford group on one qubit as tergite-tuner's: 24 elements, element 0
the identity, each played as one to three turns about an axis in the xy plane, by 90° or 180°, 1.875 turns
on average. Its products and inverses are tergite-tuner's, element for element.

```rust
use rfqontrol_tuner::clifford::{self, Random};

let element = clifford::get_product(16, 21); // y90, then x90
let inverse = clifford::get_inverse(element);
let turns: Vec<(f64, f64)> = clifford::get_turns(element).collect(); // (theta, phi) in radians

let mut random = Random::new(0);
// 8 random elements, each followed by y90 (21), then the element that undoes them all.
let sequence = clifford::get_sequence(8, Some(21), true, &mut random);
```

`GATES` names the elements that are one gate of the device file, by tergite-tuner's names: `X`, `Y`, `X90`
and `Y90`, the gates `x`, `y`, `x90` and `y90`.

An element is a number from 0 to 23; the functions of one panic on another, as an index out of range does.
The nodes give them only elements.

A sequence draws its elements from `Random`, SplitMix64, which gives the same numbers from a seed on every
machine. It is not numpy's generator, so a seed gives other sequences than tergite-tuner's. As there,
sequences of several lengths are drawn one after another from one generator, so that none is the start of
another.

## Two qubits

`rfqontrol_tuner::two_qubit_clifford` is the Clifford group on two qubits as tergite-tuner's, after PycQED:
11,520 elements, element for element, in four classes: single-qubit Cliffords on each qubit (576), then
those with one CZ (5,184), two (5,184) and three (576). Each element is its `Step`s: single-qubit elements on
both qubits together, and CZs. `get_cz()` is the bare CZ, element 4368, tergite-tuner's `CZ_CLIFFORD_INDEX`.

```rust
use rfqontrol_tuner::{clifford::Random, two_qubit_clifford as cliffords};

let cz = cliffords::get_cz();
let mut random = Random::new(0);
// 4 random elements, each followed by the CZ, then the element that undoes them all.
let sequence = cliffords::get_sequence(4, Some(cz), true, &mut random);
let steps = cliffords::get_steps(sequence[0]);
```
