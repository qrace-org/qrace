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

//! Stands in for a Tergite server and the backend beside it, in the tests of every language.
//!
//! It knows two backends: `sim_3q`, whose qubits 0 and 1 are coupled and 1 and 2 are, and
//! `offline`. The token of its one account is `app-token`.
//!
//! - A job is queued when it is first asked about, and done from then on.
//! - Half the shots of a circuit measure 0 on every bit, and the others measure 1.
//! - A job of more than 1,000,000 shots is refused.
//! - The job `failed-job` has failed, and `queued-job` waits forever.
//!
//! It is also a backend that can be asked directly, by the client `lab` with the key in
//! `client_key.pem`, whose signatures it does not check. Each user of the client has jobs of
//! their own.

mod http;

use std::collections::HashMap;
use std::fs::{self, Permissions};
use std::io;
use std::net::TcpListener;
use std::os::unix::fs::PermissionsExt;
use std::thread;

use http::{Request, read_request, write_answer};
use serde_json::{Value, json};

const APP_TOKEN: &str = "Bearer app-token";
const JOB_TOKEN: &str = "Bearer job-token";
const CLIENT: &str = "lab";
const CLIENT_KEY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/client_key.pem");
const MAX_SHOTS: u64 = 1_000_000;

/// An HTTP status and the JSON that goes with it.
type Answer = (u16, Value);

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
    };
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            // A client that goes away in the middle of a request is no matter for the next one.
            if let Ok(request) = read_request(&stream) {
                let _ = write_answer(&stream, server.get_answer(&request));
            }
        }
    });
    Ok(url)
}

struct Server {
    url: String,
    jobs: HashMap<String, Job>,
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
            "backend" => JOB_TOKEN,
            _ => APP_TOKEN,
        };
        if request.authorization != expected_token {
            return refuse(401, "the token is not valid");
        }
        match (request.method.as_str(), path.as_slice()) {
            ("GET", ["devices"]) => (200, json!({"data": get_devices()})),
            ("GET", ["calibrations", "sim_3q"]) => (200, get_calibration()),
            ("POST", ["jobs"]) => self.make_job(),
            ("GET", ["jobs", job_id]) => self.get_job(job_id),
            ("DELETE", ["jobs", job_id]) => self.delete_job(job_id),
            ("POST", ["backend", "jobs"]) => self.upload_job(&request.body),
            ("POST", ["backend", "jobs", job_id, "cancel"]) => self.cancel_job(job_id),
            _ => refuse(404, &format!("there is no {}", request.path)),
        }
    }

    /// Answers as a backend with no frontend.
    fn get_answer_to_client(&mut self, request: &Request) -> Answer {
        if request.client != CLIENT {
            return refuse(401, "user not authenticated");
        }
        let path: Vec<&str> = request.path.trim_matches('/').split('/').collect();
        if let ["sim_3q", "jobs", job_id, ..] = path.as_slice()
            && let Some(job) = self.jobs.get(*job_id)
            && job.user != request.user
        {
            return refuse(404, "there is no such job");
        }
        match (request.method.as_str(), path.as_slice()) {
            ("GET", ["devices"]) => (200, json!(["sim_3q", "offline"])),
            ("GET", ["sim_3q", "static-properties"]) => (200, get_simulator()),
            ("GET", ["offline", "static-properties"]) => (200, get_offline_device()),
            ("GET", ["sim_3q", "dynamic-properties"]) => (200, get_calibration()),
            ("POST", ["sim_3q", "jobs"]) => self.take_job(request),
            ("GET", ["sim_3q", "jobs", job_id]) => self.get_job(job_id),
            ("DELETE", ["sim_3q", "jobs", job_id]) => self.delete_job(job_id),
            ("POST", ["sim_3q", "jobs", job_id, "cancel"]) => self.cancel_job(job_id),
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

    fn make_job(&mut self) -> Answer {
        let job_id = format!("job-{}", self.jobs.len() + 1);
        let answer = json!({
            "job_id": job_id,
            "upload_url": format!("{}/backend/jobs", self.url),
            "access_token": "job-token",
        });
        self.jobs.insert(job_id, Job::default());
        (201, answer)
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
        if get_shots(job) > MAX_SHOTS {
            return refuse(422, &format!("a job has at most {MAX_SHOTS} shots"));
        }
        (201, json!({}))
    }

    fn get_job(&mut self, job_id: &str) -> Answer {
        match job_id {
            "queued-job" => return (200, json!({"status": "pending"})),
            "failed-job" => {
                let reason = "qubit 0 is not calibrated";
                return (200, json!({"status": "failed", "failure_reason": reason}));
            }
            _ => {}
        }
        let Some(job) = self.jobs.get_mut(job_id) else {
            return refuse(404, "there is no such job");
        };
        if job.is_cancelled {
            return (200, json!({"status": "cancelled"}));
        }
        if !job.was_asked_about {
            job.was_asked_about = true;
            return (200, json!({"status": "pending"}));
        }
        let circuits = &job.params["circuits"];
        let result = json!({"memory": measure_circuits(job), "shots": get_shots(job)});
        let source = json!({"circuits": circuits});
        let done = json!({"status": "successful", "source": source, "result": result});
        (200, done)
    }

    fn delete_job(&mut self, job_id: &str) -> Answer {
        match self.jobs.remove(job_id) {
            Some(_) => (200, json!({})),
            None => refuse(404, "there is no such job"),
        }
    }

    fn cancel_job(&mut self, job_id: &str) -> Answer {
        match self.jobs.get_mut(job_id) {
            Some(job) => {
                job.is_cancelled = true;
                (200, json!({}))
            }
            None => refuse(404, "there is no such job"),
        }
    }
}

fn refuse(status: u16, reason: &str) -> Answer {
    (status, json!({"detail": reason}))
}

fn get_devices() -> Value {
    json!([get_simulator(), get_offline_device()])
}

fn get_simulator() -> Value {
    json!({
        "name": "sim_3q",
        "version": "2027.1.0-rc.2",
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
        "version": "2027.1.0-rc.2",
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

fn get_shots(job: &Job) -> u64 {
    job.params["shots"].as_u64().unwrap_or_default()
}

/// What each circuit measured, shot by shot, as hexadecimal numbers.
fn measure_circuits(job: &Job) -> Vec<Vec<String>> {
    let circuits = job.params["circuits"].as_array();
    let mut memory = Vec::new();
    for circuit in circuits.into_iter().flatten() {
        let num_clbits = circuit["num_clbits"].as_u64().unwrap_or_default();
        let ones = format!("{:#x}", (1_u64 << num_clbits) - 1);
        let mut shots = Vec::new();
        for shot in 0..get_shots(job) {
            shots.push(if shot % 2 == 0 {
                "0x0".to_owned()
            } else {
                ones.clone()
            });
        }
        memory.push(shots);
    }
    memory
}
