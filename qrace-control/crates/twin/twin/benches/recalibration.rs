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

//! How long the twin takes to recalibrate a coupled pair: the measurements of each transmon,
//! then a CZ chevron, each at 1024 shots. Run with `cargo bench -p rfqontrol-twin`.

#[path = "../tests/pair/mod.rs"]
mod pair;

use std::time::Instant;

use pair::{get_program, run, start};

const SHOTS: u32 = 1024;

fn main() {
    let emulators = start();
    let pi = "play(q0_01, constant(0.5, 40ns)); barrier q0_01, q1_01; \
              play(q1_01, constant(0.5, 40ns));";
    let mut chevron = String::new();
    for duration in [100, 200, 300, 400, 500, 600] {
        chevron.push_str(&format!(
            "if (j == {duration}) {{ play(c01_flux, constant(0.2, {duration}ns)); }}"
        ));
    }
    let measurements = [
        (
            "resonator spectroscopy",
            get_program(
                81,
                "q0",
                6.4995e9,
                "",
                "set_frequency(ro, 6.496e9 + 0.1e6 * i); delay[4ns] ro, acquire;",
            ),
        ),
        (
            "qubit spectroscopy",
            get_program(
                81,
                "q0",
                6.4995e9,
                "",
                "set_frequency(q0_01, 4.79e9 + 0.25e6 * i); delay[4ns] q0_01; \
                 play(q0_01, constant(0.01, 2us));",
            ),
        ),
        (
            "Rabi oscillation",
            get_program(
                41,
                "q0",
                6.4995e9,
                "",
                "play(q0_01, constant(0.025 * i, 40ns));",
            ),
        ),
        (
            "Ramsey fringe",
            get_program(
                81,
                "q0",
                6.4995e9,
                "",
                "play(q0_01, constant(0.25, 40ns)); delay[20ns * i + 4ns] q0_01; \
                 play(q0_01, constant(0.25, 40ns));",
            ),
        ),
        (
            "CZ chevron",
            get_program(
                9 * 6,
                "q1",
                6.6995e9,
                pi,
                &format!(
                    "set_frequency(c01_flux, 66e6 + 1e6 * (i % 9)); delay[4ns] c01_flux; \
                     int j = 100 * (i / 9 + 1); {chevron}"
                ),
            ),
        ),
    ];
    // `cargo bench -p rfqontrol-twin -- NAME` runs the measurements whose names hold NAME, in any
    // case.
    let filter = std::env::args()
        .skip(1)
        .find(|arg| !arg.starts_with("--"))
        .map(|filter| filter.to_lowercase());
    let chosen: Vec<_> = measurements
        .iter()
        .filter(|(name, _)| {
            filter
                .as_ref()
                .is_none_or(|filter| name.to_lowercase().contains(filter.as_str()))
        })
        .collect();
    if chosen.is_empty() {
        let names: Vec<_> = measurements.iter().map(|(name, _)| *name).collect();
        let filter = filter.unwrap_or_default();
        eprintln!("no measurement's name holds {filter:?}; the names are {names:?}");
        std::process::exit(1);
    }
    let mut total = 0.0;
    for (name, program) in chosen {
        let started = Instant::now();
        let readings = run(&emulators, program, SHOTS);
        let seconds = started.elapsed().as_secs_f64();
        total += seconds;
        println!(
            "{name:<24} {:>4} points {seconds:>8.2} s {:>8.1} µs a shot",
            readings.len(),
            seconds * 1e6 / f64::from(SHOTS) / readings.len() as f64
        );
    }
    println!("{:<24} {total:>20.2} s", "recalibration");
}
