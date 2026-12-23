// This code is part of Tergite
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

//! bcc-results against the Python backend: the same acquisitions give the same result file,
//! as h5py sees it, and the same job result, byte for byte
//!
//! Needs a Python environment of the backend:
//!
//! ```sh
//! BCC_DIFF_PYTHON=.venv/bin/python cargo test -p bcc-results --test differential -- --ignored
//! ```

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use bcc_config::device_parameters::DeviceCalibration;
use bcc_results::{get_job_result, read_job_from_hdf5, save_job_in_hdf5};
use common::{Case, cases, discriminators};
use serde_json::{Value, json};

#[test]
#[ignore = "needs a Python environment of the backend: set BCC_DIFF_PYTHON"]
fn result_files_and_job_results_are_the_python_backends() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let python = std::env::var("BCC_DIFF_PYTHON").expect("BCC_DIFF_PYTHON");
    let temporary = tempfile::tempdir().unwrap();
    let folder = std::env::var_os("BCC_DIFF_FOLDER")
        .map_or_else(|| temporary.path().to_path_buf(), PathBuf::from);
    let cases = cases();
    let calibration = DeviceCalibration::from_json(
        &json!({
            "name": "d",
            "version": "0",
            "qubits": [],
            "discriminators": {"lda": discriminators()},
            "last_calibrated": "2026-12-23T00:00:00Z",
        })
        .to_string(),
    )
    .unwrap();
    for (index, case) in cases.iter().enumerate() {
        save_job_in_hdf5(&case.job(), &folder.join(format!("rs-{index}.hdf5"))).unwrap();
    }
    let document = json!({
        "discriminators": discriminators(),
        "jobs": cases.iter().map(Case::to_json).collect::<Vec<Value>>(),
    });
    std::fs::write(folder.join("cases.json"), document.to_string()).unwrap();
    let status = Command::new(root.join(python))
        .arg(root.join("crates/bcc-results/tests/python/results.py"))
        .arg(&folder)
        .env("PYTHONPATH", &root)
        .env("BCC_ENV_FILE", "/nonexistent")
        .status()
        .expect("Python runs");
    assert!(status.success());

    let read = |name: String| std::fs::read_to_string(folder.join(name)).unwrap();
    for (index, case) in cases.iter().enumerate() {
        let parse = |name: String| serde_json::from_str::<Value>(&read(name)).unwrap();
        assert_eq!(
            parse(format!("rs-{index}.dump.json")),
            parse(format!("py-{index}.dump.json")),
            "case {index}: the files"
        );
        let file = folder.join(format!("py-{index}.hdf5"));
        let from_python = read_job_from_hdf5(&file).unwrap();
        // written out, as a NaN point is no number's equal
        assert_eq!(
            format!("{from_python:?}"),
            format!("{:?}", case.job()),
            "case {index}: the job read back"
        );
        let result = get_job_result(&from_python, Some(&calibration)).unwrap();
        let model = bcc_config::pyjson::to_model_json(&result).unwrap();
        assert_eq!(
            model,
            read(format!("py-{index}.model.json")),
            "case {index}"
        );
        assert_eq!(
            model,
            read(format!("rs-{index}.read-by-py.json")),
            "case {index}"
        );
        let response = bcc_config::pyjson::to_response(&result).unwrap();
        assert_eq!(
            response,
            read(format!("py-{index}.response.json")),
            "case {index}"
        );
    }
}
