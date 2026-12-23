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

//! tests/test_devices.py: the settings of the devices a process serves

mod common;

use std::path::{Path, PathBuf};

use bcc_config::{ConfigError, Devices, Environment};
use common::{context, test_environment};

/// Serves a device of each name, each with its own booking database and the given values in
/// its env file, as tests/utils/devices.py
fn load_test_devices(
    folder: &Path,
    names: &[&str],
    file_values: &[(&str, &str)],
    variables: &[(&str, &str)],
) -> Result<Devices, ConfigError> {
    let mut environment: Environment = test_environment(folder);
    environment.remove("BCC_DEFAULT_PREFIX");
    environment.remove("BCC_BOOKING_DB_URL");
    for (key, value) in variables {
        if value.is_empty() {
            environment.remove(*key);
        } else {
            environment.insert((*key).to_owned(), (*value).to_owned());
        }
    }
    let env_files: Vec<PathBuf> = names
        .iter()
        .map(|name| {
            let mut lines = format!(
                "BCC_DEFAULT_PREFIX={name}\nBCC_BOOKING_DB_URL=sqlite:///{}/{name}.db\n",
                folder.display()
            );
            for (key, value) in file_values {
                lines.push_str(&format!("{key}={value}\n"));
            }
            let file = folder.join(format!("{name}.env"));
            std::fs::write(&file, lines).unwrap();
            file
        })
        .collect();
    Devices::load(&env_files, &context(folder, environment))
}

#[test]
fn load_devices_serves_each_device_settings() {
    let folder = tempfile::tempdir().unwrap();

    let devices = load_test_devices(folder.path(), &["Alpha", "Beta"], &[], &[]).unwrap();

    assert_eq!(devices.names(), ["Alpha", "Beta"]);
    assert_eq!(devices.get(None).unwrap().default_prefix, "Alpha");
    let beta = devices.get(Some("Beta")).unwrap();
    assert_eq!(beta.default_prefix, "Beta");
    assert_eq!(
        beta.booking_db_url,
        format!("sqlite:///{}/Beta.db", folder.path().display())
    );
}

#[test]
fn bcc_env_file_names_each_device_an_api_worker_serves() {
    let folder = tempfile::tempdir().unwrap();
    let mut environment = test_environment(folder.path());
    environment.remove("BCC_DEFAULT_PREFIX");
    let env_files: Vec<String> = ["Alpha", "Beta"]
        .iter()
        .map(|name| {
            let file = folder.path().join(format!("{name}.env"));
            std::fs::write(&file, format!("BCC_DEFAULT_PREFIX={name}\n")).unwrap();
            file.display().to_string()
        })
        .collect();
    environment.insert("BCC_ENV_FILE".to_owned(), env_files.join(":"));

    let devices = Devices::load_from_environment(&context(folder.path(), environment)).unwrap();

    assert_eq!(devices.names(), ["Alpha", "Beta"]);
}

#[test]
#[ignore = "phase 3"]
fn app_keeps_each_device_resources_while_it_runs() {}

#[test]
#[ignore = "phase 3"]
fn each_device_path_reaches_that_device() {}

#[test]
fn device_env_variables_override_the_shared_ones() {
    let folder = tempfile::tempdir().unwrap();

    let devices = load_test_devices(
        folder.path(),
        &["sim", "sim_2q"],
        &[],
        &[
            ("BCC_MAX_IDLE_TIME", "7"),
            ("BCC_SIM_2Q_MAX_IDLE_TIME", "42"),
            ("BCC_MAX_SLOTS_PER_DAY", ""),
            ("MAX_SLOTS_PER_DAY", "3"),
        ],
    )
    .unwrap();

    assert_eq!(devices.get(Some("sim")).unwrap().max_idle_time, 7);
    assert_eq!(devices.get(Some("sim_2q")).unwrap().max_idle_time, 42);
    // the default, as MAX_SLOTS_PER_DAY is not BCC_ prefixed
    assert_eq!(devices.get(Some("sim_2q")).unwrap().max_slots_per_day, 1);
}

#[test]
fn env_file_keys_are_bcc_prefixed() {
    let folder = tempfile::tempdir().unwrap();
    let no_port = [("BCC_PORT", "")];

    let devices =
        load_test_devices(folder.path(), &["sim"], &[("BCC_PORT", "8123")], &no_port).unwrap();
    assert_eq!(devices.get(Some("sim")).unwrap().port, 8123);

    let error =
        load_test_devices(folder.path(), &["sim"], &[("PORT", "8123")], &no_port).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("PORT must be written BCC_<NAME>")
    );
}

#[test]
fn keys_of_the_quantify_executor_are_refused() {
    let folder = tempfile::tempdir().unwrap();
    for (key, value, message) in [
        (
            "BCC_QUANTIFY_CONFIG_FILE",
            "q.json",
            "BCC_QUANTIFY_CONFIG_FILE is now BCC_HARDWARE_CONFIG_FILE",
        ),
        (
            "BCC_QUANTIFY_METADATA_FILE",
            "q.yml",
            "BCC_QUANTIFY_METADATA_FILE is now BCC_INSTRUMENTS_FILE",
        ),
        (
            "BCC_EXECUTOR_TYPE",
            "quantify",
            "rfqontrol is the one executor",
        ),
    ] {
        let error = load_test_devices(folder.path(), &["sim"], &[(key, value)], &[]).unwrap_err();

        assert!(error.to_string().contains(message), "{error}");
    }
}

#[test]
fn an_env_file_that_chose_rfqontrol_still_loads() {
    let folder = tempfile::tempdir().unwrap();

    let devices = load_test_devices(
        folder.path(),
        &["sim"],
        &[("BCC_EXECUTOR_TYPE", "rfqontrol")],
        &[],
    )
    .unwrap();

    assert_eq!(devices.get(Some("sim")).unwrap().default_prefix, "sim");
}

#[test]
fn an_env_file_from_before_redis_was_dropped_still_loads() {
    let folder = tempfile::tempdir().unwrap();
    let file_values = [
        ("BCC_TUNER_REDIS_URL", "redis://old:1/0"),
        ("BCC_REDIS_PORT", "6379"),
    ];

    let devices = load_test_devices(folder.path(), &["sim"], &file_values, &[]).unwrap();

    assert_eq!(devices.get(Some("sim")).unwrap().default_prefix, "sim");
}

#[test]
fn each_device_has_its_own_executor_lock() {
    let folder = tempfile::tempdir().unwrap();

    let devices = load_test_devices(folder.path(), &["Alpha", "Beta"], &[], &[]).unwrap();

    // the lock is in the device's executor data folder
    assert_ne!(
        devices.get(Some("Alpha")).unwrap().executor_data_dir(),
        devices.get(Some("Beta")).unwrap().executor_data_dir()
    );
}

#[test]
#[ignore = "phase 3"]
fn switching_a_device_off_leaves_the_others_on() {}

#[test]
#[ignore = "phase 4"]
fn heavy_worker_waits_while_its_device_is_off() {}

#[test]
#[ignore = "phase 3"]
fn each_device_has_its_own_jobs() {}

#[test]
#[ignore = "phase 3"]
fn a_booking_on_one_device_leaves_the_others_free() {}

#[test]
#[ignore = "phase 4"]
fn a_restarted_device_keeps_the_recalibration_it_had_scheduled() {}

#[test]
#[ignore = "phase 3"]
fn each_route_group_reaches_the_device_its_path_names() {}
