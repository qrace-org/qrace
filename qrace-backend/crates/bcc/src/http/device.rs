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
use std::time::Duration;

use bcc_config::device_parameters::BackendConfig;
use bcc_config::folders::{create_device_folders, wake_workers};
use bcc_config::{ConfigError, DeviceSettings};
use bcc_db::{Db, DbError, FileLock, migrate};
use bcc_jobs::JobsStore;
use bcc_mss::{KeyError, MssClient, PrivateKey, PublicKey};
use chrono::{DateTime, Utc};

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

    /// Readies the device's folders, database and keys, and restarts its recalibration
    pub async fn start(settings: DeviceSettings) -> Result<Self, StartError> {
        create_device_folders(&settings)?;
        // one API at a time, as starting a device migrates its database and restarts its
        // recalibration
        let lock_file = settings.start_up_lock_file();
        // waited for on a blocking thread: on the runtime's, the waiters could take every
        // thread, leaving none for the holder to finish on
        let path = lock_file.clone();
        let _lock = tokio::task::spawn_blocking(move || FileLock::acquire(&path))
            .await
            .map_err(io::Error::other)
            .and_then(|lock| lock)
            .map_err(|error| StartError::Io(lock_file.display().to_string(), error))?;
        let db = Db::connect(&settings.booking_db_url).await?;
        migrate(&db, Some(&settings.default_prefix)).await?;
        let password = settings
            .private_key_password
            .as_ref()
            .map(|password| password.expose().as_bytes());
        let private_key = PrivateKey::load(&settings.private_key_file, password)?;
        let backend_config =
            BackendConfig::from_toml(&settings.backend_settings, &settings.calibration_seed)?;
        let device = Self {
            jobs: JobsStore::new(db.clone(), &settings.default_prefix),
            mss: MssClient::from_settings(&settings, private_key),
            mss_public_key: PublicKey::load(&settings.mss_public_key_path)?,
            backend_config: Arc::new(backend_config),
            db,
            settings,
        };
        device.restart_recalibration().await?;
        Ok(device)
    }

    /// The first recalibration is now or, where the settings say not to recalibrate at
    /// start, an interval from now, unless one scheduled before is due sooner
    async fn restart_recalibration(&self) -> Result<(), DbError> {
        let interval = self.settings.default_recalibration_interval;
        let mut first_at = Utc::now();
        if !self.settings.should_recalibrate_at_start {
            first_at = after(first_at, interval);
        }
        // else a device restarted more often than its interval would never recalibrate
        if let Some(scheduled) = bcc_recalibration::next(&self.db, self.name()).await? {
            first_at = first_at.min(scheduled.due_at);
        }
        self.schedule_recalibration(first_at, interval).await
    }

    pub async fn schedule_recalibration(
        &self,
        due_at: DateTime<Utc>,
        interval: f64,
    ) -> Result<(), DbError> {
        let id = uuid::Uuid::new_v4().to_string();
        bcc_recalibration::schedule(&self.db, self.name(), &id, due_at, Some(interval)).await?;
        self.wake_heavy_worker();
        Ok(())
    }
}

fn after(time: DateTime<Utc>, seconds: f64) -> DateTime<Utc> {
    Duration::try_from_secs_f64(seconds)
        .ok()
        .and_then(|duration| chrono::Duration::from_std(duration).ok())
        .and_then(|duration| time.checked_add_signed(duration))
        .unwrap_or(time)
}
