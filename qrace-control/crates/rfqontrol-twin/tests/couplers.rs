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

//! Measurements of two transmons and the coupler between them, as OpenQASM 3 programs that
//! rfqontrol compiles and runs on a cluster and an SPI rack with the twin behind them. Each
//! finds what tergite-twin's chip gives, from `tests/fixtures/coupler_chip.json`.

mod pair;

use num_complex::Complex64;
use serde_json::Value;

use pair::{get_program, run, set_current, start};

const FIXTURE: &str = include_str!("fixtures/coupler_chip.json");
const SHOTS: u32 = 100;

/// The index of the reading farthest from a reference.
fn get_farthest(readings: &[Complex64], reference: Complex64) -> usize {
    let distances: Vec<f64> = readings
        .iter()
        .map(|reading| (reading - reference).norm())
        .collect();
    (0..distances.len())
        .max_by(|left, right| distances[*left].total_cmp(&distances[*right]))
        .unwrap()
}

/// A coupler's bias moves its transmons: a qubit spectroscopy of q0 at three currents of the
/// SPI rack finds the frequencies that tergite-twin's chip gives them. Its pulse is a pi pulse on
/// resonance.
#[test]
fn a_coupler_spectroscopy_finds_the_transmon_moved_by_the_bias() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    let emulators = start();
    for case in fixture["currents"].as_array().unwrap() {
        let current = case["current"].as_f64().unwrap();
        let expected = case["shifted"]["q0"][0].as_f64().unwrap();
        set_current(&emulators, current);
        let first = (expected / 1e6).round() * 1e6 - 3e6;
        let step = "set_frequency(q0_01, {first:e} + 0.25e6 * i); delay[4ns] q0_01; \
                    play(q0_01, constant(0.01, 2us));"
            .replace("{first:e}", &format!("{first:e}"));
        let program = get_program(25, "q0", 6.4995e9, "", &step);
        let readings = run(&emulators, &program, SHOTS);
        let found = first + 0.25e6 * get_farthest(&readings, readings[0]) as f64;
        assert!(
            (found - expected).abs() <= 0.25e6,
            "at {current} A, q0 is at {found}, and the chip has it at {expected}"
        );
    }
}

/// A flux pulse at the frequency between |11> and |20> swaps them: the swap of a slice of a
/// CZ chevron is at that frequency of tergite-twin's chip.
#[test]
fn a_cz_chevron_swaps_at_the_frequency_of_the_chip() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    let swap = fixture["swap_frequency"].as_f64().unwrap();
    let emulators = start();
    let first = (swap / 1e6).round() * 1e6 - 4e6;
    let before = "play(q0_01, constant(0.5, 40ns)); barrier q0_01, q1_01; \
                  play(q1_01, constant(0.5, 40ns));";
    let step = format!(
        "set_frequency(c01_flux, {first:e} + 1e6 * i); delay[4ns] c01_flux; \
         play(c01_flux, constant(0.2, 400ns));"
    );
    let program = get_program(9, "q1", 6.6995e9, before, &step);
    let readings = run(&emulators, &program, SHOTS);
    // Far from the swap, q1 stays excited.
    let unswapped = (readings[0] + readings[8]) / 2.0;
    let found = first + 1e6 * get_farthest(&readings, unswapped) as f64;
    assert!(
        (found - swap).abs() <= 0.5e6,
        "the swap is at {found}, and the chip has it at {swap}"
    );
}
