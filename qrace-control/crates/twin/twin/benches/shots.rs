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

//! How the twin's cost grows with the shots of a program: qubit spectroscopy and a Rabi
//! oscillation, each over a few points, at 200 shots and at 1024. Once the repetitions of a
//! program settle, a shot costs little, so 1024 shots cost much less than five times 200. Run with
//! `cargo bench -p rfqontrol-twin --bench shots`.

#[path = "../tests/pair/mod.rs"]
mod pair;

use std::time::Instant;

use pair::{get_program, run, start};

const FEW: u32 = 200;
const MANY: u32 = 1024;
const POINTS: usize = 41;

fn main() {
    let emulators = start();
    let measurements = [
        (
            "qubit spectroscopy",
            get_program(
                POINTS,
                "q0",
                6.4995e9,
                "",
                "set_frequency(q0_01, 4.79e9 + 0.5e6 * i); delay[4ns] q0_01; \
                 play(q0_01, constant(0.01, 2us));",
            ),
        ),
        (
            "Rabi oscillation",
            get_program(
                POINTS,
                "q0",
                6.4995e9,
                "",
                "play(q0_01, constant(0.025 * i, 40ns));",
            ),
        ),
    ];
    let time = |program: &str, shots: u32| {
        let started = Instant::now();
        let readings = run(&emulators, program, shots);
        (started.elapsed().as_secs_f64(), readings)
    };
    for (name, program) in &measurements {
        let (few, _) = time(program, FEW);
        let (many, _) = time(program, MANY);
        // What each point costs besides its shots, and what each shot costs once they settle.
        let points = POINTS as f64;
        let per_shot = (many - few) / f64::from(MANY - FEW) / points;
        let fixed = few / points - f64::from(FEW) * per_shot;
        println!(
            "{name:<20} {FEW} shots {few:>6.2} s, {MANY} shots {many:>6.2} s, {:.2}x \
             (5.12x if a shot costs the same throughout); {:.2} ms a point and {:.1} µs a shot",
            many / few,
            fixed * 1e3,
            per_shot * 1e6
        );
    }
}
