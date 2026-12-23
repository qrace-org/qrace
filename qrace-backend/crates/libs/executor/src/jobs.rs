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

//! A job's preprocessing and its run

use std::path::{Path, PathBuf};

use bcc_circuits::CircuitJobParams;
use bcc_results::{NativeConfig, QuantumJob, save_job_in_hdf5};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

use crate::{ExecutorError, ExperimentLogger, RfqontrolExecutor, create_exp_folder, generate_tuid};

/// What a preprocessed job keeps for its run, in the preprocessed jobs' folder
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExperimentMetadata {
    pub tuid: String,
    pub params: CircuitJobParams,
    pub native_config: NativeConfig,
}

/// The file in the folder that keeps the job's experiments' metadata, from its
/// preprocessing to its run
pub fn get_expt_metadata_file(job_id: &str, folder: &Path) -> PathBuf {
    folder.join(format!("{job_id}-expt-metadata.json"))
}

/// Creates the folder in the executor's data of a new job's experiments, for
/// [`preprocess_circuits`] to be given its TUID
pub fn create_experiment_folder(data_dir: &Path) -> Result<(String, PathBuf), ExecutorError> {
    let tuid = generate_tuid();
    let folder = create_exp_folder(data_dir, &tuid)?;
    Ok((tuid, folder))
}

/// Compiles a gate-level job's circuits, but does not run them yet: gets the seconds they
/// would take and the file of the experiments' metadata
pub fn preprocess_circuits(
    executor: &RfqontrolExecutor,
    params: &CircuitJobParams,
    job_id: &str,
    results_folder: &Path,
    tuid: Option<String>,
) -> Result<(f64, PathBuf), ExecutorError> {
    let num_qubits = executor.backend_config().general_config.num_qubits;
    let native_config = NativeConfig::from_circuit_job_params(
        params.meas_level,
        &params.meas_return,
        params.shots,
        u64::try_from(num_qubits).unwrap_or_default(),
    )?;
    let tuid = tuid.unwrap_or_else(generate_tuid);
    create_exp_folder(executor.data_dir(), &tuid)?;
    let logger = ExperimentLogger::new(executor.data_dir(), &tuid)?;
    logger.info(&format!(
        "Preprocessing gate-level job for tuid: {tuid} (not the same as job_id)"
    ));
    // the outcome is logged in the experiment's own log, whichever it is
    match compile_and_keep(
        executor,
        params,
        job_id,
        results_folder,
        &tuid,
        native_config,
    ) {
        Ok((duration, file, count)) => {
            logger.info(&format!("Compiled {count} circuits."));
            Ok((duration, file))
        }
        Err(error) => {
            logger.error(&format!("\nFailed job: {job_id}, tuid: {tuid}\n{error}"));
            Err(error)
        }
    }
}

/// Compiles the circuits and writes what the job's run needs, and gets the seconds they
/// would take, the file written and how many experiments there are
fn compile_and_keep(
    executor: &RfqontrolExecutor,
    params: &CircuitJobParams,
    job_id: &str,
    results_folder: &Path,
    tuid: &str,
    native_config: NativeConfig,
) -> Result<(f64, PathBuf, usize), ExecutorError> {
    let preprocessed = executor.compiler().preprocess(params)?;
    let metadata = ExperimentMetadata {
        tuid: tuid.to_owned(),
        params: params.clone(),
        native_config,
    };
    let file = get_expt_metadata_file(job_id, results_folder);
    let text = serde_json::to_string(&metadata)
        .map_err(|error| ExecutorError::Refused(error.to_string()))?;
    std::fs::write(&file, text).map_err(|error| ExecutorError::io(&file, error))?;
    Ok((preprocessed.duration, file, preprocessed.experiments.len()))
}

/// Runs the preprocessed job's experiments, and gets the path of their results file
pub fn run_job(
    executor: &RfqontrolExecutor,
    job_id: &str,
    inputs_folder: &Path,
) -> Result<PathBuf, ExecutorError> {
    let preprocessed = get_expt_metadata_file(job_id, inputs_folder);
    let text = std::fs::read_to_string(&preprocessed)
        .map_err(|error| ExecutorError::io(&preprocessed, error))?;
    let metadata: ExperimentMetadata = serde_json::from_str(&text)
        .map_err(|error| ExecutorError::Refused(format!("{}: {error}", preprocessed.display())))?;
    let folder = create_exp_folder(executor.data_dir(), &metadata.tuid)?;
    let logger = ExperimentLogger::new(executor.data_dir(), &metadata.tuid)?;
    logger.info(&format!("Starting job: {}", metadata.tuid));
    logger.info(&format!("Running experiments for job id: {job_id}"));

    match run_and_save(executor, job_id, &metadata, &preprocessed, &folder, &logger) {
        Ok(file) => {
            logger.info(&format!("Stored measurement data at {}", file.display()));
            let name = if job_id.is_empty() {
                "local job"
            } else {
                job_id
            };
            logger.info(&format!("Completed {name} with tuid {}.", metadata.tuid));
            Ok(file)
        }
        Err(error) => {
            logger.error(&format!("\nFailed job: {job_id}\n{error}"));
            Err(error)
        }
    }
}

/// Runs the experiments, writes their results file and removes the preprocessed job's file
fn run_and_save(
    executor: &RfqontrolExecutor,
    job_id: &str,
    metadata: &ExperimentMetadata,
    preprocessed: &Path,
    folder: &Path,
    logger: &ExperimentLogger,
) -> Result<PathBuf, ExecutorError> {
    let job = run_experiments(executor, job_id, metadata, logger)?;
    let file = folder.join(format!("{job_id}.hdf5"));
    save_job_in_hdf5(&job, &file)?;
    match std::fs::remove_file(preprocessed) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
            return Err(ExecutorError::io(preprocessed, error));
        }
        _ => {}
    }
    Ok(file)
}

/// Runs the job's experiments, compiled again, and gets the job with their results
fn run_experiments(
    executor: &RfqontrolExecutor,
    job_id: &str,
    metadata: &ExperimentMetadata,
    logger: &ExperimentLogger,
) -> Result<QuantumJob, ExecutorError> {
    let native_config = &metadata.native_config;
    let experiments = executor.to_circuit_experiments(&metadata.params.circuits, native_config)?;
    let mut results = IndexMap::new();
    for experiment in &experiments {
        let dataset = executor.run_native(experiment, native_config, logger)?;
        results.insert(experiment.name.clone(), dataset);
    }
    let count = |value: u64| i64::try_from(value).unwrap_or(i64::MAX);
    Ok(QuantumJob {
        job_id: Some(job_id.to_owned()),
        tuid: metadata.tuid.clone(),
        meas_return: native_config.meas_return,
        meas_return_cols: count(native_config.meas_return_cols),
        meas_level: native_config.meas_level,
        n_qubits: count(native_config.n_qubits),
        memory_slot_size: 100,
        readouts: experiments
            .into_iter()
            .map(|experiment| experiment.readout)
            .collect(),
        results,
        shots: Some(count(native_config.shots)),
    })
}
