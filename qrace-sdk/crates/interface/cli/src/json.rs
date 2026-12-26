// This code is part of alqontrol.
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

//! The result of a run as JSON, for a program to read.

use alqontrol::SimulationResult;

/// One line of JSON with the shots, the seed and the counts:
///
/// ```text
/// {"shots": 1000, "seed": 7, "counts": {"00": 506, "11": 494}}
/// ```
pub(crate) fn get_json(result: &SimulationResult) -> String {
    let mut counts = Vec::with_capacity(result.counts.len());
    for (key, count) in &result.counts {
        // A key is of 0, 1 and spaces, so it is written between quotes as it is.
        counts.push(format!("\"{key}\": {count}"));
    }
    format!(
        "{{\"shots\": {}, \"seed\": {}, \"counts\": {{{}}}}}\n",
        result.shots,
        result.seed,
        counts.join(", ")
    )
}
