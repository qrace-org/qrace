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

//! What one device's worker runs on, loaded as it starts

use std::path::Path;
use std::sync::Arc;

use bcc_circuits::{CircuitPool, PoolError};
use bcc_config::device_parameters::{BackendConfig, Device, DeviceCalibration};
use bcc_config::folders::create_device_folders;
use bcc_config::pyjson::to_model_json;
use bcc_config::{ConfigError, DeviceSettings};
use bcc_db::{Db, DbError, DeviceParameters, FileLock, JobError, JobsStore, Stage, migrate};
use bcc_executor::{ExecutorError, ExecutorOptions, RfqontrolExecutor, get_expt_metadata_file};
use bcc_mss::{DeviceEvent, EventData, KeyError, MssClient, PrivateKey, PublicKey, send_mss_event};
use bcc_results::{QuantumJob, ResultsError, read_job_from_hdf5};
use chrono::Utc;

use crate::executor::{SharedExecutor, share};

/// Reads a job's results file, as postprocessing does
pub type ResultsReader = Arc<dyn Fn(&Path) -> Result<QuantumJob, ResultsError> + Send + Sync>;

/// What one device runs on
#[derive(Clone)]
pub struct DeviceResources {
    pub settings: DeviceSettings,
    pub db: Db,
    pub jobs: JobsStore,
    pub mss: Arc<MssClient>,
    /// the backend config, of its executor where it has one
    pub backend_config: Arc<BackendConfig>,
    /// the heavy worker's only, which runs the jobs on the device
    pub executor: Option<SharedExecutor>,
    pub read_results: ResultsReader,
}

/// Why a worker could not start
#[derive(Debug, thiserror::Error)]
pub enum StartupError {
    #[error(transparent)]
    Config(#[from] ConfigError),
    #[error(transparent)]
    Db(#[from] DbError),
    #[error(transparent)]
    Job(#[from] JobError),
    #[error(transparent)]
    Key(#[from] KeyError),
    #[error(transparent)]
    Executor(#[from] ExecutorError),
    #[error(transparent)]
    Pool(#[from] PoolError),
    #[error("{0}")]
    Other(String),
}

impl DeviceResources {
    /// The file held while the device's quantum executor is in use
    pub fn executor_lock_file(&self) -> std::path::PathBuf {
        self.settings
            .executor_data_dir()
            .join(".quantum-executor.lock")
    }

    pub fn name(&self) -> &str {
        &self.settings.default_prefix
    }

    /// Waits for the executor's lock, which processes take for the executor
    pub async fn lock_executor(&self) -> std::io::Result<FileLock> {
        let file = self.executor_lock_file();
        tokio::task::spawn_blocking(move || FileLock::acquire(&file))
            .await
            .map_err(std::io::Error::other)?
    }
}

/// Readies the device's folders and database, and gets its resources, without an executor
async fn connect(settings: &DeviceSettings) -> Result<DeviceResources, StartupError> {
    create_device_folders(settings)?;
    let lock_file = settings.start_up_lock_file();
    // as the API may not have yet, under the lock it migrates under
    let db = {
        let path = lock_file.clone();
        let _lock = tokio::task::spawn_blocking(move || FileLock::acquire(&path))
            .await
            .map_err(|error| StartupError::Other(error.to_string()))?
            .map_err(|error| StartupError::Other(format!("{}: {error}", lock_file.display())))?;
        let db = Db::connect(&settings.booking_db_url).await?;
        migrate(&db, Some(&settings.default_prefix)).await?;
        db
    };
    let password = settings
        .private_key_password
        .as_ref()
        .map(|password| password.expose().as_bytes());
    let private_key = PrivateKey::load(&settings.private_key_file, password)?;
    // read though no worker checks a signature, so that a missing key stops it too
    PublicKey::load(&settings.mss_public_key_path)?;
    let backend_config =
        BackendConfig::from_toml(&settings.backend_settings, &settings.calibration_seed)?;
    Ok(DeviceResources {
        jobs: JobsStore::new(db.clone(), &settings.default_prefix),
        mss: Arc::new(MssClient::from_settings(settings, private_key)),
        backend_config: Arc::new(backend_config),
        executor: None,
        read_results: Arc::new(read_job_from_hdf5),
        db,
        settings: settings.clone(),
    })
}

/// Loads what a worker runs the device's work with; a heavy worker also gets the executor,
/// fails what recalibrations a worker before left started, sends jobs that the Python
/// backend preprocessed back to preprocessing, and publishes the device
pub async fn load(
    settings: &DeviceSettings,
    should_load_executor: bool,
    pool: &CircuitPool,
) -> Result<DeviceResources, StartupError> {
    let mut device = connect(settings).await?;
    if !should_load_executor {
        return Ok(device);
    }
    // a heavy worker alone recalibrates, so one starting finds any left by the last
    fail_abandoned_recalibrations(&device).await?;
    let options = ExecutorOptions::from_settings(settings)?;
    let name = options.backend_config.general_config.name.clone();
    let executor = pool.run(move || RfqontrolExecutor::new(options)).await??;
    device.backend_config = executor.backend_config().clone();
    tracing::info!(
        target: "uvicorn.error",
        "QuantumExecutor initialised for backend '{name}'.'"
    );
    let calibration = DeviceCalibration::from_config(&device.backend_config)?;
    let calibration = executor.add_pulse_calibration(calibration)?;
    device.executor = Some(share(executor));
    requeue_jobs_without_metadata(&device).await?;
    save_all_device_params(&device, &calibration).await?;
    Ok(device)
}

/// Sends the preprocessed jobs that have no experiments' metadata, as those the Python
/// backend pickled, back to preprocessing, from their uploaded files
async fn requeue_jobs_without_metadata(device: &DeviceResources) -> Result<(), StartupError> {
    let pool = device.settings.preprocessed_job_pool();
    for job_id in device
        .db
        .waiting_job_ids(device.name(), Stage::ExecQ)
        .await?
    {
        if get_expt_metadata_file(&job_id, &pool).exists() {
            continue;
        }
        let moved = device
            .db
            .move_waiting_job(device.name(), &job_id, Stage::ExecQ, Stage::PreProcQ)
            .await?;
        if moved {
            tracing::info!("job {job_id} has no experiments' metadata, so is preprocessed again");
            let _ = std::fs::remove_file(pool.join(format!("{job_id}-expt-metadata.pickle")));
        }
    }
    Ok(())
}

/// Fails the device's recalibrations that a worker started and stopped before they ended,
/// unless one is running, which holds the executor's lock
pub(crate) async fn fail_abandoned_recalibrations(
    device: &DeviceResources,
) -> Result<(), StartupError> {
    let file = device.executor_lock_file();
    let lock = FileLock::try_acquire(&file)
        .map_err(|error| StartupError::Other(format!("{}: {error}", file.display())))?;
    let Some(_lock) = lock else {
        tracing::warn!("a recalibration is running, so none was abandoned");
        return Ok(());
    };
    device
        .db
        .fail_started_recalibrations(
            device.name(),
            "the worker running it stopped before it ended",
            Utc::now(),
        )
        .await?;
    Ok(())
}

/// Saves the device's properties and calibration, and sends them to MSS, or keeps them for
/// it while it cannot be reached
pub async fn save_all_device_params(
    device: &DeviceResources,
    calibration: &DeviceCalibration,
) -> Result<(), StartupError> {
    let info = Device::from_config(&device.backend_config)?;
    let json = |error: serde_json::Error| StartupError::Other(error.to_string());
    let parameters = DeviceParameters {
        device_info: to_model_json(&info).map_err(json)?,
        calibration_info: to_model_json(calibration).map_err(json)?,
    };
    device
        .db
        .save_device_parameters(&info.name, &parameters)
        .await?;
    for data in [
        EventData::Initialized(Box::new(info)),
        EventData::Recalibrated(Box::new(calibration.clone())),
    ] {
        send_mss_event(&device.db, &device.mss, &DeviceEvent::new(data)).await?;
    }
    Ok(())
}
