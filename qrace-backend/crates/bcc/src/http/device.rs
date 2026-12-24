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

//! What each device served runs on, and its start

use std::io;
use std::sync::Arc;

use bcc_config::device_parameters::BackendConfig;
use bcc_config::folders::{create_device_folders, wake_workers};
use bcc_config::{ConfigError, DeviceSettings};
use bcc_db::{Db, DbError, FileLock, migrate};
use bcc_jobs::JobsStore;
use bcc_mss::{KeyError, MssClient, PrivateKey, PublicKey};

/// Why a device could not be started
#[derive(Debug, thiserror::Error)]
pub enum StartError {
    #[error(transparent)]
    Config(#[from] ConfigError),
    #[error(transparent)]
    Db(#[from] DbError),
    #[error(transparent)]
    Key(#[from] KeyError),
    #[error("{0}: {1}")]
    Io(String, std::io::Error),
}

pub(crate) struct Device {
    pub settings: DeviceSettings,
    pub db: Db,
    pub jobs: JobsStore,
    pub mss: MssClient,
    // an `Arc`, as the threads that read uploaded circuits hold the config too
    pub backend_config: Arc<BackendConfig>,
    pub mss_public_key: PublicKey,
}

impl Device {
    /// The device's name, which its rows are kept under
    pub fn name(&self) -> &str {
        &self.settings.default_prefix
    }

    pub fn wake_heavy_worker(&self) {
        wake_workers(&self.settings, "heavy");
    }

    /// Readies the device's folders, database and keys, restarts its recalibration, and
    /// makes the schedules of its recipes follow its config
    pub async fn start(settings: DeviceSettings) -> Result<Self, StartError> {
        create_device_folders(&settings)?;
        // one API at a time, as starting a device migrates its database and restarts its
        // recalibration; the lock is held until `_lock` leaves scope, at the end
        let _lock = lock_start_up(&settings).await?;
        let db = Db::connect(&settings.booking_db_url).await?;
        migrate(&db, Some(&settings.default_prefix)).await?;
        let password = settings
            .private_key_password
            .as_ref()
            .map(|password| password.expose().as_bytes());
        let private_key = PrivateKey::load(&settings.private_key_file, password)?;
        let backend_config =
            BackendConfig::from_toml(&settings.backend_settings, &settings.calibration_seed)?;
        bcc_executor::check_recipes(&backend_config, settings.calibrator)?;
        let device = Self {
            jobs: JobsStore::new(db.clone(), &settings.default_prefix),
            mss: MssClient::from_settings(&settings, private_key),
            mss_public_key: PublicKey::load(&settings.mss_public_key_path)?,
            backend_config: Arc::new(backend_config),
            db,
            settings,
        };
        bcc_recalibration::restart(&device.db, &device.settings).await?;
        let recipes = &device.backend_config.recipes;
        bcc_recalibration::sync_recipes(&device.db, &device.settings, recipes).await?;
        Ok(device)
    }
}

/// Takes the device's start-up lock, waiting for whoever holds it
async fn lock_start_up(settings: &DeviceSettings) -> Result<FileLock, StartError> {
    let lock_file = settings.start_up_lock_file();
    // waited for on a blocking thread: on the runtime's, the waiters could take every
    // thread, leaving none for the holder to finish on
    let path = lock_file.clone();
    let joined = tokio::task::spawn_blocking(move || FileLock::acquire(&path)).await;
    // the outer error is the thread's, the inner one the lock's
    let lock = match joined {
        Ok(lock) => lock,
        Err(error) => Err(io::Error::other(error)),
    };
    lock.map_err(|error| StartError::Io(lock_file.display().to_string(), error))
}
