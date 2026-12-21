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
    analyse_qubits, analyse_resonators, get_crossing_currents, get_sides_crossed, get_unsettled,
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
    let sweep = Sweep {
        coupler: "c",
        currents: get_currents(),
        points: 31,
        amplitudes: vec![0.01],
    };
    insert_sweep(dataset, &sweep, element, role, frequencies);
}

/// A qubit spectroscopy's sweep: its coupler, its currents, how many frequencies over 6 MHz, and its
/// amplitudes.
struct Sweep {
    coupler: &'static str,
    currents: Vec<f64>,
    points: u32,
    amplitudes: Vec<f64>,
}

/// As `insert_qubit`, over `sweep`; each amplitude has the same spectroscopy.
fn insert_sweep(
    dataset: &mut Dataset,
    sweep: &Sweep,
    element: &str,
    role: &str,
    frequencies: &dyn Fn(f64) -> f64,
) {
    let currents = sweep.currents.clone();
    let step = 6e6 / f64::from(sweep.points - 1);
    let spans: Vec<f64> = (0..sweep.points)
        .map(|index| QUBIT - 3e6 + step * f64::from(index))
        .collect();
    let amplitudes = sweep.amplitudes.len();
    let mut random = StdRng::seed_from_u64(3);
    let normal = Normal::new(0.0, 1e-4).unwrap();
    let (ground, excited) = (Complex64::new(0.002, 0.001), Complex64::new(0.006, -0.002));
    let values = (currents.iter())
        .flat_map(|current| {
            let peak = frequencies(*current);
            let row = spans.iter().map(move |frequency| {
                let detuning = (frequency - peak) / 0.3e6;
                let population = if peak.is_finite() {
                    0.5 / (1.0 + detuning * detuning)
                } else {
                    0.0
                };
                ground + (excited - ground) * population
            });
            let row: Vec<Complex64> = row.collect();
            std::iter::repeat_n(row, amplitudes).flatten()
        })
        .map(|value| value + Complex64::new(normal.sample(&mut random), normal.sample(&mut random)))
        .collect();
    let axis = |values: Vec<f64>| Axis {
        values,
        attributes: BTreeMap::new(),
    };
    dataset.axes.insert("dc_currents".into(), axis(currents));
    dataset.axes.insert(
        format!("spec_amplitudes{element}"),
        axis(sweep.amplitudes.clone()),
    );
    dataset
        .axes
        .insert(format!("spec_frequencies{element}"), axis(spans));
    let attributes = [
        ("coupler", sweep.coupler),
        ("qubit", element),
        ("role", role),
    ]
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
/// it comes back: no crossing is found, and the qubit's peaks up to where it was lost are kept, as the pull
/// that `coupler_dc_spectroscopy` fits.
#[test]
fn a_qubit_pushed_out_of_the_span_keeps_its_peaks() {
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

    let fits = analyse_qubits(&dataset, "c").unwrap();

    assert!(get_list(&fits, "control_qubit_crossing_points").is_empty());
    let currents = get_list(&fits, "control_qubit_currents");
    let frequencies = get_list(&fits, "control_qubit_frequencies");
    assert!(
        !currents.is_empty() && currents.len() == frequencies.len(),
        "{currents:?}"
    );
    assert!(
        frequencies
            .iter()
            .all(|frequency| (frequency - QUBIT).abs() < 3e6),
        "{frequencies:?}"
    );
    assert_eq!(
        get_list(&fits, "target_qubit_currents").len(),
        get_list(&fits, "target_qubit_frequencies").len()
    );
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

/// A sweep of 401 frequencies, finer than tergite-tuner's 71, does not take the drift of a qubit's tails
/// across its median for crossings.
#[test]
fn a_fine_sweep_finds_one_crossing_where_the_qubit_changes_side() {
    let slope = -1e9 / 0.8e-3;
    let sweep = Sweep {
        coupler: "c",
        currents: (0..101)
            .map(|index| 1.0e-3 + 8e-6 * f64::from(index))
            .collect(),
        points: 401,
        amplitudes: vec![0.01],
    };
    let mut dataset = Dataset::default();
    let pulled = |current| {
        let frequency = get_qubit(current, 1.4e-3, slope, 10e6);
        if (frequency - QUBIT).abs() < 3e6 {
            frequency
        } else {
            f64::NAN
        }
    };
    insert_sweep(&mut dataset, &sweep, "c_q1", "control", &pulled);
    insert_sweep(&mut dataset, &sweep, "c_q2", "target", &|_| QUBIT);

    let fits = analyse_qubits(&dataset, "c").unwrap();

    let control = get_list(&fits, "control_qubit_crossing_points");
    assert_eq!(control.len(), 1, "{control:?}");
    assert!((control[0] - 1.4e-3).abs() < 40e-6, "{control:?}");
    assert!(get_list(&fits, "target_qubit_crossing_points").is_empty());
}

/// A spectroscopy of more than one amplitude is refused, not read as one.
#[test]
fn a_qubit_spectroscopy_of_two_amplitudes_is_invalid_input() {
    let sweep = Sweep {
        coupler: "c",
        currents: get_currents(),
        points: 31,
        amplitudes: vec![0.01, 0.02],
    };
    let mut dataset = Dataset::default();
    insert_sweep(&mut dataset, &sweep, "c_q1", "control", &|_| QUBIT);
    insert_sweep(&mut dataset, &sweep, "c_q2", "target", &|_| QUBIT);

    let error = analyse_qubits(&dataset, "c").unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
    assert!(
        error.message.contains("one spectroscopy amplitude"),
        "{error}"
    );
}

/// A coupler and qubits whose names start with the variables' prefix are found.
#[test]
fn names_that_start_with_y_are_found() {
    let sweep = Sweep {
        coupler: "yy",
        currents: get_currents(),
        points: 31,
        amplitudes: vec![0.01],
    };
    let mut dataset = Dataset::default();
    insert_sweep(&mut dataset, &sweep, "yy_yq1", "control", &|_| QUBIT);
    insert_sweep(&mut dataset, &sweep, "yy_yq2", "target", &|_| QUBIT);

    let fits = analyse_qubits(&dataset, "yy").unwrap();

    assert!(get_list(&fits, "control_qubit_crossing_points").is_empty());
}

/// A resonator with no dip at any current fails, rather than stores no crossing.
#[test]
fn a_resonator_with_no_dip_at_any_current_fails() {
    let currents = get_currents();
    let frequencies: Vec<f64> = (0..41)
        .map(|index| 6e9 + 0.1e6 * f64::from(index))
        .collect();
    let mut dataset = Dataset::default();
    let axis = |values: Vec<f64>| Axis {
        values,
        attributes: BTreeMap::new(),
    };
    dataset
        .axes
        .insert("dc_currents".into(), axis(currents.clone()));
    for (element, role) in [("c_q1", "control"), ("c_q2", "target")] {
        dataset.axes.insert(
            format!("ro_frequencies{element}"),
            axis(frequencies.clone()),
        );
        let attributes = [("coupler", "c"), ("qubit", element), ("role", role)]
            .into_iter()
            .map(|(name, value)| (name.to_string(), Value::from(value)))
            .collect();
        let values = vec![Complex64::new(0.01, 0.0); currents.len() * frequencies.len()];
        let variable = Variable {
            axes: vec!["dc_currents".into(), format!("ro_frequencies{element}")],
            values: Values::Complex(values),
            attributes,
        };
        dataset.variables.insert(format!("y{element}"), variable);
    }

    let error = analyse_resonators(&dataset, "c").unwrap_err();

    assert_eq!(error.kind, ErrorKind::AnalysisFailed, "{error}");
    assert!(error.message.contains("no resonator's dip"), "{error}");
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
fn jumps_one_after_another_are_one_crossing_and_jumps_apart_are_two() {
    let currents: Vec<f64> = (0..10).map(f64::from).collect();
    // Two jumps one after another, then two with a current between them that does not jump.
    let frequencies = [5.0, 5.0, 6.0, 7.0, 7.0, 7.0, 6.0, 6.0, 5.0, 5.0];

    assert_eq!(
        get_crossing_currents(&currents, &frequencies, [0.5, 0.1, 10.0]),
        [2.0, 5.5, 7.5]
    );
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
        "spi_module_number = 1\ndac_name = \"dac+1\"",
        "spi_module_number = 1\ndac_name = \"dac01\"",
        "spi_module_number = 1\ndac_name = \"dac0\"\nmax_current = 60e-3",
        "spi_module_number = 1\ndac_name = \"dac0\"\nmax_current = 1e-3\nramp_max_step = 2e-3",
        "spi_module_number = 1\ndac_name = \"dac0\"\nramp_rat = 1e-3",
        "spi_module_number = 1\ndac_name = \"dac0\"\nramp_rate = 0",
        "spi_module_number = 1\ndac_name = \"dac0\"\nmax_current = -1e-3",
        "dac_name = \"dac0\"",
    ] {
        let error = SpiConfig::from_toml(&format!("[c]\n{section}"), "/dev/null").unwrap_err();
        assert_eq!(error.kind, ErrorKind::InvalidInput, "{section}: {error}");
    }
}

/// A search flags the interval of its first pass a crossing is in, and no other: a qubit pushed by 70 MHz
/// squared over its detuning from a coupler sweeping 1 GHz/mA, seen every 0.4 mA of a grid of 0.1 mA, where
/// the analysis looks for jumps of 340 kHz. The push is megahertz across the sweep.
#[test]
fn a_search_flags_the_interval_a_strong_crossing_is_in() {
    let qubit = 4.8e9;
    let coupler = |current: f64| 4.15e9 + 1e12 * current;
    let currents: Vec<f64> = (0..11).map(|step| -2e-3 + 0.4e-3 * step as f64).collect();
    let found: Vec<f64> = (currents.iter())
        .map(|current| qubit + 70e6 * 70e6 / (qubit - coupler(*current)))
        .collect();

    let flagged = get_unsettled(&currents, &found, 340e3, 0.1e-3);

    // The crossing is at 0.65 mA.
    assert_eq!(flagged.len(), 1, "{flagged:?}");
    assert!(
        flagged[0][0] < 0.65e-3 && 0.65e-3 < flagged[0][1],
        "{flagged:?}"
    );
}

/// Two crossings near the coupler's top, between the same two currents, push both the same way: the search
/// flags the interval where the push is largest. Noise below the bound flags nothing.
#[test]
fn a_search_flags_two_crossings_near_the_coupler_s_top_and_not_noise() {
    let qubit = 4.8e9;
    // The coupler's top, 4.805 GHz, at 0.2 mA: it crosses the qubit at 0.1 and 0.3 mA.
    let coupler = |current: f64| 4.805e9 - 0.5e9 * ((current - 0.2e-3) / 1e-3).powi(2);
    let currents: Vec<f64> = (0..11).map(|step| -2e-3 + 0.4e-3 * step as f64).collect();
    let found: Vec<f64> = (currents.iter())
        .map(|current| qubit + 20e6 * 20e6 / (qubit - coupler(*current)))
        .collect();

    let flagged = get_unsettled(&currents, &found, 340e3, 0.1e-3);

    assert_eq!(flagged.len(), 1, "{flagged:?}");
    assert!(
        flagged[0][0] < 0.1e-3 && 0.3e-3 < flagged[0][1],
        "{flagged:?}"
    );
    let mut rng = StdRng::seed_from_u64(1);
    let noise = Normal::new(0.0, 5e3).unwrap();
    let quiet: Vec<f64> = currents
        .iter()
        .map(|_| qubit + noise.sample(&mut rng))
        .collect();
    assert_eq!(
        get_unsettled(&currents, &quiet, 340e3, 0.1e-3),
        Vec::<[f64; 2]>::new()
    );
}

/// A crossing is read only between neighbours of the grid, or with only currents where it is not found
/// between: a change across currents a search did not measure is not one, however large.
#[test]
fn a_crossing_is_read_only_between_neighbours_of_the_grid() {
    let currents = [0.0, 0.1e-3, 0.5e-3, 0.6e-3, 0.7e-3, 0.8e-3];
    let frequencies = [
        5.0e9,
        5.0e9,
        5.0e9 + 1e6,
        5.0e9 + 1e6,
        f64::NAN,
        5.0e9 - 1e6,
    ];

    let crossings = get_sides_crossed(&currents, &frequencies, 340e3, 0.3e-3);
    let jumps = get_crossing_currents(&currents, &frequencies, [340e3, 1e3, 0.3e-3]);

    // 0.1 to 0.5 mA was not measured; 0.6 to 0.8 mA was, 0.7 mA lost.
    assert_eq!(crossings, [0.7e-3]);
    assert_eq!(jumps, [0.7e-3]);
}

/// A frequency not found flags the intervals on either side; neighbours one step apart are never flagged.
#[test]
fn a_search_flags_a_frequency_not_found_and_not_a_finished_interval() {
    let currents = [0.0, 0.4e-3, 0.8e-3, 0.9e-3];
    let found = [5e9, f64::NAN, 5e9, 5e9];

    let flagged = get_unsettled(&currents, &found, 100e3, 0.1e-3);

    assert_eq!(flagged, [[0.0, 0.4e-3], [0.4e-3, 0.8e-3]]);
}
