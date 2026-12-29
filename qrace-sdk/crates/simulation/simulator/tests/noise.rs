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

//! Noise changes what a circuit counts, as often as its chances say.

mod utils;

use qrace_control_error::ErrorKind;
use qrace_sdk_simulator::{LocalNoise, NoiseModel, Relaxation, SimulationOptions, simulate};
use utils::{count_with_noise, list, parse};

const SHOTS: u64 = 4000;
const MICROSECOND: f64 = 1e-6;
/// A qubit that relaxes in a microsecond, and loses its phase no sooner than that makes it.
const FAST_DECAY: Relaxation = Relaxation {
    t1: MICROSECOND,
    t2: 2.0 * MICROSECOND,
    gate_seconds: 0.0,
};

/// How many of the shots counted a key.
fn count_key(program: &str, key: &str, noise: &NoiseModel) -> u64 {
    let counts = count_with_noise(program, SHOTS, 5, noise);
    counts.get(key).copied().unwrap_or(0)
}

/// Whether a count is what a chance makes of the shots, give or take five times the spread
/// of chance. A chance of 0 or 1 has no spread, and the count is then exact.
fn is_near(count: u64, chance: f64) -> bool {
    let shots = SHOTS as f64;
    let spread = (shots * chance * (1.0 - chance)).sqrt();
    (count as f64 - shots * chance).abs() <= 5.0 * spread
}

#[test]
fn an_error_that_is_certain_happens_after_every_gate() {
    let quiet = NoiseModel::default();
    let cases = [
        ("qubit q; bit c; x q; c = measure q;", quiet, "1"),
        (
            "qubit q; bit c; x q; c = measure q;",
            NoiseModel {
                bit_flip: 1.0,
                ..NoiseModel::default()
            },
            "0",
        ),
        (
            "qubit q; bit c; h q; h q; c = measure q;",
            NoiseModel {
                phase_flip: 1.0,
                ..NoiseModel::default()
            },
            "1",
        ),
        (
            "qubit q; bit c; c = measure q;",
            NoiseModel {
                readout_0_as_1: 1.0,
                ..NoiseModel::default()
            },
            "1",
        ),
        (
            "qubit q; bit c; x q; c = measure q;",
            NoiseModel {
                readout_1_as_0: 1.0,
                ..NoiseModel::default()
            },
            "0",
        ),
    ];

    for (program, noise, key) in cases {
        let counts = count_with_noise(program, 20, 1, &noise);

        assert_eq!(list(&counts), [(key, 20)], "{program} {noise:?}");
    }
}

#[test]
fn an_error_happens_as_often_as_its_chance() {
    let one_gate = "qubit q; bit c; id q; c = measure q;";
    let two_qubits = "qubit[2] q; bit[2] c; cx q[0], q[1]; c = measure q;";
    // An X or a Y flips a qubit and a Z does not: two of three.
    let cases = [
        (
            one_gate,
            NoiseModel {
                bit_flip: 0.25,
                ..NoiseModel::default()
            },
            "1",
            0.25,
        ),
        (
            one_gate,
            NoiseModel {
                readout_0_as_1: 0.25,
                ..NoiseModel::default()
            },
            "1",
            0.25,
        ),
        (
            one_gate,
            NoiseModel {
                depolarizing: 0.3,
                ..NoiseModel::default()
            },
            "1",
            0.2,
        ),
        (
            one_gate,
            NoiseModel {
                depolarizing_two_qubit: 0.3,
                ..NoiseModel::default()
            },
            "1",
            0.0,
        ),
        (
            two_qubits,
            NoiseModel {
                depolarizing_two_qubit: 1.0,
                ..NoiseModel::default()
            },
            "00",
            1.0 / 9.0,
        ),
        (
            two_qubits,
            NoiseModel {
                depolarizing: 1.0,
                ..NoiseModel::default()
            },
            "00",
            1.0,
        ),
    ];

    for (program, noise, key, chance) in cases {
        let count = count_key(program, key, &noise);

        assert!(is_near(count, chance), "{program} {noise:?}: {count}");
    }
}

#[test]
fn an_error_on_a_pair_is_one_of_15() {
    let program = "qubit[2] q; bit[2] c; cx q[0], q[1]; c = measure q;";
    let noise = NoiseModel {
        depolarizing_pair: 1.0,
        ..NoiseModel::default()
    };

    // Of the 15, ZI, IZ and ZZ flip neither qubit, and four flip either one, or both.
    for (key, chance) in [("00", 3.0), ("01", 4.0), ("10", 4.0), ("11", 4.0)] {
        let count = count_key(program, key, &noise);

        assert!(is_near(count, chance / 15.0), "{key}: {count}");
    }
}

#[test]
fn local_noise_is_for_the_gates_and_the_qubits_it_names() {
    let program = "qubit[3] q; bit[3] c; x q; cx q[0], q[1]; cx q[1], q[2]; c = measure q;";
    let flip = NoiseModel {
        bit_flip: 1.0,
        ..NoiseModel::default()
    };
    // Without noise the bits are 101.
    let cases = [
        (None, vec![], "001"),
        (Some("x"), vec![], "000"),
        (Some("cx"), vec![2], "001"),
        (Some("x"), vec![2], "001"),
        (Some("cx"), vec![1, 0], "010"),
        (Some("cx"), vec![0, 2], "101"),
        (Some("cz"), vec![], "101"),
    ];

    for (gate, qubits, key) in cases {
        let count = count_key(program, key, &get_local(gate, &qubits, &flip));

        assert_eq!(count, SHOTS, "{gate:?} {qubits:?}");
    }
}

#[test]
fn local_noise_is_all_that_its_qubits_have() {
    let program = "qubit[3] q; bit[2] c; x q[0]; x q[2]; c[0] = measure q[0]; c[1] = measure q[2];";
    let misread = NoiseModel {
        readout_1_as_0: 1.0,
        ..NoiseModel::default()
    };
    // Qubit 1 is idle, and is left out of the state: the noise is still that of qubit 2.
    let mut noise = get_local(None, &[2], &misread);
    noise.bit_flip = 1.0;

    assert_eq!(count_key(program, "00", &noise), SHOTS);

    // The last that fits counts.
    noise
        .local
        .extend(get_local(None, &[2], &NoiseModel::default()).local);
    assert_eq!(count_key(program, "10", &noise), SHOTS);
}

/// A model with noise for some gates and qubits alone.
fn get_local(gate: Option<&str>, qubits: &[usize], noise: &NoiseModel) -> NoiseModel {
    let local = LocalNoise {
        gate: gate.map(str::to_owned),
        qubits: qubits.to_vec(),
        noise: noise.clone(),
    };
    NoiseModel {
        local: vec![local],
        ..NoiseModel::default()
    }
}

#[test]
fn a_qubit_that_waits_falls_to_0_as_t1_says() {
    let noise = NoiseModel {
        relaxation: Some(FAST_DECAY),
        ..NoiseModel::default()
    };
    let no_wait = "qubit q; bit c; x q; c = measure q;";
    let one_t1 = "qubit q; bit c; x q; delay[1us] q; c = measure q;";
    let other_qubit = "qubit[2] q; bit c; x q[0]; delay[1us] q[1]; c = measure q[0];";
    let fallen_chance = 1.0 - (-1.0_f64).exp();

    assert_eq!(count_key(no_wait, "0", &noise), 0);
    assert!(is_near(count_key(one_t1, "0", &noise), fallen_chance));
    assert_eq!(count_key(other_qubit, "0", &noise), 0);
}

#[test]
fn a_qubit_that_waits_loses_its_phase_as_t2_says() {
    let program = "qubit q; bit c; h q; delay[1us] q; h q; c = measure q;";
    let only_falling = NoiseModel {
        relaxation: Some(FAST_DECAY),
        ..NoiseModel::default()
    };
    let only_phase = NoiseModel {
        relaxation: Some(Relaxation {
            t1: 1.0,
            t2: MICROSECOND,
            gate_seconds: 0.0,
        }),
        ..NoiseModel::default()
    };
    // The phase that is left decides between 0 and 1: all of it gives 0, and none a coin.
    let phase_left_by_falling = (-0.5_f64).exp();
    let phase_left_by_t2 = (-1.0_f64).exp();

    let after_falling = count_key(program, "1", &only_falling);
    let after_t2 = count_key(program, "1", &only_phase);

    assert!(
        is_near(after_falling, (1.0 - phase_left_by_falling) / 2.0),
        "{after_falling}"
    );
    assert!(
        is_near(after_t2, (1.0 - phase_left_by_t2) / 2.0),
        "{after_t2}"
    );
}

#[test]
fn a_gate_that_takes_time_lets_its_qubits_relax() {
    let noise = NoiseModel {
        relaxation: Some(Relaxation {
            gate_seconds: 1.0,
            ..FAST_DECAY
        }),
        ..NoiseModel::default()
    };

    let counts = count_with_noise("qubit q; bit c; x q; c = measure q;", 20, 1, &noise);

    assert_eq!(list(&counts), [("0", 20)]);
}

#[test]
fn a_program_that_reads_what_it_measures_acts_on_what_was_read() {
    let program = "qubit q; bit c; c = measure q; if (c) { x q; } c = measure q;";
    let noise = NoiseModel {
        readout_0_as_1: 1.0,
        ..NoiseModel::default()
    };

    let counts = count_with_noise(program, 20, 1, &noise);

    assert_eq!(list(&counts), [("1", 20)]);
}

#[test]
fn a_seed_counts_the_same_with_noise() {
    let program = "qubit[2] q; bit[2] c; h q[0]; cx q[0], q[1]; c = measure q;";
    let noise = NoiseModel {
        depolarizing: 0.05,
        depolarizing_two_qubit: 0.1,
        readout_1_as_0: 0.02,
        relaxation: Some(Relaxation {
            gate_seconds: 0.05 * MICROSECOND,
            ..FAST_DECAY
        }),
        ..NoiseModel::default()
    };

    let first = count_with_noise(program, 500, 9, &noise);
    let second = count_with_noise(program, 500, 9, &noise);

    assert_eq!(first, second);
    assert_eq!(first.len(), 4);
}

#[test]
fn noise_that_is_no_chance_or_no_time_is_refused() {
    let relaxing = |relaxation| NoiseModel {
        relaxation: Some(relaxation),
        ..NoiseModel::default()
    };
    let cases = [
        (
            NoiseModel {
                bit_flip: 1.5,
                ..NoiseModel::default()
            },
            "the chance of a bit flip is from 0 to 1, and not 1.5",
        ),
        (
            NoiseModel {
                readout_1_as_0: f64::NAN,
                ..NoiseModel::default()
            },
            "the chance of reading a 1 as 0 is from 0 to 1, and not NaN",
        ),
        (
            NoiseModel {
                depolarizing: -0.1,
                ..NoiseModel::default()
            },
            "the chance of depolarizing is from 0 to 1, and not -0.1",
        ),
        (
            relaxing(Relaxation {
                t1: 0.0,
                ..FAST_DECAY
            }),
            "T1 is a time above 0 seconds, and not 0",
        ),
        (
            relaxing(Relaxation {
                t2: 3.0 * MICROSECOND,
                ..FAST_DECAY
            }),
            "T2 is at most twice T1, and 0.000003 is more than twice 0.000001",
        ),
        (
            relaxing(Relaxation {
                gate_seconds: -1.0,
                ..FAST_DECAY
            }),
            "a gate lasts 0 seconds or more, and not -1",
        ),
        (
            get_local(None, &[1, 1], &NoiseModel::default()),
            "noise is for qubit 1 twice",
        ),
        (
            get_local(None, &[], &get_local(None, &[], &NoiseModel::default())),
            "the noise of some gates or qubits has none within it for others",
        ),
    ];
    let program = parse("qubit q; bit c; c = measure q;");

    for (noise, message) in cases {
        let options = SimulationOptions {
            noise,
            ..SimulationOptions::default()
        };

        let error = simulate(&program, &options).unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput);
        assert_eq!(error.message, message);
    }
}
