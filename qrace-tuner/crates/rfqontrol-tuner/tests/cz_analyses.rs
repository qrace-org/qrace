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
//! The CZ nodes' analyses, on shots of known populations.

use std::collections::BTreeMap;
use std::f64::consts::PI;

use num_complex::Complex64;
use rfqontrol_tuner::ErrorKind;
use rfqontrol_tuner::fit::{Axis, Dataset, Values, Variable};
use rfqontrol_tuner::nodes::cz::{
    analyse_calibration, analyse_chevron, analyse_local_phases, analyse_parametrization, analyse_rb,
};
use serde_json::{Value, json};

const SHOTS: usize = 400;

/// A qubit of coupler `c` over `axes`, after the current, each named for the qubit, and its shots: at each
/// point, `populations(point)` of them in 0, 1 and 2, in that order, read by sectors at 0, 120 and 240
/// degrees. `extra` is laid over its attributes.
fn insert(
    dataset: &mut Dataset,
    element: &str,
    role: &str,
    axes: &[(&str, Vec<f64>)],
    populations: &dyn Fn(&[f64]) -> [f64; 3],
    extra: &Value,
) {
    let axis = |values: Vec<f64>| Axis {
        values,
        attributes: BTreeMap::new(),
    };
    dataset.axes.insert("dc_currents".into(), axis(vec![0.0]));
    let mut names = vec!["dc_currents".to_string()];
    for (name, values) in axes {
        let name = format!("{name}{element}");
        dataset.axes.insert(name.clone(), axis(values.clone()));
        names.push(name);
    }
    let shots_name = format!("shots{element}");
    dataset.axes.insert(
        shots_name.clone(),
        axis((0..SHOTS).map(|shot| shot as f64).collect()),
    );
    names.push(shots_name);
    let states =
        [0.0f64, 120.0, 240.0].map(|degrees| Complex64::from_polar(1.0, degrees.to_radians()));
    let mut values = Vec::new();
    let mut point = vec![0usize; axes.len()];
    loop {
        let coordinates: Vec<f64> = (point.iter().zip(axes))
            .map(|(index, (_, values))| values[*index])
            .collect();
        let shares = populations(&coordinates);
        let counts = [
            (shares[0] * SHOTS as f64).round() as usize,
            (shares[1] * SHOTS as f64).round() as usize,
        ];
        for shot in 0..SHOTS {
            let state = match shot {
                shot if shot < counts[0] => 0,
                shot if shot < counts[0] + counts[1] => 1,
                _ => 2,
            };
            values.push(states[state]);
        }
        let Some(last) = (0..axes.len())
            .rev()
            .find(|axis| point[*axis] + 1 < axes[*axis].1.len())
        else {
            break;
        };
        point[last] += 1;
        point[last + 1..].iter_mut().for_each(|index| *index = 0);
    }
    let mut attributes: BTreeMap<String, Value> = [
        ("coupler", json!("c")),
        ("qubit", json!(element)),
        ("role", json!(role)),
        ("centroid_I", json!(0.0)),
        ("centroid_Q", json!(0.0)),
        ("omega_01", json!(60.0)),
        ("omega_12", json!(180.0)),
        ("omega_20", json!(300.0)),
    ]
    .into_iter()
    .map(|(name, value)| (name.to_string(), value))
    .collect();
    if let Some(extra) = extra.as_object() {
        attributes.extend(extra.clone());
    }
    let variable = Variable {
        axes: names,
        values: Values::Complex(values),
        attributes,
    };
    dataset.variables.insert(format!("y{element}"), variable);
}

/// The share of |11> left after `duration` at `frequency`, of a swap to |20> at 80 MHz whose rate on
/// resonance is 1 / 300 ns.
fn get_left(frequency: f64, duration: f64) -> f64 {
    let (detuning, rate) = (frequency - 80e6, 1.0 / 300e-9);
    let generalised = (detuning * detuning + rate * rate).sqrt();
    1.0 - (rate / generalised).powi(2) * (PI * generalised * duration).sin().powi(2)
}

/// A pair in |11> that leaves for |20> by `left`: the control to 2, the target to 0.
fn insert_swap(dataset: &mut Dataset, axes: &[(&str, Vec<f64>)], left: &dyn Fn(&[f64]) -> f64) {
    let none = Value::Null;
    insert(
        dataset,
        "c_q1",
        "control",
        axes,
        &|point| [0.0, left(point), 1.0 - left(point)],
        &none,
    );
    insert(
        dataset,
        "c_q0",
        "target",
        axes,
        &|point| [1.0 - left(point), left(point), 0.0],
        &none,
    );
}

fn get_list(fits: &rfqontrol_tuner::Fits, name: &str) -> Vec<f64> {
    let count = fits[&format!("{name}[]")].value as usize;
    (0..count)
        .map(|index| fits[&format!("{name}[{index}]")].value)
        .collect()
}

#[test]
fn the_parametrization_takes_the_frequency_and_amplitude_that_take_11_farthest() {
    let frequencies: Vec<f64> = (0..21).map(|index| 70e6 + 1e6 * f64::from(index)).collect();
    let amplitudes = vec![0.1, 0.15, 0.2, 0.25];
    let axes = [
        ("cz_frequencies", frequencies),
        ("cz_amplitudes", amplitudes),
    ];
    let mut dataset = Dataset::default();
    // Half the swap's rate at 0.1, full at 0.15 and beyond, over a fixed 150 ns: on resonance a half swap
    // at 0.1, and a full one from 0.15, its resonance moving up by 2 MHz each 0.05 beyond.
    insert_swap(&mut dataset, &axes, &|point| {
        let shift = (point[1] - 0.15).max(0.0) / 0.05 * 2e6;
        let duration = 150e-9 * (point[1] / 0.15).min(1.0);
        get_left(point[0] - shift, duration)
    });

    let fits = analyse_parametrization(&dataset, "c").unwrap();

    assert_eq!(fits["cz_pulse_frequency"].value, 80e6, "{fits:?}");
    assert_eq!(fits["cz_pulse_amplitude"].value, 0.15, "{fits:?}");

    // A coupler that takes |11> nowhere fails.
    let mut dataset = Dataset::default();
    insert_swap(&mut dataset, &axes, &|_| 1.0);
    let error = analyse_parametrization(&dataset, "c").unwrap_err();
    assert_eq!(error.kind, ErrorKind::AnalysisFailed, "{error}");

    // Amplitudes no pulse plays are refused.
    let axes = [
        ("cz_frequencies", vec![80e6, 81e6]),
        ("cz_amplitudes", vec![-0.2, 0.1]),
    ];
    let mut dataset = Dataset::default();
    insert_swap(&mut dataset, &axes, &|_| 0.0);
    let error = analyse_parametrization(&dataset, "c").unwrap_err();
    assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
}

#[test]
fn the_chevron_finds_the_period_of_each_frequency_that_swaps_far_enough() {
    let frequencies: Vec<f64> = (0..7).map(|index| 77e6 + 1e6 * f64::from(index)).collect();
    let durations: Vec<f64> = (0..50)
        .map(|index| 24e-9 + 8e-9 * f64::from(index))
        .collect();
    let axes = [
        ("cz_frequencies", frequencies.clone()),
        ("cz_durations", durations),
    ];
    let mut dataset = Dataset::default();
    insert_swap(&mut dataset, &axes, &|point| get_left(point[0], point[1]));

    let fits = analyse_chevron(&dataset, "c").unwrap();

    let found = get_list(&fits, "cz_working_frequencies");
    let periods = get_list(&fits, "cz_working_durations");
    assert!(found.contains(&80e6), "{found:?}");
    for (frequency, period) in found.iter().zip(&periods) {
        let detuning = frequency - 80e6;
        let expected = 1.0 / (detuning * detuning + (1.0 / 300e-9_f64).powi(2)).sqrt();
        assert!(
            (period - expected).abs() < 12e-9,
            "{frequency}: {period} against {expected}"
        );
        assert_eq!((period * 1e9).round() % 4.0, 0.0, "{period}");
    }
    // Far off resonance the swing is below tergite-tuner's 0.3, so those frequencies are not working points.
    assert!(!found.contains(&77e6) || periods.len() == frequencies.len());

    let mut dataset = Dataset::default();
    insert_swap(&mut dataset, &axes, &|_| 1.0);
    let error = analyse_chevron(&dataset, "c").unwrap_err();
    assert_eq!(error.kind, ErrorKind::AnalysisFailed, "{error}");
}

/// The target's fringe at `phase` degrees, turned by `turn` degrees: its share of 1.
fn get_fringe(phase: f64, turn: f64) -> [f64; 3] {
    let one = 0.5 * (1.0 - (phase - turn).to_radians().cos());
    [1.0 - one, one, 0.0]
}

#[test]
fn the_calibration_takes_the_working_point_whose_conditional_phase_is_nearest_180_degrees() {
    let conditional = [100.0, 170.0, 230.0];
    let phases: Vec<f64> = (0..30)
        .map(|index| 420.0 * f64::from(index) / 29.0)
        .collect();
    let axes = [
        ("cz_working_indices", vec![0.0, 1.0, 2.0]),
        ("control_ons", vec![0.0, 1.0]),
        ("ramsey_phases", phases),
    ];
    let state = json!({"coupler_state": {
        "cz_working_frequencies": [79e6, 80e6, 81e6],
        "cz_working_durations": [2.8e-7, 3.0e-7, 2.8e-7],
    }});
    let mut dataset = Dataset::default();
    insert(
        &mut dataset,
        "c_q1",
        "control",
        &axes,
        &|point| {
            let on = point[1];
            [1.0 - on, on, 0.0]
        },
        &state,
    );
    insert(
        &mut dataset,
        "c_q0",
        "target",
        &axes,
        &|point| {
            let local = 30.0;
            get_fringe(point[2], local + point[1] * conditional[point[0] as usize])
        },
        &state,
    );

    let fits = analyse_calibration(&dataset, "c").unwrap();

    assert_eq!(fits["cz_pulse_frequency"].value, 80e6, "{fits:?}");
    assert_eq!(fits["cz_pulse_duration"].value, 3.0e-7, "{fits:?}");
    assert!((fits["cz_phase"].value - 170.0).abs() < 2.0, "{fits:?}");

    // A target that stays in 0 shows no fringe, and no conditional phase.
    let mut dataset = Dataset::default();
    for (element, role) in [("c_q1", "control"), ("c_q0", "target")] {
        insert(
            &mut dataset,
            element,
            role,
            &axes,
            &|_| [1.0, 0.0, 0.0],
            &state,
        );
    }
    let error = analyse_calibration(&dataset, "c").unwrap_err();
    assert_eq!(error.kind, ErrorKind::AnalysisFailed, "{error}");
}

#[test]
fn the_local_phases_are_each_qubits_turn_by_the_pulse_against_a_wait() {
    let phases: Vec<f64> = (0..31)
        .map(|index| 360.0 * f64::from(index) / 30.0)
        .collect();
    let axes = [
        ("swaps", vec![0.0, 1.0]),
        ("gate_modes", vec![0.0, 1.0]),
        ("local_phases", phases),
    ];
    let (control_turn, target_turn) = (-40.0, 75.0);
    let none = Value::Null;
    let mut dataset = Dataset::default();
    // The target's Ramsey with no swap, the control's with one; the other qubit stays in 0.
    insert(
        &mut dataset,
        "c_q1",
        "control",
        &axes,
        &|point| match point[0] {
            0.0 => [1.0, 0.0, 0.0],
            _ => get_fringe(point[2], 10.0 + point[1] * control_turn),
        },
        &none,
    );
    insert(
        &mut dataset,
        "c_q0",
        "target",
        &axes,
        &|point| match point[0] {
            0.0 => get_fringe(point[2], -20.0 + point[1] * target_turn),
            _ => [1.0, 0.0, 0.0],
        },
        &none,
    );

    let fits = analyse_local_phases(&dataset, "c").unwrap();

    assert!(
        (fits["cz_dynamic_control"].value - control_turn).abs() < 2.0,
        "{fits:?}"
    );
    assert!(
        (fits["cz_dynamic_target"].value - target_turn).abs() < 2.0,
        "{fits:?}"
    );

    // Qubits that stay in 0 show no fringe, and no local phase.
    let mut dataset = Dataset::default();
    for (element, role) in [("c_q1", "control"), ("c_q0", "target")] {
        insert(
            &mut dataset,
            element,
            role,
            &axes,
            &|_| [1.0, 0.0, 0.0],
            &none,
        );
    }
    let error = analyse_local_phases(&dataset, "c").unwrap_err();
    assert_eq!(error.kind, ErrorKind::AnalysisFailed, "{error}");
    assert!(error.message.contains("no fringe"), "{error}");
}

#[test]
fn rb_gives_the_czs_fidelity_from_the_decays_with_and_without_it() {
    let lengths = vec![0.0, 1.0, 2.0, 4.0, 8.0, 16.0, 32.0];
    let (p, interleaved_p): (f64, f64) = (0.97, 0.94);
    let axes = [
        ("seeds", vec![0.0, 1.0]),
        ("interleaved_cliffords", vec![-1.0, 4368.0]),
        ("number_of_cliffords", lengths),
    ];
    let none = Value::Null;
    // Each qubit in 0 for the square root of the pair's share in 00, their readouts taken as one: a shot
    // finds the control in 0 for the first of its shots, and the target for the same ones.
    let both = move |point: &[f64]| {
        let decay = if point[1] < 0.0 { p } else { interleaved_p };
        0.25 + 0.75 * decay.powf(point[2])
    };
    let mut dataset = Dataset::default();
    insert(
        &mut dataset,
        "c_q1",
        "control",
        &axes,
        &|point| [both(point), 1.0 - both(point), 0.0],
        &none,
    );
    insert(
        &mut dataset,
        "c_q0",
        "target",
        &axes,
        &|point| [both(point), 1.0 - both(point), 0.0],
        &none,
    );

    let fits = analyse_rb(&dataset, "c").unwrap();

    let expected = 0.25 + 0.75 * interleaved_p / p;
    assert!(
        (fits["cz_fidelity"].value - expected).abs() < 0.005,
        "{fits:?}"
    );
    assert!((fits["p"].value - p).abs() < 0.005, "{fits:?}");
}
