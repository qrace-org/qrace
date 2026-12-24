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

//! The tasks of a job's stages, each on the device's executor

use std::path::{Path, PathBuf};
use std::sync::PoisonError;

use bcc_circuits::{CircuitPool, PoolError};
use bcc_config::device_parameters::DeviceCalibration;
use bcc_config::pyrepr::repr_of;
use bcc_db::DbError;
use bcc_devices::{DeviceResources, DevicesError, parameters};
use bcc_executor::{Executor, ExecutorError, SharedExecutor, UNEXPECTED_ERROR};
use bcc_results::{MeasLevel, ResultsError, get_job_result};

use crate::stages::{mark_job_failed, update_job_stage};
use crate::{
    Job, JobError, JobFile, JobResult, JobResultCircuit, JobStatus, Memory, Stage, store_of,
    updates,
};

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

impl From<DevicesError> for TaskError {
    fn from(error: DevicesError) -> Self {
        match error {
            DevicesError::Db(error) => Self::Db(error),
            error => Self::Other(error.to_string()),
        }
    }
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
        match self {
            // the backend's own errors, whose repr is their name and message
            Self::Deleted(_) => format!("ItemNotFoundError: {message}"),
            Self::Cancelled => format!("JobAlreadyCancelled: {message}"),
            Self::Invalid(_) => repr_of("ValidationError", &message),
            Self::Executor(error) => error.repr(),
            _ => repr_of("RuntimeError", &message),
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

/// Runs `work` with the executor to itself
// the executor is behind a `Mutex`, shared with recalibration, and is a `Box<dyn Executor>`:
// an rfqontrol or a simulated one. A lock that a panicking thread held is taken all the same
// (`into_inner`)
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
        updates::send(&device.db, &device.mss, &job).await?;
    }
    Err(error)
}

/// Prepares the job for execution, setting its estimated duration
pub async fn preprocess(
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
    update_job_stage(&store_of(device), &job.job_id, Stage::PreProcW).await?;
    let duration = estimate_duration(device, pool, file).await?;
    let job = store_of(device)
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
    store_of(device)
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
pub async fn execute(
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
    update_job_stage(&store_of(device), &job_id, Stage::ExecW).await?;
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
    if store_of(device).get_one(&job_id).await?.status == JobStatus::Cancelled {
        return Err(TaskError::Cancelled);
    }
    tracing::info!("Job executed successfully");
    Ok(results_file)
}

/// Makes the job's result from its results file, and tells MSS
pub async fn postprocess(
    device: &DeviceResources,
    pool: &CircuitPool,
    job: &Job,
    results_file: &Path,
) -> Result<(), TaskError> {
    tracing::info!("Postprocessing logfile {}", results_file.display());
    let new_file = move_to_log_files(device, results_file)?;
    update_job_stage(&store_of(device), &job.job_id, Stage::PstProcW).await?;
    let result = read_result(device, pool, new_file).await?;
    end_successfully(device, &job.job_id, result).await
}

/// Moves the results file among the log files that users can download
fn move_to_log_files(device: &DeviceResources, results_file: &Path) -> Result<PathBuf, TaskError> {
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
    Ok(new_file)
}

/// The job's result, made of what its results file holds, on a thread of the pool
async fn read_result(
    device: &DeviceResources,
    pool: &CircuitPool,
    file: PathBuf,
) -> Result<JobResult, TaskError> {
    // the pool's thread gets its own handle to the reader (an `Arc`)
    let read = device.read_results.clone();
    let quantum_job = pool.run(move || read(&file)).await??;
    let calibration = if quantum_job.meas_level == MeasLevel::Discriminated {
        Some(calibration_of(device).await?)
    } else {
        None
    };
    let result = pool
        .run(move || get_job_result(&quantum_job, calibration.as_ref()))
        .await??;
    Ok(to_db_result(result))
}

/// Marks the job successful with its result, and tells MSS, unless it has already ended
async fn end_successfully(
    device: &DeviceResources,
    job_id: &str,
    result: JobResult,
) -> Result<(), TaskError> {
    let url = format!("{}/logfiles/{job_id}", device.settings.machine_root_url);
    let now = bcc_config::datetime::utc_now_str();
    let ended = store_of(device)
        .mark_ended(job_id, |job| {
            job.status = JobStatus::Successful;
            job.result = Some(result);
            job.download_url = Some(url);
            job.updated_at = Some(now);
        })
        .await;
    match ended {
        Ok(job) => updates::send(&device.db, &device.mss, &job).await?,
        Err(JobError::AlreadyEnded(..)) => {}
        Err(error) => return Err(error.into()),
    }
    Ok(())
}

async fn calibration_of(device: &DeviceResources) -> Result<DeviceCalibration, TaskError> {
    let name = &device.backend_config.general_config.name;
    Ok(parameters::calibration(&device.db, name).await?)
}

fn to_db_result(result: bcc_results::JobResult) -> JobResult {
    let memory = match result.memory {
        bcc_results::Memory::Hex(shots) => Memory::Hex(shots),
        bcc_results::Memory::Iq(experiments) => {
            let mut lists = Vec::new();
            for shots in experiments {
                let mut shot_lists = Vec::new();
                for points in shots {
                    // each point, a pair of numbers, becomes a list of two
                    let points = points.into_iter().map(|point| point.to_vec()).collect();
                    shot_lists.push(points);
                }
                lists.push(shot_lists);
            }
            Memory::Iq(lists)
        }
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
