// This code is part of rfqontrol-tuner.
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
//! The analyses of the qubit nodes, on made-up data.

use std::collections::BTreeMap;

use num_complex::Complex64;
use rand::SeedableRng;
use rand::rngs::StdRng;
use rand_distr::{Distribution, Normal};
use rfqontrol_tuner::fit::models::oscillation;
use rfqontrol_tuner::fit::{Axis, Dataset, Values, Variable};
use rfqontrol_tuner::{ErrorKind, nodes};

/// A dataset of one qubit, `q0`, over `axes`, of `values` and normal noise in I and in Q.
fn get_dataset(axes: &[(&str, Vec<f64>)], values: Vec<Complex64>, noise: f64) -> Dataset {
    let mut random = StdRng::seed_from_u64(2);
    let normal = Normal::new(0.0, noise).unwrap();
    let values = (values.into_iter())
        .map(|value| value + Complex64::new(normal.sample(&mut random), normal.sample(&mut random)))
        .collect();
    let mut dataset = Dataset::default();
    for (name, points) in axes {
        let axis = Axis {
            values: points.clone(),
            attributes: BTreeMap::new(),
        };
        dataset.axes.insert(format!("{name}q0"), axis);
    }
    let axes = axes.iter().map(|(name, _)| format!("{name}q0")).collect();
    let variable = Variable {
        axes,
        values: Values::Complex(values),
        attributes: BTreeMap::new(),
    };
    dataset.variables.insert("yq0".into(), variable);
    dataset
}

/// A readout that moves from `ground` towards `excited` by `population`.
fn get_readout(population: f64) -> Complex64 {
    let (ground, excited) = (Complex64::new(0.002, 0.001), Complex64::new(0.006, -0.002));
    ground + (excited - ground) * population
}

fn get_spectroscopy(centre: f64, noise: f64) -> Dataset {
    let amplitudes = vec![0.002, 0.005, 0.01];
    let frequencies: Vec<f64> = (0..71)
        .map(|index| 4.797e9 + 6e6 * f64::from(index) / 70.0)
        .collect();
    let values = (amplitudes.iter())
        .flat_map(|amplitude| {
            let width = 60e6 * amplitude;
            frequencies.iter().map(move |frequency| {
                let detuning = (frequency - centre) / width;
                get_readout(0.5 / (1.0 + detuning * detuning))
            })
        })
        .collect();
    get_dataset(
        &[
            ("spec_amplitudes", amplitudes),
            ("spec_frequencies", frequencies),
        ],
        values,
        noise,
    )
}

#[test]
fn qubit_spectroscopy_finds_the_peak_between_its_points() {
    let fits = nodes::analyse(
        "qubit_01_spectroscopy",
        &get_spectroscopy(4.80003e9, 1e-4),
        "q0",
    )
    .unwrap();

    assert!(
        (fits["frequency"].value - 4.80003e9).abs() < 20e3,
        "{}",
        fits["frequency"].value
    );
    assert!([0.002, 0.005, 0.01].contains(&fits["amplitude"].value));
}

#[test]
fn qubit_spectroscopy_with_no_peak_or_one_at_its_end_fails() {
    for (centre, noise) in [
        (4.8e9, 0.05),
        (4.797e9, 1e-4),
        (4.7964e9, 1e-4),
        (4.8037e9, 1e-4),
        (4.79e9, 1e-4),
    ] {
        let error = nodes::analyse(
            "qubit_01_spectroscopy",
            &get_spectroscopy(centre, noise),
            "q0",
        )
        .unwrap_err();

        assert_eq!(
            error.kind,
            ErrorKind::AnalysisFailed,
            "{centre} {noise}: {}",
            error.message
        );
    }
}

fn get_rabi(amp180: f64, noise: f64) -> Dataset {
    let amplitudes: Vec<f64> = (0..61)
        .map(|index| 0.002 + 0.898 * f64::from(index) / 60.0)
        .collect();
    let values = (amplitudes.iter())
        .map(|amplitude| {
            get_readout((1.0 - (std::f64::consts::PI * amplitude / amp180).cos()) / 2.0)
        })
        .collect();
    get_dataset(&[("mw_amplitudes", amplitudes)], values, noise)
}

#[test]
fn rabi_oscillations_find_the_pi_amplitude() {
    for amp180 in [0.08, 0.35, 0.8] {
        let fits = nodes::analyse("rabi_oscillations", &get_rabi(amp180, 1e-4), "q0").unwrap();

        let fit = fits["amp180"];
        assert!(
            (fit.value - amp180).abs() < 4.0 * fit.error.unwrap(),
            "{amp180}: {fit:?}"
        );
    }
}

#[test]
fn rabi_oscillations_in_noise_or_beyond_the_sweep_fail() {
    for (amp180, noise) in [(0.35, 0.05), (3.0, 1e-4)] {
        let error =
            nodes::analyse("rabi_oscillations", &get_rabi(amp180, noise), "q0").unwrap_err();

        assert_eq!(
            error.kind,
            ErrorKind::AnalysisFailed,
            "{amp180} {noise}: {}",
            error.message
        );
    }
}

fn get_ramsey(qubit: f64, noise: f64, t2: f64) -> Dataset {
    let frequencies: Vec<f64> = [-2.1e6, -1.3e6, -0.5e6, 0.3e6, 1.1e6, 1.9e6]
        .iter()
        .map(|detuning| 4.8e9 + detuning)
        .collect();
    let delays: Vec<f64> = (0..22)
        .map(|index| 4e-9 + 96e-9 * f64::from(index))
        .collect();
    let values = (frequencies.iter())
        .flat_map(|frequency| {
            let parameters = [0.5, (frequency - qubit).abs(), 0.0, 0.5, t2];
            delays.iter().map(move |&delay| {
                get_readout(oscillation::get_decaying_cosine(delay, &parameters))
            })
        })
        .collect();
    get_dataset(
        &[
            ("ramsey_frequencies", frequencies),
            ("ramsey_delays", delays),
        ],
        values,
        noise,
    )
}

#[test]
fn ramsey_fringes_vanish_at_the_qubit_frequency() {
    for qubit in [4.79977e9, 4.8e9, 4.80142e9] {
        let fits =
            nodes::analyse("ramsey_correction", &get_ramsey(qubit, 1e-5, 20e-6), "q0").unwrap();

        let fit = fits["frequency"];
        assert!((fit.value - qubit).abs() < 5e3, "{qubit}: {fit:?}");
    }
}

#[test]
fn ramsey_fringes_in_noise_fail() {
    let error =
        nodes::analyse("ramsey_correction", &get_ramsey(4.8e9, 0.05, 20e-6), "q0").unwrap_err();

    assert_eq!(error.kind, ErrorKind::AnalysisFailed, "{}", error.message);
}

#[test]
fn a_target_runs_after_the_nodes_it_depends_on() {
    let order: Vec<&str> = (nodes::get_ancestors("ramsey_correction").unwrap().iter())
        .map(|node| node.name)
        .collect();

    assert_eq!(
        order,
        [
            "resonator_spectroscopy",
            "qubit_01_spectroscopy",
            "rabi_oscillations",
            "ramsey_correction"
        ]
    );
}

#[test]
fn ramsey_fringes_over_no_delays_are_invalid_input() {
    let dataset = get_dataset(
        &[
            ("ramsey_frequencies", vec![4.8e9, 4.801e9, 4.802e9]),
            ("ramsey_delays", vec![]),
        ],
        vec![],
        0.0,
    );

    let error = nodes::analyse("ramsey_correction", &dataset, "q0").unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
}

/// tergite-tuner's T1 delays, from 8 ns to 360 µs.
fn get_t1(t1: f64, noise: f64) -> Dataset {
    let delays: Vec<f64> = [
        0.0, 1.0, 2.0, 4.0, 8.0, 15.0, 25.0, 40.0, 60.0, 90.0, 140.0, 200.0, 280.0, 360.0,
    ]
    .iter()
    .map(|microseconds| 8e-9 + microseconds * 1e-6)
    .collect();
    let values = delays
        .iter()
        .map(|delay| get_readout((-delay / t1).exp()))
        .collect();
    get_dataset(&[("delays", delays)], values, noise)
}

#[test]
fn t1_finds_the_decay_time_in_microseconds() {
    let fits = nodes::t1::analyse(&get_t1(40e-6, 2e-4), "q0").unwrap();

    let time = fits["time"];
    assert!(
        (time.value - 40.0).abs() < 4.0 * time.error.unwrap(),
        "{time:?}"
    );
}

#[test]
fn t1_beyond_the_sweep_or_in_noise_fails() {
    for (t1, noise) in [(3e-3, 2e-4), (40e-6, 0.05)] {
        let error = nodes::t1::analyse(&get_t1(t1, noise), "q0").unwrap_err();

        assert_eq!(
            error.kind,
            ErrorKind::AnalysisFailed,
            "{t1} {noise}: {error}"
        );
    }
}

#[test]
fn delays_off_the_nanosecond_grid_or_too_few_are_invalid_input() {
    let device = rfqontrol_tuner::DeviceConfig::default();
    for (node, delays) in [
        (&nodes::t1::NODE, vec![1.5e-9; 1]),
        (
            &nodes::t2_echo::NODE,
            (1..=20)
                .map(|index| f64::from(index) * 1e-6 + 1e-9)
                .collect(),
        ),
        (
            &nodes::t1::NODE,
            (1..=20)
                .map(|index| f64::from(index) * 1e-6 + 0.5e-9)
                .collect(),
        ),
    ] {
        let record =
            serde_json::json!({"t1_time": 40.0, "clock_freqs": {"f01": 4e9}, "delays": delays});
        let record = record.as_object().unwrap().clone().into_iter().collect();

        let error = (node.get_points)("q0", &record, &device).unwrap_err();

        assert_eq!(
            error.kind,
            ErrorKind::InvalidInput,
            "{}: {error}",
            node.name
        );
    }
}

#[test]
fn ramsey_fringes_that_do_not_decay_over_the_delays_give_the_frequency() {
    let fits =
        nodes::analyse("ramsey_correction", &get_ramsey(4.80142e9, 1e-5, 1.0), "q0").unwrap();

    let fit = fits["frequency"];
    assert!((fit.value - 4.80142e9).abs() < 5e3, "{fit:?}");
}

/// Repeated groups of pulses about a right value, `best`: each group turns the qubit by `rate` times the
/// swept value's distance from it, so that `n` groups leave the excited state's population at
/// `sin²(n rate (x - best) / 2)`. Row 0, no groups, is the ground state.
fn get_repeated(sweep: &str, best: f64, rate: f64, first: f64, last: f64) -> Dataset {
    let repetitions = vec![0.0, 1.0, 7.0, 13.0];
    let points: Vec<f64> = (0..40)
        .map(|index| first + (last - first) * f64::from(index) / 39.0)
        .collect();
    let values = (repetitions.iter())
        .flat_map(|count| {
            points
                .iter()
                .map(move |point| get_readout((count * rate * (point - best) / 2.0).sin().powi(2)))
        })
        .collect();
    get_dataset(
        &[("X_repetitions", repetitions), (sweep, points)],
        values,
        5e-5,
    )
}

#[test]
fn motzoi_and_n_rabi_find_where_repeated_pulses_leave_the_ground_state() {
    for best in [-0.21, -0.05, 0.04] {
        let dataset = get_repeated("mw_motzois", best, 2.0, -0.4, 0.1);
        let fits = nodes::analyse("motzoi_parameter", &dataset, "q0").unwrap();
        let found = fits["motzoi"].value;
        assert!((found - best).abs() < 0.01, "{best}: {found}");
    }
    // A pi pulse's amplitude off by δ turns the qubit 2π δ / 0.52 further each pair.
    let dataset = get_repeated("mw_amplitudes", 0.52, 24.0, 0.49, 0.55);
    let fits = nodes::analyse("n_rabi_oscillations", &dataset, "q0").unwrap();
    let found = fits["amp180"].value;
    assert!((found - 0.52).abs() < 0.002, "{found}");
}

#[test]
fn readouts_that_agree_away_from_the_ground_state_are_not_taken() {
    // 13 groups turn the qubit 2π further than 1 and 7 at -0.05 + 2π/6: all three agree there, excited.
    let dataset = get_repeated("mw_motzois", -0.05, 15.0, -0.4, 0.1);
    let fits = nodes::analyse("motzoi_parameter", &dataset, "q0").unwrap();
    let found = fits["motzoi"].value;
    assert!((found + 0.05).abs() < 0.005, "{found}");
}

#[test]
fn a_sweep_that_does_not_reach_the_value_or_changes_nothing_fails() {
    let beyond = get_repeated("mw_motzois", 0.3, 1.0, -0.4, 0.1);
    let flat = get_repeated("mw_motzois", -0.05, 0.0, -0.4, 0.1);
    for dataset in [beyond, flat] {
        let error = nodes::analyse("motzoi_parameter", &dataset, "q0").unwrap_err();
        assert_eq!(error.kind, ErrorKind::AnalysisFailed, "{error}");
    }
    let mut no_ground = get_repeated("mw_motzois", -0.05, 2.0, -0.4, 0.1);
    no_ground.axes.get_mut("X_repetitionsq0").unwrap().values[0] = 1.0;
    let error = nodes::analyse("motzoi_parameter", &no_ground, "q0").unwrap_err();
    assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
}

/// The 21 pairs of all_xy and its two calibration points, with every pulse's turn `1 + error` times
/// what it should be, from the populations its pairs give.
fn get_all_xy(error: f64) -> Dataset {
    // The pairs as (theta, phi) in degrees, as tergite-tuner's.
    let pairs: [[(f64, f64); 2]; 21] = [
        [(0.0, 0.0), (0.0, 0.0)],
        [(180.0, 0.0), (180.0, 0.0)],
        [(180.0, 90.0), (180.0, 90.0)],
        [(180.0, 0.0), (180.0, 90.0)],
        [(180.0, 90.0), (180.0, 0.0)],
        [(90.0, 0.0), (0.0, 0.0)],
        [(90.0, 90.0), (0.0, 0.0)],
        [(90.0, 0.0), (90.0, 90.0)],
        [(90.0, 90.0), (90.0, 0.0)],
        [(90.0, 0.0), (180.0, 90.0)],
        [(90.0, 90.0), (180.0, 0.0)],
        [(180.0, 0.0), (90.0, 90.0)],
        [(180.0, 90.0), (90.0, 0.0)],
        [(90.0, 0.0), (180.0, 0.0)],
        [(180.0, 0.0), (90.0, 0.0)],
        [(90.0, 90.0), (180.0, 90.0)],
        [(180.0, 90.0), (90.0, 90.0)],
        [(180.0, 0.0), (0.0, 0.0)],
        [(180.0, 90.0), (0.0, 0.0)],
        [(90.0, 0.0), (90.0, 0.0)],
        [(90.0, 90.0), (90.0, 90.0)],
    ];
    // The Bloch vector, turned by each pulse about its axis in the equator.
    let turn = |vector: [f64; 3], (theta, phi): (f64, f64)| {
        let (theta, phi) = (theta.to_radians() * (1.0 + error), phi.to_radians());
        let axis = [phi.cos(), phi.sin(), 0.0];
        let dot: f64 = (0..3).map(|i| axis[i] * vector[i]).sum();
        let cross = [
            axis[1] * vector[2] - axis[2] * vector[1],
            axis[2] * vector[0] - axis[0] * vector[2],
            axis[0] * vector[1] - axis[1] * vector[0],
        ];
        let (cos, sin) = (theta.cos(), theta.sin());
        [0, 1, 2].map(|i| vector[i] * cos + cross[i] * sin + axis[i] * dot * (1.0 - cos))
    };
    let mut values: Vec<Complex64> = (pairs.iter())
        .map(|pair| {
            let vector = pair
                .iter()
                .fold([0.0, 0.0, 1.0], |vector, &pulse| turn(vector, pulse));
            get_readout((1.0 - vector[2]) / 2.0)
        })
        .collect();
    values.extend([get_readout(0.0), get_readout(1.0)]);
    get_dataset(
        &[("XY_pairs", (0..23).map(f64::from).collect())],
        values,
        2e-5,
    )
}

#[test]
fn all_xy_measures_how_far_the_gates_are_from_right() {
    let right = nodes::analyse("all_xy", &get_all_xy(0.0), "q0").unwrap();
    let off = nodes::analyse("all_xy", &get_all_xy(0.1), "q0").unwrap();

    let (right, off) = (right["all_xy_error"], off["all_xy_error"]);
    assert!(right.value < 0.01, "{right:?}");
    assert!(off.value > 5.0 * right.value && off.value > 0.03, "{off:?}");
    assert!(right.error.is_some());

    let mut short = get_all_xy(0.0);
    short.axes.get_mut("XY_pairsq0").unwrap().values.pop();
    let error = nodes::analyse("all_xy", &short, "q0").unwrap_err();
    assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
}

#[test]
fn repeated_pulse_nodes_measure_the_ground_state_first_and_refuse_bad_settings() {
    let device = rfqontrol_tuner::DeviceConfig::default();
    let get_record = |settings: serde_json::Value| {
        let mut record = serde_json::json!({"rxy": {"amp180": 0.5}});
        for (key, value) in settings.as_object().unwrap() {
            record[key] = value.clone();
        }
        record.as_object().unwrap().clone().into_iter().collect()
    };

    let points = (nodes::motzoi_parameter::NODE.get_points)(
        "q0",
        &get_record(serde_json::json!({})),
        &device,
    )
    .unwrap();
    assert_eq!(points[0], [0.0, 1.0, 7.0, 13.0]);
    assert_eq!(points[1].len(), 40);
    assert!((points[1][0] + 0.4).abs() < 1e-12 && (points[1][39] - 0.1).abs() < 1e-12);
    let points = (nodes::n_rabi_oscillations::NODE.get_points)(
        "q0",
        &get_record(serde_json::json!({})),
        &device,
    )
    .unwrap();
    assert_eq!(points[0], [0.0, 1.0, 7.0, 13.0, 19.0]);
    assert!((points[1][0] - 0.47).abs() < 1e-12 && (points[1][29] - 0.53).abs() < 1e-12);

    for (node, settings) in [
        (
            &nodes::motzoi_parameter::NODE,
            serde_json::json!({"x_repetitions": [7, 1]}),
        ),
        (
            &nodes::motzoi_parameter::NODE,
            serde_json::json!({"x_repetitions": [1]}),
        ),
        (
            &nodes::motzoi_parameter::NODE,
            serde_json::json!({"x_repetitions": [1, 2.5]}),
        ),
        (
            &nodes::motzoi_parameter::NODE,
            serde_json::json!({"x_repetitions": [1, 51]}),
        ),
        (
            &nodes::motzoi_parameter::NODE,
            serde_json::json!({"motzoi_min": 0.1, "motzoi_max": -0.4}),
        ),
        (
            &nodes::n_rabi_oscillations::NODE,
            serde_json::json!({"amplitude_span": 0.0}),
        ),
        (
            &nodes::n_rabi_oscillations::NODE,
            serde_json::json!({"amplitude_span": 0.5, "rxy": {"amp180": 0.9}}),
        ),
    ] {
        let error = (node.get_points)("q0", &get_record(settings.clone()), &device).unwrap_err();
        assert_eq!(
            error.kind,
            ErrorKind::InvalidInput,
            "{} {settings}: {error}",
            node.name
        );
    }
}

#[test]
fn punchout_with_no_resonator_to_fit_fails() {
    let amplitudes = vec![0.02, 0.1, 0.18];
    let frequencies: Vec<f64> = (0..41)
        .map(|index| 6.5e9 + 1e5 * f64::from(index))
        .collect();
    let values = vec![Complex64::new(0.001, 0.0); amplitudes.len() * frequencies.len()];
    let dataset = get_dataset(
        &[
            ("ro_amplitudes", amplitudes),
            ("ro_frequencies", frequencies),
        ],
        values,
        1e-4,
    );

    let error = nodes::analyse("punchout", &dataset, "q0").unwrap_err();

    assert_eq!(error.kind, ErrorKind::AnalysisFailed, "{error}");
}

/// The resonator's response to the qubit in each state, over `frequencies`: dips of one linewidth whose
/// centres are `shift` apart, around 6.5 GHz.
fn get_two_states(frequencies: &[f64], shift: f64) -> Vec<Complex64> {
    let linewidth = 4e5;
    [6.5e9, 6.5e9 - shift]
        .iter()
        .flat_map(|centre| {
            frequencies.iter().map(move |frequency| {
                let detuning = 2.0 * (frequency - centre) / linewidth;
                Complex64::new(0.01, 0.0) * (1.0 - 0.8 / Complex64::new(1.0, detuning))
            })
        })
        .collect()
}

#[test]
fn the_readout_frequency_is_where_the_states_lie_furthest_apart() {
    let frequencies: Vec<f64> = (0..41)
        .map(|index| 6.498e9 + 1e5 * f64::from(index))
        .collect();
    let get = |frequencies: &[f64], shift| {
        let axes = [
            ("qubit_states", vec![0.0, 1.0]),
            ("ro_opt_frequencies", frequencies.to_vec()),
        ];
        let dataset = get_dataset(&axes, get_two_states(frequencies, shift), 1e-5);
        nodes::analyse("ro_frequency_two_state_optimization", &dataset, "q0")
    };

    // Dips less than a linewidth apart lie furthest apart halfway between them; dips further apart, at
    // either dip.
    let found = get(&frequencies, 3e5).unwrap()["frequency"].value;
    assert!((found - 6.49985e9).abs() < 2e4, "{found}");
    let found = get(&frequencies, 1.5e6).unwrap()["frequency"].value;
    let nearest = (found - 6.5e9).abs().min((found - 6.4985e9).abs());
    assert!(nearest < 5e4, "{found}");

    let above: Vec<f64> = (0..41)
        .map(|index| 6.5005e9 + 1e5 * f64::from(index))
        .collect();
    let error = get(&above, 3e5).unwrap_err();
    assert_eq!(error.kind, ErrorKind::AnalysisFailed, "{error}");
}

/// Shots of each state at each amplitude: two blobs of `spread` around their means, which lie further
/// apart the higher the amplitude, but for the highest, which `amplitudes` takes to drive the resonator
/// so hard that the states agree.
fn get_shots(amplitudes: &[f64], shots: usize, spread: f64) -> Dataset {
    let highest = amplitudes.len() - 1;
    let values = (amplitudes.iter().enumerate())
        .flat_map(|(index, amplitude)| {
            let separation = if index == highest { 0.0 } else { *amplitude };
            [
                Complex64::new(0.0, 0.0),
                Complex64::new(separation, separation / 2.0),
            ]
            .into_iter()
            .flat_map(move |mean| std::iter::repeat_n(mean, shots))
        })
        .collect();
    get_dataset(
        &[
            ("ro_amplitudes", amplitudes.to_vec()),
            ("qubit_states", vec![0.0, 1.0]),
            ("ro_frequencies", vec![6.5e9]),
            ("shots", (0..shots).map(|shot| shot as f64).collect()),
        ],
        values,
        spread,
    )
}

#[test]
fn the_readout_amplitude_is_the_one_whose_shots_are_told_apart_best() {
    let amplitudes = [0.002, 0.004, 0.006, 0.008];
    let dataset = get_shots(&amplitudes, 500, 0.002);

    let fits = nodes::analyse("ro_amplitude_two_state_optimization", &dataset, "q0").unwrap();

    let value = |name: &str| fits[name].value;
    assert_eq!(value("pulse_amp"), 0.006);
    assert!(
        value("fidelity") > 0.85 && value("fidelity") < 1.0,
        "{fits:?}"
    );
    // State 1 lies along (2, 1), so turned by -atan(1/2) it lies along I, above the threshold: half way
    // between the two, where both states are equally likely.
    let rotation = value("acq_rotation");
    let expected = 360.0 - 0.5f64.atan().to_degrees();
    assert!(
        (rotation - expected).abs() < 3.0,
        "{rotation} against {expected}"
    );
    let threshold = value("acq_threshold");
    let halfway = Complex64::new(0.006, 0.003).norm() / 2.0;
    assert!(
        (threshold - halfway).abs() < 0.1 * halfway,
        "{threshold} against {halfway}"
    );
    // The stored discriminant reads a shot as the rotation and threshold do.
    let (a, b, c) = (
        value("lda_coef_0"),
        value("lda_coef_1"),
        value("lda_intercept"),
    );
    let turn = Complex64::from_polar(1.0, -rotation.to_radians());
    for shot in [
        Complex64::new(0.001, 0.0),
        Complex64::new(0.004, 0.003),
        Complex64::new(0.0, -0.002),
    ] {
        let by_line = a * shot.re + b * shot.im + c > 0.0;
        let by_threshold = (shot * turn.conj()).re > threshold;
        assert_eq!(by_line, by_threshold, "{shot}");
    }
}

#[test]
fn of_amplitudes_that_tell_the_states_apart_as_well_the_lowest_is_taken() {
    // Shots of little spread: every amplitude but the highest tells every shot apart.
    let dataset = get_shots(&[0.002, 0.004, 0.006, 0.008], 200, 1e-5);

    let fits = nodes::analyse("ro_amplitude_two_state_optimization", &dataset, "q0").unwrap();

    assert_eq!(fits["fidelity"].value, 1.0);
    assert_eq!(fits["pulse_amp"].value, 0.002);
}

#[test]
fn a_frequency_sweep_whose_states_read_the_same_or_not_finite_fails() {
    let frequencies: Vec<f64> = (0..41)
        .map(|index| 6.498e9 + 1e5 * f64::from(index))
        .collect();
    let axes = [
        ("qubit_states", vec![0.0, 1.0]),
        ("ro_opt_frequencies", frequencies.clone()),
    ];
    let flat = get_dataset(&axes, vec![Complex64::new(0.001, 0.0); 82], 0.0);
    let mut values = get_two_states(&frequencies, 3e5);
    values[60] = Complex64::new(f64::NAN, 0.0);
    let not_finite = get_dataset(&axes, values, 0.0);
    for dataset in [flat, not_finite] {
        let error =
            nodes::analyse("ro_frequency_two_state_optimization", &dataset, "q0").unwrap_err();
        assert_eq!(error.kind, ErrorKind::AnalysisFailed, "{error}");
    }
}

#[test]
fn shots_of_one_state_alone_are_not_told_apart() {
    let mut dataset = get_shots(&[0.002, 0.004], 100, 0.002);
    let Values::Complex(values) = &mut dataset.variables.get_mut("yq0").unwrap().values else {
        unreachable!()
    };
    values
        .iter_mut()
        .for_each(|value| *value = Complex64::new(0.001, 0.001));

    let error = nodes::analyse("ro_amplitude_two_state_optimization", &dataset, "q0").unwrap_err();

    assert_eq!(error.kind, ErrorKind::AnalysisFailed, "{error}");
}

#[test]
fn a_dataset_over_the_sweeps_in_another_order_or_of_readouts_not_finite_is_refused() {
    let mut dataset = get_all_xy(0.0);
    let Values::Complex(values) = &mut dataset.variables.get_mut("yq0").unwrap().values else {
        unreachable!()
    };
    values[3] = Complex64::new(f64::NAN, 0.0);
    let error = nodes::analyse("all_xy", &dataset, "q0").unwrap_err();
    assert_eq!(error.kind, ErrorKind::AnalysisFailed, "{error}");

    let mut dataset = get_spectroscopy(4.8e9, 1e-5);
    dataset.variables.get_mut("yq0").unwrap().axes.reverse();
    let error = nodes::analyse("qubit_01_spectroscopy", &dataset, "q0").unwrap_err();
    assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
    assert!(error.message.contains("spec_amplitudesq0"), "{error}");
}

/// Shots of states 0, 1 and 2 at each amplitude: blobs of `spread` at the corners of a triangle that grows
/// with the amplitude.
fn get_three_state_shots(amplitudes: &[f64], shots: usize, spread: f64) -> Dataset {
    let values = (amplitudes.iter())
        .flat_map(|amplitude| {
            [
                Complex64::new(0.0, 0.0),
                Complex64::new(*amplitude, 0.0),
                Complex64::new(*amplitude / 2.0, *amplitude),
            ]
            .into_iter()
            .flat_map(move |mean| std::iter::repeat_n(mean, shots))
        })
        .collect();
    get_dataset(
        &[
            ("ro_amplitudes", amplitudes.to_vec()),
            ("qubit_states", vec![0.0, 1.0, 2.0]),
            ("shots", (0..shots).map(|shot| shot as f64).collect()),
        ],
        values,
        spread,
    )
}

#[test]
fn the_three_state_readout_amplitude_is_the_lowest_that_tells_the_states_apart_best() {
    let dataset = get_three_state_shots(&[0.001, 0.003, 0.02, 0.03], 300, 0.0015);

    let fits = nodes::analyse("ro_amplitude_three_state_optimization", &dataset, "q0").unwrap();

    let value = |name: &str| fits[name].value;
    assert_eq!(value("pulse_amp"), 0.02, "{fits:?}");
    assert_eq!(value("fidelity"), 1.0);
    // Of equal blobs the boundaries are the sides' perpendicular bisectors, which meet at the circumcentre.
    let centroid = Complex64::new(value("centroid_I"), value("centroid_Q"));
    let centre = Complex64::new(0.01, 0.02 * 3.0 / 8.0);
    assert!(
        (centroid - centre).norm() < 1e-3,
        "{centroid} against {centre}"
    );
    let omega_01 = value("omega_01");
    assert!((omega_01 - 270.0).abs() < 5.0, "{omega_01}");
    assert_eq!(value("inv_cm_opt"), 0.0);

    // An amplitude whose states read alike is passed over; if all do, the node fails.
    let dataset = get_three_state_shots(&[0.0, 0.02], 300, 0.0015);
    let fits = nodes::analyse("ro_amplitude_three_state_optimization", &dataset, "q0").unwrap();
    assert_eq!(fits["pulse_amp"].value, 0.02);
    let dataset = get_three_state_shots(&[0.0, 0.0], 300, 0.0015);
    let error =
        nodes::analyse("ro_amplitude_three_state_optimization", &dataset, "q0").unwrap_err();
    assert_eq!(error.kind, ErrorKind::AnalysisFailed, "{error}");
}

#[test]
fn three_states_that_read_alike_or_of_too_few_shots_are_not_told_apart() {
    let get_shots = |spread: f64, shots: usize| {
        let dataset = get_three_state_shots(&[0.02], shots, spread);
        // three_state_discrimination's dataset is over states and shots alone.
        let mut variable = dataset.variables["yq0"].clone();
        variable.axes.remove(0);
        let mut dataset = dataset.clone();
        dataset.axes.remove("ro_amplitudesq0");
        dataset.variables.insert("yq0".into(), variable);
        dataset
    };

    let fits = nodes::analyse("three_state_discrimination", &get_shots(0.0015, 300), "q0").unwrap();
    assert_eq!(fits["fidelity"].value, 1.0);

    let error =
        nodes::analyse("three_state_discrimination", &get_shots(1.0, 300), "q0").unwrap_err();
    assert_eq!(error.kind, ErrorKind::AnalysisFailed, "{error}");
    let error =
        nodes::analyse("three_state_discrimination", &get_shots(0.0015, 5), "q0").unwrap_err();
    assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
}

#[test]
fn the_three_state_readout_frequency_weighs_the_states_1_and_2_twice() {
    let frequencies: Vec<f64> = (0..41)
        .map(|index| 6.496e9 + 1e5 * f64::from(index))
        .collect();
    // Dips 0.3 MHz apart at 6.5 GHz, 6.4997 GHz and 6.4994 GHz.
    let mut values = get_two_states(&frequencies, 3e5);
    values.extend(get_two_states(&frequencies, 6e5).split_off(frequencies.len()));
    let axes = [
        ("qubit_states", vec![0.0, 1.0, 2.0]),
        ("ro_opt_frequencies", frequencies),
    ];
    let dataset = get_dataset(&axes, values, 1e-5);

    let fits = nodes::analyse("ro_frequency_three_state_optimization", &dataset, "q0").unwrap();

    let found = fits["frequency"].value;
    assert!((found - 6.4997e9).abs() < 1.5e5, "{found}");
    let error = nodes::analyse("ro_frequency_two_state_optimization", &dataset, "q0").unwrap_err();
    assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
}

/// Shots at the points of states 0, 1 and 2, as many of each as `shares` gives of `count`, and the sectors
/// that read them: 0 at (-1, 0), 1 at (1, 0) and 2 at (0, 1.5).
fn get_state_shots(shares: [f64; 2], count: usize) -> Vec<Complex64> {
    let zeros = (shares[0] * count as f64).round() as usize;
    let twos = (shares[1] * count as f64).round() as usize;
    (0..count)
        .map(|shot| match shot {
            shot if shot < zeros => Complex64::new(-1.0, 0.0),
            shot if shot < zeros + twos => Complex64::new(0.0, 1.5),
            _ => Complex64::new(1.0, 0.0),
        })
        .collect()
}

#[test]
fn randomized_benchmarking_finds_the_decay_of_each_clifford_and_of_the_gate_interleaved() {
    let lengths = [0.0, 50.0, 100.0, 200.0, 400.0, 800.0];
    let (p, interleaved_p, leaking) = (0.995_f64, 0.993_f64, 0.998_f64);
    let count = 20_000;
    let mut values = Vec::new();
    for _seed in 0..2 {
        for decay in [p, interleaved_p] {
            for m in lengths {
                let two = 0.03 - 0.03 * leaking.powf(m);
                values.extend(get_state_shots([0.48 * decay.powf(m) + 0.5, two], count));
            }
        }
    }
    let axes = [
        ("seeds", vec![0.0, 1.0]),
        ("interleaved_cliffords", vec![-1.0, 21.0]),
        ("number_of_cliffords", lengths.to_vec()),
        ("shots", (0..count).map(|shot| shot as f64).collect()),
    ];
    let mut dataset = get_dataset(&axes, values, 1e-3);
    let without = dataset.clone();
    let attributes = &mut dataset.variables.get_mut("yq0").unwrap().attributes;
    for (field, value) in [
        ("centroid_I", 0.0),
        ("centroid_Q", 0.5),
        ("omega_01", 270.0),
        ("omega_12", 45.0),
        ("omega_20", 135.0),
    ] {
        attributes.insert(field.into(), value.into());
    }

    let fits = nodes::analyse("randomized_benchmarking", &dataset, "q0").unwrap();

    let value = |name: &str| fits[name].value;
    assert!((value("p") - p).abs() < 1e-4, "{fits:?}");
    assert!(
        (value("interleaved_p") - interleaved_p).abs() < 1e-4,
        "{fits:?}"
    );
    let fidelity = 1.0 - 0.5 * (1.0 - interleaved_p / p);
    assert!((value("fidelity") - fidelity).abs() < 1e-4, "{fits:?}");
    assert!(
        (value("leakage") - (1.0 - leaking)).abs() < 3e-4,
        "{fits:?}"
    );
    // Its shots are read with the boundaries the dataset keeps, three different ones.
    let error = nodes::analyse("randomized_benchmarking", &without, "q0").unwrap_err();
    assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
    let mut equal = dataset.clone();
    let attributes = &mut equal.variables.get_mut("yq0").unwrap().attributes;
    attributes.insert("omega_12".into(), 270.0.into());
    let error = nodes::analyse("randomized_benchmarking", &equal, "q0").unwrap_err();
    assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
    // A shot that is not finite is no state.
    let mut unread = dataset.clone();
    if let Values::Complex(values) = &mut unread.variables.get_mut("yq0").unwrap().values {
        values[7] = Complex64::new(f64::NAN, 0.0);
    }
    let error = nodes::analyse("randomized_benchmarking", &unread, "q0").unwrap_err();
    assert_eq!(error.kind, ErrorKind::AnalysisFailed, "{error}");
    // The gate interleaved is one of the device file's.
    let mut other = dataset.clone();
    other
        .axes
        .get_mut("interleaved_cliffordsq0")
        .unwrap()
        .values = vec![-1.0, 99.0];
    let error = nodes::analyse("randomized_benchmarking", &other, "q0").unwrap_err();
    assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
}

/// Sequences that end long before the decay does cannot tell its end from its rate: no `p` is stored.
#[test]
fn randomized_benchmarking_fails_where_its_sequences_are_too_short_to_know_the_decay() {
    let lengths = [0.0, 4.0, 8.0, 16.0, 32.0];
    let p = 0.9995_f64;
    let count = 200;
    let mut values = Vec::new();
    for _gate in 0..2 {
        for (index, m) in lengths.iter().enumerate() {
            // A shot or two off the decay, as shot noise leaves it.
            let wobble = [0.0, 0.005, -0.005, 0.01, -0.005][index];
            values.extend(get_state_shots(
                [0.48 * p.powf(*m) + 0.5 + wobble, 0.0],
                count,
            ));
        }
    }
    let axes = [
        ("seeds", vec![0.0]),
        ("interleaved_cliffords", vec![-1.0, 21.0]),
        ("number_of_cliffords", lengths.to_vec()),
        ("shots", (0..count).map(|shot| shot as f64).collect()),
    ];
    let mut dataset = get_dataset(&axes, values, 1e-3);
    let attributes = &mut dataset.variables.get_mut("yq0").unwrap().attributes;
    for (field, value) in [
        ("centroid_I", 0.0),
        ("centroid_Q", 0.5),
        ("omega_01", 270.0),
        ("omega_12", 45.0),
        ("omega_20", 135.0),
    ] {
        attributes.insert(field.into(), value.into());
    }

    let error = nodes::analyse("randomized_benchmarking", &dataset, "q0").unwrap_err();

    assert_eq!(error.kind, ErrorKind::AnalysisFailed, "{error}");
    assert!(error.message.contains("not known"), "{error}");
}

#[test]
fn purity_benchmarking_finds_the_decay_of_the_purity() {
    let lengths = [0.0, 20.0, 50.0, 100.0, 200.0, 400.0];
    let unitarity = 0.99_f64;
    let (ground, excited) = (Complex64::new(0.1, 0.2), Complex64::new(0.4, -0.3));
    let mut values = Vec::new();
    for basis in 0..5 {
        for m in lengths {
            // A Bloch vector along (1, 1, 1) whose purity, its length squared, decays from 0.95 to 0.05.
            let component = ((0.9 * unitarity.powf(m) + 0.05) / 3.0).sqrt();
            let share = (1.0 + component) / 2.0;
            let share = [share, share, share, 0.0, 1.0][basis];
            values.push(ground + share * (excited - ground));
        }
    }
    let axes = [
        ("seeds", vec![0.0]),
        ("bases", vec![0.0, 1.0, 2.0, 3.0, 4.0]),
        ("number_of_cliffords", lengths.to_vec()),
    ];

    let fits = nodes::analyse(
        "purity_benchmarking",
        &get_dataset(&axes, values, 1e-12),
        "q0",
    )
    .unwrap();

    let found = fits["purity_fidelity"].value;
    assert!((found - unitarity).abs() < 1e-6, "{found}");
}

/// A recorded dataset over fewer lengths than a decay is fitted over is refused, as the settings are.
#[test]
fn purity_benchmarking_refuses_a_dataset_over_fewer_than_4_lengths() {
    for count in 1..4 {
        let lengths: Vec<f64> = (0..count).map(|length| f64::from(length) * 10.0).collect();
        let values = (0..5 * count)
            .map(|index| Complex64::new(f64::from(index % 5), 0.0))
            .collect();
        let axes = [
            ("seeds", vec![0.0]),
            ("bases", vec![0.0, 1.0, 2.0, 3.0, 4.0]),
            ("number_of_cliffords", lengths),
        ];

        let error = nodes::analyse(
            "purity_benchmarking",
            &get_dataset(&axes, values, 1e-12),
            "q0",
        )
        .unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{count}: {error}");
    }
}
