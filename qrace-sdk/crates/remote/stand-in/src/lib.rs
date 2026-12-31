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

//! Stands in for a cloud in the tests of every language.
//!
//! It knows two chips: `sim_3q`, whose qubits 0 and 1 are coupled and 1 and 2 are, and
//! `offline`. The token of its one user is `app-token`.
//!
//! - A job is queued when it is first asked about, and done from then on.
//! - Half the shots of a circuit measure 0 on every bit, and the others measure 1.
//! - Of a job of `meas_level` 1, the points of the two halves are -1+0.5i and 1+0.5i. Of one of
//!   `meas_level` 0, the signal is 0+0.5i, 1+0.5i, 2+0.5i and 3+0.5i.
//! - A job of more than 1,000,000 shots is refused.
//! - The job `failed-job` has failed, and `queued-job` waits forever.
//! - Its user is in the projects `project-1` and `project-2`, and was granted time for the second.
//! - Someone else has booked `sim_3q` from 9 to 10 on 1 January 2100, UTC. A booking that starts
//!   then too is refused.
//!
//! It is also a runner that can be asked directly, by the client `lab` with the key in
//! `client_key.pem`, whose signatures it does not check. Each user of the client has jobs of
//! their own.

mod account;
mod http;
mod measuring;

use std::collections::HashMap;
use std::fs::{self, Permissions};
use std::io;
use std::net::TcpListener;
use std::os::unix::fs::PermissionsExt;
use std::thread;

use account::{Account, get_booking_rules, get_projects, is_project};
use http::{Body, Request, read_request, write_answer};
use measuring::{get_data_file, measure_circuits};
use serde_json::{Value, json};

const APP_TOKEN: &str = "Bearer app-token";
const JOB_TOKEN: &str = "Bearer job-token";
const CLIENT: &str = "lab";
const CLIENT_KEY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/client_key.pem");
const MAX_SHOTS: u64 = 1_000_000;

/// An HTTP status and what goes with it.
type Answer = (u16, Body);

/// Starts a stand-in on a free port of this computer, and gives its URL. It runs until the
/// program ends.
pub fn start() -> io::Result<String> {
    // Git does not keep who may read a file, and a key that everyone can read is refused.
    fs::set_permissions(CLIENT_KEY, Permissions::from_mode(0o600))?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let url = format!("http://{}", listener.local_addr()?);
    let mut server = Server {
        url: url.clone(),
        jobs: HashMap::new(),
        account: Account::default(),
    };
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            // A client that goes away in the middle of a request is no matter for the next one.
            if let Ok(request) = read_request(&stream) {
                let (status, body) = server.get_answer(&request);
                let _ = write_answer(&stream, status, &body);
            }
        }
    });
    Ok(url)
}

struct Server {
    url: String,
    jobs: HashMap<String, Job>,
    account: Account,
}

/// A job that was made here.
#[derive(Default)]
struct Job {
    /// What was uploaded: the circuits and how to run them.
    params: Value,
    /// Whom of a client's users it is of, if a client sent it.
    user: String,
    is_cancelled: bool,
    was_asked_about: bool,
}

impl Server {
    fn get_answer(&mut self, request: &Request) -> Answer {
        if !request.client.is_empty() {
            return self.get_answer_to_client(request);
        }
        let path: Vec<&str> = request.path.trim_matches('/').split('/').collect();
        let expected_token = match path[0] {
            "uploads" => JOB_TOKEN,
            _ => APP_TOKEN,
        };
        if request.authorization != expected_token {
            return refuse(401, "the token is not valid");
        }
        match (request.method.as_str(), path.as_slice()) {
            ("GET", ["devices"]) => reply(200, json!({"data": get_devices()})),
            ("GET", ["calibrations", "sim_3q"]) => reply(200, get_calibration()),
            ("POST", ["jobs"]) => self.make_job(request),
            ("GET", ["jobs", job_id]) => self.get_job(job_id),
            ("GET", ["jobs", job_id, "data"]) => self.get_file(job_id),
            ("POST", ["jobs", job_id, "cancel"]) => self.cancel_job(job_id),
            ("DELETE", ["jobs", job_id]) => self.delete_job(job_id),
            ("GET", ["projects"]) => reply(200, get_projects()),
            ("GET", ["requests"]) => self.account.list_requests(request),
            ("POST", ["requests"]) => self.account.create_request(request),
            ("GET", ["devices", "sim_3q", "booking-rules"]) => reply(200, get_booking_rules()),
            ("GET", ["devices", "sim_3q", "bookings"]) => self.account.list_bookings(request),
            ("POST", ["devices", "sim_3q", "bookings"]) => self.account.create_booking(request),
            ("PUT", ["devices", "sim_3q", "bookings", id]) => {
                self.account.change_booking(id, request)
            }
            ("DELETE", ["devices", "sim_3q", "bookings", id]) => self.account.cancel_booking(id),
            ("POST", ["uploads"]) => self.upload_job(&request.body),
            _ => refuse(404, &format!("there is no {}", request.path)),
        }
    }

    /// Answers as a runner with no cloud.
    fn get_answer_to_client(&mut self, request: &Request) -> Answer {
        if request.client != CLIENT {
            return refuse(401, "user not authenticated");
        }
        let path: Vec<&str> = request.path.trim_matches('/').split('/').collect();
        if let ["sim_3q", "jobs" | "logfiles", job_id, ..] = path.as_slice()
            && let Some(job) = self.jobs.get(*job_id)
            && job.user != request.user
        {
            return refuse(404, "there is no such job");
        }
        match (request.method.as_str(), path.as_slice()) {
            ("GET", ["devices"]) => reply(200, json!(["sim_3q", "offline"])),
            ("GET", ["sim_3q", "static-properties"]) => reply(200, get_simulator()),
            ("GET", ["offline", "static-properties"]) => reply(200, get_offline_device()),
            ("GET", ["sim_3q", "dynamic-properties"]) => reply(200, get_calibration()),
            ("POST", ["sim_3q", "jobs"]) => self.take_job(request),
            ("GET", ["sim_3q", "jobs", job_id]) => self.get_job(job_id),
            ("DELETE", ["sim_3q", "jobs", job_id]) => self.delete_job(job_id),
            ("POST", ["sim_3q", "jobs", job_id, "cancel"]) => self.cancel_job(job_id),
            ("GET", ["sim_3q", "logfiles", job_id]) => self.get_file(job_id),
            _ => refuse(404, &format!("there is no {}", request.path)),
        }
    }

    /// Takes a job that a client made itself.
    fn take_job(&mut self, request: &Request) -> Answer {
        let uploaded = read_json_part(&request.body).unwrap_or_default();
        let job_id = uploaded["job_id"].as_str().unwrap_or_default().to_owned();
        let job = Job {
            user: request.user.clone(),
            ..Job::default()
        };
        self.jobs.insert(job_id, job);
        self.upload_job(&request.body)
    }

    fn make_job(&mut self, request: &Request) -> Answer {
        let new: Value = serde_json::from_str(&request.body).unwrap_or_default();
        if !new["project_id"].is_null() && !is_project(&new["project_id"]) {
            return refuse(404, "there is no such project");
        }
        let job_id = format!("job-{}", self.jobs.len() + 1);
        let answer = json!({
            "job_id": job_id,
            "upload_url": format!("{}/uploads", self.url),
            "access_token": "job-token",
        });
        self.jobs.insert(job_id, Job::default());
        reply(201, answer)
    }

    /// Takes the file of a job, which comes as one part of a form.
    fn upload_job(&mut self, form: &str) -> Answer {
        let Some(uploaded) = read_json_part(form) else {
            return refuse(422, "the job is not JSON");
        };
        let job_id = uploaded["job_id"].as_str().unwrap_or_default();
        let Some(job) = self.jobs.get_mut(job_id) else {
            return refuse(404, "there is no such job");
        };
        job.params = uploaded["params"].clone();
        if job.params["shots"].as_u64() > Some(MAX_SHOTS) {
            return refuse(422, &format!("a job has at most {MAX_SHOTS} shots"));
        }
        reply(201, json!({}))
    }

    fn get_job(&mut self, job_id: &str) -> Answer {
        match job_id {
            "queued-job" => return reply(200, json!({"status": "pending"})),
            "failed-job" => {
                let reason = "qubit 0 is not calibrated";
                return reply(200, json!({"status": "failed", "failure_reason": reason}));
            }
            _ => {}
        }
        let Some(job) = self.jobs.get_mut(job_id) else {
            return refuse(404, "there is no such job");
        };
        if job.is_cancelled {
            return reply(200, json!({"status": "cancelled"}));
        }
        if !job.was_asked_about {
            job.was_asked_about = true;
            return reply(200, json!({"status": "pending"}));
        }
        let result = json!({
            "memory": measure_circuits(&job.params),
            "shots": job.params["shots"],
            "meas_level": job.params["meas_level"],
            "circuits": job.params["circuits"],
        });
        reply(200, json!({"status": "successful", "result": result}))
    }

    fn get_file(&self, job_id: &str) -> Answer {
        match self.jobs.get(job_id) {
            Some(job) => (200, Body::File(get_data_file(job_id, &job.params))),
            None => refuse(404, "there is no such job"),
        }
    }

    fn delete_job(&mut self, job_id: &str) -> Answer {
        match self.jobs.remove(job_id) {
            Some(_) => reply(200, json!({})),
            None => refuse(404, "there is no such job"),
        }
    }

    fn cancel_job(&mut self, job_id: &str) -> Answer {
        match self.jobs.get_mut(job_id) {
            Some(job) => {
                job.is_cancelled = true;
                reply(200, json!({}))
            }
            None => refuse(404, "there is no such job"),
        }
    }
}

fn reply(status: u16, json: Value) -> Answer {
    (status, Body::Json(json))
}

fn refuse(status: u16, reason: &str) -> Answer {
    reply(status, json!({"detail": reason}))
}

fn get_devices() -> Value {
    json!([get_simulator(), get_offline_device()])
}

fn get_simulator() -> Value {
    json!({
        "name": "sim_3q",
        "version": "2027.1.0-rc.6",
        "description": "Three qubits in a row",
        "number_of_qubits": 3,
        "is_online": true,
        "is_simulator": true,
        "characterized": true,
        "coupling_map": [[0, 1], [1, 0], [1, 2], [2, 1]],
        "qubit_ids_coupler_map": [[[0, 1], 0], [[1, 2], 1]],
    })
}

fn get_offline_device() -> Value {
    json!({
        "name": "offline",
        "version": "2027.1.0-rc.6",
        "number_of_qubits": 1,
        "is_online": false,
        "is_simulator": false,
        "characterized": false,
        "coupling_map": [],
    })
}

fn get_calibration() -> Value {
    json!({
        "last_calibrated": "2026-12-28T10:00:00Z",
        "qubits": [{"id": 0}, {"id": 1}, {"id": 2}],
        "couplers": [{"id": 0}, {"id": 1}],
    })
}

fn read_json_part(form: &str) -> Option<Value> {
    let start = form.find('{')?;
    let end = form.rfind('}')?;
    serde_json::from_str(&form[start..=end]).ok()
}
