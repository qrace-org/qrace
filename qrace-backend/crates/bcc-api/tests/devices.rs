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

//! tests/api/test_devices.py

mod common;

use common::*;
use serde_json::{Value, json};

#[tokio::test]
#[ignore = "phase 4"]
async fn only_the_heavy_worker_publishes_the_device_and_its_calibration() {}

#[tokio::test]
#[ignore = "phase 4"]
async fn the_heavy_worker_publishes_the_frames_and_defcals_of_pulse_level_jobs() {}

#[tokio::test]
#[ignore = "phase 4"]
async fn the_heavy_worker_starts_without_mss_and_publishes_once_it_is_back() {}

#[tokio::test]
async fn get_static_properties() {
    let fixtures = [
        "static_properties.json",
        "static_properties.simq1.json",
        "static_properties.simq2.json",
    ];
    for (device, fixture) in fixtures.into_iter().enumerate() {
        let api = TestApi::of(device).await;
        api.publish().await;
        let user = api.new_user().await;

        let response = api.get("/static-properties", &user).await;

        let expected = std::fs::read(mss::fixture(fixture)).unwrap();
        let expected: Value = serde_json::from_slice(&expected).unwrap();
        assert_eq!(response.both(), (200, expected), "{fixture}");
    }
}

#[tokio::test]
async fn unauthenticated_get_static_props() {
    let api = TestApi::start().await;

    let response = api.anonymous("GET", "/static-properties").await;

    let expected = json!({"detail": "user not authenticated"});
    assert_eq!(response.both(), (401, expected));
}

/// The expected values are of the executor's calibration, which the heavy worker publishes
#[tokio::test]
#[ignore = "phase 4"]
async fn get_dynamic_properties() {}

#[tokio::test]
async fn unauthenticated_get_dynamic_props() {
    let api = TestApi::start().await;

    let response = api.anonymous("GET", "/dynamic-properties").await;

    let expected = json!({"detail": "user not authenticated"});
    assert_eq!(response.both(), (401, expected));
}
