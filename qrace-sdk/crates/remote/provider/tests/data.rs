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

//! What a stand-in for a server measures, at each level.

use qrace_control_error::ErrorKind;
use qrace_sdk_circuit::QuantumCircuit;
use qrace_sdk_provider::{Job, JobData, MeasLevel, MeasReturnType, Provider, RunOptions};
use qrace_sdk_simulator::Complex64;

/// The real parts of the points of two shots of the stand-in, and of its signal.
const POINTS: [f64; 2] = [-1.0, 1.0];
const TRACE: [f64; 4] = [0.0, 1.0, 2.0, 3.0];

/// What the stand-in gives of a bit, whose number is in the imaginary part.
fn get_points<const COUNT: usize>(real_parts: [f64; COUNT], clbit: u32) -> [Complex64; COUNT] {
    real_parts.map(|real_part| Complex64::new(real_part, f64::from(clbit) + 0.5))
}

/// Runs a circuit of two bits twice.
fn run(meas_level: MeasLevel, meas_return: Option<MeasReturnType>) -> Job {
    let provider = Provider::new(&qrace_sdk_stand_in::start().unwrap(), Some("app-token")).unwrap();
    let mut circuit = QuantumCircuit::new(2, 0).unwrap();
    circuit.measure_all().unwrap();
    let options = RunOptions {
        shots: 2,
        meas_level,
        meas_return,
    };
    let backend = provider.get_backend("sim_3q").unwrap();
    backend.run(&[circuit], &options).unwrap()
}

#[test]
fn bits_come_shot_by_shot_and_counted() {
    let result = run(MeasLevel::Classified, None).result().unwrap();

    assert_eq!(result.meas_level, MeasLevel::Classified);
    assert_eq!(result.memory, [["00", "11"]]);
    let expected = [("00".to_owned(), 1), ("11".to_owned(), 1)];
    assert_eq!(result.counts, [expected.into()]);
    assert!(result.points.is_empty());
}

#[test]
fn points_come_bit_by_bit_for_each_shot_or_as_their_mean() {
    let single = run(MeasLevel::Kerneled, None).result().unwrap();
    let average = run(MeasLevel::Kerneled, Some(MeasReturnType::Average));

    assert_eq!(single.meas_level, MeasLevel::Kerneled);
    assert_eq!(
        single.points,
        [[get_points(POINTS, 0), get_points(POINTS, 1)]]
    );
    assert!(single.counts.is_empty() && single.memory.is_empty());
    let means = [get_points([0.0], 0), get_points([0.0], 1)];
    assert_eq!(average.result().unwrap().points, [means]);
}

#[test]
fn the_signal_comes_bit_by_bit_for_each_nanosecond() {
    let result = run(MeasLevel::Raw, None).result().unwrap();

    assert_eq!(result.meas_level, MeasLevel::Raw);
    assert_eq!(
        result.points,
        [[get_points(TRACE, 0), get_points(TRACE, 1)]]
    );
    assert_eq!(result.shots, 2);
}

#[test]
fn the_signal_of_each_shot_is_refused_before_a_job_is_made() {
    let provider = Provider::new(&qrace_sdk_stand_in::start().unwrap(), Some("app-token")).unwrap();
    let options = RunOptions {
        meas_level: MeasLevel::Raw,
        meas_return: Some(MeasReturnType::Single),
        ..RunOptions::default()
    };
    let circuit = QuantumCircuit::new(1, 1).unwrap();

    let sent = provider
        .get_backend("sim_3q")
        .unwrap()
        .run(&[circuit], &options);

    assert_eq!(sent.unwrap_err().kind, ErrorKind::InvalidInput);
}

#[test]
fn the_data_of_counted_bits_are_their_points() {
    let job = run(MeasLevel::Classified, None);

    let data = job.data().unwrap();

    assert_eq!(data.job_id, job.job_id());
    assert_eq!((data.meas_level, data.shots), (MeasLevel::Classified, 2));
    assert_eq!(data.meas_return, MeasReturnType::Single);
    let places: Vec<_> = data
        .measurements
        .iter()
        .map(|found| (found.circuit, found.qubit, found.clbit))
        .collect();
    assert_eq!(places, [(0, 6, 0), (0, 7, 1)]);
    assert_eq!(data.measurements[1].points, get_points(POINTS, 1));
    assert_eq!(data.measurements[1].frequency, None);
}

#[test]
fn data_that_are_saved_are_read_again() {
    let job = run(MeasLevel::Raw, None);
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("job.npz");

    job.save_data(&path).unwrap();
    let data = JobData::read(&path).unwrap();

    assert_eq!(data, job.data().unwrap());
    assert_eq!(data.measurements[0].points, get_points(TRACE, 0));
    assert_eq!(data.measurements[0].frequency, Some(50e6));
    assert_eq!(data.measurements[0].start, Some(2e-6));
}

#[test]
fn a_file_of_something_else_is_refused() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("job.npz");
    std::fs::write(&path, "no data").unwrap();

    for path in [path, folder.path().join("nowhere.npz")] {
        let error = JobData::read(path).unwrap_err();
        assert_eq!(error.kind, ErrorKind::InvalidInput);
    }
}
