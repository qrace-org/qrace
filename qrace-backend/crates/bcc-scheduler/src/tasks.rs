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

//! The stages of a job, and a recalibration, each on the device's executor

use std::path::{Path, PathBuf};
use std::sync::PoisonError;

use bcc_api::jobfile::JobFile;
use bcc_circuits::{CircuitPool, PoolError};
use bcc_config::device_parameters::DeviceCalibration;
use bcc_config::pyjson::to_model_json;
use bcc_db::{
    DbError, DeviceParameters, Job, JobError, JobResult, JobResultCircuit, JobStatus, Memory, Stage,
};
use bcc_executor::{ExecutorError, UNEXPECTED_ERROR};
use bcc_mss::{DeviceEvent, EventData, send_mss_event};
use bcc_results::{MeasLevel, ResultsError, get_job_result};

use crate::executor::{Executor, SharedExecutor};
use crate::logs::repr_of;
use crate::resources::DeviceResources;
use crate::stages::{mark_job_failed, update_job_in_mss, update_job_stage};

/// Why a stage did not finish
#[derive(Debug, thiserror::Error)]
pub enum TaskError {
    /// The job was deleted while the worker had it
    #[error("'{0}' not found")]
    Deleted(String),
    #[error("cancelled")]
    Cancelled,
    /// A job file the backend does not take, with pydantic's message
    #[error("{0}")]
    Invalid(String),
    #[error(transparent)]
    Executor(#[from] ExecutorError),
    #[error(transparent)]
    Job(JobError),
    #[error(transparent)]
    Db(#[from] DbError),
    #[error(transparent)]
    Pool(#[from] PoolError),
    #[error(transparent)]
    Results(#[from] ResultsError),
    #[error("{0}")]
    Other(String),
}

impl From<JobError> for TaskError {
    fn from(error: JobError) -> Self {
        match error {
            JobError::NotFound(job_id) => Self::Deleted(job_id),
            error => Self::Job(error),
        }
    }
}

impl TaskError {
    /// The error as Python's `repr` writes the exception it stands for
    pub fn repr(&self) -> String {
        let message = self.to_string();
        let name = match self {
            Self::Deleted(_) => "ItemNotFoundError",
            Self::Cancelled => "JobAlreadyCancelled",
            Self::Invalid(_) => "ValidationError",
            Self::Executor(ExecutorError::Circuit(_)) => "UnsupportedCircuitError",
            Self::Executor(ExecutorError::Rfqontrol(_)) => "RfqontrolError",
            Self::Executor(ExecutorError::Calibrator(_)) => "TunerError",
            _ => "RuntimeError",
        };
        match self {
            // the backend's own errors, whose repr is their name and message
            Self::Deleted(_) | Self::Cancelled | Self::Executor(ExecutorError::Circuit(_)) => {
                format!("{name}: {message}")
            }
            _ => repr_of(name, &message),
        }
    }

    /// The reason a job that failed of this gives
    fn failure_reason(&self) -> String {
        match self {
            Self::Invalid(message) => message.clone(),
            Self::Executor(error) => error.failure_reason(),
            _ => UNEXPECTED_ERROR.to_owned(),
        }
    }
}

fn locked<T>(executor: &SharedExecutor, work: impl FnOnce(&mut Box<dyn Executor>) -> T) -> T {
    work(&mut executor.lock().unwrap_or_else(PoisonError::into_inner))
}

fn executor_of(device: &DeviceResources) -> Result<SharedExecutor, TaskError> {
    device
        .executor
        .clone()
        .ok_or_else(|| TaskError::Other("the device has no executor".to_owned()))
}

/// Fails the job, and tells MSS, on an error but its cancellation; either way it is given back
async fn fail_on_error<T>(
    device: &DeviceResources,
    job_id: &str,
    outcome: Result<T, TaskError>,
) -> Result<T, TaskError> {
    let error = match outcome {
        Ok(value) => return Ok(value),
        Err(error) => error,
    };
    match &error {
        TaskError::Cancelled => {
            tracing::error!("{error}");
            return Err(error);
        }
        TaskError::Invalid(_) | TaskError::Executor(ExecutorError::Circuit(_)) => {}
        _ => tracing::error!("Job failed\nJob execution failed. exp: {error}"),
    }
    if let Some(job) = mark_job_failed(device, job_id, &error.failure_reason()).await? {
        update_job_in_mss(device, job).await?;
    }
    Err(error)
}

/// Prepares the job for execution, setting its estimated duration
pub(crate) async fn preprocess(
    device: &DeviceResources,
    pool: &CircuitPool,
    job: &Job,
    job_file: &Path,
) -> Result<Job, TaskError> {
    let outcome = preprocess_job(device, pool, job, job_file).await;
    fail_on_error(device, &job.job_id, outcome).await
}

async fn preprocess_job(
    device: &DeviceResources,
    pool: &CircuitPool,
    job: &Job,
    job_file: &Path,
) -> Result<Job, TaskError> {
    let bytes = std::fs::read(job_file)
        .map_err(|error| TaskError::Other(format!("{}: {error}", job_file.display())))?;
    let file = JobFile::from_json(&bytes).map_err(TaskError::Invalid)?;
    update_job_stage(&device.jobs, &job.job_id, Stage::PreProcW).await?;
    let duration = estimate_duration(device, pool, file).await?;
    let job = device
        .jobs
        .update(&job.job_id, |job| job.estimated_duration = Some(duration))
        .await?;
    Ok(job)
}

/// Compiles the job's circuits, in a folder of the executor's data it records for the job,
/// and gets the seconds they would take
async fn estimate_duration(
    device: &DeviceResources,
    pool: &CircuitPool,
    file: JobFile,
) -> Result<f64, TaskError> {
    let executor = executor_of(device)?;
    let _lock = device
        .lock_executor()
        .await
        .map_err(|error| TaskError::Other(error.to_string()))?;
    let shared = executor.clone();
    let (tuid, folder) = pool
        .run(move || locked(&shared, |executor| executor.create_experiment_folder()))
        .await??;
    // before compiling, which may fail, so that the folder goes with the job anyway
    device
        .jobs
        .set_experiment_folder(&file.job_id, &folder.display().to_string())
        .await?;
    let results_folder = device.settings.preprocessed_job_pool();
    let duration = pool
        .run(move || {
            locked(&executor, |executor| {
                executor.preprocess(&file.params, &file.job_id, &results_folder, tuid)
            })
        })
        .await??;
    Ok(duration)
}

/// Runs the preprocessed job, and gets the path of its results file
pub(crate) async fn execute(
    device: &DeviceResources,
    pool: &CircuitPool,
    job: &Job,
) -> Result<PathBuf, TaskError> {
    let outcome = execute_job(device, pool, job).await;
    fail_on_error(device, &job.job_id, outcome).await
}

async fn execute_job(
    device: &DeviceResources,
    pool: &CircuitPool,
    job: &Job,
) -> Result<PathBuf, TaskError> {
    let job_id = job.job_id.clone();
    update_job_stage(&device.jobs, &job_id, Stage::ExecW).await?;
    let results_file = {
        // so that nothing else runs on the device meanwhile
        let executor = executor_of(device)?;
        let _lock = device
            .lock_executor()
            .await
            .map_err(|error| TaskError::Other(error.to_string()))?;
        let inputs = device.settings.preprocessed_job_pool();
        let id = job_id.clone();
        pool.run(move || locked(&executor, |executor| executor.run(&id, &inputs)))
            .await??
    };
    if device.jobs.get_one(&job_id).await?.status == JobStatus::Cancelled {
        return Err(TaskError::Cancelled);
    }
    tracing::info!("Job executed successfully");
    Ok(results_file)
}

/// Makes the job's result from its results file, and tells MSS
pub(crate) async fn postprocess(
    device: &DeviceResources,
    pool: &CircuitPool,
    job: &Job,
    results_file: &Path,
) -> Result<(), TaskError> {
    tracing::info!("Postprocessing logfile {}", results_file.display());
    let folder = device.settings.log_file_pool();
    let stem = results_file
        .file_stem()
        .ok_or_else(|| TaskError::Other("the results file has no name".to_owned()))?;
    std::fs::create_dir_all(&folder)
        .map_err(|error| TaskError::Other(format!("{}: {error}", folder.display())))?;
    let new_file = folder.join(stem).with_extension("hdf5");
    std::fs::rename(results_file, &new_file)
        .map_err(|error| TaskError::Other(format!("{}: {error}", results_file.display())))?;
    tracing::info!("Moved the logfile to {}", new_file.display());
    update_job_stage(&device.jobs, &job.job_id, Stage::PstProcW).await?;

    let read = device.read_results.clone();
    let quantum_job = pool.run(move || read(&new_file)).await??;
    let calibration = if quantum_job.meas_level == MeasLevel::Discriminated {
        Some(calibration_of(device).await?)
    } else {
        None
    };
    let result = pool
        .run(move || get_job_result(&quantum_job, calibration.as_ref()))
        .await??;
    let result = to_db_result(result);
    let url = format!(
        "{}/logfiles/{}",
        device.settings.machine_root_url, job.job_id
    );
    let now = bcc_config::datetime::utc_now_str();
    let ended = device
        .jobs
        .mark_ended(&job.job_id, |job| {
            job.status = JobStatus::Successful;
            job.result = Some(result);
            job.download_url = Some(url);
            job.updated_at = Some(now);
        })
        .await;
    match ended {
        Ok(job) => update_job_in_mss(device, job).await?,
        Err(JobError::AlreadyEnded(..)) => {}
        Err(error) => return Err(error.into()),
    }
    Ok(())
}

async fn calibration_of(device: &DeviceResources) -> Result<DeviceCalibration, TaskError> {
    let name = &device.backend_config.general_config.name;
    let parameters = parameters_of(device, name).await?;
    serde_json::from_str(&parameters.calibration_info)
        .map_err(|error| TaskError::Other(error.to_string()))
}

async fn parameters_of(
    device: &DeviceResources,
    name: &str,
) -> Result<DeviceParameters, TaskError> {
    device
        .db
        .get_device_parameters(name)
        .await?
        .ok_or_else(|| TaskError::Other(format!("'{name}' not found")))
}

fn to_db_result(result: bcc_results::JobResult) -> JobResult {
    let memory = match result.memory {
        bcc_results::Memory::Hex(shots) => Memory::Hex(shots),
        bcc_results::Memory::Iq(points) => Memory::Iq(
            points
                .into_iter()
                .map(|experiment| {
                    experiment
                        .into_iter()
                        .map(|shot| shot.into_iter().map(|point| point.to_vec()).collect())
                        .collect()
                })
                .collect(),
        ),
    };
    let circuits = result
        .circuits
        .into_iter()
        .map(|circuit| JobResultCircuit {
            name: circuit.name,
            num_clbits: i64::try_from(circuit.num_clbits).unwrap_or(i64::MAX),
        })
        .collect();
    JobResult {
        memory,
        shots: result.shots,
        meas_level: Some(result.meas_level),
        meas_return: Some(result.meas_return.to_owned()),
        circuits: Some(circuits),
    }
}

/// Recalibrates the device, and saves and sends MSS the calibration it found
pub(crate) async fn recalibrate(
    device: &DeviceResources,
    pool: &CircuitPool,
) -> Result<(), TaskError> {
    let executor = executor_of(device)?;
    // so that the recalibration runs without interference
    let _lock = device
        .lock_executor()
        .await
        .map_err(|error| TaskError::Other(error.to_string()))?;
    let calibration = pool
        .run(move || {
            locked(&executor, |executor| {
                executor
                    .recalibrate()?
                    .map(|calibration| executor.add_pulse_calibration(calibration))
                    .transpose()
            })
        })
        .await??;
    if let Some(calibration) = calibration {
        save_calibration(device, calibration).await?;
    }
    Ok(())
}

/// Saves the device's new calibration and sends it to MSS
async fn save_calibration(
    device: &DeviceResources,
    calibration: DeviceCalibration,
) -> Result<(), TaskError> {
    let name = device.backend_config.general_config.name.clone();
    let mut parameters = parameters_of(device, &name).await?;
    parameters.calibration_info =
        to_model_json(&calibration).map_err(|error| TaskError::Other(error.to_string()))?;
    device.db.save_device_parameters(&name, &parameters).await?;
    let event = DeviceEvent::new(EventData::Recalibrated(Box::new(calibration)));
    send_mss_event(&device.db, &device.mss, &event).await?;
    Ok(())
}
