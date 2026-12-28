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

use super::hamiltonian::get_assignment;
use super::*;

#[test]
fn samples_with_a_digest_of_their_own_are_told_apart() {
    let constant = vec![Complex64::new(0.5, 0.0); 40];
    let mut other = constant.clone();
    other[39] = Complex64::new(0.5, 1e-12);
    let mut shifted = constant.clone();
    shifted.push(Complex64::new(0.5, 0.0));
    let swapped: Vec<Complex64> = constant.iter().map(|sample| sample.conj() * -1.0).collect();
    let all = [constant, other, shifted, swapped];
    let digests = all.clone().map(|samples| get_digest(&samples));
    for (index, samples) in all.iter().enumerate() {
        assert_eq!(digests[index], get_digest(samples));
        assert!(
            digests[index + 1..]
                .iter()
                .all(|other| *other != digests[index])
        );
    }
}

const RABI_FREQUENCY: f64 = 25e6;

fn get_transmon(frequency: f64, t1: f64, t2: f64) -> Transmon {
    Transmon {
        frequency,
        anharmonicity: -230e6,
        rabi_frequency: RABI_FREQUENCY,
        t1,
        t2,
        phase_direction: Default::default(),
        residual_population: 0.0,
        frequency_drift: 0.0,
    }
}

fn get_cell(t1: f64, t2: f64) -> Cell {
    Cell::new(&[("q0".into(), get_transmon(4.8e9, t1, t2))], &[], &[]).unwrap()
}

#[test]
fn a_transmon_relaxes_to_its_residual_population_in_its_t1() {
    let transmon = Transmon {
        residual_population: 0.05,
        ..get_transmon(4.8e9, 20e-6, 30e-6)
    };
    let mut cell = Cell::new(&[("q0".into(), transmon)], &[], &[]).unwrap();
    let size = cell.get_size();
    let resting = cell.get_resting_populations();
    let excited = |states: &States| states[(size + 1, 0)].re;
    assert!(
        (resting[1] - 0.05 / 0.95 / (1.0 + 0.05 / 0.95 + (0.05f64 / 0.95).powi(2))).abs() < 1e-12
    );

    let ground = cell.get_ground_state();
    // After t1, |1> has come 1 - 1/e of the way to where it rests.
    let once = cell.idle(&ground, 20_000);
    let expected = resting[1] * (1.0 - (-1.0f64).exp());
    assert!(
        (excited(&once) - expected).abs() < 2e-3,
        "{}",
        excited(&once)
    );
    let rested = cell.idle(&ground, 400_000);
    for (level, population) in resting.iter().enumerate() {
        let element = level * size + level;
        assert!((rested[(element, 0)].re - population).abs() < 1e-9);
    }
    let trace: f64 = (0..size)
        .map(|level| rested[(level * size + level, 0)].re)
        .sum();
    assert!((trace - 1.0).abs() < 1e-12);
}

/// A square pulse that turns the transmon by half a turn: 20 ns at 1/(2 x 25 MHz x 20 ns).
fn get_pi_pulse() -> Vec<Complex64> {
    let amplitude = 1.0 / (2.0 * RABI_FREQUENCY * 20e-9);
    vec![Complex64::new(amplitude, 0.0); 20]
}

fn get_pulse(envelope: &[Complex64], frequency: f64, phase: f64) -> Pulse<'_> {
    Pulse {
        mode: 0,
        start: 0,
        envelope,
        frequency,
        phase,
    }
}

fn get_excited(cell: &mut Cell, states: &States, pulse: &Pulse) -> Vec<f64> {
    let played = cell.play_tone(states, pulse);
    get_column(&cell.get_populations(&played))
}

#[test]
fn a_resonant_pi_pulse_excites_the_transmon() {
    let mut cell = get_cell(1.0, 2.0);
    let ground = cell.get_ground_state();
    let populations = get_excited(&mut cell, &ground, &get_pulse(&get_pi_pulse(), 4.8e9, 0.0));
    // The third level takes a little, as the pulse is short against the anharmonicity.
    assert!(populations[1] > 0.95, "{populations:?}");
}

#[test]
fn an_excited_transmon_relaxes_at_its_t1() {
    let mut cell = get_cell(10e-6, 20e-6);
    let excited = cell.get_mixture(&Populations::from_column_slice(3, 1, &[0.0, 1.0, 0.0]));
    let idled = cell.idle(&excited, 10_000);
    let relaxed = get_column(&cell.get_populations(&idled));
    assert!((relaxed[1] - (-1.0_f64).exp()).abs() < 1e-9, "{relaxed:?}");
}

#[test]
fn a_superposition_loses_its_coherence_at_its_t2() {
    let mut cell = get_cell(1.0, 10e-6);
    let ground = cell.get_ground_state();
    let half = cell.play_tone(&ground, &get_pulse(&get_pi_pulse()[..10], 4.8e9, 0.0));
    let coherence = |states: &States| states[(1, 0)].norm();
    let before = coherence(&half);
    let after = coherence(&cell.idle(&half, 10_000));
    assert!(
        (after / before - (-1.0_f64).exp()).abs() < 1e-3,
        "{before} {after}"
    );
}

#[test]
fn a_detuned_drive_excites_less() {
    let mut cell = get_cell(1.0, 2.0);
    let ground = cell.get_ground_state();
    let pulse = get_pi_pulse();
    let resonant = get_excited(&mut cell, &ground, &get_pulse(&pulse, 4.8e9, 0.0))[1];
    let detuned = get_excited(&mut cell, &ground, &get_pulse(&pulse, 4.85e9, 0.0))[1];
    assert!(detuned < resonant / 2.0, "{detuned} {resonant}");
}

#[test]
fn the_phase_of_a_second_pulse_turns_its_axis() {
    // Two half pulses along one axis excite; the second a half turn later undoes the first.
    let mut cell = get_cell(1.0, 2.0);
    let pulse = &get_pi_pulse()[..10];
    let ground = cell.get_ground_state();
    let half = cell.play_tone(&ground, &get_pulse(pulse, 4.8e9, 0.0));
    let along = get_excited(&mut cell, &half, &get_pulse(pulse, 4.8e9, 0.0));
    let against = get_excited(&mut cell, &half, &get_pulse(pulse, 4.8e9, 0.5));
    assert!(along[1] > 0.95, "{along:?}");
    assert!(against[0] > 0.98, "{against:?}");
}

#[test]
fn a_stepped_tone_plays_as_the_exact_one() {
    let mut cell = get_cell(10e-6, 15e-6);
    let ground = cell.get_ground_state();
    let envelope = get_pi_pulse();
    let pulse = get_pulse(&envelope, 4.81e9, 0.1);
    let exact = cell.play_tone(&ground, &pulse);
    let stepped = cell.play_stepped(&ground, &[pulse], 0, 20);
    let (exact, stepped) = (cell.get_populations(&exact), cell.get_populations(&stepped));
    assert!((&exact - &stepped).abs().max() < 1e-5, "{exact} {stepped}");
}

fn get_coupler(transmons: [&str; 2]) -> Coupler {
    Coupler {
        transmons: transmons.map(str::to_owned),
        max_frequency: 8e9,
        asymmetry: 0.0,
        anharmonicity: -100e6,
        couplings: [50e6, 50e6],
        direct_coupling: 0.0,
        t1: None,
        t2: None,
        flux_offset: 0.0,
        flux_per_current: 0.0,
        flux_per_amplitude: 1.0,
    }
}

#[test]
fn three_coupled_transmons_are_each_excited_at_once() {
    let frequencies = [4.8e9, 5.0e9, 5.2e9];
    let transmons: Vec<(String, Transmon)> = frequencies
        .iter()
        .enumerate()
        .map(|(index, frequency)| (format!("q{index}"), get_transmon(*frequency, 1.0, 2.0)))
        .collect();
    let couplers = [("c01".to_owned(), get_coupler(["q0", "q1"]), 0.0)];
    let mut cell = Cell::new(&transmons, &couplers, &[]).unwrap();
    let envelope = get_pi_pulse();
    let mut states = cell.get_ground_state();
    for (mode, frequency) in frequencies.into_iter().enumerate() {
        let pulse = Pulse {
            mode,
            ..get_pulse(&envelope, frequency, 0.0)
        };
        states = cell.play_tone(&states, &pulse);
    }

    let populations = get_column(&cell.get_populations(&states));
    let excited = cell
        .get_basis()
        .iter()
        .position(|state| state == &[1, 1, 1, 0]);
    assert!(populations[excited.unwrap()] > 0.9, "{populations:?}");
}

/// The ZZ of two transmons with a parked coupler between them, at each of its fluxes, in Hz.
fn get_zz(coupler: &Coupler, fluxes: &[f64]) -> Vec<f64> {
    let [first, second] = [get_transmon(4.8e9, 1.0, 2.0), get_transmon(5.0e9, 1.0, 2.0)];
    fluxes
        .iter()
        .map(|flux| {
            let energies = get_parked_energies(&first, &second, coupler, *flux).unwrap();
            energies[1][1] - energies[1][0] - energies[0][1]
        })
        .collect()
}

#[test]
fn a_direct_coupling_cancels_the_coupler_s_zz_where_it_idles() {
    // The coupler from 8 GHz down to about 6 GHz, well above the transmons.
    let fluxes: Vec<f64> = (0..34).map(|index| f64::from(index) * 0.01).collect();
    let mut coupler = get_coupler(["q0", "q1"]);
    let alone = get_zz(&coupler, &fluxes);
    coupler.direct_coupling = 1.5e6;
    let cancelled = get_zz(&coupler, &fluxes);

    // Without it, the ZZ falls as the coupler moves away, and never changes sign.
    assert!(
        alone.iter().all(|zz| zz.signum() == alone[0].signum()),
        "{alone:?}"
    );
    assert!(alone[0].abs() < alone[33].abs(), "{alone:?}");
    // With it, the ZZ crosses zero where the coupler is far enough above.
    let crossing = cancelled
        .windows(2)
        .position(|pair| pair[0].signum() != pair[1].signum());
    assert!(crossing.is_some_and(|index| index > 10), "{cancelled:?}");
    // The transmons' frequencies are still as given where the coupler is offset.
    let [first, second] = [get_transmon(4.8e9, 1.0, 2.0), get_transmon(5.0e9, 1.0, 2.0)];
    let energies = get_parked_energies(&first, &second, &coupler, 0.0).unwrap();
    assert!((energies[1][0] - 4.8e9).abs() < 1.0 && (energies[0][1] - 5.0e9).abs() < 1.0);
}

#[test]
fn a_cell_of_four_transmons_is_refused() {
    let transmons: Vec<(String, Transmon)> = (0..4)
        .map(|index| {
            (
                format!("q{index}"),
                get_transmon(4.8e9 + f64::from(index) * 1e8, 1.0, 2.0),
            )
        })
        .collect();
    let error = Cell::new(&transmons, &[], &[]).err().unwrap();
    assert!(error.to_string().contains("static_zz = false"), "{error}");
}

#[test]
fn the_hungarian_method_gives_each_row_its_largest_column() {
    let vectors = DMatrix::from_row_slice(3, 3, &[0.1, 0.9, 0.0, 0.8, 0.3, 0.1, 0.0, 0.1, 0.9]);
    assert_eq!(get_assignment(&vectors), [1, 0, 2]);
}

#[test]
fn a_flux_pulse_plays_as_stepping_through_it_at_any_phase_of_its_carrier() {
    // Two transmons and a coupler above them, driven at |11>-|20> as for a CZ, its envelope
    // ramped at its ends.
    let transmons = [
        ("q0".to_owned(), get_transmon(4.8e9, 50e-6, 60e-6)),
        ("q1".to_owned(), get_transmon(5.1e9, 50e-6, 60e-6)),
    ];
    let coupler = Coupler {
        max_frequency: 7.3e9,
        anharmonicity: -75e6,
        couplings: [77e6, 80e6],
        flux_offset: 0.25,
        flux_per_amplitude: 0.25,
        ..get_coupler(["q0", "q1"])
    };
    let mut cell = Cell::new(&transmons, &[("c".to_owned(), coupler, 0.25)], &[]).unwrap();
    let envelope: Vec<Complex64> = (0..200)
        .map(|index: i32| {
            let ramp = f64::from(index.min(199 - index).min(4) + 1) / 5.0;
            Complex64::new(0.2 * ramp, 0.0)
        })
        .collect();
    let size = cell.get_size();
    let dressed = cell.get_mixture(&DMatrix::identity(size, size));
    for phase in [0.0, 0.123_456_789, 0.5, 0.987_654_321] {
        let pulse = Pulse {
            mode: 2,
            start: 0,
            envelope: &envelope,
            frequency: 182e6,
            phase,
        };
        let stepped = cell.get_stepped_unitaries(&[pulse], 0, 200);
        let stepped: Vec<(f64, &Matrix)> = stepped.iter().map(|(l, u)| (*l, u)).collect();
        let stepped = cell.play_damped(&dressed, &stepped);
        let played = cell.play_stepped(&dressed, &[pulse], 0, 200);
        let (stepped, played) = (
            cell.get_populations(&stepped),
            cell.get_populations(&played),
        );
        assert!(
            (&stepped - &played).abs().max() < 1e-9,
            "{stepped} {played}"
        );
    }
    // The flat top's samples were taken as functions of the phase, the ramps' stepped.
    let smooth = (cell.samples.values())
        .filter(|played| matches!(played, SampleTable::Smooth(_)))
        .count();
    assert_eq!(smooth, 1);
}

#[test]
fn a_folded_flux_pulse_plays_as_stepping_through_it_within_its_bin() {
    let transmons = [
        ("q0".to_owned(), get_transmon(4.8e9, 50e-6, 60e-6)),
        ("q1".to_owned(), get_transmon(5.1e9, 50e-6, 60e-6)),
    ];
    let coupler = Coupler {
        max_frequency: 7.3e9,
        anharmonicity: -75e6,
        couplings: [77e6, 80e6],
        flux_offset: 0.25,
        flux_per_amplitude: 0.25,
        ..get_coupler(["q0", "q1"])
    };
    let mut cell = Cell::new(&transmons, &[("c".to_owned(), coupler, 0.25)], &[]).unwrap();
    let envelope: Vec<Complex64> = (0..200)
        .map(|index: i32| {
            let ramp = f64::from(index.min(199 - index).min(4) + 1) / 5.0;
            Complex64::new(0.2 * ramp, 0.0)
        })
        .collect();
    let size = cell.get_size();
    let dressed = cell.get_mixture(&DMatrix::identity(size, size));
    let get_pulse = |phase| Pulse {
        mode: 2,
        start: 0,
        envelope: &envelope,
        frequency: 182e6,
        phase,
    };
    let phases = [0.0, 0.123_456_789, 0.5, 0.987_654_321, 0.3 + 1.0 / 128.0];
    for phase in phases {
        cell.set_flux_bins(None);
        let exact = cell.play_stepped(&dressed, &[get_pulse(phase)], 0, 200);
        let exact = cell.get_populations(&exact);
        cell.set_flux_bins(Some(64));
        let rounded = cell.get_flux_phase(phase);
        assert!((rounded - phase).abs() <= 1.0 / 128.0 + 1e-12);
        let folded = cell.play_stepped(&dressed, &[get_pulse(phase)], 0, 200);
        let folded = cell.get_populations(&folded);
        cell.set_flux_bins(None);
        let at_bin = cell.play_stepped(&dressed, &[get_pulse(rounded)], 0, 200);
        let at_bin = cell.get_populations(&at_bin);
        // Of its loss in chunks of 20 ns, and then of its phase in its bin.
        assert!((&at_bin - &folded).abs().max() < 2e-4, "{at_bin} {folded}");
        assert!((&exact - &folded).abs().max() < 1e-3, "{exact} {folded}");
    }
    // Two pulses at one bin are one fold; a bin is not another's.
    cell.set_flux_bins(Some(64));
    let size = cell.folds.len();
    cell.play_stepped(&dressed, &[get_pulse(0.5 + 1.0 / 256.0)], 0, 200);
    cell.play_stepped(&dressed, &[get_pulse(0.5 - 1.0 / 256.0)], 0, 200);
    assert_eq!(cell.folds.len(), size + 1);
    cell.play_stepped(&dressed, &[get_pulse(0.5 + 1.0 / 64.0)], 0, 200);
    assert_eq!(cell.folds.len(), size + 2);
}

#[test]
fn two_drives_play_as_stepping_through_them_at_any_phases() {
    // Two coupled transmons each driven by a pi pulse, the second's starting 5 ns later.
    let transmons = [
        ("q0".to_owned(), get_transmon(4.8e9, 50e-6, 60e-6)),
        ("q1".to_owned(), get_transmon(5.1e9, 50e-6, 60e-6)),
    ];
    let coupler = Coupler {
        max_frequency: 7.3e9,
        couplings: [77e6, 80e6],
        flux_offset: 0.25,
        ..get_coupler(["q0", "q1"])
    };
    let mut cell = Cell::new(&transmons, &[("c".to_owned(), coupler, 0.25)], &[]).unwrap();
    let envelope = get_pi_pulse();
    let size = cell.get_size();
    let dressed = cell.get_mixture(&DMatrix::identity(size, size));
    let phases = [(0.0, 0.0), (0.1, 0.7), (0.9, 0.35), (0.123_456, 0.654_321)];
    for _ in 0..20 {
        for (first, second) in phases {
            let pulses = [
                get_pulse(&envelope, 4.8e9, first),
                Pulse {
                    mode: 1,
                    start: 5,
                    ..get_pulse(&envelope, 5.1e9, second)
                },
            ];
            let stepped = cell.get_stepped_unitaries(&pulses, 0, 25);
            let stepped: Vec<(f64, &Matrix)> = stepped.iter().map(|(l, u)| (*l, u)).collect();
            let stepped = cell.play_damped(&dressed, &stepped);
            let played = cell.play_stepped(&dressed, &pulses, 0, 25);
            let (stepped, played) = (
                cell.get_populations(&stepped),
                cell.get_populations(&played),
            );
            assert!(
                (&stepped - &played).abs().max() < 1e-9,
                "{stepped} {played}"
            );
        }
    }
    // The samples where both play, alike, were taken as one function of their phases.
    let both: Vec<&SampleTable> = (cell.samples.iter())
        .filter(|((_, pulses), _)| pulses.len() == 2)
        .map(|(_, played)| played)
        .collect();
    assert!(matches!(both.as_slice(), [SampleTable::Smooth(_)]));
}
