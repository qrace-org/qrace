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

//! Snapshots of what a session calibrated, so that what a node calibrates changes only on purpose.
//!
//! The twin draws its shots from a seeded generator, so on one platform a session calibrates the same
//! values every time, and a snapshot is checked to the last bits of a float. Another platform's
//! mathematics differs in those bits, which moves a few shots and, through the nodes that adapt their
//! sweeps, the values a little; there a value is checked against its own uncertainty.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use qrace_tuner::DeviceState;
use serde_json::{Map, Value, json};

/// The relative difference of two numbers on the platform the snapshot was taken on
const SAME_PLATFORM: f64 = 1e-6;
/// How many of its fit errors a value may move on another platform
const ERRORS_ALLOWED: f64 = 3.0;
/// How much a fit error itself may change on another platform, relative to it
const ERROR_CHANGE: f64 = 0.5;
/// How much a value with no fit error may change on another platform, relative to it
const VALUE_CHANGE: f64 = 0.05;

/// Checks that a session left the device as it did when the snapshot `name` was taken. After a change
/// meant to change what a node calibrates, write the snapshots again with
/// `QRACE_TUNER_UPDATE_SNAPSHOTS=1`, and say what changed in the changelog.
pub fn check_snapshot(name: &str, state: &DeviceState) {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/snapshots")
        .join(format!("{name}.json"));
    let now = serde_json::to_value(state).unwrap();
    if std::env::var_os("QRACE_TUNER_UPDATE_SNAPSHOTS").is_some() {
        let snapshot = json!({"recorded_on": get_platform(), "state": now});
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(
            &file,
            serde_json::to_string_pretty(&snapshot).unwrap() + "\n",
        )
        .unwrap();
        return;
    }

    let text = fs::read_to_string(&file).unwrap_or_else(|error| {
        panic!(
            "{}: {error}; write it with QRACE_TUNER_UPDATE_SNAPSHOTS=1",
            file.display()
        )
    });
    let snapshot: Value = serde_json::from_str(&text).unwrap();
    let is_same_platform = snapshot["recorded_on"] == get_platform();
    let mut differences = Vec::new();
    compare(
        &snapshot["state"],
        &now,
        name,
        is_same_platform,
        &mut differences,
    );
    assert!(
        differences.is_empty(),
        "{name} differs from its snapshot, taken on {}:\n{}",
        snapshot["recorded_on"],
        differences.join("\n")
    );
}

/// The operating system and processor, such as `macos aarch64`, and whether the code is optimized, which changes
/// the last bits as another platform does
fn get_platform() -> String {
    let platform = format!("{} {}", std::env::consts::OS, std::env::consts::ARCH);
    if cfg!(debug_assertions) {
        platform
    } else {
        platform + ", optimized"
    }
}

/// Adds to `differences` each place where the state differs from its snapshot by more than allowed.
fn compare(
    before: &Value,
    now: &Value,
    path: &str,
    is_same_platform: bool,
    differences: &mut Vec<String>,
) {
    match (before, now) {
        (Value::Object(before), Value::Object(now)) => {
            compare_fields(before, now, path, is_same_platform, differences);
        }
        (Value::Array(before), Value::Array(now)) => {
            compare_items(before, now, path, is_same_platform, differences);
        }
        (Value::Number(was), Value::Number(is)) => {
            let (was, is) = (was.as_f64().unwrap(), is.as_f64().unwrap());
            let relative = if is_same_platform {
                SAME_PLATFORM
            } else {
                VALUE_CHANGE
            };
            let allowed = relative * was.abs().max(is.abs());
            check_number(was, is, allowed, path, differences);
        }
        _ => {
            if before != now {
                differences.push(format!("{path}: {now}, against {before}"));
            }
        }
    }
}

/// [`compare`] for two tables, a number of which may move as far as its fit error allows.
fn compare_fields(
    before: &Map<String, Value>,
    now: &Map<String, Value>,
    path: &str,
    is_same_platform: bool,
    differences: &mut Vec<String>,
) {
    let keys: BTreeSet<&String> = before.keys().chain(now.keys()).collect();
    for key in keys {
        let place = format!("{path}.{key}");
        let (Some(was), Some(is)) = (before.get(key), now.get(key)) else {
            differences.push(format!("{place}: only in one of them"));
            continue;
        };
        if let (Value::Number(was), Value::Number(is)) = (was, is) {
            let allowed = get_allowed(key, before, now, is_same_platform);
            let (was, is) = (was.as_f64().unwrap(), is.as_f64().unwrap());
            check_number(was, is, allowed, &place, differences);
        } else {
            compare(was, is, &place, is_same_platform, differences);
        }
    }
}

/// [`compare`] for two lists, item by item.
fn compare_items(
    before: &[Value],
    now: &[Value],
    path: &str,
    is_same_platform: bool,
    differences: &mut Vec<String>,
) {
    if before.len() != now.len() {
        differences.push(format!(
            "{path}: {} items, against {}",
            now.len(),
            before.len()
        ));
        return;
    }
    for (index, (was, is)) in before.iter().zip(now).enumerate() {
        let place = format!("{path}[{index}]");
        compare(was, is, &place, is_same_platform, differences);
    }
}

/// How far the field `key` may move: on another platform, as far as its fit error, when it has one.
fn get_allowed(
    key: &str,
    before_fields: &Map<String, Value>,
    now_fields: &Map<String, Value>,
    is_same_platform: bool,
) -> f64 {
    let number = |fields: &Map<String, Value>, key: &str| fields.get(key).and_then(Value::as_f64);
    let size = number(before_fields, key)
        .unwrap()
        .abs()
        .max(number(now_fields, key).unwrap().abs());
    if is_same_platform {
        return SAME_PLATFORM * size;
    }
    let error_key = format!("{key}_error");
    if let (Some(error_before), Some(error_now)) = (
        number(before_fields, &error_key),
        number(now_fields, &error_key),
    ) {
        return ERRORS_ALLOWED * error_before.abs().max(error_now.abs()) + SAME_PLATFORM * size;
    }
    if key.ends_with("_error") {
        return ERROR_CHANGE * size;
    }
    VALUE_CHANGE * size
}

/// Adds to `differences` a number that moved by more than `allowed`.
fn check_number(was: f64, is: f64, allowed: f64, place: &str, differences: &mut Vec<String>) {
    if (was - is).abs() > allowed {
        differences.push(format!(
            "{place}: {is}, against {was} (by at most {allowed:.3e})"
        ));
    }
}
