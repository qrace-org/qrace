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

//! Measurements of two transmons and the coupler between them, as OpenQASM 3 programs that
//! qrace-control compiles and runs on a cluster and an SPI rack with the twin behind them. Each
//! finds what tergite-twin's chip gives, from `tests/fixtures/coupler_chip.json`.

mod pair;

use num_complex::Complex64;
use serde_json::Value;

use qrace_control::qblox::{Cluster, ModuleParameter};
use qrace_twin::{Crosstalk, Emulators};

use pair::{TIMEOUT, get_program, get_wiring, run, set_current, start, start_wired};

const FIXTURE: &str = include_str!("fixtures/coupler_chip.json");
const SHOTS: u32 = 100;
/// The slot of the module on the coupler's flux line.
const FLUX_SLOT: u32 = 6;
/// Between two frequencies of a spectroscopy, in Hz.
const STEP: f64 = 0.25e6;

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

/// Where a spectroscopy finds q0, in Hz, within 3 MHz of a frequency. Its pulse is a pi pulse
/// on resonance.
fn find_frequency(emulators: &Emulators, expected: f64) -> f64 {
    let first = (expected / 1e6).round() * 1e6 - 3e6;
    let step = format!(
        "set_frequency(q0_01, {first:e} + {STEP:e} * i); delay[4ns] q0_01; \
         play(q0_01, constant(0.01, 2us));"
    );
    let program = get_program(25, "q0", 6.4995e9, "", &step);
    let readings = run(emulators, &program, SHOTS);
    first + STEP * get_farthest(&readings, readings[0]) as f64
}

/// A coupler's bias moves its transmons: a qubit spectroscopy of q0 at three currents of the
/// SPI rack finds the frequencies that tergite-twin's chip gives them.
#[test]
fn a_coupler_spectroscopy_finds_the_transmon_moved_by_the_bias() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    let emulators = start();
    for case in fixture["currents"].as_array().unwrap() {
        let current = case["current"].as_f64().unwrap();
        let expected = case["shifted"]["q0"][0].as_f64().unwrap();
        set_current(&emulators, current);
        let found = find_frequency(&emulators, expected);
        assert!(
            (found - expected).abs() <= STEP,
            "at {current} A, q0 is at {found}, and the chip has it at {expected}"
        );
    }
}

/// The offset of the output on a coupler's flux line moves its transmons as a bias that gives the
/// same flux does: 1 V, of the 2.5 V of full scale, is an amplitude of 0.4 and a flux of 0.1, as
/// 5 mA is.
#[test]
fn an_offset_on_a_flux_line_moves_a_transmon_as_the_bias_does() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    assert_eq!(fixture["currents"][1]["current"], 0.005);
    let emulators = start();
    let mut cluster = Cluster::connect(&emulators.cluster.get_address(), TIMEOUT).unwrap();
    for (offset, case) in [(1.0, 1), (0.0, 0)] {
        let expected = fixture["currents"][case]["shifted"]["q0"][0]
            .as_f64()
            .unwrap();
        cluster
            .set_module_parameter(FLUX_SLOT, ModuleParameter::DacOffset(0), offset)
            .unwrap();
        let found = find_frequency(&emulators, expected);
        assert!(
            (found - expected).abs() <= STEP,
            "at {offset} V, q0 is at {found}, and the chip has it at {expected}"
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

/// A pulse on q0's drive line at q1's frequency turns q1 through the line's crosstalk to it as
/// q1's own line would at the crosstalk's share of its amplitude, and leaves it be without it.
#[test]
fn a_drive_line_turns_the_transmon_it_crosstalks_to() {
    let read = |emulators: &_, step: &str| {
        run(emulators, &get_program(1, "q1", 6.6995e9, "", step), SHOTS)[0]
    };
    let across = "set_frequency(q0_01, 4.5e9); delay[4ns] q0_01; play(q0_01, constant(1.0, 40ns));";
    let mut wiring = get_wiring();
    wiring.crosstalk.push(Crosstalk {
        line: "q0".into(),
        transmon: "q1".into(),
        gain: 0.5,
        phase: 0.0,
    });
    let crossed = start_wired(wiring);
    let separate = start();

    let ground = read(&separate, "");
    let own = read(&separate, "play(q1_01, constant(0.5, 40ns));");
    let through = read(&crossed, across);
    let apart = read(&separate, across);

    let span = (own - ground).norm();
    assert!(
        (through - own).norm() < 0.1 * span,
        "{through} against {own}"
    );
    assert!(
        (apart - ground).norm() < 0.1 * span,
        "{apart} against {ground}"
    );
}
