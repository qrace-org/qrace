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

//! The bookings, the projects and the requests of a user of the stand-in that every language uses.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use qrace::{
    Backend, BookingRules, Project, Provider, QuantumCircuit, Request, RequestStatus, RunOptions,
};
use qrace_control::ErrorKind;

/// 1 January 2100 at 9 in UTC, when someone else has booked the backend.
const NINE: Duration = Duration::from_secs(4_102_477_200);
const HOUR: Duration = Duration::from_secs(3600);

fn get_provider() -> Provider {
    Provider::new(&qrace_sdk_stand_in::start().unwrap(), "app-token").unwrap()
}

fn get_backend() -> Backend {
    get_provider().get_backend("sim_3q").unwrap()
}

/// The time so many hours after nine.
fn get_time(hours: u32) -> SystemTime {
    UNIX_EPOCH + NINE + hours * HOUR
}

#[test]
fn a_backend_is_booked_and_the_booking_moved_and_cancelled() {
    let backend = get_backend();

    let id = backend.create_booking(get_time(1), get_time(2)).unwrap();
    backend
        .change_booking(&id, get_time(3), get_time(4))
        .unwrap();
    let mine = backend.my_bookings().unwrap();
    let all = backend.bookings().unwrap();
    backend.cancel_booking(&id).unwrap();

    assert_eq!(mine.len(), 1);
    assert_eq!((&*mine[0].id, &*mine[0].user_id), (&*id, "ada"));
    assert_eq!(
        (mine[0].starts_at, mine[0].ends_at),
        (get_time(3), get_time(4))
    );
    assert_eq!(all.len(), 2);
    assert_eq!((&*all[0].user_id, all[0].starts_at), ("", get_time(0)));
    assert!(backend.my_bookings().unwrap().is_empty());
}

#[test]
fn a_booking_that_cannot_be_is_refused() {
    let backend = get_backend();

    let taken = backend
        .create_booking(get_time(0), get_time(1))
        .unwrap_err();
    let too_early = backend.create_booking(UNIX_EPOCH - HOUR, get_time(1));
    let no_id = backend.cancel_booking("../jobs").unwrap_err();

    assert_eq!(taken.kind, ErrorKind::InvalidInput);
    assert!(taken.message.ends_with("another booking is in the way"));
    assert_eq!(too_early.unwrap_err().kind, ErrorKind::InvalidInput);
    assert_eq!(no_id.message, "'../jobs' is not the id of a booking");
}

#[test]
fn the_rules_for_bookings_are_read() {
    let rules = get_backend().booking_rules().unwrap();

    let expected = BookingRules {
        min_length: Duration::from_secs(60),
        max_length: 2 * HOUR,
        max_per_day: 4,
        max_idle_time: Duration::from_secs(300),
        max_days_ahead: 14,
    };
    assert_eq!(rules, expected);
}

#[test]
fn the_projects_of_a_user_are_listed_with_the_time_left() {
    let projects = get_provider().projects().unwrap();

    let expected = Project {
        id: "project-2".to_owned(),
        name: "Qubit physics".to_owned(),
        description: "Coherence of new chips".to_owned(),
        is_personal: false,
        is_active: false,
        is_pulse_allowed: true,
        qpu_seconds: -1.5,
    };
    assert_eq!(projects.len(), 2);
    assert!(projects[0].is_personal);
    assert_eq!(projects[1], expected);
}

#[test]
fn time_is_asked_for_and_the_answer_read() {
    let provider = get_provider();

    let id = provider
        .create_time_request("project-2", 7200.0, "One more sweep")
        .unwrap();
    let requests = provider.requests().unwrap();

    let granted = Request {
        id: "granted-request".to_owned(),
        kind: "time".to_owned(),
        project_name: "Qubit physics".to_owned(),
        qpu_seconds: 3600.0,
        reason: "A sweep of all couplers".to_owned(),
        status: RequestStatus::Granted,
        answer: "Half of it for now".to_owned(),
        granted_qpu_seconds: 1800.0,
        created_at: UNIX_EPOCH + Duration::from_secs(1_798_452_000),
    };
    assert_eq!(requests.len(), 2);
    assert_eq!((&requests[0].id, requests[0].qpu_seconds), (&id, 7200.0));
    assert_eq!(requests[0].reason, "One more sweep");
    assert_eq!(requests[0].status, RequestStatus::Pending);
    assert_eq!(requests[1], granted);
}

#[test]
fn a_list_of_more_than_one_part_is_read_whole() {
    let provider = get_provider();
    for _ in 0..200 {
        let asked = provider.create_time_request("project-2", 60.0, "One more sweep");
        asked.unwrap();
    }

    let requests = provider.requests().unwrap();

    assert_eq!(requests.len(), 201);
    assert_eq!(requests[200].id, "granted-request");
}

#[test]
fn a_time_that_is_no_number_is_not_asked_for() {
    let provider = Provider::new("http://127.0.0.1:1", "app-token").unwrap();

    let refused = provider.create_time_request("project-2", f64::NAN, "One more sweep");

    assert_eq!(refused.unwrap_err().kind, ErrorKind::InvalidInput);
}

#[test]
fn a_job_takes_the_time_of_the_project_it_names() {
    let mut circuit = QuantumCircuit::new(1, 1).unwrap();
    circuit.measure(0, 0).unwrap();
    let run = |project_id: &str| {
        let options = RunOptions {
            project_id: Some(project_id.to_owned()),
            ..RunOptions::default()
        };
        get_backend().run(&[circuit.clone()], &options)
    };

    let refused = run("project-3").unwrap_err();

    assert!(run("project-1").is_ok());
    assert!(refused.message.ends_with("there is no such project"));
}
