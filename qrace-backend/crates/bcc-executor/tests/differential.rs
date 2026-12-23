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

//! The Rust executor against the Python one, on the twin: the same jobs give the same
//! durations, the same measurements in their result files, to the bit, and the same job
//! results, the twin's noise starting from the chip's noise_seed in both
//!
//! Needs a Python environment of the backend:
//!
//! ```sh
//! BCC_DIFF_PYTHON=.venv/bin/python cargo test -p bcc-executor --test differential -- --ignored
//! ```

mod common;

use std::path::PathBuf;
use std::process::Command;

use bcc_config::Calibrator;
use bcc_config::device_parameters::{BackendConfig, DeviceCalibration};
use bcc_device::CircuitJobParams;
use bcc_executor::{RfqontrolExecutor, preprocess_circuits, run_job};
use bcc_results::{get_job_result, read_job_from_hdf5};
use common::{
    BELL_STATE, chip_options, device, fixture, get_qasm, load_toml, on_large_stack, save_toml,
};
use serde_json::{Value, json};

fn jobs() -> Vec<Value> {
    let circuit = |name: &str, body: &str, clbits: u64| json!({"name": name, "qasm": get_qasm(body, clbits), "num_clbits": clbits});
    let measured = "c[0] = measure $0;\nc[1] = measure $1;";
    let bell = circuit("bell", &format!("{BELL_STATE}\n{measured}"), 2);
    let flips = circuit(
        "flips",
        &format!("x $1;\nrz(0.3) $0;\nsx $0;\n{measured}"),
        2,
    );
    let twice = circuit(
        "twice",
        "h $0;\nc[2] = measure $0;\nc[0] = measure $1;\nx $0;\nc[1] = measure $0;",
        4,
    );
    let pulses = circuit(
        "pulses",
        "defcalgrammar \"openpulse\";\ncal { set_phase(q12_drive, pi); \
         play(q13_drive, constant(0.05, 100dt)); }\nsx $0;\nc[0] = measure $0;\n\
         c[1] = measure $1;",
        2,
    );
    vec![
        json!({"circuits": [bell, flips], "shots": 500, "meas_level": 2}),
        json!({"circuits": [twice], "shots": 100, "meas_level": 2, "meas_return": "avg"}),
        json!({"circuits": [bell, twice], "shots": 64, "meas_level": 1}),
        json!({"circuits": [flips, twice], "shots": 1000, "meas_level": 1, "meas_return": "avg"}),
        json!({"circuits": [pulses], "shots": 200, "meas_level": 1}),
    ]
}

#[test]
#[ignore = "needs a Python environment of the backend: set BCC_DIFF_PYTHON"]
fn jobs_on_the_twin_are_the_python_executors() {
    on_large_stack(|| {
        let root = device::env::root();
        let python = std::env::var("BCC_DIFF_PYTHON").expect("BCC_DIFF_PYTHON");
        let temporary = tempfile::tempdir().unwrap();
        let folder = std::env::var_os("BCC_DIFF_FOLDER")
            .map_or_else(|| temporary.path().to_path_buf(), PathBuf::from);
        let seed_file = folder.join("seed.toml");
        std::fs::copy(fixture("sim_2q.seed.toml"), &seed_file).unwrap();
        // writes the backend config that Python reads too
        let mut options = chip_options(&folder, &seed_file, None, Calibrator::None);
        // the test device's pulse limits, for it to take pulse-level blocks
        let config_file = folder.join("backend_config.toml");
        let mut config = load_toml(&config_file);
        config["pulse_limits"] = load_toml(&fixture("backend_config.toml"))["pulse_limits"].clone();
        save_toml(&config_file, &config);
        options.backend_config = BackendConfig::from_toml(&config_file, &seed_file).unwrap();
        let executor = RfqontrolExecutor::new(options).unwrap();
        let calibration = DeviceCalibration::from_config(executor.backend_config()).unwrap();
        let jobs = jobs();
        for (index, job) in jobs.iter().enumerate() {
            let job_id = format!("job-{index}");
            let params: CircuitJobParams = serde_json::from_value(job.clone()).unwrap();
            let (duration, _) =
                preprocess_circuits(&executor, &params, &job_id, &folder, None).unwrap();
            let file = run_job(&executor, &job_id, &folder).unwrap();
            std::fs::copy(&file, folder.join(format!("{job_id}.hdf5"))).unwrap();
            let result =
                get_job_result(&read_job_from_hdf5(&file).unwrap(), Some(&calibration)).unwrap();
            std::fs::write(
                folder.join(format!("{job_id}.json")),
                bcc_config::pyjson::to_model_json(&result).unwrap(),
            )
            .unwrap();
            std::fs::write(
                folder.join(format!("{job_id}.duration")),
                bcc_config::pyjson::float_repr(duration),
            )
            .unwrap();
        }
        std::fs::write(folder.join("jobs.json"), Value::from(jobs).to_string()).unwrap();

        let status = Command::new(root.join(python))
            .arg(root.join("crates/bcc-executor/tests/python/jobs.py"))
            .arg(&folder)
            .env("PYTHONPATH", &root)
            .env("BCC_ENV_FILE", "/nonexistent")
            .status()
            .expect("Python runs");
        assert!(status.success());
    });
}
