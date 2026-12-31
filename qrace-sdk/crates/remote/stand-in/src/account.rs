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

//! The bookings, the projects and the requests of the user of a stand-in.

use serde_json::{Value, json};

use crate::http::Request;
use crate::{Answer, refuse, reply};

/// What the user has booked and asked for since the stand-in started.
#[derive(Default)]
pub(crate) struct Account {
    bookings: Vec<Value>,
    /// The newest first.
    requests: Vec<Value>,
    /// How many bookings and requests there were, which number the next one.
    count: usize,
}

impl Account {
    pub(crate) fn list_bookings(&self, request: &Request) -> Answer {
        if get_parameter(request, "since").is_none() {
            return refuse(422, "name the time since when to list bookings");
        }
        let mut bookings = self.bookings.clone();
        if !get_parameter(request, "mine").is_some() {
            bookings.insert(0, get_booking_of_another());
        }
        reply_with_part(request, bookings)
    }

    pub(crate) fn create_booking(&mut self, request: &Request) -> Answer {
        let mut booking = read_json(request);
        if booking["starts_at"] == get_booking_of_another()["starts_at"] {
            return refuse(409, "another booking is in the way");
        }
        booking["id"] = self.make_id("booking");
        booking["user_id"] = json!("ada");
        self.bookings.push(booking.clone());
        reply(201, booking)
    }

    pub(crate) fn change_booking(&mut self, id: &str, request: &Request) -> Answer {
        let times = read_json(request);
        let Some(booking) = self.bookings.iter_mut().find(|found| found["id"] == id) else {
            return refuse(404, "there is no such booking");
        };
        booking["starts_at"] = times["starts_at"].clone();
        booking["ends_at"] = times["ends_at"].clone();
        reply(200, booking.clone())
    }

    pub(crate) fn cancel_booking(&mut self, id: &str) -> Answer {
        let count = self.bookings.len();
        self.bookings.retain(|booking| booking["id"] != id);
        match self.bookings.len() == count {
            true => refuse(404, "there is no such booking"),
            false => reply(200, json!({})),
        }
    }

    pub(crate) fn list_requests(&self, request: &Request) -> Answer {
        let mut requests = self.requests.clone();
        requests.push(get_granted_request());
        reply_with_part(request, requests)
    }

    pub(crate) fn create_request(&mut self, request: &Request) -> Answer {
        let new = read_json(request);
        if !is_project(&new["wish"]["project_id"]) {
            return refuse(404, "there is no such project");
        }
        let request = json!({
            "id": self.make_id("request"),
            "wish": new["wish"],
            "project_name": "Qubit physics",
            "reason": new["reason"],
            "status": "pending",
            "answer": null,
            "created_at": "2026-12-29T10:00:00Z",
            "granted_qpu_seconds": null,
        });
        self.requests.insert(0, request.clone());
        reply(201, request)
    }

    fn make_id(&mut self, what: &str) -> Value {
        self.count += 1;
        json!(format!("new-{what}-{}", self.count))
    }
}

pub(crate) fn get_booking_rules() -> Value {
    json!({
        "min_length": 60.0,
        "max_length": 7200.0,
        "max_per_day": 4,
        "max_idle_time": 300,
        "max_days_ahead": 14,
    })
}

pub(crate) fn get_projects() -> Value {
    json!({"data": [
        {
            "id": "project-1",
            "name": "ada@example.com",
            "description": "",
            "is_personal": true,
            "is_active": true,
            "is_pulse_allowed": false,
            "qpu_seconds": 60.0,
        },
        {
            "id": "project-2",
            "name": "Qubit physics",
            "description": "Coherence of new chips",
            "is_personal": false,
            "is_active": false,
            "is_pulse_allowed": true,
            "qpu_seconds": -1.5,
        },
    ]})
}

/// Whether the user is in a project of this id.
pub(crate) fn is_project(id: &Value) -> bool {
    id == "project-1" || id == "project-2"
}

/// A booking of someone else, whose name is not told.
fn get_booking_of_another() -> Value {
    json!({
        "id": "booking-of-another",
        "starts_at": "2100-01-01T09:00:00Z",
        "ends_at": "2100-01-01T10:00:00Z",
    })
}

fn get_granted_request() -> Value {
    json!({
        "id": "granted-request",
        "wish": {"kind": "time", "project_id": "project-2", "qpu_seconds": 3600.0},
        "project_name": "Qubit physics",
        "reason": "A sweep of all couplers",
        "status": "granted",
        "answer": "Half of it for now",
        "created_at": "2026-12-28T10:00:00Z",
        "granted_qpu_seconds": 1800.0,
    })
}

/// Answers with the part of a list that a request asks for, as a cloud does.
fn reply_with_part(request: &Request, listed: Vec<Value>) -> Answer {
    let get_number = |name| get_parameter(request, name)?.parse().ok();
    let (Some(skip), Some(limit)) = (get_number("skip"), get_number("limit")) else {
        return refuse(422, "name the part of the list");
    };
    let part: Vec<_> = listed.into_iter().skip(skip).take(limit).collect();
    reply(200, json!({"data": part}))
}

fn get_parameter<'a>(request: &'a Request, name: &str) -> Option<&'a str> {
    let mut parameters = request
        .query
        .split('&')
        .filter_map(|text| text.split_once('='));
    parameters
        .find(|(found, _)| *found == name)
        .map(|(_, value)| value)
}

fn read_json(request: &Request) -> Value {
    serde_json::from_str(&request.body).unwrap_or_default()
}
