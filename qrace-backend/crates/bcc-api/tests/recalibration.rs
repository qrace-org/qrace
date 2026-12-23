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

//! tests/api/test_recalibration.py, but for what needs a worker to recalibrate

mod common;

use chrono::{DateTime, TimeDelta, Utc};
use common::*;
use serde_json::{Value, json};

async fn info(api: &TestApi) -> Value {
    let response = api.admin("GET", "/recalibration/info").await;
    assert_eq!(response.status, 200);
    response.json()
}

async fn init(api: &TestApi, query: &str) -> Response {
    api.admin("POST", &format!("/recalibration/init{query}"))
        .await
}

fn due_at(info: &Value) -> DateTime<Utc> {
    let text = info["next_job_enqueued_at"].as_str().expect("a time");
    text.parse().expect("a time")
}

fn query_time(time: DateTime<Utc>) -> String {
    time.format("%Y-%m-%dT%H:%M:%S%.6fZ").to_string()
}

/// The worker's part of the test is phase 4's
#[tokio::test]
async fn init_recalibration_with_interval() {
    let api = TestApi::start().await;
    let user = api.new_user().await;

    let refused = api
        .mss("POST", "/recalibration/init", &mss_user(&user))
        .await;
    let response = init(&api, "?interval=4").await;

    assert_eq!(refused.both(), (403, json!({"detail": "Forbidden"})));
    assert_eq!(response.both(), (200, json!({"status": "success"})));
    assert_eq!(info(&api).await["interval"], 4.0);
}

#[tokio::test]
async fn init_recalibration_without_interval() {
    let api = TestApi::start().await;
    let start_up = info(&api).await["next_job_id"].clone();

    let response = init(&api, "").await;

    assert_eq!(response.both(), (200, json!({"status": "success"})));
    let info = info(&api).await;
    assert_ne!(info["next_job_id"], start_up);
    assert_eq!(info["interval"], 10.0);
    assert!(due_at(&info) <= Utc::now());
}

#[tokio::test]
async fn init_recalibration_with_start_time() {
    let api = TestApi::start().await;
    let start = Utc::now() + TimeDelta::seconds(20);

    let response = init(&api, &format!("?start_timestamp={}", query_time(start))).await;

    assert_eq!(response.status, 200);
    let due = due_at(&info(&api).await);
    assert!((due - start).num_milliseconds().abs() < 1);
}

#[tokio::test]
async fn get_recalibration_info() {
    let api = TestApi::start().await;
    let initial = info(&api).await;
    let start = Utc::now() + TimeDelta::seconds(20);

    init(
        &api,
        &format!("?interval=4&start_timestamp={}", query_time(start)),
    )
    .await;
    let scheduled = info(&api).await;

    for (info, interval) in [(&initial, 10.0), (&scheduled, 4.0)] {
        let expected = json!({
            "current_job_id": null, "current_job_status": null,
            "current_job_started_at": null, "previous_job_id": null,
            "previous_job_status": null, "previous_job_started_at": null,
            "previous_job_ended_at": null, "previous_job_error": null,
            "next_job_id": info["next_job_id"], "next_job_status": "scheduled",
            "next_job_enqueued_at": info["next_job_enqueued_at"], "interval": interval
        });
        assert_eq!(info, &expected);
    }
    assert_ne!(initial["next_job_id"], scheduled["next_job_id"]);
}

#[tokio::test]
async fn cancel_default_recalibration() {
    let api = TestApi::start().await;

    let response = api.admin("POST", "/recalibration/cancel").await;

    assert_eq!(response.both(), (200, json!({"status": "success"})));
    assert_eq!(info(&api).await["next_job_id"], Value::Null);
}

/// Whatever the server's own timezone
#[tokio::test]
async fn init_recalibration_reads_a_naive_start_time_as_utc() {
    let api = TestApi::start().await;
    let start = DateTime::from_timestamp(Utc::now().timestamp() + 3600, 0).unwrap();

    let naive = start.format("%Y-%m-%dT%H:%M:%S");
    init(&api, &format!("?start_timestamp={naive}")).await;

    assert_eq!(due_at(&info(&api).await), start);
}

#[tokio::test]
async fn cancel_restarted_recalibration() {
    let api = TestApi::start().await;
    api.admin("POST", "/recalibration/cancel").await;
    let start = Utc::now() + TimeDelta::seconds(20);

    init(
        &api,
        &format!("?interval=4&start_timestamp={}", query_time(start)),
    )
    .await;
    assert_eq!(info(&api).await["next_job_status"], "scheduled");
    let response = api.admin("POST", "/recalibration/cancel").await;

    assert_eq!(response.both(), (200, json!({"status": "success"})));
    assert_eq!(info(&api).await["next_job_id"], Value::Null);
}

#[test]
#[ignore = "phase 4"]
fn recalibration_sends_the_calibration_to_mss() {}

#[test]
#[ignore = "phase 4"]
fn recalibration_reaches_what_the_device_runs_and_serves() {}

#[test]
#[ignore = "phase 4"]
fn failed_recalibration_schedules_the_next() {}

#[test]
#[ignore = "phase 4"]
fn a_recalibration_that_swallows_errors_still_stops_at_its_time_limit() {}

#[test]
#[ignore = "phase 4"]
fn ended_recalibrations_expire_after_their_ttl_but_the_last() {}

#[test]
#[ignore = "phase 4"]
fn recalibration_left_started_by_a_dead_worker_fails_as_a_new_one_starts() {}

#[test]
#[ignore = "phase 4"]
fn cancel_recalibration_while_one_runs() {}
