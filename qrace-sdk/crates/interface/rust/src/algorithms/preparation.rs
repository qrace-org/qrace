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

//! A circuit that makes a given state of qubits at 0.

use num_complex::Complex64;
use qrace_control::{Error, ErrorKind, Result};

use crate::algorithms::program::get_circuit;
use crate::circuit::QuantumCircuit;

/// The most qubits of a state: each qubit more doubles the gates, and these have about 400,000.
const MAX_QUBITS: usize = 16;
/// How far from 1 the chances of all values may add up to.
const NORM_TOLERANCE: f64 = 1e-9;

/// The turns that make two amplitudes of one, for each value of the qubits above: `ry` shares
/// its size out between them, and `rz` sets their phases apart.
struct Split {
    ry_angles: Vec<f64>,
    rz_angles: Vec<f64>,
}

/// The circuit that makes a state of qubits that are at 0. `amplitudes` has an amplitude for
/// each value of the qubits, by the number it is with qubit 0 the lowest bit, as
/// `Statevector::amplitudes` gives them.
///
/// The state is made in all exactness, the phase of the whole included, with about `6 * 2^n`
/// gates for `n` qubits, and 16 qubits at most.
pub fn prepare_state(amplitudes: &[Complex64]) -> Result<QuantumCircuit> {
    let num_qubits = get_qubit_count(amplitudes)?;
    let (splits, phase) = take_apart(amplitudes);
    let mut circuit = get_circuit(&format!("qubit[{num_qubits}] q;\ngphase({phase:?});\n"))?;
    for (target, split) in splits.iter().enumerate().rev() {
        turn_by_upper_qubits(&mut circuit, "ry", &split.ry_angles, target)?;
        turn_by_upper_qubits(&mut circuit, "rz", &split.rz_angles, target)?;
    }
    Ok(circuit)
}

fn get_qubit_count(amplitudes: &[Complex64]) -> Result<usize> {
    let count = amplitudes.len();
    if count < 2 || !count.is_power_of_two() {
        let message = format!("a state has 2, 4, 8 or so on amplitudes, and not {count}");
        return Err(Error::new(ErrorKind::InvalidInput, message));
    }
    let num_qubits = count.trailing_zeros() as usize;
    if num_qubits > MAX_QUBITS {
        let message =
            format!("a state of at most {MAX_QUBITS} qubits is prepared, not of {num_qubits}");
        return Err(Error::new(ErrorKind::Unsupported, message));
    }
    let total: f64 = amplitudes.iter().map(Complex64::norm_sqr).sum();
    // Asked this way round, a total that is NaN is refused too.
    let is_normalized = (total - 1.0).abs() <= NORM_TOLERANCE;
    if !is_normalized {
        let message = format!("the chances of the values of a state add up to 1, not to {total}");
        return Err(Error::new(ErrorKind::InvalidInput, message));
    }
    Ok(num_qubits)
}

/// How each qubit splits the amplitudes, qubit 0 first, and the phase of the one amplitude that
/// is left in the end.
fn take_apart(amplitudes: &[Complex64]) -> (Vec<Split>, f64) {
    let mut splits = Vec::new();
    let mut joined = amplitudes.to_vec();
    while joined.len() > 1 {
        splits.push(get_split(&joined));
        joined = join_pairs(&joined);
    }
    (splits, get_phase(joined[0]))
}

fn get_split(amplitudes: &[Complex64]) -> Split {
    let mut split = Split {
        ry_angles: Vec::new(),
        rz_angles: Vec::new(),
    };
    for pair in amplitudes.chunks(2) {
        split
            .ry_angles
            .push(2.0 * pair[1].norm().atan2(pair[0].norm()));
        split
            .rz_angles
            .push(get_phase(pair[1]) - get_phase(pair[0]));
    }
    split
}

/// One amplitude for each pair: as large as the two together, with a phase halfway between
/// theirs.
fn join_pairs(amplitudes: &[Complex64]) -> Vec<Complex64> {
    let mut joined = Vec::with_capacity(amplitudes.len() / 2);
    for pair in amplitudes.chunks(2) {
        let size = pair[0].norm().hypot(pair[1].norm());
        let phase = f64::midpoint(get_phase(pair[0]), get_phase(pair[1]));
        joined.push(Complex64::from_polar(size, phase));
    }
    joined
}

/// The phase of an amplitude, and none for 0, which has the phase of its sign if that is minus.
fn get_phase(amplitude: Complex64) -> f64 {
    if amplitude == Complex64::ZERO {
        return 0.0;
    }
    amplitude.arg()
}

/// Turns the qubit `target` by the angle that the number in the qubits above it picks.
///
/// Half the angles are done with the highest qubit, and the function calls itself for the rest:
/// a `cx` before and after a turn turns it the other way, so what is done between two `cx` is
/// added where that qubit is 0 and taken off where it is 1.
fn turn_by_upper_qubits(
    circuit: &mut QuantumCircuit,
    gate: &str,
    angles: &[f64],
    target: usize,
) -> Result<()> {
    if angles.iter().all(|angle| *angle == 0.0) {
        return Ok(());
    }
    if let [angle] = angles {
        return circuit.append(gate, &[*angle], &[target]);
    }
    let (where_zero, where_one) = angles.split_at(angles.len() / 2);
    let mut shared = Vec::with_capacity(where_zero.len());
    let mut added = Vec::with_capacity(where_zero.len());
    for (zero, one) in where_zero.iter().zip(where_one) {
        shared.push(f64::midpoint(*zero, *one));
        added.push((zero - one) / 2.0);
    }
    let highest = target + angles.len().trailing_zeros() as usize;
    turn_by_upper_qubits(circuit, gate, &shared, target)?;
    circuit.cx(highest, target)?;
    turn_by_upper_qubits(circuit, gate, &added, target)?;
    circuit.cx(highest, target)
}
