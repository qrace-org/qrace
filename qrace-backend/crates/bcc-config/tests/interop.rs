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

//! Compares what the Rust and the Python backend make of the same inputs. Needs the Python
//! backend's environment, which `uv run` gets

mod common;

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use bcc_config::device_parameters::{BackendConfig, Device, DeviceCalibration};
use bcc_config::instruments::Instruments;
use bcc_config::{ConfigError, Environment, ValidationError, dotenv, pyjson, pytoml};
use common::{context, fixture, load_toml, root, save_toml, test_environment};
use serde_json::{Map, Value, json};

/// The outcome of each case in Python
fn python(cases: &[Value]) -> Vec<Value> {
    let mut child = Command::new("uv")
        .args(["run", "--frozen", "-q", "python"])
        .arg(root().join("crates/bcc-config/tests/python/dump.py"))
        .current_dir(root())
        .env("PYTHONPATH", root())
        .env("BCC_ENV_FILE", "/nonexistent")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("uv runs the Python backend's code");
    let input = serde_json::to_vec(cases).unwrap();
    child.stdin.take().unwrap().write_all(&input).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "the Python side failed");
    serde_json::from_slice(&output.stdout).expect("Python's JSON")
}

fn errors_of(error: &ValidationError) -> Value {
    error
        .errors
        .iter()
        .map(|detail| {
            let loc: Vec<String> = detail.loc.iter().map(ToString::to_string).collect();
            json!([loc, detail.kind, detail.msg])
        })
        .collect()
}

fn refusal(error: ConfigError) -> Value {
    match error {
        ConfigError::Invalid(error) => json!({"errors": errors_of(&error)}),
        other => json!({"refused": other.to_string()}),
    }
}

fn rust_device_parameters(config: &Path, seed: &Path) -> Value {
    let outcome = || -> Result<Value, ConfigError> {
        let config = BackendConfig::from_toml(config, seed)?;
        let mut calibration = DeviceCalibration::from_config(&config)?;
        calibration.last_calibrated = "NOW".to_owned();
        let device = Device::from_config(&config)?;
        let mut tables = Map::new();
        tables.insert(
            "calibration_config".to_owned(),
            serde_json::to_value(calibration.to_calibration_config()?).unwrap(),
        );
        Ok(json!({
            "device": pyjson::to_model_json(&device).unwrap(),
            "calibration": pyjson::to_model_json(&calibration).unwrap(),
            "device_response": pyjson::to_response(&device).unwrap(),
            "seed": pytoml::dumps(&tables),
        }))
    };
    match outcome() {
        Ok(value) => json!({"ok": value}),
        Err(error) => refusal(error),
    }
}

#[test]
fn the_device_parameters_are_written_byte_for_byte_as_python_writes_them() {
    let folder = tempfile::tempdir().unwrap();
    let edge = folder.path().join("edge.seed.toml");
    save_toml(
        &edge,
        &json!({"calibration_config": {
            "qubit": [
                {"id": "q12", "frequency": 1, "index": 2.0, "pi_pulse_amplitude": "0.5",
                 "t1_decoherence": 1e-9, "pulse_type": "Gau\"ss'é\\"},
            ],
            "readout_resonator": [{"id": 12.7, "name": "r"}],
            "units": {"qubit": {"frequency": "Hz"}},
        }}),
    );
    let pairs: Vec<(PathBuf, PathBuf)> = [
        ("backend_config.toml", "dummy_system.seed.toml"),
        ("backend_config.toml", "system.seed.toml"),
        ("backend_config.toml", "expected_recalibration.seed.toml"),
        ("backend_config.simq1.toml", "sim_1q.seed.toml"),
        ("backend_config.simq1.toml", "sim_1q.rough.seed.toml"),
        ("backend_config.simq2.toml", "sim_2q.seed.toml"),
        ("backend_config.simq2.toml", "sim_2q.rough.seed.toml"),
    ]
    .iter()
    .map(|(config, seed)| (fixture(config), fixture(seed)))
    .chain([
        (
            root().join("backend_config.example.toml"),
            root().join("calibration.seed.example.toml"),
        ),
        (fixture("backend_config.toml"), edge),
    ])
    .collect();
    let cases: Vec<Value> = pairs
        .iter()
        .map(|(config, seed)| json!({"kind": "device_parameters", "config": config, "seed": seed}))
        .collect();

    for ((config, seed), expected) in pairs.iter().zip(python(&cases)) {
        let got = rust_device_parameters(config, seed);
        assert!(expected["ok"].is_object(), "{expected}");

        // an online_date left out is when each read the config
        let is_dated = load_toml(config)["general_config"]
            .get("online_date")
            .is_some();
        if is_dated {
            assert_eq!(
                got,
                expected,
                "{} with {}",
                config.display(),
                seed.display()
            );
        } else {
            assert_eq!(got["ok"]["calibration"], expected["ok"]["calibration"]);
            assert_eq!(got["ok"]["seed"], expected["ok"]["seed"]);
        }
    }
}

#[test]
fn an_invalid_backend_config_is_refused_as_python_refuses_it() {
    let folder = tempfile::tempdir().unwrap();
    let base = load_toml(&fixture("backend_config.simq2.toml"));
    let changes: [(&str, Value); 14] = [
        ("/general_config/num_qubits", json!("two")),
        ("/general_config/num_qubits", json!(1.5)),
        ("/general_config/max_clbits", json!(0)),
        ("/general_config/name", json!(3)),
        ("/general_config/is_active", json!("maybe")),
        ("/device_config/qubit_ids", json!(["q13", "q12"])),
        ("/device_config/phase_directions", json!({"q99": "ahead"})),
        (
            "/device_config/phase_directions",
            json!({"q12": "sideways"}),
        ),
        (
            "/pulse_limits",
            json!({"max_amplitude": {"drive": -1}, "extra": 1}),
        ),
        ("/simulator/chip/qubits/q12/t2", json!(1.0)),
        ("/simulator/chip/qubits/q12/t1", json!(-1.0)),
        ("/simulator/chip/flux_phase_bins", json!(2)),
        ("/simulator/chip/couplers/q12_q13/asymmetry", json!(2.0)),
        ("/simulator/seed", json!(1)),
    ];
    let seed = fixture("sim_2q.seed.toml");
    let configs: Vec<PathBuf> = changes
        .iter()
        .enumerate()
        .map(|(index, (pointer, value))| {
            let mut config = base.clone();
            let (parent, key) = pointer.rsplit_once('/').unwrap();
            let parent = if parent.is_empty() {
                &mut config
            } else {
                config.pointer_mut(parent).expect(pointer)
            };
            parent[key] = value.clone();
            let file = folder.path().join(format!("{index}.toml"));
            save_toml(&file, &config);
            file
        })
        .collect();
    let cases: Vec<Value> = configs
        .iter()
        .map(|config| json!({"kind": "device_parameters", "config": config, "seed": seed}))
        .collect();

    for (config, expected) in configs.iter().zip(python(&cases)) {
        let got = rust_device_parameters(config, &seed);
        eprintln!("{expected}");
        assert!(expected["ok"].is_null(), "{expected}");

        assert_eq!(
            got,
            expected,
            "{}",
            std::fs::read_to_string(config).unwrap()
        );
    }
}

/// Every number as a float, as the two writers differ on a float that is whole
fn normalised(value: Value) -> Value {
    match value {
        Value::Number(number) => json!(number.as_f64().unwrap()),
        Value::Array(items) => items.into_iter().map(normalised).collect(),
        Value::Object(table) => table
            .into_iter()
            .map(|(key, value)| (key, normalised(value)))
            .collect(),
        other => other,
    }
}

#[test]
fn settings_are_read_as_python_reads_them() {
    let folder = tempfile::tempdir().unwrap();
    let cwd = folder.path().canonicalize().unwrap();
    let env_file = cwd.join("device.env");
    std::fs::write(
        &env_file,
        "export BCC_PORT=9000 # a comment\nBCC_CORS_ORIGINS=' a , b ,'\n\
         BCC_LOG_LEVEL=\" info \"\nBCC_JWT_TTL=-5\nBCC_MAX_IDLE_TIME=\n\
         BCC_SHOULD_RECALIBRATE_AT_START=yes\nBCC_STORAGE_ROOT=data//./x/\n\
         BCC_PRIVATE_KEY_PASSWORD=secret\nBCC_STORAGE_PREFIX_DIRNAME=shared\n\
         BCC_MSS_MACHINE_ROOT_URL=HTTPS://user@MSS.Example.com:8443/path\n\
         BCC_SIM_2Q_PORT=1\nBCC_UNKNOWN=1\n",
    )
    .unwrap();
    let base = test_environment(&cwd);
    let mut without = base.clone();
    for name in [
        "PORT",
        "CORS_ORIGINS",
        "LOG_LEVEL",
        "JWT_TTL",
        "MAX_IDLE_TIME",
        "STORAGE_ROOT",
    ] {
        without.remove(&format!("BCC_{name}"));
    }
    without.remove("BCC_MSS_MACHINE_ROOT_URL");
    without.remove("BCC_STORAGE_PREFIX_DIRNAME");
    let with = |environment: &Environment, variables: &[(&str, &str)]| {
        let mut environment = environment.clone();
        for (key, value) in variables {
            environment.insert((*key).to_owned(), (*value).to_owned());
        }
        environment
    };
    let environments = [
        base.clone(),
        without.clone(),
        with(
            &without,
            &[
                ("BCC_DEFAULT_PREFIX", "sim-2q"),
                ("BCC_SIM_2Q_PORT", "8_001"),
                ("BCC_SIM_2Q_MAX_SLOTS_PER_DAY", "-3"),
                ("BCC_SIM_2Q_JOB_SUPERVISOR_LOG", "s.log"),
                ("bcc_max_execution_time", "12.0"),
                ("BCC_CURRENT_DATE", "2030-01-01T10:00:00+02:00"),
                ("BCC_CALIBRATOR", "none"),
            ],
        ),
        with(
            &base,
            &[
                ("BCC_APP_SETTINGS", "production"),
                ("BCC_CURRENT_DATE", "2030-01-01"),
            ],
        ),
        with(&base, &[("BCC_BOOKING_DB_URL", "postgresql://u:p%40@db/x")]),
        with(
            &base,
            &[
                ("BCC_PORT", "abc"),
                ("BCC_MAX_WORKER_WAIT_TIME", "0"),
                ("BCC_CALIBRATOR", "x"),
                ("BCC_MAX_IDLE_TIME", "1.5"),
                ("BCC_SHOULD_RECALIBRATE_AT_START", "2"),
                ("BCC_JOB_SUPERVISOR_LOG_MAX_BYTES", "-1"),
                ("BCC_MSS_PUBLIC_KEY_PATH", "no-such.pem"),
                ("BCC_PRIVATE_KEY_FILE", "no-such.pem"),
                ("BCC_JWT_SECRET", ""),
            ],
        ),
        with(
            &base,
            &[
                ("BCC_QUANTIFY_CONFIG_FILE", "q"),
                ("BCC_EXECUTOR_TYPE", "quantify"),
            ],
        ),
        with(&base, &[("BCC_SYSTEM_TEST_EXECUTOR_TYPE", "quantify")]),
    ];
    let cases: Vec<Value> = environments
        .iter()
        .map(|environment| {
            json!({
                "kind": "settings", "environment": environment, "cwd": cwd,
                "env_file": env_file,
            })
        })
        .collect();

    for (environment, expected) in environments.into_iter().zip(python(&cases)) {
        let context = context(&cwd, environment);
        let got = match bcc_config::read_device_settings(&env_file, &context) {
            Ok(settings) => json!({"ok": serde_json::to_value(settings).unwrap()}),
            Err(error) => refusal(error),
        };

        assert_eq!(normalised(got), normalised(expected));
    }
}

#[test]
fn toml_is_written_as_python_writes_it() {
    let files: Vec<PathBuf> = [
        "backend_config.toml",
        "backend_config.simq2.toml",
        "sim_2q.seed.toml",
        "system.seed.toml",
        "chip_node_config.toml",
        "chip_calib_device_config.toml",
    ]
    .iter()
    .map(|name| fixture(name))
    .collect();
    let cases: Vec<Value> = files
        .iter()
        .map(|file| json!({"kind": "toml", "file": file}))
        .collect();

    for (file, expected) in files.iter().zip(python(&cases)) {
        let got = pytoml::dumps(load_toml(file).as_object().unwrap());

        assert_eq!(json!({"ok": got}), expected, "{}", file.display());
    }
}

#[test]
fn env_files_are_parsed_as_python_dotenv_parses_them() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("x.env");
    std::fs::write(
        &file,
        "# c\r\nexport A=1 # t\r\nB='x \\' # y'\nC=\"a\\nb\\\"\" # c\nD=${HOME}/${A}/${N:-z}#no\n\
         BARE\nE=\nF=\"two\nlines\"\nbad line here\nG = spaced value  \nH=#v\nI=a\\nb\n\
         J='unterminated\nK=ok\n'L'=1\nM=\"x\" trailing\nA=again\nN=${UNSET} ${B\n=x\n",
    )
    .unwrap();
    let environment = Environment::from([("HOME".to_owned(), "/home/a".to_owned())]);

    let expected = python(&[json!({
        "kind": "dotenv", "file": file, "environment": environment,
    })]);

    let got = dotenv::parse(&std::fs::read_to_string(&file).unwrap(), &environment);
    assert_eq!(json!({"ok": got}), expected[0]);
}

#[test]
fn instruments_are_read_as_python_reads_them() {
    let folder = tempfile::tempdir().unwrap();
    let written = |name: &str, text: &str| {
        let file = folder.path().join(name);
        std::fs::write(&file, text).unwrap();
        file
    };
    let files = [
        fixture("dummy-instruments.yml"),
        fixture("generic-instruments.yml"),
        fixture("real-instruments.yml"),
        fixture("broken-instruments.yml"),
        written(
            "name.yml",
            "rack: {instrument_type: Cluster, ip_address: 1.2.3.4}\n",
        ),
        written("ip.yml", "clusterA: {instrument_type: Cluster}\n"),
        written(
            "delay.yml",
            "clusterA: {instrument_type: Cluster, ip_address: x, is_dummy: yes, \
             experiment_delay: '2'}\n",
        ),
    ];
    let cases: Vec<Value> = files
        .iter()
        .map(|file| json!({"kind": "instruments", "file": file}))
        .collect();

    for (file, expected) in files.iter().zip(python(&cases)) {
        let got = match Instruments::from_yaml(file) {
            Ok(instruments) => json!({"ok": {
                "names": instruments.0.keys().collect::<Vec<_>>(),
                "experiment_delay": instruments.experiment_delay(),
            }}),
            Err(error) => refusal(error),
        };

        assert_eq!(got, expected, "{}", file.display());
    }
}
