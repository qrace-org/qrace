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
//! The coupler nodes' analyses, on data of known crossings, and the SPI configuration.

use std::collections::BTreeMap;

use num_complex::Complex64;
use rand::SeedableRng;
use rand::rngs::StdRng;
use rand_distr::{Distribution, Normal};
use rfqontrol_tuner::fit::{Axis, Dataset, Values, Variable};
use rfqontrol_tuner::nodes::coupler_spectroscopy::{
    analyse_qubits, get_crossing_currents, get_sides_crossed,
};
use rfqontrol_tuner::{ErrorKind, SpiConfig};
use serde_json::Value;

const QUBIT: f64 = 4.0e9;
/// The currents: 11, 80 µA apart, as tergite-tuner's step.
fn get_currents() -> Vec<f64> {
    (0..11)
        .map(|index| 1.0e-3 + 80e-6 * f64::from(index))
        .collect()
}

/// The qubit's frequency where a coupler of `slope` in Hz/A crosses it at `crossing`, coupled by
/// `coupling`: pulled away from the coupler, to the far side past it.
fn get_qubit(current: f64, crossing: f64, slope: f64, coupling: f64) -> f64 {
    let coupler = QUBIT + slope * (current - crossing);
    let detuning = coupler - QUBIT;
    (QUBIT + coupler) / 2.0
        - detuning.signum() * (detuning * detuning / 4.0 + coupling * coupling).sqrt()
}

/// A qubit spectroscopy of each current, 31 frequencies over 6 MHz around `QUBIT`, its peak at
/// `frequencies(current)`: none where that is not finite.
fn insert_qubit(
    dataset: &mut Dataset,
    element: &str,
    role: &str,
    frequencies: &dyn Fn(f64) -> f64,
) {
    let currents = get_currents();
    let spans: Vec<f64> = (0..31)
        .map(|index| QUBIT - 3e6 + 0.2e6 * f64::from(index))
        .collect();
    let mut random = StdRng::seed_from_u64(3);
    let normal = Normal::new(0.0, 1e-4).unwrap();
    let (ground, excited) = (Complex64::new(0.002, 0.001), Complex64::new(0.006, -0.002));
    let values = (currents.iter())
        .flat_map(|current| {
            let peak = frequencies(*current);
            spans.iter().map(move |frequency| {
                let detuning = (frequency - peak) / 0.3e6;
                let population = if peak.is_finite() {
                    0.5 / (1.0 + detuning * detuning)
                } else {
                    0.0
                };
                ground + (excited - ground) * population
            })
        })
        .map(|value| value + Complex64::new(normal.sample(&mut random), normal.sample(&mut random)))
        .collect();
    let axis = |values: Vec<f64>| Axis {
        values,
        attributes: BTreeMap::new(),
    };
    dataset.axes.insert("dc_currents".into(), axis(currents));
    dataset
        .axes
        .insert(format!("spec_amplitudes{element}"), axis(vec![0.01]));
    dataset
        .axes
        .insert(format!("spec_frequencies{element}"), axis(spans));
    let attributes = [("coupler", "c"), ("qubit", element), ("role", role)]
        .into_iter()
        .map(|(name, value)| (name.to_string(), Value::from(value)))
        .collect();
    let variable = Variable {
        axes: vec![
            "dc_currents".into(),
            format!("spec_amplitudes{element}"),
            format!("spec_frequencies{element}"),
        ],
        values: Values::Complex(values),
        attributes,
    };
    dataset.variables.insert(format!("y{element}"), variable);
}

fn get_list(fits: &rfqontrol_tuner::Fits, name: &str) -> Vec<f64> {
    let count = fits[&format!("{name}[]")].value as usize;
    (0..count)
        .map(|index| fits[&format!("{name}[{index}]")].value)
        .collect()
}

/// A weak coupling pulls each qubit by less than tergite-tuner's 2 MHz jump: the side it is pulled to
/// still finds the crossing, and a qubit lost at the crossing itself does not hide it. At 100 MHz a step of
/// the current, the coupler is 50 MHz from the qubit at the currents either side of a crossing between
/// them, and 100 MHz where it is at one.
#[test]
fn a_weakly_coupled_crossing_is_found_where_the_qubit_changes_side() {
    let slope = -100e6 / 80e-6;
    let mut dataset = Dataset::default();
    insert_qubit(&mut dataset, "c_q1", "control", &|current| {
        get_qubit(current, 1.45e-3, slope, 6e6)
    });
    insert_qubit(&mut dataset, "c_q2", "target", &|current| {
        if (current - 1.32e-3).abs() < 1e-6 {
            f64::NAN
        } else {
            get_qubit(current, 1.32e-3, slope, 8e6)
        }
    });

    let fits = analyse_qubits(&dataset, "c").unwrap();

    let control = get_list(&fits, "control_qubit_crossing_points");
    let target = get_list(&fits, "target_qubit_crossing_points");
    assert_eq!(control.len(), 1, "{control:?}");
    assert!((control[0] - 1.44e-3).abs() < 1e-9, "{control:?}");
    assert_eq!(target.len(), 1, "{target:?}");
    assert!((target[0] - 1.32e-3).abs() < 1e-9, "{target:?}");
}

/// A coupling wider than the span pushes the qubit out of it before its crossing, and the sweep ends before
/// it comes back: no crossing is stored, and the analysis says why.
#[test]
fn a_qubit_pushed_out_of_the_span_with_no_crossing_found_fails() {
    let slope = -100e6 / 80e-6;
    let mut dataset = Dataset::default();
    insert_qubit(&mut dataset, "c_q1", "control", &|current| {
        let frequency = get_qubit(current, 1.75e-3, slope, 20e6);
        if (frequency - QUBIT).abs() < 3e6 {
            frequency
        } else {
            f64::NAN
        }
    });
    insert_qubit(&mut dataset, "c_q2", "target", &|_| QUBIT);

    let error = analyse_qubits(&dataset, "c").unwrap_err();

    assert_eq!(error.kind, ErrorKind::AnalysisFailed, "{error}");
    assert!(error.message.contains("c_q1 leaves the span"), "{error}");
}

/// A coupler that never nears a qubit leaves it where it is: no crossing, and no failure.
#[test]
fn a_qubit_the_coupler_does_not_cross_has_no_crossing() {
    let mut dataset = Dataset::default();
    insert_qubit(&mut dataset, "c_q1", "control", &|current| {
        QUBIT + 1e8 * (current - 1.4e-3)
    });
    insert_qubit(&mut dataset, "c_q2", "target", &|_| QUBIT);

    let fits = analyse_qubits(&dataset, "c").unwrap();

    assert!(get_list(&fits, "control_qubit_crossing_points").is_empty());
    assert!(get_list(&fits, "target_qubit_crossing_points").is_empty());
}

/// A dataset without a coupler's two roles is invalid input.
#[test]
fn a_dataset_without_a_role_of_the_coupler_is_invalid_input() {
    let mut dataset = Dataset::default();
    insert_qubit(&mut dataset, "c_q1", "control", &|_| QUBIT);

    let error = analyse_qubits(&dataset, "c").unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
}

#[test]
fn sides_crossed_are_where_the_frequency_passes_its_median_by_more_than_the_threshold() {
    let currents = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
    let frequencies = [10.0, 9.0, f64::NAN, 12.0, 11.5, 11.0, 10.4];

    // From 9 to 12 across the median of 10.7, the gap of the missing frequency between them.
    assert_eq!(get_sides_crossed(&currents, &frequencies, 2.0, 1.0), [2.0]);
    // A smaller step across the median, from 11 to 10.4, counts once the threshold is below it; one within
    // the width of another is the same crossing.
    assert_eq!(
        get_sides_crossed(&currents, &frequencies, 0.5, 1.0),
        [2.0, 5.5]
    );
    assert_eq!(get_sides_crossed(&currents, &frequencies, 0.5, 4.0), [3.75]);
    assert!(get_sides_crossed(&currents, &[f64::NAN; 7], 0.5, 1.0).is_empty());
}

#[test]
fn crossing_currents_are_tergite_tunes_jumps_with_lone_gaps_filled() {
    let currents = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0];
    // A lone gap between two frequencies 0.1 apart is filled; the jump from 5.1 to 7 is a crossing.
    let frequencies = [5.0, f64::NAN, 5.1, 7.0, 7.0, 7.0];

    assert_eq!(
        get_crossing_currents(&currents, &frequencies, [1.0, 0.5, 1.0]),
        [2.5]
    );
    assert!(get_crossing_currents(&currents, &frequencies, [3.0, 0.5, 1.0]).is_empty());
}

#[test]
fn the_spi_configuration_is_tergite_tuners_with_its_ramp_by_default() {
    let text = r#"
[q06_q07]
spi_module_number = 4
dac_name = "dac1"
edge_group = 1

[q07_q08]
spi_module_number = 4
dac_name = "dac2"
ramp_rate = 1e-3
max_current = 2e-3
"#;
    let config = SpiConfig::from_toml(text, "/dev/null").unwrap();

    assert_eq!(config.port, "/dev/null");
    let dac = &config.dacs["q06_q07"];
    assert_eq!((dac.module, dac.dac), (4, 1));
    assert_eq!(
        (dac.ramp_rate, dac.ramp_max_step, dac.max_current),
        (40e-6, 1e-6, 3.1e-3)
    );
    let dac = &config.dacs["q07_q08"];
    assert_eq!((dac.ramp_rate, dac.max_current), (1e-3, 2e-3));
}

#[test]
fn an_spi_configuration_that_cannot_be_used_is_invalid_input() {
    for section in [
        "spi_module_number = 0\ndac_name = \"dac0\"",
        "spi_module_number = 16\ndac_name = \"dac0\"",
        "spi_module_number = 1\ndac_name = \"dac4\"",
        "spi_module_number = 1\ndac_name = \"0\"",
        "spi_module_number = 1\ndac_name = \"dac0\"\nramp_rate = 0",
        "spi_module_number = 1\ndac_name = \"dac0\"\nmax_current = -1e-3",
        "dac_name = \"dac0\"",
    ] {
        let error = SpiConfig::from_toml(&format!("[c]\n{section}"), "/dev/null").unwrap_err();
        assert_eq!(error.kind, ErrorKind::InvalidInput, "{section}: {error}");
    }
}
