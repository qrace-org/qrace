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
