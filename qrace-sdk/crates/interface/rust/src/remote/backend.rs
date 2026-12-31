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

use std::time::SystemTime;

use qrace_control::{Error, ErrorKind, Result};

use crate::circuit::QuantumCircuit;
use crate::remote::booking::{Booking, BookingRules, NewBooking};
use crate::remote::connection::Connection;
use crate::remote::job::{JOBS_PATH, Job, check_id, get_jobs_path};
use crate::remote::key::get_random_uuid;
use crate::remote::measurement::{MeasLevel, MeasReturnType};
use crate::remote::messages::{
    Calibration, Created, CreatedJob, Device, JobCircuit, JobFile, JobParams, NewJob,
};
use crate::remote::time::format_time;
use crate::transpiler::{MAX_TARGET_QUBITS, Target};

const DEFAULT_SHOTS: u64 = 1024;
/// What a backend plays as one pulse or none on one qubit.
const SINGLE_QUBIT_GATES: [&str; 4] = ["rz", "sx", "x", "rx"];
const TWO_QUBIT_GATE: &str = "cz";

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
    /// How far the backend works out what it measures.
    pub meas_level: MeasLevel,
    /// Whether it sends each shot or their mean. If left out, each shot, or at level 0 their mean,
    /// which is all that can be recorded there. Bits are always sent shot by shot.
    pub meas_return: Option<MeasReturnType>,
    /// The id of the project whose time the job takes. A token that is for a project says it already,
    /// and a runner has no projects.
    pub project_id: Option<String>,
}

impl Default for RunOptions {
    fn default() -> Self {
        Self {
            shots: DEFAULT_SHOTS,
            meas_level: MeasLevel::default(),
            meas_return: None,
            project_id: None,
        }
    }
}

impl RunOptions {
    fn get_meas_return(&self) -> Result<MeasReturnType> {
        let default = self.meas_level.get_default_return();
        let meas_return = self.meas_return.unwrap_or(default);
        if self.meas_level == MeasLevel::Raw && meas_return == MeasReturnType::Single {
            let message = "at level 0 a backend records the mean of the shots, and not each";
            return Err(Error::new(ErrorKind::InvalidInput, message));
        }
        Ok(meas_return)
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
        if options.project_id.is_some() {
            self.connection.check_is_to_cloud()?;
        }
        let meas_return = options.get_meas_return()?;
        let params = JobParams {
            circuits: job_circuits,
            shots: options.shots,
            meas_level: options.meas_level as u8,
            meas_return: meas_return.get_name(),
        };
        let job = match self.connection.is_to_runner() {
            true => self.send_to_runner(params)?,
            false => self.send_to_cloud(params, options.project_id.as_deref())?,
        };
        Ok(job.with_cregs(cregs))
    }

    /// What the backend allows in a booking.
    pub fn booking_rules(&self) -> Result<BookingRules> {
        self.connection.check_is_to_cloud()?;
        let action = "the rules for bookings could not be read";
        self.connection.get(&self.get_path("booking-rules"), action)
    }

    /// The bookings of the backend that have not ended, by when they start.
    pub fn bookings(&self) -> Result<Vec<Booking>> {
        self.list_bookings("")
    }

    /// Those of them that are the token's user's own.
    pub fn my_bookings(&self) -> Result<Vec<Booking>> {
        self.list_bookings("&mine=true")
    }

    /// Books the backend, and gives the id of the booking. Meanwhile it runs only the jobs of the
    /// token's user. The token must be for no project, as for the two below.
    pub fn create_booking(&self, starts_at: SystemTime, ends_at: SystemTime) -> Result<String> {
        self.connection.check_is_to_cloud()?;
        let new = NewBooking::new(starts_at, ends_at)?;
        let action = "the backend could not be booked";
        let created: Created = (self.connection).post(&self.get_path("bookings"), &new, action)?;
        Ok(created.id)
    }

    /// Moves a booking that has not started to other times. One that cannot be moved there stays
    /// as it is.
    pub fn change_booking(
        &self,
        booking_id: &str,
        starts_at: SystemTime,
        ends_at: SystemTime,
    ) -> Result<()> {
        self.connection.check_is_to_cloud()?;
        check_id(booking_id, "a booking")?;
        let new = NewBooking::new(starts_at, ends_at)?;
        let path = self.get_path(&format!("bookings/{booking_id}"));
        let action = "the booking could not be moved";
        self.connection.put(&path, &new, action)
    }

    /// Cancels a booking that has not started.
    pub fn cancel_booking(&self, booking_id: &str) -> Result<()> {
        self.connection.check_is_to_cloud()?;
        check_id(booking_id, "a booking")?;
        let path = self.get_path(&format!("bookings/{booking_id}"));
        let action = "the booking could not be cancelled";
        self.connection.delete(&path, action)
    }

    /// The bookings that have not ended and that a filter of the query leaves.
    fn list_bookings(&self, filter: &str) -> Result<Vec<Booking>> {
        let now = format_time(SystemTime::now())?;
        let path = format!("{}?since={now}{filter}", self.get_path("bookings"));
        let action = "the bookings could not be listed";
        self.connection.get_list(&path, action)
    }

    /// The path of something that a cloud has of the backend.
    fn get_path(&self, what: &str) -> String {
        format!("/devices/{}/{what}", self.name)
    }

    /// Sends a runner a job, which takes the id it is given.
    fn send_to_runner(&self, params: JobParams) -> Result<Job> {
        let path = get_jobs_path(&self.name);
        let job = Job::new(get_random_uuid()?, path.clone(), self.connection.clone());
        let file = JobFile {
            job_id: job.job_id(),
            params,
        };
        let sent = self.connection.upload(&path, &file);
        check_sent(job, sent)
    }

    /// Asks a cloud for a job, and sends its circuits to the address that it gives.
    fn send_to_cloud(&self, params: JobParams, project_id: Option<&str>) -> Result<Job> {
        let calibration = self.get_calibration()?;
        let calibration_date = calibration.and_then(|found| found.last_calibrated);
        let new = NewJob {
            device: &self.name,
            calibration_date: calibration_date.as_deref(),
            project_id,
        };
        let action = "the server did not take the job";
        let created: CreatedJob = self.connection.post(JOBS_PATH, &new, action)?;
        let file = JobFile {
            job_id: &created.job_id,
            params,
        };
        let (address, token) = (&created.upload_url, &created.access_token);
        let sent = self.connection.upload_to(address, token, &file);
        let path = JOBS_PATH.to_owned();
        let job = Job::new(created.job_id, path, self.connection.clone());
        check_sent(job, sent)
    }

    /// The latest calibration, or `None` if the backend has not been calibrated yet.
    fn get_calibration(&self) -> Result<Option<Calibration>> {
        if !self.device.characterized {
            return Ok(None);
        }
        let path = match self.connection.is_to_runner() {
            true => format!("/{}/dynamic-properties", self.name),
            false => format!("/calibrations/{}", self.name),
        };
        let action = "the calibration of the backend could not be read";
        let calibration = self.connection.get(&path, action)?;
        Ok(Some(calibration))
    }
}

/// The job, if its circuits were sent. If not, the server is to forget it, as it would wait for
/// them for good.
fn check_sent(job: Job, sent: Result<()>) -> Result<Job> {
    if let Err(error) = sent {
        // What went wrong with sending them is what the caller needs to know, and not whether
        // the deletion does.
        let _ = job.delete();
        return Err(error);
    }
    Ok(job)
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
