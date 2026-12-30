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

//! Circuits that were sent to a backend, and what they measured.

use std::fs;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use qrace_control_error::{Error, ErrorKind, Result};
use qrace_sdk_circuit::{QuantumCircuit, Register};
use qrace_sdk_simulator::{Complex64, Counts};
use serde_json::value::RawValue;

use crate::connection::{Connection, JobRoute};
use crate::data::JobData;
use crate::measurement::MeasLevel;
use crate::memory::{count_shots, get_points_by_bit, get_shots, get_traces};
use crate::messages::{CreatedJob, JobFile, JobMemory, JobParams, JobState, Points, ResultCircuit};

/// The pause between two questions about a job is this part of the time it has taken, so that a
/// short job is not waited for long, and a long one is not asked about often.
const PAUSE_PART: u32 = 4;
const SHORTEST_PAUSE: Duration = Duration::from_millis(100);
const LONGEST_PAUSE: Duration = Duration::from_secs(2);
/// The register of a circuit that is known only by how many bits it has.
const CLBITS_NAME: &str = "c";
/// The path of the jobs of a frontend, and below its name of those of a backend.
const JOBS_PATH: &str = "/jobs";

/// Circuits that were sent to a backend.
#[derive(Debug, Clone)]
pub struct Job {
    job_id: String,
    /// The registers of each circuit, if this program sent the job.
    cregs: Option<Vec<Vec<Register>>>,
    /// The path of the server's jobs, below which this one is.
    jobs_path: String,
    /// How the backend is asked about this job, if this program may.
    route: Option<JobRoute>,
    /// When this program sent the job or found it.
    known_since: Instant,
    connection: Connection,
}

/// How far a job is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobStatus {
    /// It waits for its turn.
    Queued,
    Running,
    /// It ran, and what it measured can be read.
    Done,
    Cancelled,
    Failed,
}

/// What the circuits of a job measured.
#[derive(Debug, Clone, PartialEq)]
pub struct JobResult {
    /// How many shots gave each value of the bits, circuit by circuit. There are none unless the
    /// level is [`MeasLevel::Classified`].
    pub counts: Vec<Counts>,
    /// The value of the bits of each shot, circuit by circuit, in the order the shots were run.
    /// Its texts are the keys of `counts`.
    pub memory: Vec<Vec<String>>,
    /// At the other levels, the points of each circuit, and there of each bit that was measured,
    /// the lowest bit first: a point for each shot, or their mean, or at level 0 the signal at
    /// each nanosecond.
    pub points: Vec<Vec<Vec<Complex64>>>,
    pub meas_level: MeasLevel,
    /// How many times each circuit was run.
    pub shots: u64,
}

impl JobStatus {
    /// Whether nothing more happens to the job.
    pub fn is_final(self) -> bool {
        matches!(self, Self::Done | Self::Cancelled | Self::Failed)
    }

    fn from_name(name: &str) -> Result<Self> {
        match name {
            "pending" => Ok(Self::Queued),
            "executing" => Ok(Self::Running),
            "successful" => Ok(Self::Done),
            "cancelled" => Ok(Self::Cancelled),
            "failed" => Ok(Self::Failed),
            _ => Err(get_unreadable(&format!("a job of status '{name}'"))),
        }
    }
}

impl Job {
    /// A job that a frontend has just made, to be uploaded to the backend it names.
    pub(crate) fn at_frontend(created: CreatedJob, connection: Connection) -> Self {
        let route = JobRoute::Token {
            url: created.upload_url,
            token: created.access_token,
        };
        Self {
            route: Some(route),
            ..Self::found_at_frontend(created.job_id, connection)
        }
    }

    /// A job of a frontend that is only known by its id.
    pub(crate) fn found_at_frontend(job_id: String, connection: Connection) -> Self {
        Self {
            job_id,
            cregs: None,
            jobs_path: JOBS_PATH.to_owned(),
            route: None,
            known_since: Instant::now(),
            connection,
        }
    }

    /// A job of a backend that is asked directly, new or known by its id.
    pub(crate) fn at_backend(job_id: String, jobs_path: String, connection: Connection) -> Self {
        let route = JobRoute::Key {
            path: jobs_path.clone(),
        };
        Self {
            jobs_path,
            route: Some(route),
            ..Self::found_at_frontend(job_id, connection)
        }
    }

    /// The job, with the registers of its circuits.
    pub(crate) fn with_cregs(self, cregs: Vec<Vec<Register>>) -> Self {
        Self {
            cregs: Some(cregs),
            ..self
        }
    }

    /// Sends the backend the circuits of the job.
    pub(crate) fn upload(&self, params: JobParams) -> Result<()> {
        let file = JobFile {
            job_id: &self.job_id,
            params,
        };
        let sent = self.connection.upload(self.get_route()?, &file);
        if sent.is_err() {
            // The server would wait for this job for good. What went wrong with sending it is
            // what the caller needs to know, so a failure of the deletion is not reported.
            let action = "the job could not be deleted";
            let _ = self.connection.delete(&self.get_path(), action);
        }
        sent
    }

    /// The same job, if the server knows it.
    pub(crate) fn check_known(self) -> Result<Self> {
        self.get_state()?;
        Ok(self)
    }

    /// The id that the server knows the job by, to find it again with
    /// [`Provider::job`](crate::Provider::job).
    pub fn job_id(&self) -> &str {
        &self.job_id
    }

    /// How far the job is, which the server is asked.
    pub fn status(&self) -> Result<JobStatus> {
        JobStatus::from_name(&self.get_state()?.status)
    }

    /// Waits until the job has ended, or for `timeout` if it is given, and gives how far the job
    /// is then.
    pub fn wait(&self, timeout: Option<Duration>) -> Result<JobStatus> {
        JobStatus::from_name(&self.wait_for_state(timeout)?.status)
    }

    /// Waits until the job has ended, and gives what its circuits measured. A job that failed or
    /// was cancelled is an error, which says why.
    pub fn result(&self) -> Result<JobResult> {
        let state = self.wait_for_state(None)?;
        self.check_done(&state)?;
        let result = state.result.as_ref();
        let Some((result, sent)) = result.and_then(|it| Some((it, it.memory.as_deref()?))) else {
            return Err(get_unreadable(
                "a job that is done, without what it measured",
            ));
        };
        match serde_json::from_str::<Vec<Vec<&str>>>(sent.get()) {
            Ok(memory) => self.get_bits_result(&state, result, &memory),
            Err(_) => get_points_result(result, sent),
        }
    }

    /// Waits until the job has ended, and gets the file of all that it measured: also at level 2,
    /// the points that the bits were worked out from. A job that a frontend knows gives it only to
    /// the program that sent it.
    pub fn data(&self) -> Result<JobData> {
        JobData::from_bytes(&self.get_data_file()?)
    }

    /// Waits until the job has ended, and saves the file of all that it measured, over any file at
    /// `path`. [`JobData::read`] reads it, and so does numpy.
    pub fn save_data(&self, path: impl AsRef<Path>) -> Result<()> {
        let path = path.as_ref();
        fs::write(path, self.get_data_file()?).map_err(|error| {
            let message = format!("{}: {error}", path.display());
            Error::new(ErrorKind::InvalidInput, message)
        })
    }

    /// Asks the backend to cancel the job. One that a frontend knows can only be cancelled by the
    /// program that sent it.
    pub fn cancel(&self) -> Result<()> {
        self.connection.cancel(self.get_route()?, &self.job_id)
    }

    /// The result of a job whose bits were worked out.
    fn get_bits_result(
        &self,
        state: &JobState,
        result: &JobMemory,
        memory: &[Vec<&str>],
    ) -> Result<JobResult> {
        let cregs = self.get_cregs(state)?;
        if memory.len() != cregs.len() {
            let found = format!("{} results of {} circuits", memory.len(), cregs.len());
            return Err(get_unreadable(&found));
        }
        let mut texts = Vec::new();
        for (shots, circuit_cregs) in memory.iter().zip(&cregs) {
            texts.push(get_shots(shots, circuit_cregs)?);
        }
        let measured = memory.first().map_or(0, Vec::len) as u64;
        Ok(JobResult {
            counts: texts.iter().map(|shots| count_shots(shots)).collect(),
            memory: texts,
            points: Vec::new(),
            meas_level: MeasLevel::Classified,
            shots: result.shots.unwrap_or(measured),
        })
    }

    fn get_data_file(&self) -> Result<Vec<u8>> {
        let state = self.wait_for_state(None)?;
        self.check_done(&state)?;
        let action = "what the job measured could not be read";
        match &self.route {
            Some(JobRoute::Key { path }) => {
                // The files are beside the jobs: /device/jobs and /device/logfiles.
                let folder = path.trim_end_matches(JOBS_PATH);
                let path = format!("{folder}/logfiles/{}", self.job_id);
                self.connection.get_file(&path, action)
            }
            Some(JobRoute::Token { token, .. }) => {
                let address = state.download_url.ok_or_else(|| {
                    get_unreadable("a job that is done, without where its data are")
                })?;
                self.connection.get_file_at(&address, token, action)
            }
            None => {
                let message =
                    "a frontend gives the data of a job only to the program that sent the job";
                Err(Error::new(ErrorKind::Unsupported, message))
            }
        }
    }

    /// What the server says of the job once it has ended, or once `timeout` is over.
    fn wait_for_state(&self, timeout: Option<Duration>) -> Result<JobState> {
        let start = Instant::now();
        loop {
            let state = self.get_state()?;
            let is_final = JobStatus::from_name(&state.status)?.is_final();
            let left = timeout.map(|timeout| timeout.saturating_sub(start.elapsed()));
            if is_final || left == Some(Duration::ZERO) {
                return Ok(state);
            }
            let pause = self.known_since.elapsed() / PAUSE_PART;
            let pause = pause.clamp(SHORTEST_PAUSE, LONGEST_PAUSE);
            thread::sleep(pause.min(left.unwrap_or(pause)));
        }
    }

    fn get_route(&self) -> Result<&JobRoute> {
        self.route.as_ref().ok_or_else(|| {
            let message = "a job can only be cancelled by the program that sent it";
            Error::new(ErrorKind::Unsupported, message)
        })
    }

    fn get_path(&self) -> String {
        format!("{}/{}", self.jobs_path, self.job_id)
    }

    fn get_state(&self) -> Result<JobState> {
        self.connection
            .get(&self.get_path(), "the job could not be read")
    }

    fn check_done(&self, state: &JobState) -> Result<()> {
        let (what, reason) = match JobStatus::from_name(&state.status)? {
            JobStatus::Failed => ("failed", &state.failure_reason),
            JobStatus::Cancelled => ("was cancelled", &state.cancellation_reason),
            _ => return Ok(()),
        };
        let reason = reason.as_deref().unwrap_or("no reason was given");
        let message = format!("job {} {what}: {reason}", self.job_id);
        Err(Error::new(ErrorKind::Instrument, message))
    }

    /// The registers of each circuit: those that were sent, or else what the server has kept of
    /// the circuits.
    fn get_cregs(&self, state: &JobState) -> Result<Vec<Vec<Register>>> {
        if let Some(cregs) = &self.cregs {
            return Ok(cregs.clone());
        }
        if let Some(source) = &state.source {
            let mut cregs = Vec::new();
            for circuit in &source.circuits {
                cregs.push(QuantumCircuit::from_qasm(&circuit.qasm)?.cregs().to_vec());
            }
            return Ok(cregs);
        }
        let circuits = match &state.result {
            Some(JobMemory {
                circuits: Some(circuits),
                ..
            }) => circuits,
            _ => return Err(get_unreadable("a job without its circuits")),
        };
        Ok(circuits.iter().map(get_only_register).collect())
    }
}

/// The path of the jobs of a backend that is asked directly.
pub(crate) fn get_jobs_path(backend: &str) -> String {
    format!("/{backend}{JOBS_PATH}")
}

/// Refuses an id that cannot be one, before it is made part of a path.
pub(crate) fn check_job_id(job_id: &str) -> Result<()> {
    let is_plain = |character: char| character.is_ascii_alphanumeric() || character == '-';
    if job_id.is_empty() || !job_id.chars().all(is_plain) {
        let message = format!("'{job_id}' is not the id of a job");
        return Err(Error::new(ErrorKind::InvalidInput, message));
    }
    Ok(())
}

/// The result of a job whose points were not told apart.
fn get_points_result(result: &JobMemory, sent: &RawValue) -> Result<JobResult> {
    let circuits: Points = serde_json::from_str(sent.get())
        .map_err(|error| get_unreadable(&format!("points that cannot be read: {error}")))?;
    let meas_level = match result.meas_level {
        Some(number) => MeasLevel::from_number(number)?,
        None => MeasLevel::Kerneled,
    };
    let mut points = Vec::new();
    for circuit in &circuits {
        points.push(match meas_level {
            MeasLevel::Raw => get_traces(circuit),
            _ => get_points_by_bit(circuit)?,
        });
    }
    let measured = circuits.first().map_or(0, Vec::len) as u64;
    Ok(JobResult {
        counts: Vec::new(),
        memory: Vec::new(),
        points,
        meas_level,
        shots: result.shots.unwrap_or(measured),
    })
}

fn get_only_register(circuit: &ResultCircuit) -> Vec<Register> {
    vec![Register {
        name: CLBITS_NAME.to_owned(),
        size: circuit.num_clbits,
        is_indexed: true,
    }]
}

fn get_unreadable(what: &str) -> Error {
    Error::new(
        ErrorKind::Instrument,
        format!("the server answered with {what}"),
    )
}
