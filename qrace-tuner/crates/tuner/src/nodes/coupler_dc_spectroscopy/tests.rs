// This code is part of qrace.
//
// (C) Copyright Eleftherios Moschandreou 2023, 2024, 2025, 2026
// (C) Copyright Michele Faucci Giannelli 2024, 2025
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.
//
// Modified from tergite_autocalibration/lib/nodes/coupler/spectroscopy of tergite-autocalibration.

//! The curve's fit over crossings and pulls made from known couplers.

use super::grid::fit_curve;
use super::pull::{Pull, get_branch};
use super::refine::Found;
use super::{Crossing, MAX_ASYMMETRY, Sweep};

/// A chip's qubits and resonators, in GHz.
const TWO_TRANSMONS: [(f64, f64); 2] = [(4.8, 6.5), (5.1, 6.81)];
const TERGITE_V8A: [(f64, f64); 2] = [(4.6362, 6.8323), (5.0655, 7.0805)];
/// The qubits' coupling to the coupler, in GHz.
const COUPLING: f64 = 0.07;
/// The span of a qubit's sweep, in GHz: tergite-tuner's.
const SPAN: f64 = 6e-3;
/// What the peaks' noise is drawn from.
const SEED: u64 = 0x2545_f491_4f6c_dd1d;

/// The twin's coupler, a symmetric SQUID: `(top + ec) sqrt|cos φ| - ec`, in GHz and mA.
fn get_frequency(top: f64, centre: f64, period: f64, current: f64) -> f64 {
    let ec = 0.1;
    let phase = std::f64::consts::PI * (current - centre) / period;
    (top + ec) * phase.cos().abs().sqrt() - ec
}

/// What each resonator's sweep finds of the coupler, `points` currents over `range`: a crossing between
/// two currents where the coupler passes the resonator or its qubit, those within two steps one.
fn get_sweeps(
    chip: &[(f64, f64)],
    truth: [f64; 3],
    range: [f64; 2],
    points: usize,
) -> (Vec<Crossing>, Vec<Sweep>) {
    let [top, centre, period] = truth;
    let step = (range[1] - range[0]) / (points - 1) as f64;
    let currents: Vec<f64> = (0..points)
        .map(|index| range[0] + step * index as f64)
        .collect();
    let (mut crossings, mut sweeps) = (Vec::new(), Vec::new());
    for (qubit, resonator) in chip {
        let mut found: Vec<f64> = Vec::new();
        for pair in currents.windows(2) {
            let [before, after] =
                [pair[0], pair[1]].map(|current| get_frequency(top, centre, period, current));
            if [*qubit, *resonator]
                .iter()
                .any(|level| (before > *level) != (after > *level))
            {
                found.push((pair[0] + pair[1]) / 2.0);
            }
        }
        let mut groups: Vec<Vec<f64>> = Vec::new();
        for current in found {
            match groups.last_mut() {
                Some(group) if current - group[group.len() - 1] <= 2.0 * step => {
                    group.push(current)
                }
                _ => groups.push(vec![current]),
            }
        }
        let found: Vec<f64> = (groups.iter())
            .map(|group| group.iter().sum::<f64>() / group.len() as f64)
            .collect();
        for current in &found {
            crossings.push(Crossing {
                current: *current,
                levels: vec![*resonator, *qubit],
            });
        }
        sweeps.push(Sweep {
            levels: [*resonator, *qubit],
            found,
            range,
            step,
        });
    }
    (crossings, sweeps)
}

/// What each qubit's spectroscopy finds at `points` currents over `range`: its peak, the qubit's branch of
/// its avoided crossing with the coupler, coupled by 70 MHz, to tergite-tuner's step of 6 MHz over 71, where
/// the sweep that follows it finds it; each moved by up to `jitter` steps either way, as noise or drift would,
/// drawn from `seed`.
fn get_pulls(
    chip: &[(f64, f64)],
    truth: [f64; 3],
    range: [f64; 2],
    points: usize,
    jitter: i64,
    mut seed: u64,
) -> Vec<Pull> {
    let [top, centre, period] = truth;
    // A draw of whole steps, the same each run.
    let mut draw = move || {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        ((seed >> 33) % (2 * jitter as u64 + 1)) as i64 - jitter
    };
    let frequency_step = SPAN / 70.0;
    let step = (range[1] - range[0]) / (points - 1) as f64;
    (chip.iter())
        .map(|(qubit, _)| {
            let get_peak = |current: f64| {
                get_branch(
                    *qubit,
                    get_frequency(top, centre, period, current),
                    COUPLING,
                )
            };
            let parked = get_peak(0.0);
            let currents: Vec<f64> = (0..points)
                .map(|index| range[0] + step * index as f64)
                .collect();
            let peaks: Vec<f64> = currents.iter().map(|current| get_peak(*current)).collect();
            let mut pull = Pull {
                currents: Vec::new(),
                frequencies: Vec::new(),
                step: frequency_step,
            };
            for (index, is_found) in follow(&peaks, parked, SPAN / 2.0).iter().enumerate() {
                let steps = ((peaks[index] - parked) / frequency_step).round() + draw() as f64;
                if *is_found {
                    pull.currents.push(currents[index]);
                    pull.frequencies.push(parked + steps * frequency_step);
                }
            }
            pull
        })
        .collect()
}

/// Which of the `peaks` a sweep finds that reaches `reach` either way of `parked`, or of the peak found at the
/// current before or after.
fn follow(peaks: &[f64], parked: f64, reach: f64) -> Vec<bool> {
    let is_near = |peak: f64, other: f64| (peak - other).abs() <= reach;
    let mut is_found: Vec<bool> = peaks.iter().map(|peak| is_near(*peak, parked)).collect();
    for index in 1..peaks.len() {
        is_found[index] |= is_found[index - 1] && is_near(peaks[index], peaks[index - 1]);
    }
    for index in (1..peaks.len()).rev() {
        is_found[index - 1] |= is_found[index] && is_near(peaks[index - 1], peaks[index]);
    }
    is_found
}

/// Keeps the peaks that a sweep around `parked` finds.
fn keep_near(pull: &mut Pull, parked: f64) {
    let found = pull.currents.iter().zip(&pull.frequencies);
    (pull.currents, pull.frequencies) = found
        .filter(|(_, frequency)| (*frequency - parked).abs() <= SPAN / 2.0)
        .unzip();
}

/// Whether the curve is the coupler's, within twice its errors and the sweep's step.
fn is_right(found: &Found, truth: [f64; 3]) -> bool {
    is_within(found, truth, 2.0)
}

/// Whether the curve is the coupler's, within `sigmas` of its errors and the sweep's step.
fn is_within(found: &Found, truth: [f64; 3], sigmas: f64) -> bool {
    let [top, centre, period] = truth;
    let (curve, errors) = (found.curve, found.errors);
    let turns = (curve.centre - centre) / period;
    (curve.top - top).abs() < sigmas * errors.top + 0.02
        && (turns - turns.round()).abs() * period < sigmas * errors.centre + 0.05
        && (curve.period - period).abs() < sigmas * errors.period + 0.01 * period
}

/// Over couplers of many tops, periods and currents on both test chips' qubits, swept over the DAC's ±3 mA:
/// the fit gives the coupler's curve or fails, never another curve. Slow unoptimised: run it with
/// `cargo test --release -- --ignored`.
#[test]
#[ignore = "a minute or more unoptimised"]
fn the_fit_gives_the_coupler_s_curve_or_none() {
    // Right, failed and wrong, from the crossings alone, with the qubits' pull, and with it moved by up to
    // two steps either way: a fit of jittered peaks, whose errors are as honest as their scatter, is
    // wrong beyond four of its errors, as about one of the scan's 450 values is beyond three by chance.
    let mut counts = [[0, 0, 0]; 3];
    for chip in [TWO_TRANSMONS, TERGITE_V8A] {
        for top in [5.5, 6.1, 6.7, 7.3, 7.6] {
            for period in [2.5, 3.333, 5.0, 6.667, 10.0] {
                for centre in [-2.0, -0.7, 0.5] {
                    let truth = [top, centre, period];
                    let (crossings, sweeps) = get_sweeps(&chip, truth, [-3.0, 3.0], 61);
                    let pulls = get_pulls(&chip, truth, [-3.0, 3.0], 61, 0, SEED);
                    let jittered = get_pulls(&chip, truth, [-3.0, 3.0], 61, 2, SEED);
                    for (case, (pulls, counts)) in [&[][..], &pulls[..], &jittered[..]]
                        .iter()
                        .zip(&mut counts)
                        .enumerate()
                    {
                        let sigmas = if case == 2 { 4.0 } else { 2.0 };
                        match fit_curve(&crossings, &sweeps, pulls, MAX_ASYMMETRY) {
                            Ok(found) if is_within(&found, truth, sigmas) => counts[0] += 1,
                            Ok(found) => {
                                eprintln!("WRONG {truth:?}, case {case}: {found:?}");
                                counts[2] += 1;
                            }
                            Err(error) => {
                                eprintln!(
                                    "FAILED {truth:?} {} crossings, {} pulls: {}",
                                    crossings.len(),
                                    pulls.len(),
                                    error.message
                                );
                                counts[1] += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    let [
        [alone, alone_failed, _],
        [pulled, pulled_failed, _],
        [jittered, jittered_failed, _],
    ] = counts;
    eprintln!(
        "crossings alone: {alone} right, {alone_failed} failed; with the pull: {pulled} right, \
         {pulled_failed} failed; with it jittered: {jittered} right, {jittered_failed} failed"
    );
    assert!(
        counts.iter().all(|counts| counts[2] == 0)
            && alone >= alone_failed
            && pulled > alone
            && jittered >= alone,
        "{counts:?}"
    );
}

/// The test chips' couplers over their sweeps, and tergite_v8a's over the DAC's ±3 mA, which crosses ten
/// times: each curve is found, with its qubits' pull, as the node measures them.
#[test]
fn the_test_chips_couplers_are_found() {
    for (chip, truth, range, points) in [
        (TWO_TRANSMONS, [6.2, -0.667, 6.667], [-2.8, 2.8], 57),
        (TERGITE_V8A, [7.3, -0.833, 3.333], [-1.5, 0.6], 43),
        (TERGITE_V8A, [7.3, -0.833, 3.333], [-3.0, 3.0], 61),
    ] {
        let (crossings, sweeps) = get_sweeps(&chip, truth, range, points);
        let pulls = get_pulls(&chip, truth, range, points, 0, SEED);
        let found = fit_curve(&crossings, &sweeps, &pulls, MAX_ASYMMETRY).unwrap();
        assert!(
            is_right(&found, truth),
            "{truth:?} over {range:?}: {found:?}"
        );
    }
}

/// The target's peaks are all where the coupler is as far from it, so only their noise spreads them.
#[test]
fn peaks_that_only_noise_spreads_do_not_move_the_curve() {
    let (truth, range) = ([6.7, -0.7, 2.5], [-3.0, 3.0]);
    let (crossings, sweeps) = get_sweeps(&TERGITE_V8A, truth, range, 61);
    let pulls = get_pulls(&TERGITE_V8A, truth, range, 61, 2, SEED);

    let found = fit_curve(&crossings, &sweeps, &pulls, MAX_ASYMMETRY).unwrap();

    assert!(is_right(&found, truth), "{found:?}");
}

/// A curve can go exactly through these four crossings, which still know it only to the sweep's steps.
#[test]
fn a_curve_that_fits_exactly_keeps_its_errors() {
    let (truth, range) = ([5.5, -0.7, 3.333], [-1.5, 1.5]);
    let (crossings, sweeps) = get_sweeps(&TWO_TRANSMONS, truth, range, 61);
    let pulls = get_pulls(&TWO_TRANSMONS, truth, range, 61, 0, SEED);

    let found = fit_curve(&crossings, &sweeps, &pulls, MAX_ASYMMETRY).unwrap();

    assert!(is_right(&found, truth), "{found:?}");
}

/// Four crossings fit the qubits below a top of 5.5 GHz and the resonators below one of 7.4 GHz, and the noise of the
/// peaks makes the wrong one fit slightly better. The peaks are those of a sweep that does not follow the qubits, as
/// `coupler_anticrossing`'s: followed further, they tell the two apart.
#[test]
fn a_curve_that_only_noise_tells_from_another_fails() {
    let (truth, range) = ([5.5, 0.5, 10.0], [-3.0, 3.0]);
    let (crossings, sweeps) = get_sweeps(&TERGITE_V8A, truth, range, 61);
    let mut pulls = get_pulls(&TERGITE_V8A, truth, range, 61, 2, 87);
    for (pull, (qubit, _)) in pulls.iter_mut().zip(&TERGITE_V8A) {
        let coupler = get_frequency(truth[0], truth[1], truth[2], 0.0);
        keep_near(pull, get_branch(*qubit, coupler, COUPLING));
    }

    let error = fit_curve(&crossings, &sweeps, &pulls, MAX_ASYMMETRY).unwrap_err();

    assert!(error.message.contains("as well"), "{}", error.message);
}

/// two_transmons' resonators jump where its coupler crosses their qubits, a pair on either side of its
/// top. Taken for the resonators' own crossings, they fit as well, but the curve then crosses the qubits
/// within the sweep, where their resonators did not jump: they are the qubits'. The crossings alone do
/// not tell its bottom, nor so its SQUID's asymmetry: its qubits' pull, as the node measures it, does.
#[test]
fn crossings_that_fit_either_way_are_those_the_sweep_agrees_with() {
    let found = [(5.1, 6.81, [-2.4, 1.1]), (4.8, 6.5, [-2.6, 1.3])];
    let (mut crossings, mut sweeps) = (Vec::new(), Vec::new());
    for (qubit, resonator, currents) in found {
        for current in currents {
            crossings.push(Crossing {
                current,
                levels: vec![resonator, qubit],
            });
        }
        sweeps.push(Sweep {
            levels: [resonator, qubit],
            found: currents.to_vec(),
            range: [-2.8, 2.8],
            step: 0.1,
        });
    }

    let pulls = get_pulls(
        &TWO_TRANSMONS,
        [6.2, -0.667, 6.667],
        [-2.2, 2.0],
        43,
        0,
        SEED,
    );

    let curve = fit_curve(&crossings, &sweeps, &pulls, MAX_ASYMMETRY)
        .unwrap()
        .curve;

    assert!((curve.top - 6.2).abs() < 0.4, "{curve:?}");
    assert!((curve.centre + 0.65).abs() < 0.05, "{curve:?}");
}

/// Over [-2.8, 2.0] mA, as two_transmons' configuration sweeps, the resonators' reading puts the
/// qubits' crossings just beyond the sweep for some charging energies: both fit, and none is stored.
#[test]
fn crossings_that_fit_either_way_over_a_short_sweep_fail() {
    let found = [(5.1, 6.81, [-2.4, 1.1]), (4.8, 6.5, [-2.6, 1.3])];
    let (mut crossings, mut sweeps) = (Vec::new(), Vec::new());
    for (qubit, resonator, currents) in found {
        for current in currents {
            crossings.push(Crossing {
                current,
                levels: vec![resonator, qubit],
            });
        }
        sweeps.push(Sweep {
            levels: [resonator, qubit],
            found: currents.to_vec(),
            range: [-2.8, 2.0],
            step: 0.1,
        });
    }
    assert!(fit_curve(&crossings, &sweeps, &[], MAX_ASYMMETRY).is_err());
}

#[test]
fn too_few_crossings_fail() {
    let crossings: Vec<Crossing> = (0..3)
        .map(|index| Crossing {
            current: index as f64,
            levels: vec![5.0],
        })
        .collect();
    assert!(fit_curve(&crossings, &[], &[], MAX_ASYMMETRY).is_err());
}
