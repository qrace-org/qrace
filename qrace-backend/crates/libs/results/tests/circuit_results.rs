// This code is part of qrace
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE.txt file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! The memory of gate-level jobs, from their acquisitions and readouts

use num_complex::Complex64;
use qrace_backend_circuits::{CircuitReadout, Measurement};
use qrace_backend_config::device_parameters::DeviceCalibration;
use qrace_backend_results::{
    Acquisitions, Dataset, MeasLevel, MeasReturn, Memory, QuantumJob, ResultsError,
    apply_linear_discriminator, discriminate_circuit_results, get_circuit_iq_memory,
    get_job_result, read_job_from_hdf5, save_job_in_hdf5,
};
use serde_json::json;

const SHOTS: usize = 3;

/// Measurements, each channel's state, the number of bits and the hex of a shot
type Landing = (&'static [(i64, u64)], &'static [f64], u64, &'static str);

/// An IQ point
fn point(re: f64, im: f64) -> Complex64 {
    Complex64::new(re, im)
}

/// A circuit's readout, its measurements each a qubit and a classical bit
fn readout(name: &str, num_clbits: u64, measurements: &[(i64, u64)]) -> CircuitReadout {
    CircuitReadout {
        name: name.to_owned(),
        num_clbits,
        measurements: measurements
            .iter()
            .map(|&(qubit_id, clbit)| Measurement { qubit_id, clbit })
            .collect(),
    }
}

/// Each channel's acquisitions, a row per shot
fn dataset(channels: &[&[Complex64]]) -> Dataset {
    channels
        .iter()
        .zip(0..)
        .map(|(values, channel)| (channel, Acquisitions::per_shot(values.to_vec())))
        .collect()
}

/// The acquisitions of a channel whose shots are averaged
fn averaged(value: Complex64) -> Acquisitions {
    Acquisitions {
        shape: vec![1],
        values: vec![value],
    }
}

/// A job of these readouts, each with its experiment's acquisitions
fn job(
    meas_level: MeasLevel,
    meas_return: MeasReturn,
    readouts: Vec<CircuitReadout>,
    datasets: Vec<Dataset>,
) -> QuantumJob {
    let results = readouts
        .iter()
        .zip(datasets)
        .zip(1..)
        .map(|((readout, dataset), index)| (format!("{}~{index}", readout.name), dataset))
        .collect();
    QuantumJob {
        tuid: "20260101-000000-000-abcdef".to_owned(),
        meas_return,
        meas_level,
        meas_return_cols: 1,
        n_qubits: 3,
        readouts,
        job_id: Some("job".to_owned()),
        memory_slot_size: 100,
        results,
        shots: None,
    }
}

/// Discriminates each IQ point by its real part: 1 if positive
fn states(_: i64, points: &[Complex64]) -> Result<Vec<u8>, ResultsError> {
    Ok(points
        .iter()
        .map(|point| u8::from(point.re > 0.0))
        .collect())
}

#[test]
fn each_measurement_lands_on_its_clbit() {
    let cases: [Landing; 6] = [
        (&[(12, 0)], &[1.0], 1, "0x1"),
        (&[(13, 0)], &[1.0], 2, "0x1"),
        (&[(12, 1), (13, 0)], &[1.0, 0.0], 2, "0x2"),
        (&[(12, 1), (13, 0)], &[0.0, 1.0], 2, "0x1"),
        (&[(12, 2)], &[1.0], 3, "0x4"),
        (&[(12, 0), (12, 0)], &[1.0, 0.0], 1, "0x0"),
    ];
    for (measurements, states_by_channel, num_clbits, expected) in cases {
        let channels: Vec<Vec<Complex64>> = states_by_channel
            .iter()
            .map(|&state| vec![point(state, 0.0); SHOTS])
            .collect();
        let channels: Vec<&[Complex64]> = channels.iter().map(Vec::as_slice).collect();
        let job = job(
            MeasLevel::Discriminated,
            MeasReturn::Appended,
            vec![readout("test", num_clbits, measurements)],
            vec![dataset(&channels)],
        );

        let got = discriminate_circuit_results(&job, states).unwrap();

        assert_eq!(got, [[expected; SHOTS]], "{measurements:?}");
    }
}

#[test]
fn the_discriminator_gets_each_measurements_qubit() {
    let zeros = [point(0.0, 0.0); SHOTS];
    let job = job(
        MeasLevel::Discriminated,
        MeasReturn::Appended,
        vec![readout("test", 2, &[(14, 1), (12, 0)])],
        vec![dataset(&[&zeros, &zeros])],
    );
    let mut qubit_ids = Vec::new();

    discriminate_circuit_results(&job, |qubit_id, points| {
        qubit_ids.push(qubit_id);
        states(qubit_id, points)
    })
    .unwrap();

    assert_eq!(qubit_ids, [14, 12]);
}

#[test]
fn iq_memory_lists_each_shots_points_by_clbit() {
    let job = job(
        MeasLevel::Integrated,
        MeasReturn::Appended,
        vec![readout("test", 3, &[(12, 2), (13, 0)])],
        vec![dataset(&[
            &[point(1.0, 2.0), point(3.0, 4.0)],
            &[point(5.0, 6.0), point(7.0, 8.0)],
        ])],
    );

    let got = get_circuit_iq_memory(&job).unwrap();

    assert_eq!(got, [[[[5.0, 6.0], [1.0, 2.0]], [[7.0, 8.0], [3.0, 4.0]]]]);
}

#[test]
fn averaged_iq_memory_has_one_point_per_clbit() {
    let results = Dataset::from([
        (0, averaged(point(1.0, 2.0))),
        (1, averaged(point(3.0, 4.0))),
    ]);
    let job = job(
        MeasLevel::Integrated,
        MeasReturn::Averaged,
        vec![readout("test", 2, &[(12, 1), (13, 0)])],
        vec![results],
    );

    let got = get_circuit_iq_memory(&job).unwrap();

    assert_eq!(got, [[[[3.0, 4.0], [1.0, 2.0]]]]);
}

#[test]
fn a_shot_lists_each_channels_iq_points_in_turn() {
    let two = |values: [(f64, f64); 4]| Acquisitions {
        shape: vec![2, 2],
        values: values.map(|(re, im)| point(re, im)).to_vec(),
    };
    let results = Dataset::from([
        (0, two([(1.0, 2.0), (3.0, 4.0), (5.0, 6.0), (7.0, 8.0)])),
        (1, two([(0.0, 9.0), (0.0, 11.0), (0.0, 10.0), (0.0, 12.0)])),
    ]);
    // channel 1 is measured into the lower bit, so it comes first
    let job = job(
        MeasLevel::Integrated,
        MeasReturn::Appended,
        vec![readout("test", 2, &[(12, 1), (13, 0)])],
        vec![results],
    );

    let got = get_circuit_iq_memory(&job).unwrap();

    assert_eq!(
        got[0][1],
        [[0.0, 10.0], [0.0, 12.0], [5.0, 6.0], [7.0, 8.0]]
    );
}

#[test]
fn an_iq_point_is_zero_unless_finite() {
    let job = job(
        MeasLevel::Integrated,
        MeasReturn::Appended,
        vec![readout("test", 1, &[(12, 0)])],
        vec![dataset(&[&[point(1.0, 2.0), point(f64::NAN, 1.0)]])],
    );

    let got = get_circuit_iq_memory(&job).unwrap();

    assert_eq!(got, [[[[1.0, 2.0]], [[0.0, 0.0]]]]);
}

#[test]
fn readouts_must_match_the_experiments() {
    let one = readout("test", 1, &[(12, 0)]);
    let zeros = [point(0.0, 0.0); SHOTS];
    let mut job = job(
        MeasLevel::Discriminated,
        MeasReturn::Appended,
        vec![one.clone()],
        vec![dataset(&[&zeros])],
    );
    job.readouts.push(one);

    let error = discriminate_circuit_results(&job, states).unwrap_err();

    assert_eq!(
        error.to_string(),
        "the job has 2 readouts for 1 experiment results"
    );
}

#[test]
fn a_gate_level_job_round_trips_through_hdf5() {
    for meas_return in [MeasReturn::Appended, MeasReturn::Averaged] {
        let readouts = vec![
            readout("bell", 2, &[(12, 1), (13, 0)]),
            readout("x", 1, &[(12, 0)]),
        ];
        let datasets = vec![
            dataset(&[
                &[point(0.0, 1.0), point(0.0, 2.0)],
                &[point(0.0, 3.0), point(0.0, 4.0)],
            ]),
            Dataset::from([(0, averaged(point(0.0, 5.0)))]),
        ];
        let job = job(MeasLevel::Integrated, meas_return, readouts, datasets);
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("job.hdf5");

        save_job_in_hdf5(&job, &file).unwrap();
        let got = read_job_from_hdf5(&file).unwrap();

        assert_eq!(got, job);
        assert_eq!(
            get_circuit_iq_memory(&got).unwrap(),
            get_circuit_iq_memory(&job).unwrap()
        );
    }
}

/// A calibration with these LDA discriminators
fn calibration(lda: serde_json::Value) -> DeviceCalibration {
    DeviceCalibration::from_json(
        &json!({
            "name": "d",
            "version": "0",
            "qubits": [],
            "discriminators": {"lda": lda},
            "last_calibrated": "2026-12-23T00:00:00",
        })
        .to_string(),
    )
    .unwrap()
}

#[test]
fn a_qubit_below_10_is_discriminated_by_either_name() {
    for key in ["q06", "q6"] {
        let calibration =
            calibration(json!({key: {"coef_0": 1.0, "coef_1": 0.0, "intercept": 0.0}}));

        let got = apply_linear_discriminator(&calibration, 6, &[point(-1.0, 0.0), point(1.0, 0.0)]);

        assert_eq!(got.unwrap(), [0, 1], "{key}");
    }
}

/// A job of one circuit that measures one qubit
fn one_qubit_job(meas_level: MeasLevel) -> QuantumJob {
    job(
        meas_level,
        MeasReturn::Appended,
        vec![readout("exp", 1, &[(12, 0)])],
        vec![dataset(&[&[point(1.0, 2.0), point(3.0, 4.0)]])],
    )
}

#[test]
fn integrated_results_are_the_iq_points_of_each_shot() {
    let result = get_job_result(&one_qubit_job(MeasLevel::Integrated), None).unwrap();

    assert_eq!(
        result.memory,
        Memory::Iq(vec![vec![vec![[1.0, 2.0]], vec![[3.0, 4.0]]]])
    );
}

#[test]
fn raw_results_are_refused() {
    let error = get_job_result(&one_qubit_job(MeasLevel::Raw), None).unwrap_err();

    assert!(error.to_string().contains("meas_level"), "{error}");
}
