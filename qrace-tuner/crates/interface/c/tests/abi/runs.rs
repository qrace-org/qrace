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

//! What a node's run and a recorded dataset give.

use std::ffi::CString;
use std::ptr;

use crate::utils::{
    Documents, get_dataset, get_fits, get_message, get_recorded_folder, get_run, read, start_twin,
};
use qrace_tuner_ffi::*;

#[test]
fn a_run_node_gives_each_qubits_fits_or_its_failure_and_its_dataset() {
    let (_twin, address) = start_twin();
    let device = read("device_config.toml").replace(
        "q06 = { VNA_frequency = 6.5006e9 }",
        "q06 = { VNA_frequency = 6.52e9 }",
    );
    let documents = Documents::with_device(&["q06", "q07"], &address, &device);
    let session = documents.open();
    let node = CString::new("resonator_spectroscopy").unwrap();
    let mut run = ptr::dangling_mut();

    // SAFETY: the session is open, `node` a string, and `run` can be written to.
    let status = unsafe { qrace_tuner_run_node(session, node.as_ptr(), &mut run) };

    assert_eq!(
        status,
        QraceTunerStatus::QRACE_TUNER_OK,
        "{}",
        get_message()
    );
    let (name, outcomes) = get_run(run);
    assert_eq!(name, "resonator_spectroscopy");
    let (status, message) = outcomes["q06"].as_ref().unwrap_err();
    assert_eq!(
        *status,
        QraceTunerStatus::QRACE_TUNER_ANALYSIS_FAILED,
        "{message}"
    );
    assert!(
        outcomes["q07"].as_ref().unwrap()["frequency"].0 > 6e9,
        "{outcomes:?}"
    );
    let mut fits = ptr::dangling_mut();
    let mut outcome = QraceTunerOutcome {
        element: ptr::null(),
        status: QraceTunerStatus::QRACE_TUNER_OK,
        message: ptr::null(),
    };
    // SAFETY: `run` is live, and the outputs can be written to. q06, which has no fits, is at 0.
    let statuses = unsafe {
        [
            qrace_tuner_run_get_fits(run, 0, &mut fits),
            qrace_tuner_run_get(run, 2, &mut outcome),
        ]
    };
    assert_eq!(statuses, [QraceTunerStatus::QRACE_TUNER_INVALID_INPUT; 2]);
    assert!(fits.is_null());
    let mut dataset = ptr::dangling_mut();
    // SAFETY: `run` is live and freed once, and `dataset` can be written to.
    let status = unsafe {
        let status = qrace_tuner_run_get_dataset(run, &mut dataset);
        qrace_tuner_run_free(run);
        status
    };
    assert_eq!(status, QraceTunerStatus::QRACE_TUNER_OK);
    let values = get_dataset(dataset);
    let (axes, real, imaginary) = &values.variables["yq07"];
    let points = values.axes[&axes[0]].len();
    assert!(points > 1);
    assert_eq!(
        (real.len(), imaginary.as_ref().unwrap().len()),
        (points, points)
    );
    // SAFETY: each is live, not in use, and freed once.
    unsafe {
        qrace_tuner_dataset_free(dataset);
        qrace_tuner_close(session);
    }
}

#[test]
fn a_recorded_dataset_is_read_as_arrays_and_analysed_with_no_instrument() {
    let path = CString::new(get_recorded_folder().to_str().unwrap()).unwrap();
    let mut dataset = ptr::dangling_mut();

    // SAFETY: `path` is a zero-terminated string, and `dataset` can be written to.
    let status = unsafe { qrace_tuner_dataset_read(path.as_ptr(), &mut dataset) };

    assert_eq!(
        status,
        QraceTunerStatus::QRACE_TUNER_OK,
        "{}",
        get_message()
    );
    let values = get_dataset(dataset);
    assert!(!values.variables.is_empty());
    assert!(values.attributes.is_object());
    for (axes, real, _) in values.variables.values() {
        let points: usize = axes.iter().map(|axis| values.axes[axis].len()).product();
        assert_eq!(real.len(), points);
    }
    let [node, element] = ["resonator_spectroscopy", "q06"].map(|text| CString::new(text).unwrap());
    let mut fits = ptr::dangling_mut();
    // SAFETY: each is a zero-terminated string or a live dataset, and `fits` can be written to.
    let status =
        unsafe { qrace_tuner_analyse(node.as_ptr(), dataset, element.as_ptr(), &mut fits) };
    assert_eq!(
        status,
        QraceTunerStatus::QRACE_TUNER_OK,
        "{}",
        get_message()
    );
    assert!(get_fits(fits)["frequency"].0 > 6e9);
    // SAFETY: each is live and freed once.
    unsafe {
        qrace_tuner_fits_free(fits);
        qrace_tuner_dataset_free(dataset);
    }
}

#[test]
fn a_number_that_is_not_finite_crosses_as_it_is() {
    use qrace_tuner::fit::{Axis, Dataset, Values, Variable, dataset};
    let folder = tempfile::tempdir().unwrap();
    let recorded = Dataset {
        axes: [(
            "points".to_string(),
            Axis {
                values: vec![0.0, 1.0, 2.0, 3.0],
                ..Axis::default()
            },
        )]
        .into(),
        variables: [(
            "yq06".to_string(),
            Variable {
                axes: vec!["points".into()],
                values: Values::Real(vec![f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1.5]),
                attributes: Default::default(),
            },
        )]
        .into(),
        ..Dataset::default()
    };
    dataset::write(&recorded, folder.path()).unwrap();
    let path = CString::new(folder.path().to_str().unwrap()).unwrap();
    let mut dataset = ptr::dangling_mut();

    // SAFETY: `path` is a zero-terminated string, and `dataset` can be written to.
    let status = unsafe { qrace_tuner_dataset_read(path.as_ptr(), &mut dataset) };

    assert_eq!(
        status,
        QraceTunerStatus::QRACE_TUNER_OK,
        "{}",
        get_message()
    );
    let (_, real, imaginary) = &get_dataset(dataset).variables["yq06"];
    assert!(real[0].is_nan());
    assert_eq!(real[1..], [f64::INFINITY, f64::NEG_INFINITY, 1.5]);
    assert!(imaginary.is_none());
    // SAFETY: `dataset` is live and freed once.
    unsafe { qrace_tuner_dataset_free(dataset) };
}
