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

//! Runs the jobs as rows of the SQL database, which each worker claims
//!
//! A device's heavy worker claims the job the bookings let execute, then its oldest job to
//! preprocess, then its due recalibration; a light worker claims every device's oldest job to
//! postprocess. A booking's start and end are times the claim compares with now, a
//! recalibration is a row with a due time, a cancelled job one no claim takes, and a job
//! whose stage outlives its timeout is failed by whichever worker next looks. A worker with
//! nothing to claim waits for a wake-up, the next change in the bookings, or the fallback
//! wait, whichever comes first. Each pass first sends MSS the events kept while it could not
//! be reached.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use bcc_access::nonces;
use bcc_circuits::CircuitPool;
use bcc_config::folders::{delete_job_files, wake_workers};
use bcc_db::{Db, DbError, ExecutionClaim, Job, JobError, JobStatus, Stage};
use bcc_devices::switch;
use bcc_mss::send_kept_mss_events;
use chrono::{DateTime, TimeDelta, Utc};
use tokio::sync::Notify;

use crate::WorkerDeadline;
use crate::logs::repr_of;
use crate::resources::DeviceResources;
use crate::stages::{mark_job_failed, update_job_in_mss, update_job_stage};
use crate::tasks::{self, TaskError};
use crate::wakeups::WakeUpListener;

/// What a worker may take past the time its step is allowed, MSS's response timeout aside,
/// before the process that started it takes it to be stuck
const DEADLINE_MARGIN_SECONDS: f64 = 60.0;
/// How long a stage past its time limit is given to end before the worker gives up on it
const STUCK_GRACE: Duration = Duration::from_secs(5);

/// Why the dispatcher could not go on
#[derive(Debug, thiserror::Error)]
pub enum SchedulerError {
    #[error(transparent)]
    Db(#[from] DbError),
    #[error(transparent)]
    Job(#[from] JobError),
    #[error("cannot listen for wake-ups: {0}")]
    WakeUps(std::io::Error),
}

/// What a run came to
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RunOutcome {
    /// whether it ran anything
    pub has_run: bool,
    /// whether a stage past its time limit would not end, so the process is to stop
    pub is_stuck: bool,
}

/// Stops a running dispatcher after the work under way
#[derive(Debug, Clone, Default)]
pub struct StopHandle {
    is_stopped: Arc<AtomicBool>,
    notify: Arc<Notify>,
}

impl StopHandle {
    pub fn stop(&self) {
        self.is_stopped.store(true, Ordering::SeqCst);
        // a permit, so that the wait under way, or else the next, ends
        self.notify.notify_one();
    }

    fn is_stopped(&self) -> bool {
        self.is_stopped.load(Ordering::SeqCst)
    }
}

/// Claims and runs the work of its devices: the heavy work, a device's recalibrations,
/// preprocessing and executions; the light work, every device's postprocessing
pub struct Dispatcher {
    pub devices: Vec<DeviceResources>,
    should_run_heavy: bool,
    should_run_light: bool,
    /// a heavy worker runs one device, which switching off stops
    pub should_wait_while_offline: bool,
    deadline: Option<WorkerDeadline>,
    pool: CircuitPool,
    stop: StopHandle,
    // the device a pass starts from, the one after that which last ran something, so that a
    // light worker takes its devices in turn
    next_device: usize,
    // by device, the time before which MSS, found unreachable, is not tried
    mss_retry_times: HashMap<String, Instant>,
    is_stuck: bool,
}

impl Dispatcher {
    pub fn new(
        devices: Vec<DeviceResources>,
        should_run_heavy: bool,
        should_run_light: bool,
        deadline: Option<WorkerDeadline>,
        pool: CircuitPool,
    ) -> Self {
        Self {
            devices,
            should_run_heavy,
            should_run_light,
            should_wait_while_offline: true,
            deadline,
            pool,
            stop: StopHandle::default(),
            next_device: 0,
            mss_retry_times: HashMap::new(),
            is_stuck: false,
        }
    }

    pub fn stop_handle(&self) -> StopHandle {
        self.stop.clone()
    }

    /// Runs what is due until stopped, or, in a burst, until nothing is; at most
    /// `max_jobs` stages and recalibrations
    pub async fn run(
        &mut self,
        is_burst: bool,
        max_jobs: Option<usize>,
    ) -> Result<RunOutcome, SchedulerError> {
        let listener = if is_burst {
            None
        } else {
            let folders: Vec<_> = self
                .devices
                .iter()
                .map(|device| device.settings.wakeups_dir())
                .collect();
            let listener =
                WakeUpListener::new(folders.iter().map(|folder| folder.as_path()), &self.kinds())
                    .map_err(SchedulerError::WakeUps)?;
            Some(listener)
        };
        let mut run_count = 0;
        while !self.stop.is_stopped()
            && !self.is_stuck
            && max_jobs.is_none_or(|most| run_count < most)
        {
            let mut has_run = false;
            for offset in 0..self.devices.len() {
                let index = (self.next_device + offset) % self.devices.len();
                if self.run_once(index).await? {
                    has_run = true;
                    run_count += 1;
                    self.next_device = index + 1;
                    break;
                }
            }
            if !has_run {
                let Some(listener) = &listener else {
                    break;
                };
                let wait = self.wait_seconds().await?;
                self.set_deadline(wait + DEADLINE_MARGIN_SECONDS);
                let wait = Duration::try_from_secs_f64(wait.max(0.0))
                    .unwrap_or(Duration::from_secs(u32::MAX.into()));
                listener.wait(wait, &self.stop.notify).await;
            }
        }
        Ok(RunOutcome {
            has_run: run_count > 0,
            is_stuck: self.is_stuck,
        })
    }

    fn kinds(&self) -> Vec<&'static str> {
        let mut kinds = Vec::new();
        if self.should_run_heavy {
            kinds.push("heavy");
        }
        if self.should_run_light {
            kinds.push("light");
        }
        kinds
    }

    fn set_deadline(&self, seconds: f64) {
        if let Some(deadline) = &self.deadline {
            deadline.set_in(seconds);
        }
    }

    /// The seconds to the bookings' next change in which jobs may execute, at most the
    /// shortest of its devices' BCC_MAX_WORKER_WAIT_TIME
    pub async fn wait_seconds(&self) -> Result<f64, SchedulerError> {
        let max_wait = self
            .devices
            .iter()
            .map(|device| device.settings.max_worker_wait_time)
            .fold(f64::INFINITY, f64::min);
        let mut next: Option<DateTime<Utc>> = None;
        if self.should_run_heavy {
            for device in &self.devices {
                if let Some(time) = next_change_at(device).await? {
                    next = Some(next.map_or(time, |other| other.min(time)));
                }
            }
        }
        Ok(match next {
            None => max_wait,
            Some(time) => {
                let seconds = (time - Utc::now()).num_microseconds().unwrap_or(0) as f64 / 1e6;
                seconds.min(max_wait)
            }
        })
    }

    async fn run_once(&mut self, index: usize) -> Result<bool, SchedulerError> {
        let device = self.devices[index].clone();
        // for telling MSS of the kept events and of overdue jobs
        self.set_deadline(device.settings.mss_response_timeout + DEADLINE_MARGIN_SECONDS);
        self.sync_with_mss(&device).await?;
        fail_overdue_jobs(&device).await?;
        fail_jobs_queued_too_long(&device).await?;
        nonces::delete_expired(&device.db).await?;
        delete_expired_jobs(&device).await?;
        delete_expired_recalibrations(&device).await?;
        if self.should_run_light && self.run_next_postprocessing(&device).await? {
            return Ok(true);
        }
        if !self.should_run_heavy {
            return Ok(false);
        }
        if self.should_wait_while_offline && switch::is_off(&device.db, device.name()).await? {
            return Ok(false);
        }
        // recalibration last, when the device has no job to run
        Ok(self.run_next_execution(&device).await?
            || self.run_next_preprocessing(&device).await?
            || self.run_due_recalibration(&device).await?)
    }

    /// Sends MSS the device's kept events and, from its heavy worker, keeps it connected so
    /// that MSS counts it online; after a failure not again for the longest reconnection
    /// delay
    async fn sync_with_mss(&mut self, device: &DeviceResources) -> Result<(), SchedulerError> {
        let name = device.name();
        if self
            .mss_retry_times
            .get(name)
            .is_some_and(|retry| Instant::now() < *retry)
        {
            return Ok(());
        }
        let mut is_reached = send_kept_mss_events(&device.db, &device.mss, Some(0)).await?;
        if is_reached && self.should_run_heavy {
            is_reached = device.mss.ensure_connected().await;
        }
        if !is_reached {
            let delay =
                Duration::try_from_secs_f64(device.settings.mss_max_reconnection_delay.max(0.0))
                    .unwrap_or_default();
            if let Some(retry) = Instant::now().checked_add(delay) {
                self.mss_retry_times.insert(name.to_owned(), retry);
            }
        }
        Ok(())
    }

    /// Preprocesses the device's oldest job waiting for it; whether there was one
    pub async fn run_next_preprocessing(
        &mut self,
        device: &DeviceResources,
    ) -> Result<bool, SchedulerError> {
        let claimed = device
            .db
            .claim_oldest_job(device.name(), Stage::PreProcQ, Utc::now())
            .await?;
        let Some(job) = claimed.map(|claimed| claimed.job) else {
            return Ok(false);
        };
        let job_file = device.settings.job_upload_pool().join(&job.job_id);
        let limit = device.settings.max_preprocessing_time;
        let pool = self.pool.clone();
        let outcome = self
            .limited(
                device,
                limit,
                tasks::preprocess(device, &pool, &job, &job_file),
            )
            .await;
        let outcome = match outcome {
            Some(Ok(preprocessed)) => mark_preprocessed(device, &preprocessed)
                .await
                .map_err(TaskError::from),
            Some(Err(error)) => {
                log_failure("preprocess", &error);
                Ok(())
            }
            None => fail_job(device, &job.job_id, "timed out")
                .await
                .map_err(TaskError::from),
        };
        ignore_deletion(&job.job_id, outcome)?;
        Ok(true)
    }

    /// Executes the job the bookings let run next on the device; whether there was one
    pub async fn run_next_execution(
        &mut self,
        device: &DeviceResources,
    ) -> Result<bool, SchedulerError> {
        let claim = ExecutionClaim {
            now: Utc::now(),
            max_idle: max_idle_time(device),
        };
        let claimed = device.db.claim_next_execution(device.name(), claim).await?;
        let Some(job) = claimed.map(|claimed| claimed.job) else {
            return Ok(false);
        };
        let limit = device.settings.max_execution_time;
        let pool = self.pool.clone();
        let outcome = self
            .limited(device, limit, tasks::execute(device, &pool, &job))
            .await;
        let outcome = match outcome {
            Some(Ok(results_file)) => mark_executed(device, &job.job_id, &results_file).await,
            Some(Err(error)) => {
                log_failure("execute", &error);
                Ok(())
            }
            None => fail_job(device, &job.job_id, "timed out")
                .await
                .map_err(TaskError::from),
        };
        ignore_deletion(&job.job_id, outcome)?;
        Ok(true)
    }

    /// Postprocesses the device's oldest executed job; whether there was one
    pub async fn run_next_postprocessing(
        &mut self,
        device: &DeviceResources,
    ) -> Result<bool, SchedulerError> {
        let claimed = device
            .db
            .claim_oldest_job(device.name(), Stage::PstProcQ, Utc::now())
            .await?;
        let Some(claimed) = claimed else {
            return Ok(false);
        };
        let job = claimed.job;
        let results_file = claimed.results_file.unwrap_or_default();
        let limit = device.settings.max_postprocessing_time;
        let pool = self.pool.clone();
        let outcome = self
            .limited(
                device,
                limit,
                tasks::postprocess(device, &pool, &job, results_file.as_ref()),
            )
            .await
            .unwrap_or_else(|| Err(TaskError::Other(took_longer(limit))));
        let outcome = match outcome {
            Ok(()) => mark_postprocessed(device, &job.job_id).await,
            // the job was deleted
            Err(error @ TaskError::Deleted(_)) => Err(error),
            Err(error) => {
                tracing::error!("{error}");
                fail_job(device, &job.job_id, "error during post processing")
                    .await
                    .map_err(TaskError::from)
            }
        };
        ignore_deletion(&job.job_id, outcome)?;
        Ok(true)
    }

    /// Recalibrates the device if one is due, having first scheduled the next
    pub async fn run_due_recalibration(
        &mut self,
        device: &DeviceResources,
    ) -> Result<bool, SchedulerError> {
        let next_id = uuid::Uuid::new_v4().to_string();
        let claimed = device
            .db
            .claim_due_recalibration(device.name(), &next_id, Utc::now())
            .await?;
        let Some(id) = claimed else {
            return Ok(false);
        };
        let limit = device.settings.max_recalibration_queue_time;
        let pool = self.pool.clone();
        let outcome = self
            .limited(device, limit, tasks::recalibrate(device, &pool))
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
        device
            .db
            .end_recalibration(&id, status, error, Utc::now())
            .await?;
        Ok(true)
    }

    /// Runs the task for at most the seconds, 0 for no limit, setting the deadline past them
    /// by MSS's response timeout, for telling MSS of the step, and a margin; none once it
    /// has run past them. A task that keeps its circuit thread busy all the same leaves the
    /// dispatcher stuck.
    async fn limited<T>(
        &mut self,
        device: &DeviceResources,
        seconds: i64,
        task: impl Future<Output = T>,
    ) -> Option<T> {
        if seconds <= 0 {
            self.set_deadline(f64::INFINITY);
            return Some(task.await);
        }
        let seconds = Duration::from_secs(seconds.unsigned_abs());
        self.set_deadline(
            seconds.as_secs_f64() + device.settings.mss_response_timeout + DEADLINE_MARGIN_SECONDS,
        );
        match tokio::time::timeout(seconds, task).await {
            Ok(value) => Some(value),
            Err(_) => {
                let free = self.pool.run(|| ());
                if tokio::time::timeout(STUCK_GRACE, free).await.is_err() {
                    self.is_stuck = true;
                }
                None
            }
        }
    }
}

fn took_longer(seconds: i64) -> String {
    format!("took longer than {seconds} seconds")
}

fn log_failure(task: &str, error: &TaskError) {
    match error {
        TaskError::Deleted(job_id) => {
            tracing::info!("job {job_id} was deleted while a worker had it");
        }
        error => tracing::error!("{task} failed: {}", error.repr()),
    }
}

/// Leaves quietly a job found deleted, as a user may delete one at any stage
fn ignore_deletion(job_id: &str, outcome: Result<(), TaskError>) -> Result<(), SchedulerError> {
    match outcome {
        Ok(()) => Ok(()),
        Err(TaskError::Deleted(_)) => {
            tracing::info!("job {job_id} was deleted while a worker had it");
            Ok(())
        }
        Err(TaskError::Db(error)) => Err(error.into()),
        Err(TaskError::Job(error)) => Err(error.into()),
        Err(error) => {
            tracing::error!("job {job_id}: {error}");
            Ok(())
        }
    }
}

/// Marks the job failed, and tells MSS, unless it has ended
async fn fail_job(device: &DeviceResources, job_id: &str, reason: &str) -> Result<(), JobError> {
    if let Some(job) = mark_job_failed(device, job_id, reason).await? {
        update_job_in_mss(device, job).await?;
    }
    Ok(())
}

/// Leaves the preprocessed job for the bookings to let execute, or fails a booker's that is
/// too long for what is left of their booking
async fn mark_preprocessed(device: &DeviceResources, job: &Job) -> Result<(), JobError> {
    let now = Utc::now();
    let booking = device.db.active_booking(device.name(), now).await?;
    if let Some(booking) = booking {
        let left = (booking.end_utc - now).num_microseconds().unwrap_or(0) as f64 / 1e6;
        if booking.user_id == job.user_id
            && !device
                .db
                .is_booking_excluded(device.name(), &job.job_id)
                .await?
            && job.estimated_duration.unwrap_or(0.0) > left
        {
            let reason = "job too long for the time left in the booking";
            return fail_job(device, &job.job_id, reason).await;
        }
    }
    update_job_stage(&device.jobs, &job.job_id, Stage::ExecQ).await?;
    Ok(())
}

/// Leaves the executed job for a light worker to postprocess its results file
async fn mark_executed(
    device: &DeviceResources,
    job_id: &str,
    results_file: &std::path::Path,
) -> Result<(), TaskError> {
    // before the stage, which lets a light worker claim the job and read its results file
    let found = device
        .db
        .set_executed(
            device.name(),
            job_id,
            Utc::now(),
            &results_file.display().to_string(),
        )
        .await?;
    if !found {
        return Err(TaskError::Deleted(job_id.to_owned()));
    }
    update_job_stage(&device.jobs, job_id, Stage::PstProcQ).await?;
    wake_workers(&device.settings, "light");
    Ok(())
}

/// Moves the postprocessed job to its final stage, and tells MSS
async fn mark_postprocessed(device: &DeviceResources, job_id: &str) -> Result<(), TaskError> {
    let mut job = update_job_stage(&device.jobs, job_id, Stage::FinalQ).await?;
    if job.status == JobStatus::Successful {
        job = update_job_stage(&device.jobs, job_id, Stage::FinalW).await?;
    }
    update_job_in_mss(device, job).await?;
    Ok(())
}

/// Fails the device's jobs whose stage has run past its timeout, as their worker died
pub async fn fail_overdue_jobs(device: &DeviceResources) -> Result<(), SchedulerError> {
    let settings = &device.settings;
    let now = Utc::now();
    let cutoffs: Vec<_> = [
        (Stage::PreProcW, settings.max_preprocessing_time),
        (Stage::ExecW, settings.max_execution_time),
        (Stage::PstProcW, settings.max_postprocessing_time),
    ]
    .into_iter()
    // a timeout of 0 is none
    .filter(|(_, timeout)| *timeout > 0)
    .filter_map(|(stage, timeout)| {
        Some((
            stage,
            now.checked_sub_signed(TimeDelta::try_seconds(timeout)?)?,
        ))
    })
    .collect();
    for job_id in device.db.overdue_job_ids(device.name(), &cutoffs).await? {
        fail_if_there(device, &job_id, "timed out").await?;
    }
    Ok(())
}

/// Fails the device's preprocessed jobs that have waited past BCC_MAX_EXECUTION_QUEUE_TIME
/// to execute
pub async fn fail_jobs_queued_too_long(device: &DeviceResources) -> Result<(), SchedulerError> {
    let seconds = device.settings.max_execution_queue_time;
    // a limit of 0 is none
    let Some(cutoff) = TimeDelta::try_seconds(seconds)
        .filter(|_| seconds > 0)
        .and_then(|wait| Utc::now().checked_sub_signed(wait))
    else {
        return Ok(());
    };
    for job_id in device
        .db
        .jobs_queued_since_before(device.name(), cutoff)
        .await?
    {
        let reason = format!("waited longer than {seconds} s to execute");
        fail_if_there(device, &job_id, &reason).await?;
    }
    Ok(())
}

async fn fail_if_there(
    device: &DeviceResources,
    job_id: &str,
    reason: &str,
) -> Result<(), SchedulerError> {
    ignore_deletion(
        job_id,
        fail_job(device, job_id, reason)
            .await
            .map_err(TaskError::from),
    )
}

/// Deletes the device's jobs that ended over BCC_JOBS_STORE_TTL ago, and their files
pub async fn delete_expired_jobs(device: &DeviceResources) -> Result<(), SchedulerError> {
    let ttl = Duration::try_from_secs_f64(device.settings.jobs_store_ttl.max(0.0))
        .unwrap_or(Duration::from_secs(u32::MAX.into()));
    for (job_id, folder) in device.jobs.delete_expired(ttl).await? {
        if let Err(error) = delete_job_files(&device.settings, &job_id, folder.as_deref()) {
            tracing::warn!("cannot delete the files of job {job_id}: {error}");
        }
    }
    Ok(())
}

/// Deletes the device's recalibrations that ended over BCC_RECALIBRATIONS_TTL ago, but the
/// last that ended, which /recalibration/info shows
pub async fn delete_expired_recalibrations(device: &DeviceResources) -> Result<(), SchedulerError> {
    let expired_at = TimeDelta::try_milliseconds((device.settings.recalibrations_ttl * 1e3) as i64)
        .and_then(|ttl| Utc::now().checked_sub_signed(ttl));
    if let Some(expired_at) = expired_at {
        device
            .db
            .delete_recalibrations_ended_before(device.name(), expired_at)
            .await?;
    }
    Ok(())
}

fn max_idle_time(device: &DeviceResources) -> TimeDelta {
    TimeDelta::try_seconds(device.settings.max_idle_time).unwrap_or(TimeDelta::MAX)
}

/// When the bookings next change which waiting job may execute, if one waits
pub async fn next_change_at(
    device: &DeviceResources,
) -> Result<Option<DateTime<Utc>>, SchedulerError> {
    let db: &Db = &device.db;
    let name = device.name();
    if !db.has_waiting_job(name, Stage::ExecQ).await? {
        return Ok(None);
    }
    let now = Utc::now();
    let mut times = Vec::new();
    if let Some(booking) = db.active_booking(name, now).await? {
        times.push(booking.end_utc);
        let active_at = db.booker_active_at(name, &booking, now).await?;
        times.extend(active_at.checked_add_signed(max_idle_time(device)));
    }
    if let Some(booking) = db.next_booking(name, now).await? {
        times.push(booking.start_utc);
    }
    Ok(times.into_iter().filter(|time| *time > now).min())
}
