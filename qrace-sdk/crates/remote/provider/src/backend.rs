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

//! A quantum computer that runs circuits.

use qrace_control_error::{Error, ErrorKind, Result};
use qrace_sdk_circuit::{QuantumCircuit, Register};
use qrace_sdk_transpiler::{MAX_TARGET_QUBITS, Target};

use crate::connection::Connection;
use crate::job::{Job, get_jobs_path};
use crate::key::get_random_uuid;
use crate::messages::{Calibration, CreatedJob, Device, JobCircuit, JobParams, NewJob};

const DEFAULT_SHOTS: u64 = 1024;
/// What a backend plays as one pulse or none on one qubit.
const SINGLE_QUBIT_GATES: [&str; 4] = ["rz", "sx", "x", "rx"];
const TWO_QUBIT_GATE: &str = "cz";
const COUNTS_LEVEL: u8 = 2;
const EACH_SHOT: &str = "single";

/// A quantum computer that a server knows.
#[derive(Debug, Clone)]
pub struct Backend {
    pub name: String,
    pub version: String,
    /// What its owners say of it, if anything.
    pub description: String,
    pub num_qubits: usize,
    pub is_online: bool,
    pub is_simulator: bool,
    device: Device,
    connection: Connection,
}

/// How the circuits of a job are run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunOptions {
    /// How many times each circuit is run.
    pub shots: u64,
}

impl Default for RunOptions {
    fn default() -> Self {
        Self {
            shots: DEFAULT_SHOTS,
        }
    }
}

impl Backend {
    pub(crate) fn new(device: Device, connection: Connection) -> Result<Self> {
        if device.number_of_qubits > MAX_TARGET_QUBITS {
            let message = format!(
                "the server says that '{}' has {} qubits, and {MAX_TARGET_QUBITS} is the most",
                device.name, device.number_of_qubits
            );
            return Err(Error::new(ErrorKind::Instrument, message));
        }
        Ok(Self {
            name: device.name.clone(),
            version: device.version.clone(),
            description: device.description.clone().unwrap_or_default(),
            num_qubits: device.number_of_qubits,
            is_online: device.is_online,
            is_simulator: device.is_simulator,
            device,
            connection,
        })
    }

    /// The gates of the backend and the qubits it couples, as its latest calibration has them:
    /// what to transpile a circuit to before it is run.
    pub fn target(&self) -> Result<Target> {
        let mut gates = SINGLE_QUBIT_GATES.to_vec();
        let coupling_map = match self.get_calibration()? {
            Some(calibration) => get_calibrated_pairs(&self.device, &calibration),
            None => Vec::new(),
        };
        if !coupling_map.is_empty() {
            gates.push(TWO_QUBIT_GATE);
        }
        Ok(Target::new(self.num_qubits, &coupling_map, &gates))
    }

    /// Sends circuits to be run, as one job, and gives the job without waiting for it.
    ///
    /// Qubit 0 of a circuit is qubit 0 of the backend. The backend refuses a gate on two qubits
    /// that it does not couple, so a circuit of several qubits is best transpiled to
    /// [`target`](Self::target) first.
    pub fn run(&self, circuits: &[QuantumCircuit], options: &RunOptions) -> Result<Job> {
        let mut job_circuits = Vec::new();
        let mut cregs = Vec::new();
        for (index, circuit) in circuits.iter().enumerate() {
            job_circuits.push(get_job_circuit(circuit, index)?);
            cregs.push(circuit.cregs().to_vec());
        }
        if job_circuits.is_empty() {
            let message = "a job needs a circuit to run";
            return Err(Error::new(ErrorKind::InvalidInput, message));
        }
        let params = JobParams {
            circuits: job_circuits,
            shots: options.shots,
            meas_level: COUNTS_LEVEL,
            meas_return: EACH_SHOT,
        };
        let job = self.make_job(cregs)?;
        job.upload(params)?;
        Ok(job)
    }

    /// A job that is yet to be uploaded. A frontend gives it an id and a token to send it with;
    /// a backend takes the id it is given.
    fn make_job(&self, cregs: Vec<Vec<Register>>) -> Result<Job> {
        let connection = self.connection.clone();
        if self.connection.is_to_backend() {
            let path = get_jobs_path(&self.name);
            let job = Job::at_backend(get_random_uuid()?, path, connection);
            return Ok(job.with_cregs(cregs));
        }
        let created = self.create_job()?;
        Ok(Job::at_frontend(created, connection).with_cregs(cregs))
    }

    /// Asks a frontend for a job.
    fn create_job(&self) -> Result<CreatedJob> {
        let calibration = self.get_calibration()?;
        let calibration_date = calibration.and_then(|found| found.last_calibrated);
        let message = NewJob {
            device: &self.name,
            calibration_date: calibration_date.as_deref(),
        };
        let action = "the server did not take the job";
        self.connection.post("/jobs/", &message, action)
    }

    /// The latest calibration, or `None` if the backend has not been calibrated yet.
    fn get_calibration(&self) -> Result<Option<Calibration>> {
        if !self.device.characterized {
            return Ok(None);
        }
        let path = match self.connection.is_to_backend() {
            true => format!("/{}/dynamic-properties", self.name),
            false => format!("/calibrations/{}", self.name),
        };
        let action = "the calibration of the backend could not be read";
        let calibration = self.connection.get(&path, action)?;
        Ok(Some(calibration))
    }
}

fn get_job_circuit(circuit: &QuantumCircuit, index: usize) -> Result<JobCircuit> {
    let parameters = circuit.parameters();
    if !parameters.is_empty() {
        let names = parameters.join(", ");
        let message = format!("circuit {index} has parameters without a value: {names}");
        return Err(Error::new(ErrorKind::InvalidInput, message));
    }
    Ok(JobCircuit {
        name: format!("circuit_{index}"),
        qasm: circuit.to_qasm(),
        num_clbits: circuit.num_clbits(),
    })
}

/// The pairs of qubits whose coupler is calibrated, each once.
fn get_calibrated_pairs(device: &Device, calibration: &Calibration) -> Vec<(usize, usize)> {
    let mut pairs = Vec::new();
    for (qubit1, qubit2) in &device.coupling_map {
        let pair = (*qubit1.min(qubit2), *qubit1.max(qubit2));
        if pair.0 != pair.1 && !pairs.contains(&pair) && has_coupler(device, calibration, pair) {
            pairs.push(pair);
        }
    }
    pairs
}

fn has_coupler(device: &Device, calibration: &Calibration, pair: (usize, usize)) -> bool {
    let qubit_id = |qubit: usize| calibration.qubits.get(qubit).and_then(|found| found.id);
    let (Some(id1), Some(id2)) = (qubit_id(pair.0), qubit_id(pair.1)) else {
        return false;
    };
    let couplers = calibration.couplers.as_deref().unwrap_or_default();
    for (ids, coupler_id) in device.qubit_ids_coupler_map.iter().flatten() {
        let is_between = *ids == (id1, id2) || *ids == (id2, id1);
        if is_between
            && couplers
                .iter()
                .any(|coupler| coupler.id == Some(*coupler_id))
        {
            return true;
        }
    }
    false
}
