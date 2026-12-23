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

//! A device's recalibration as its heavy worker runs it, when one is due

use std::sync::PoisonError;

use bcc_circuits::{CircuitPool, PoolError};
use bcc_config::device_parameters::DeviceCalibration;
use bcc_config::pyrepr::repr_of;
use bcc_db::{DbError, FileLock};
use bcc_devices::{DeviceResources, DevicesError, StartupError, parameters};
use bcc_executor::{Executor, ExecutorError, SharedExecutor};
use bcc_scheduler::Limits;
use chrono::{TimeDelta, Utc};

/// Why a recalibration failed
#[derive(Debug, thiserror::Error)]
pub enum RecalibrationError {
    #[error(transparent)]
    Executor(#[from] ExecutorError),
    #[error(transparent)]
    Pool(#[from] PoolError),
    #[error(transparent)]
    Devices(#[from] DevicesError),
    #[error("{0}")]
    Other(String),
}

impl RecalibrationError {
    /// The error as Python's `repr` writes the exception it stands for
    pub fn repr(&self) -> String {
        match self {
            Self::Executor(error) => error.repr(),
            error => repr_of("RuntimeError", &error.to_string()),
        }
    }
}

/// Recalibrates the device if one is due, having first scheduled the next
pub async fn run_due(
    device: &DeviceResources,
    pool: &CircuitPool,
    limits: &mut Limits,
) -> Result<bool, DbError> {
    let next_id = uuid::Uuid::new_v4().to_string();
    let claimed = crate::claim_due(&device.db, device.name(), &next_id, Utc::now()).await?;
    let Some(id) = claimed else {
        return Ok(false);
    };
    let limit = device.settings.max_recalibration_queue_time;
    let outcome = limits
        .run(
            limit,
            device.settings.mss_response_timeout,
            recalibrate(device, pool),
            || pool.until_free(),
        )
        .await;
    let failure = match outcome {
        Some(Ok(())) => None,
        Some(Err(error)) => Some((error.to_string(), error.repr())),
        None => {
            let message = took_longer(limit);
            let repr = repr_of("TimeLimitReached", &message);
            Some((message, repr))
        }
    };
    let status = if failure.is_some() {
        "failed"
    } else {
        "finished"
    };
    if let Some((message, _)) = &failure {
        tracing::error!("recalibration failed: {message}");
    }
    let error = failure.as_ref().map(|(_, repr)| repr.as_str());
    crate::end(&device.db, &id, status, error, Utc::now()).await?;
    Ok(true)
}

fn took_longer(seconds: i64) -> String {
    format!("took longer than {seconds} seconds")
}

/// Recalibrates the device, and saves and sends MSS the calibration it found
async fn recalibrate(
    device: &DeviceResources,
    pool: &CircuitPool,
) -> Result<(), RecalibrationError> {
    let executor = executor_of(device)?;
    // so that the recalibration runs without interference
    let _lock = device
        .lock_executor()
        .await
        .map_err(|error| RecalibrationError::Other(error.to_string()))?;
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
) -> Result<(), RecalibrationError> {
    let name = &device.backend_config.general_config.name;
    parameters::publish_calibration(&device.db, &device.mss, name, calibration).await?;
    Ok(())
}

fn locked<T>(executor: &SharedExecutor, work: impl FnOnce(&mut Box<dyn Executor>) -> T) -> T {
    work(&mut executor.lock().unwrap_or_else(PoisonError::into_inner))
}

fn executor_of(device: &DeviceResources) -> Result<SharedExecutor, RecalibrationError> {
    device
        .executor
        .clone()
        .ok_or_else(|| RecalibrationError::Other("the device has no executor".to_owned()))
}

/// Deletes the device's recalibrations that ended over BCC_RECALIBRATIONS_TTL ago, but the
/// last that ended, which /recalibration/info shows
pub async fn delete_expired(device: &DeviceResources) -> Result<(), DbError> {
    let expired_at = TimeDelta::try_milliseconds((device.settings.recalibrations_ttl * 1e3) as i64)
        .and_then(|ttl| Utc::now().checked_sub_signed(ttl));
    if let Some(expired_at) = expired_at {
        crate::delete_ended_before(&device.db, device.name(), expired_at).await?;
    }
    Ok(())
}

/// Fails the device's recalibrations that a worker started and stopped before they ended,
/// unless one is running, which holds the executor's lock
pub async fn fail_abandoned(device: &DeviceResources) -> Result<(), StartupError> {
    let file = device.executor_lock_file();
    let lock = FileLock::try_acquire(&file)
        .map_err(|error| StartupError::Other(format!("{}: {error}", file.display())))?;
    let Some(_lock) = lock else {
        tracing::warn!("a recalibration is running, so none was abandoned");
        return Ok(());
    };
    crate::fail_started(
        &device.db,
        device.name(),
        "the worker running it stopped before it ended",
        Utc::now(),
    )
    .await?;
    Ok(())
}
