// This code is part of alqontrol.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! Circuits that were sent to a backend, and what they measured.

use std::thread;
use std::time::{Duration, Instant};

use alqontrol_circuit::{QuantumCircuit, Register};
use alqontrol_simulator::Counts;
use rfqontrol_error::{Error, ErrorKind, Result};

use crate::connection::Connection;
use crate::memory::get_counts;
use crate::messages::{CreatedJob, JobMemory, JobState, ResultCircuit};

/// The pause between two questions about a job is this part of the time it has taken, so that a
/// short job is not waited for long, and a long one is not asked about often.
const PAUSE_PART: u32 = 4;
const SHORTEST_PAUSE: Duration = Duration::from_millis(100);
const LONGEST_PAUSE: Duration = Duration::from_secs(2);
/// The register of a circuit that is known only by how many bits it has.
const CLBITS_NAME: &str = "c";

/// Circuits that were sent to a backend.
#[derive(Debug, Clone)]
pub struct Job {
    job_id: String,
    /// The registers of each circuit, if this program sent the job.
    cregs: Option<Vec<Vec<Register>>>,
    /// How the backend is reached about this job, if this program sent it.
    upload: Option<Upload>,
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
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobResult {
    /// How many shots gave each value of the bits, circuit by circuit.
    pub counts: Vec<Counts>,
    /// How many times each circuit was run.
    pub shots: u64,
}

/// Where a job was sent, and the token for it.
#[derive(Clone)]
struct Upload {
    url: String,
    token: String,
}

// Written by hand so that the token is never printed.
impl std::fmt::Debug for Upload {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "Upload({})", self.url)
    }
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
    /// A job that was just sent.
    pub(crate) fn new(
        created: CreatedJob,
        cregs: Vec<Vec<Register>>,
        connection: Connection,
    ) -> Self {
        Self {
            job_id: created.job_id,
            cregs: Some(cregs),
            upload: Some(Upload {
                url: created.upload_url,
                token: created.access_token,
            }),
            known_since: Instant::now(),
            connection,
        }
    }

    /// A job that was sent before, which the server must know.
    pub(crate) fn find(job_id: &str, connection: Connection) -> Result<Self> {
        let is_plain = |character: char| character.is_ascii_alphanumeric() || character == '-';
        if job_id.is_empty() || !job_id.chars().all(is_plain) {
            let message = format!("'{job_id}' is not the id of a job");
            return Err(Error::new(ErrorKind::InvalidInput, message));
        }
        let job = Self {
            job_id: job_id.to_owned(),
            cregs: None,
            upload: None,
            known_since: Instant::now(),
            connection,
        };
        job.get_state()?;
        Ok(job)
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
        let start = Instant::now();
        loop {
            let status = self.status()?;
            let left = timeout.map(|timeout| timeout.saturating_sub(start.elapsed()));
            if status.is_final() || left == Some(Duration::ZERO) {
                return Ok(status);
            }
            let pause = self.known_since.elapsed() / PAUSE_PART;
            let pause = pause.clamp(SHORTEST_PAUSE, LONGEST_PAUSE);
            thread::sleep(pause.min(left.unwrap_or(pause)));
        }
    }

    /// Waits until the job has ended, and gives what its circuits measured. A job that failed or
    /// was cancelled is an error, which says why.
    pub fn result(&self) -> Result<JobResult> {
        self.wait(None)?;
        let state = self.get_state()?;
        self.check_done(&state)?;
        let cregs = self.get_cregs(&state)?;
        let Some(JobMemory {
            shots,
            memory: Some(memory),
            ..
        }) = state.result
        else {
            return Err(get_unreadable(
                "a job that is done, without what it measured",
            ));
        };
        if memory.len() != cregs.len() {
            let found = format!("{} results of {} circuits", memory.len(), cregs.len());
            return Err(get_unreadable(&found));
        }
        let mut counts = Vec::new();
        for (circuit_shots, circuit_cregs) in memory.iter().zip(&cregs) {
            counts.push(get_counts(circuit_shots, circuit_cregs)?);
        }
        let measured = memory.first().map_or(0, Vec::len) as u64;
        Ok(JobResult {
            counts,
            shots: shots.unwrap_or(measured),
        })
    }

    /// Asks the backend to cancel the job. Only the program that sent a job can.
    pub fn cancel(&self) -> Result<()> {
        let Some(upload) = &self.upload else {
            let message = "a job can only be cancelled by the program that sent it";
            return Err(Error::new(ErrorKind::Unsupported, message));
        };
        let url = format!("{}/{}/cancel", upload.url, self.job_id);
        self.connection.cancel(&url, &upload.token)
    }

    fn get_state(&self) -> Result<JobState> {
        let path = format!("/jobs/{}", self.job_id);
        self.connection.get(&path, "the job could not be read")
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
