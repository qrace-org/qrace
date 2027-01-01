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

//! What a readout tone measures of the transmons on its feedline.

mod pair;

use num_complex::Complex64;
use pair::{RESET, read, run, run_with_hardware, start};
use serde_json::{Value, json};

const SHOTS: u32 = 200;
/// Between the dips of each transmon's |0> and |1>.
const READOUTS: [f64; 2] = [6.4995e9, 6.6995e9];

/// A drive of q0, a readout of a transmon, another drive of q0, and a readout of q0; the drives
/// at their amplitudes.
fn get_program(amplitudes: [f64; 2], between: usize) -> String {
    let frames = "q0_01, ro0, acquire0, ro1, acquire1";
    format!(
        "OPENQASM 3;
defcalgrammar \"openpulse\";
bit[2] c;
cal {{
    port q0_mw;
    port q0_res;
    port q1_res;
    frame q0_01 = newframe(q0_mw, 4.8e9, 0.0);
    @qrace.clock q0.ro
    frame ro0 = newframe(q0_res, {first:e}, 0.0);
    @qrace.clock q0.ro
    frame acquire0 = newframe(q0_res, {first:e}, 0.0);
    @qrace.clock q1.ro
    frame ro1 = newframe(q1_res, {second:e}, 0.0);
    @qrace.clock q1.ro
    frame acquire1 = newframe(q1_res, {second:e}, 0.0);
}}
cal {{
    delay[{RESET}us] {frames};
    barrier {frames};
    play(q0_01, constant({first_amplitude}, 40ns));
    barrier {frames};
    play(ro{between}, constant(0.05, 1200ns));
    delay[100ns] acquire{between};
    c[0] = capture_v1(acquire{between}, 1us);
    barrier {frames};
    play(q0_01, constant({second_amplitude}, 40ns));
    barrier {frames};
    play(ro0, constant(0.05, 1200ns));
    delay[100ns] acquire0;
    c[1] = capture_v1(acquire0, 1us);
}}
",
        first = READOUTS[0],
        second = READOUTS[1],
        first_amplitude = amplitudes[0],
        second_amplitude = amplitudes[1],
    )
}

// As far as the east is from the west, so far has he removed our transgressions from us.
// (Psalms 103:12)

/// The mixer corrections of a laboratory make up for its mixers, and so leave one sideband.
#[test]
fn mixer_corrections_change_nothing_that_is_read() {
    let mut hardware: Value = serde_json::from_str(&read("pair_hardware_config.json")).unwrap();
    let correction = json!({
        "dc_offset_i": -0.0109, "dc_offset_q": -0.0022, "amp_ratio": 0.9712, "phase_error": -21.4
    });
    hardware["hardware_options"]["mixer_corrections"] =
        json!({"q0:mw-q0.01": correction, "q0:res-q0.ro": correction});
    let program = get_program([0.25, 0.25], 0);

    let corrected = run_with_hardware(&start(), &program, SHOTS, &hardware.to_string());

    assert_eq!(corrected, run(&start(), &program, SHOTS));
}

/// A tone at one resonator leaves the transmon of another on its feedline unmeasured: two half
/// turns of q0 around a readout of q1 still turn it over, and around a readout of q0 they leave
/// it half in each level.
#[test]
fn a_readout_measures_only_the_transmon_whose_resonator_it_probes() {
    let emulators = start();
    let get_reading =
        |amplitudes, between| run(&emulators, &get_program(amplitudes, between), SHOTS)[1];
    // A pi pulse is 40 ns at 0.5.
    let (ground, excited) = (get_reading([0.0; 2], 1), get_reading([0.5, 0.0], 1));
    let axis = excited - ground;
    let get_excited = |reading: Complex64| ((reading - ground) * axis.conj()).re / axis.norm_sqr();
    let beside = get_excited(get_reading([0.25; 2], 1));
    let measured = get_excited(get_reading([0.25; 2], 0));
    assert!(beside > 0.9, "q0 is excited in {beside} of its shots");
    assert!(
        (measured - 0.5).abs() < 0.15,
        "q0 is excited in {measured} of its shots"
    );
}
