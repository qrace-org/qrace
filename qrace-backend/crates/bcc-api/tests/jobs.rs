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

//! tests/api/test_jobs.py, but for what needs the workers to run the jobs

mod common;

use bcc_db::{JobStatus, Stage};
use common::*;
use serde_json::{Value, json};

fn bearer(token: &str) -> Vec<(String, String)> {
    vec![
        ("authorization".to_owned(), format!("Bearer {token}")),
        ("content-type".to_owned(), "application/json".to_owned()),
    ]
}

async fn cancel_with_token(api: &TestApi, job_id: &str, token: &str, body: Value) -> Response {
    let path = format!("/jobs/{job_id}/cancel");
    api.send("POST", &path, &bearer(token), body.to_string())
        .await
}

async fn cancel_as(api: &TestApi, job_id: &str, from: &Mss, reason: &str) -> Response {
    let body = json!({"reason": reason});
    api.json(&format!("/jobs/{job_id}/cancel"), from, &body)
        .await
}

fn admin_of(user_id: &str) -> Mss {
    Mss {
        is_admin: Some("True".to_owned()),
        ..mss_user(user_id)
    }
}

/// An API whose device has published its calibration, as a job's upload needs, and a user
/// of it
async fn ready() -> (TestApi, String) {
    let api = TestApi::start().await;
    api.publish().await;
    let user = api.new_user().await;
    (api, user)
}

async fn submit(api: &TestApi, user: &str) -> String {
    let (job_id, response) = api.submit(user).await;
    assert_eq!(response.status, 200, "{}", response.json());
    job_id
}

/// A job of the user uploaded with its token, which is given too
async fn submit_with_token(api: &TestApi, user: &str) -> (String, String) {
    let job_id = uuid4();
    let token = api.token(user, &job_id).await;
    let response = api.upload(&token, &job_file(&job_id), "").await;
    assert_eq!(response.status, 200, "{}", response.json());
    (job_id, token)
}

#[tokio::test]
async fn job_token_expires_after_jwt_ttl() {
    let api = TestApi::start().await;
    let job_id = uuid4();
    let claims = bcc_mss::jwt::Claims {
        job_id: job_id.clone(),
        user_id: uuid4(),
        is_pulse_allowed: false,
    };
    let token = bcc_mss::jwt::encode(&claims, JWT_SECRET, -1.0);

    let response = cancel_with_token(&api, &job_id, &token, json!({})).await;

    assert_eq!(response.status, 401);
}

#[tokio::test]
async fn job_token_is_valid_on_a_device_whose_current_date_is_past() {
    let folder = tempfile::tempdir().unwrap();
    let mock = mss::MockMss::start().await;
    let current = [("CURRENT_DATE", "2025-10-01T00:00:00Z")];
    let devices = settings(folder.path(), DEVICES[0], &mock.url, &current);
    let mut api = TestApi::start().await;
    api.router = bcc_api::Api::start(&devices).await.unwrap().router();
    api.db = bcc_db::Db::connect(&devices.default_device().booking_db_url)
        .await
        .unwrap();
    let job_id = uuid4();
    let token = api.token(&uuid4(), &job_id).await;

    let response = cancel_with_token(&api, &job_id, &token, json!({})).await;

    assert_eq!(response.status, 404);
}

#[tokio::test]
async fn job_token_for_another_job_is_refused() {
    let api = TestApi::start().await;
    let token = api.token(&uuid4(), &uuid4()).await;

    let response = cancel_with_token(&api, &uuid4(), &token, json!({})).await;

    assert_eq!(response.status, 403);
}

#[tokio::test]
async fn submit_jobs_invalid_token() {
    let api = TestApi::start().await;

    let response = api.upload("token", &job_file(&uuid4()), "").await;

    assert_eq!(
        response.both(),
        (401, json!({"detail": "not authenticated"}))
    );
}

#[tokio::test]
async fn submit_jobs_without_token() {
    let api = TestApi::start().await;
    let headers = [(
        "content-type".to_owned(),
        "multipart/form-data; boundary=b".to_owned(),
    )];
    let body = format!(
        "--b\r\ncontent-disposition: form-data; name=\"upload_file\"; \
         filename=\"job.json\"\r\n\r\n{}\r\n--b--\r\n",
        job_file(&uuid4())
    );

    let response = api.send("POST", "/jobs", &headers, body).await;

    let expected = json!({"detail": "user not authenticated"});
    assert_eq!(response.both(), (401, expected));
}

#[tokio::test]
async fn upload_invalid_job() {
    let (api, user) = ready().await;
    let path = mss::fixture("invalid_jobs_to_upload.json");
    let jobs: Vec<Value> = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();

    for job in jobs {
        let token = api.token(&user, &uuid4()).await;

        let response = api.upload(&token, &job.to_string(), "").await;

        assert_eq!(response.status, 400, "{job}");
        let detail = response.detail();
        assert!(
            detail.as_str().unwrap().starts_with("Invalid file: "),
            "{detail}"
        );
    }
    assert!(
        api.jobs()
            .find(None, None, 0, None)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn duplicate_job_upload() {
    let (api, user) = ready().await;
    let job_id = uuid4();
    let token = api.token(&user, &job_id).await;
    let content = job_file(&job_id);

    let first = api.upload(&token, &content, "").await;
    let second = api.upload(&token, &content, "").await;
    let fresh = api.token(&user, &job_id).await;
    let third = api.upload(&fresh, &content, "").await;

    let expected = json!({"detail": format!("job {job_id} already exists")});
    assert_eq!(first.status, 200, "{}", first.json());
    assert_eq!(second.both(), (409, expected.clone()));
    assert_eq!(third.both(), (409, expected));
}

#[tokio::test]
async fn remove_job() {
    let (api, user) = ready().await;
    let (first, second) = (submit(&api, &user).await, submit(&api, &user).await);

    let response = api
        .mss("DELETE", &format!("/jobs/{first}"), &mss_user(&user))
        .await;

    assert_eq!(response.status, 200);
    let stored = api.jobs().find(None, None, 0, None).await.unwrap();
    let ids: Vec<_> = stored.into_iter().map(|job| job.job_id).collect();
    assert_eq!(ids, [second]);
}

#[tokio::test]
async fn remove_another_users_job() {
    let (api, user) = ready().await;
    let other = api.new_user().await;
    let job_id = submit(&api, &user).await;

    let response = api
        .mss("DELETE", &format!("/jobs/{job_id}"), &mss_user(&other))
        .await;

    let expected = json!({"detail": format!("Job {job_id} not found")});
    assert_eq!(response.both(), (404, expected));
    assert!(api.jobs().get_one(&job_id).await.is_ok());
}

#[tokio::test]
async fn admin_remove_job() {
    let (api, user) = ready().await;
    let admin = api.new_user().await;
    let job_id = submit(&api, &user).await;

    let response = api
        .mss("DELETE", &format!("/jobs/{job_id}"), &admin_of(&admin))
        .await;

    assert_eq!(response.status, 200);
    assert!(api.jobs().get_one(&job_id).await.is_err());
}

#[tokio::test]
async fn unauthenticated_remove_job() {
    let (api, user) = ready().await;
    let (job_id, token) = submit_with_token(&api, &user).await;
    let path = format!("/jobs/{job_id}");
    let expected = json!({"detail": "user not authenticated"});

    let deleted = api.anonymous("DELETE", &path).await;
    let viewed = api.send("GET", &path, &bearer(&token), "").await;

    assert_eq!(deleted.both(), (401, expected.clone()));
    assert_eq!(viewed.both(), (401, expected));
    assert!(api.jobs().get_one(&job_id).await.is_ok());
}

#[tokio::test]
async fn view_job() {
    let (api, user) = ready().await;
    let (job_id, uploaded) = api.submit(&user).await;

    let response = api.get(&format!("/jobs/{job_id}"), &user).await;
    let missing = api.get(&format!("/jobs/{}", uuid4()), &user).await;

    assert_eq!(response.both(), (200, uploaded.json()));
    assert_eq!(response.json()["status"], "pending");
    assert_eq!(missing.status, 404);
}

#[tokio::test]
async fn unauthenticated_view_job() {
    let (api, user) = ready().await;
    let (job_id, token) = submit_with_token(&api, &user).await;
    let path = format!("/jobs/{job_id}");
    let expected = json!({"detail": "user not authenticated"});

    let anonymous = api.anonymous("GET", &path).await;
    let with_token = api.send("GET", &path, &bearer(&token), "").await;

    assert_eq!(anonymous.both(), (401, expected.clone()));
    assert_eq!(with_token.both(), (401, expected));
}

#[tokio::test]
async fn unauthorized_view_job() {
    let (api, user) = ready().await;
    let other = api.new_user().await;
    let job_id = submit(&api, &user).await;

    let response = api.get(&format!("/jobs/{job_id}"), &other).await;

    let expected = json!({"detail": format!("Job {job_id} not found")});
    assert_eq!(response.both(), (404, expected));
}

#[tokio::test]
async fn admin_view_job() {
    let (api, user) = ready().await;
    let admin = api.new_user().await;
    let job_id = submit(&api, &user).await;

    let response = api
        .mss("GET", &format!("/jobs/{job_id}"), &admin_of(&admin))
        .await;

    assert_eq!(response.status, 200);
    assert_eq!(response.json()["user_id"], user);
}

#[tokio::test]
async fn jobs_are_listed_only_in_pages_of_at_most_a_thousand() {
    let api = TestApi::start().await;
    for query in ["?limit=0", "?limit=1001", "?skip=-1"] {
        let response = api.get(&format!("/jobs{query}"), "").await;

        assert_eq!(response.status, 422, "{query}");
    }
}

#[tokio::test]
async fn jobs_are_listed_a_hundred_at_a_time_unless_asked() {
    let api = TestApi::start().await;

    let response = api.get("/jobs", "").await;

    // the empty user has no profile, but lists its jobs
    assert_eq!(response.status, 200);
    assert_eq!(response.json()["limit"], 100);
}

fn ids(response: &Response) -> Vec<String> {
    response.json()["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|job| job["job_id"].as_str().unwrap().to_owned())
        .collect()
}

#[tokio::test]
async fn view_jobs() {
    let (api, user) = ready().await;
    let other = api.new_user().await;
    let mut own = Vec::new();
    for _ in 0..3 {
        own.push(submit(&api, &user).await);
        submit(&api, &other).await;
    }
    let mut all = ids(&api.get("/jobs", &user).await);
    all.sort();
    own.sort();
    assert_eq!(all, own);
    let ordered = ids(&api.get("/jobs", &user).await);

    for (skip, limit) in [(0, 100), (0, 1), (1, 2), (5, 2)] {
        let response = api
            .get(&format!("/jobs?skip={skip}&limit={limit}"), &user)
            .await;

        let expected: Vec<_> = ordered.iter().skip(skip).take(limit).cloned().collect();
        assert_eq!(response.status, 200);
        assert_eq!(ids(&response), expected);
        // without the fields that are null
        assert!(!response.body.windows(4).any(|bytes| bytes == b"null"));
    }
}

#[tokio::test]
async fn view_jobs_by_status() {
    let api = TestApi::start().await;
    let user = api.new_user().await;
    let statuses = [
        JobStatus::Pending,
        JobStatus::Executing,
        JobStatus::Failed,
        JobStatus::Successful,
        JobStatus::Cancelled,
    ];
    let mut jobs = Vec::new();
    for status in statuses {
        jobs.push(api.insert_job(&user, status).await);
    }

    for job in jobs {
        let status = job.status.as_str();
        let response = api.get(&format!("/jobs?status={status}"), &user).await;

        assert_eq!(ids(&response), [job.job_id]);
    }
}

#[tokio::test]
async fn unauthenticated_view_jobs() {
    let api = TestApi::start().await;
    let token = api.token(&uuid4(), &uuid4()).await;
    let expected = json!({"detail": "user not authenticated"});

    let anonymous = api.anonymous("GET", "/jobs").await;
    let with_token = api.send("GET", "/jobs", &bearer(&token), "").await;

    assert_eq!(anonymous.both(), (401, expected.clone()));
    assert_eq!(with_token.both(), (401, expected));
}

/// The job is stored as cancelled, for the reason
async fn assert_cancelled(api: &TestApi, job_id: &str, reason: &str) {
    let job = api.jobs().get_one(job_id).await.unwrap();
    assert_eq!(job.status, JobStatus::Cancelled);
    assert_eq!(job.cancellation_reason.as_deref(), Some(reason));
}

#[tokio::test]
async fn cancel_job_via_mss() {
    let (api, user) = ready().await;
    let job_id = submit(&api, &user).await;

    let response = cancel_as(&api, &job_id, &mss_user(&user), "just testing").await;

    let detail = format!("Job of id {job_id} cancelled");
    let expected = json!({"status": "success", "detail": detail});
    assert_eq!(response.both(), (200, expected));
    assert_cancelled(&api, &job_id, "just testing").await;
}

#[tokio::test]
async fn cancel_job_directly() {
    let (api, user) = ready().await;
    let (job_id, token) = submit_with_token(&api, &user).await;

    let body = json!({"reason": "just testing"});
    let response = cancel_with_token(&api, &job_id, &token, body).await;

    assert_eq!(response.status, 200);
    assert_cancelled(&api, &job_id, "just testing").await;
    let stored = api.jobs().get_one(&job_id).await.unwrap();
    assert_eq!(stored.stage, Stage::PreProcQ);
}

/// A job cancelled with its job token, not through MSS, still reaches MSS
#[tokio::test]
async fn job_cancelled_directly_is_sent_to_mss() {
    let (api, user) = ready().await;
    let (job_id, token) = submit_with_token(&api, &user).await;

    let body = json!({"reason": "just testing"});
    cancel_with_token(&api, &job_id, &token, body).await;

    let events = api.mss.sent_events();
    let update = events
        .iter()
        .rev()
        .find(|event| event["name"] == "job_updated")
        .expect("an update");
    assert_eq!(update["data"]["job_id"], job_id);
    assert_eq!(update["data"]["status"], "cancelled");
    assert_eq!(update["data"]["cancellation_reason"], "just testing");
}

#[tokio::test]
async fn api_answers_its_health_check_while_a_cancel_waits_on_mss() {
    for is_delete in [false, true] {
        let (api, user) = ready().await;
        let job_id = submit(&api, &user).await;
        api.mss.state.lock().unwrap().is_silent = true;
        let api = std::sync::Arc::new(api);

        let waiting = tokio::spawn({
            let (api, user) = (api.clone(), user.clone());
            async move {
                if is_delete {
                    let path = format!("/jobs/{job_id}");
                    api.mss("DELETE", &path, &mss_user(&user)).await.status
                } else {
                    cancel_as(&api, &job_id, &mss_user(&user), "no")
                        .await
                        .status
                }
            }
        });
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        let response = api.anonymous("GET", "/health").await;

        assert!(!waiting.is_finished());
        assert_eq!(response.status, 200);
        assert_eq!(waiting.await.unwrap(), 200);
    }
}

async fn is_booking_excluded(api: &TestApi, job_id: &str) -> bool {
    let bcc_db::Db::Sqlite(pool) = &api.db else {
        panic!("the tests run on SQLite");
    };
    let row: (bool,) = sqlx::query_as("SELECT is_booking_excluded FROM job WHERE job_id = $1")
        .bind(job_id)
        .fetch_one(pool)
        .await
        .unwrap();
    row.0
}

#[tokio::test]
async fn job_forced_to_the_normal_queue_waits_outside_bookings() {
    let (api, user) = ready().await;
    for (query, expected) in [("?force_normal_queue=true", true), ("", false)] {
        let job_id = uuid4();
        let token = api.token(&user, &job_id).await;

        let response = api.upload(&token, &job_file(&job_id), query).await;

        assert_eq!(response.status, 200);
        assert_eq!(is_booking_excluded(&api, &job_id).await, expected);
    }
}

#[tokio::test]
async fn files_of_a_deleted_job_are_deleted() {
    let (api, user) = ready().await;
    let job_id = submit(&api, &user).await;
    let settings = api.devices.default_device();
    let files = [
        settings.job_upload_pool().join(&job_id),
        settings.log_file_pool().join(format!("{job_id}.hdf5")),
    ];
    std::fs::write(&files[1], "results").unwrap();
    assert!(files.iter().all(|file| file.exists()));

    api.mss("DELETE", &format!("/jobs/{job_id}"), &mss_user(&user))
        .await;

    assert!(files.iter().all(|file| !file.exists()));
}

#[tokio::test]
async fn experiment_folder_of_a_deleted_job_is_deleted() {
    let (api, user) = ready().await;
    let job_id = submit(&api, &user).await;
    let folder = api
        .devices
        .default_device()
        .executor_data_dir()
        .join(&job_id);
    std::fs::create_dir_all(&folder).unwrap();
    api.jobs()
        .set_experiment_folder(&job_id, folder.to_str().unwrap())
        .await
        .unwrap();

    api.mss("DELETE", &format!("/jobs/{job_id}"), &mss_user(&user))
        .await;

    assert!(!folder.exists());
}

#[tokio::test]
async fn mss_admin_new_to_the_device_views_and_cancels_job() {
    let (api, user) = ready().await;
    let job_id = submit(&api, &user).await;
    let admin = uuid4();

    let viewed = api
        .mss("GET", &format!("/jobs/{job_id}"), &admin_of(&admin))
        .await;
    let cancelled = cancel_as(&api, &job_id, &admin_of(&admin), "no").await;

    assert_eq!(viewed.status, 200);
    assert_eq!(cancelled.status, 200);
}

#[tokio::test]
async fn cancel_finished_job() {
    let api = TestApi::start().await;
    let user = api.new_user().await;
    let job = api.insert_job(&user, JobStatus::Successful).await;

    let response = cancel_as(&api, &job.job_id, &mss_user(&user), "no").await;

    assert_eq!(response.status, 406);
    let stored = api.jobs().get_one(&job.job_id).await.unwrap();
    assert_eq!(stored.status, JobStatus::Successful);
}

#[tokio::test]
async fn remove_cancelled_job() {
    let (api, user) = ready().await;
    let job_id = submit(&api, &user).await;
    cancel_as(&api, &job_id, &mss_user(&user), "no").await;

    let response = api
        .mss("DELETE", &format!("/jobs/{job_id}"), &mss_user(&user))
        .await;

    assert_eq!(response.status, 200);
    assert!(api.jobs().get_one(&job_id).await.is_err());
}

#[tokio::test]
async fn cancel_another_users_job() {
    let (api, user) = ready().await;
    let other = api.new_user().await;
    let job_id = submit(&api, &user).await;

    let response = cancel_as(&api, &job_id, &mss_user(&other), "just testing").await;

    let expected = json!({"detail": format!("Job {job_id} not found")});
    assert_eq!(response.both(), (404, expected));
    let stored = api.jobs().get_one(&job_id).await.unwrap();
    assert_eq!(stored.status, JobStatus::Pending);
}

#[tokio::test]
async fn admin_cancel_job() {
    let (api, user) = ready().await;
    let admin = api.new_user().await;
    let job_id = submit(&api, &user).await;

    let response = cancel_as(&api, &job_id, &admin_of(&admin), "just testing").await;

    assert_eq!(response.status, 200);
    assert_cancelled(&api, &job_id, "just testing").await;
}

#[tokio::test]
async fn unauthenticated_cancel_job() {
    let (api, user) = ready().await;
    let job_id = submit(&api, &user).await;
    let headers = [("content-type".to_owned(), "application/json".to_owned())];

    let path = format!("/jobs/{job_id}/cancel");
    let response = api.send("POST", &path, &headers, r#"{"reason":"x"}"#).await;

    let expected = json!({"detail": "user not authenticated"});
    assert_eq!(response.both(), (401, expected));
}

#[test]
#[ignore = "phase 4"]
fn submit_jobs_no_booking() {}

#[test]
#[ignore = "phase 4"]
fn submit_jobs_in_active_booking() {}

#[test]
#[ignore = "phase 4"]
fn submit_jobs_in_idle_booking() {}

#[test]
#[ignore = "phase 4"]
fn submit_jobs_in_idle_booking_before_another() {}

#[test]
#[ignore = "phase 4"]
fn booker_job_longer_than_the_time_left_fails() {}

#[test]
#[ignore = "phase 4"]
fn others_jobs_run_once_a_booker_whose_execution_failed_is_idle() {}

#[test]
#[ignore = "phase 4"]
fn job_whose_booking_ended_in_preprocessing_runs() {}

#[test]
#[ignore = "phase 4"]
fn submit_long_jobs_before_booking() {}

#[test]
#[ignore = "phase 4"]
fn failed_job_is_marked_failed_and_sent_to_mss() {}

#[test]
#[ignore = "phase 4"]
fn finished_job_is_sent_to_mss_with_its_results() {}

#[test]
#[ignore = "phase 4"]
fn worker_deadline_covers_the_whole_time_limit_of_its_stage() {}

#[test]
#[ignore = "phase 4"]
fn job_finished_while_mss_is_unreachable_reaches_it_once_back() {}

#[test]
#[ignore = "phase 4"]
fn job_failed_while_mss_is_unreachable_reaches_it_once_back() {}

#[test]
#[ignore = "phase 4"]
fn dead_workers_job_failed_while_mss_is_unreachable_reaches_it_once_back() {}

#[test]
#[ignore = "phase 4"]
fn cancelled_job_is_not_executed() {}

#[test]
#[ignore = "phase 4"]
fn job_cancelled_while_it_postprocesses_stays_cancelled() {}

#[test]
#[ignore = "phase 4"]
fn job_cancelled_while_it_executes_stays_cancelled_if_the_execution_fails() {}

#[test]
#[ignore = "phase 4"]
fn job_deleted_as_a_stage_ends_leaves_the_worker_running() {}

#[test]
#[ignore = "phase 4"]
fn job_deleted_while_it_postprocesses_leaves_the_worker_running() {}

#[test]
#[ignore = "phase 4"]
fn job_deleted_before_a_sweep_fails_it_leaves_the_worker_running() {}

#[test]
#[ignore = "phase 4"]
fn job_timed_out_in_execution_is_failed_once() {}

#[test]
#[ignore = "phase 4"]
fn job_that_ended_is_not_failed_by_a_sweep_that_picked_it_before() {}

#[test]
#[ignore = "phase 4"]
fn job_waiting_to_execute_past_the_limit_fails() {}

#[test]
#[ignore = "phase 4"]
fn job_whose_worker_died_fails_after_its_time_limit() {}

#[test]
#[ignore = "phase 4"]
fn files_of_an_expired_job_are_deleted() {}

#[test]
#[ignore = "phase 4"]
fn job_at_a_stage_without_a_time_limit_outlives_the_store_ttl() {}

#[test]
#[ignore = "phase 4"]
fn waiting_workers_are_woken_for_a_new_job() {}

#[test]
#[ignore = "phase 4"]
fn cancel_of_a_job_that_ends_meanwhile_is_refused() {}
