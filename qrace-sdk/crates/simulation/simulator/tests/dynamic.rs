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
//! Programs whose gates depend on what they measure are run shot by shot.

mod utils;

use utils::{count, list};

const SHOTS: u64 = 2000;

#[test]
fn a_qubit_is_put_back_to_0_by_a_gate_that_depends_on_its_measurement() {
    let program = "
        qubit q; bit before; bit after;
        h q;
        before = measure q;
        if (before) { x q; }
        after = measure q;
    ";

    let counts = count(program, SHOTS, 5);

    // A key has the last register first: `after`, then `before`.
    let keys: Vec<&String> = counts.keys().collect();
    assert_eq!(keys, ["0 0", "0 1"]);
    assert!((850..=1150).contains(&counts["0 0"]), "{counts:?}");
}

#[test]
fn a_state_is_teleported_to_a_qubit_that_no_gate_joins_to_it_after() {
    // The state `ry(1.2)` makes of qubit 0 is measured as 1 a share sin(0.6)^2 = 0.319 of the
    // time. It is moved to qubit 2 by two measurements and the gates that depend on them.
    let program = "
        qubit[3] q; bit[2] c; bit result;
        ry(1.2) q[0];
        h q[1]; cx q[1], q[2];
        cx q[0], q[1]; h q[0];
        c = measure q[0:1];
        if (c[1]) { x q[2]; }
        if (c[0]) { z q[2]; }
        result = measure q[2];
    ";

    let counts = count(program, 4000, 9);

    let mut ones = 0;
    for (key, shots) in &counts {
        if key.starts_with('1') {
            ones += shots;
        }
    }
    // 1276 of 4000 shots, give or take five times the spread of chance.
    assert!((1130..=1420).contains(&ones), "{counts:?}");
    assert_eq!(counts.len(), 8);
}

#[test]
fn a_loop_repeats_until_it_measures_what_it_waits_for() {
    let program = "
        qubit q; bit c; bit[4] tries;
        while (!c) {
            h q;
            c = measure q;
            tries = tries + 1;
        }
    ";

    let counts = count(program, 500, 2);

    assert!(counts.keys().all(|key| key.ends_with('1')), "{counts:?}");
    // About half of the shots end at the first try.
    assert!((190..=310).contains(&counts["0001 1"]), "{counts:?}");
}

#[test]
fn a_program_run_shot_by_shot_counts_the_same_for_the_same_seed() {
    let program = "qubit q; bit c; bit d; h q; c = measure q; if (c) { h q; } d = measure q;";

    assert_eq!(count(program, 300, 4), count(program, 300, 4));
    assert_ne!(count(program, 300, 4), count(program, 300, 5));
}

#[test]
fn bits_the_program_gives_a_value_are_counted_with_those_it_measures() {
    let fixed = "qubit q; bit[2] c = \"10\"; bit d; x q; d = measure q;";
    let overwritten = "qubit q; bit c; x q; c = measure q; c = 0;";

    assert_eq!(list(&count(fixed, 10, 1)), [("1 10", 10)]);
    assert_eq!(list(&count(overwritten, 10, 1)), [("0", 10)]);
}

#[test]
fn a_subroutine_that_measures_is_run_anew_for_each_shot() {
    let program = "
        qubit q; bit c; bit d;
        def flip_until_one(qubit target) -> bit {
            bit seen;
            while (!seen) { h target; seen = measure target; }
            return seen;
        }
        c = flip_until_one(q);
        d = measure q;
    ";

    assert_eq!(list(&count(program, 200, 3)), [("1 1", 200)]);
}

/// It is run anew for each of a few shots, and worked out once for many.
#[test]
fn a_long_program_with_an_if_counts_the_same_for_few_shots_as_for_many() {
    let program = "
        qubit q; bit c;
        for int i in [0:500] {
            if (c) { x q; c = measure q; } else { x q; c = measure q; }
        }
    ";

    for shots in [3, 1000] {
        assert_eq!(list(&count(program, shots, 1)), [("1", shots)]);
    }
}

#[test]
fn a_program_run_once_takes_no_memory_for_the_qubits_it_does_not_use() {
    let flips = "x q[1];".repeat(13);
    let program = format!(
        "qubit[28] q; bit c; x q[0]; c = measure q[0]; if (c) {{ {flips} }} c = measure q[1];"
    );

    let counts = count(&program, 1, 5);

    assert_eq!(list(&counts), [("1", 1)]);
}
