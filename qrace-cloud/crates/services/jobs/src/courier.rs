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

//! The way of a job to its device, and of what it measured back.

use std::collections::HashMap;
use std::convert::Infallible;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use chrono::{TimeDelta, Utc};
use qrace_cloud_devices::{Asker, DeviceError, Fault, Links, Request};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::error::JobError;
use crate::files::JobFiles;
use crate::job::{Data, Delivery, Job, JobShape, JobStatus, JobUpdate};
use crate::store::Jobs;

/// How often a device with a link is looked after.
const ROUND: Duration = Duration::from_secs(30);
/// How long a device may say nothing of a job before it is asked. Its word may have been lost.
const MAX_SILENCE: TimeDelta = TimeDelta::minutes(10);

/// The longest that a device tells of a job, in bytes: it has every shot of every circuit.
pub const MAX_UPDATE: usize = 256 * 1024 * 1024;

/// Takes the circuits of jobs to their devices, and fetches what they measured. All of it can be done twice without harm,
/// so whatever breaks off is done again.
#[derive(Debug)]
pub struct Courier {
    jobs: Jobs,
    files: JobFiles,
    links: Arc<Links>,
    /// One errand at a time each way for each device, so that its jobs arrive in order and nothing goes twice at once.
    turns: Mutex<HashMap<(String, Way), Turn>>,
}

/// Held by the errand whose turn it is.
type Turn = Arc<tokio::sync::Mutex<()>>;

/// Which way something goes. A large file on its way back holds up no job.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Way {
    ToDevice,
    Back,
}

/// The answer to `POST /token`.
#[derive(Deserialize)]
struct TokenAnswer {
    /// Encrypted for the cloud.
    access_token: String,
}

impl Courier {
    /// A courier for these jobs, between their files and the links of the devices.
    #[must_use]
    pub fn new(jobs: Jobs, files: JobFiles, links: Arc<Links>) -> Self {
        Self {
            jobs,
            files,
            links,
            turns: Mutex::default(),
        }
    }

    /// Looks after a device for as long as this is awaited: while it has a link.
    pub async fn attend(&self, device: &str) -> Infallible {
        let mut rounds = tokio::time::interval(ROUND);
        loop {
            rounds.tick().await;
            if let Err(error) = self.do_round(device).await {
                tracing::warn!("the jobs of {device} wait: {error}");
            }
        }
    }

    /// Keeps the circuits of a job and delivers them. If the device cannot be reached they wait for it, and that is no
    /// error.
    ///
    /// # Errors
    ///
    /// Fails if the job has its circuits already, or if the device does not run such a job, which has then failed.
    pub async fn accept(
        &self,
        job: &Job,
        circuits: &[u8],
        shape: &JobShape,
    ) -> Result<(), JobError> {
        let _turn = self.take_turn(&job.device, Way::ToDevice).await;
        if self.jobs.get(&job.id).await?.delivery != Delivery::Awaited {
            let message = "the job has its circuits already";
            return Err(JobError::Conflict(message.to_owned()));
        }
        self.jobs.set_shape(&job.id, shape, circuits.len()).await?;
        self.files.write_circuits(&job.id, circuits).await?;
        let (from, to) = (Delivery::Awaited, Delivery::Waiting);
        if !self.jobs.set_delivery(&job.id, from, to).await? {
            return Err(JobError::Conflict("the job has ended".to_owned()));
        }
        match self.deliver(&job.id).await {
            Err(JobError::Device(error)) => {
                tracing::info!("the job {} waits for {}: {error}", job.id, job.device);
                Ok(())
            }
            other => other,
        }
    }

    /// Fetches the file of what a job measured, if the device still has it.
    ///
    /// # Errors
    ///
    /// Fails if the device cannot be reached.
    pub async fn fetch_data(&self, device: &str, job_id: &str) -> Result<(), JobError> {
        let _turn = self.take_turn(device, Way::Back).await;
        let job = self.jobs.get(job_id).await?;
        if job.data != Data::Remote {
            return Ok(());
        }
        let (asker, token) = self.get_token(&job).await?;
        let request =
            Request::new("GET", format!("/logfiles/{job_id}")).with_header("authorization", token);
        let answer = self.links.ask(device, &asker, request).await?;
        match answer.status {
            200 => {
                if let Some(bytes) = self.files.write_data(job_id, answer).await? {
                    self.jobs.set_data(job_id, Data::Kept, bytes).await
                } else {
                    tracing::warn!("the job {job_id} measured more than is kept");
                    self.jobs.set_data(job_id, Data::Missing, 0).await
                }
            }
            404 => self.jobs.set_data(job_id, Data::Missing, 0).await,
            _ => {
                answer.read_success().await?;
                Err(DeviceError::Unreadable("it is no file".to_owned()).into())
            }
        }
    }

    /// Cancels a job for the one who asks.
    ///
    /// # Errors
    ///
    /// Fails if it has ended, or if the device has it and cannot be reached.
    pub async fn cancel(&self, job: &Job, asker: &Asker, reason: &str) -> Result<(), JobError> {
        let _turn = self.take_turn(&job.device, Way::ToDevice).await;
        let job = self.jobs.get(&job.id).await?;
        if job.status.has_ended() {
            let message = format!("the job has ended: it is {}", job.status.name());
            return Err(JobError::Conflict(message));
        }
        if job.delivery.is_begun() {
            let request = Request::new("POST", format!("/jobs/{}/cancel", job.id))
                .with_json(&json!({"reason": reason}));
            let answer = self.links.ask(&job.device, asker, request).await?;
            match answer.read_success().await {
                // It never came, or was lost there.
                Ok(_) | Err(DeviceError::Refused { status: 404, .. }) => {}
                // The device is yet to tell how.
                Err(DeviceError::Refused { status: 406, .. }) => {
                    return Err(JobError::Conflict("the job has ended".to_owned()));
                }
                Err(error) => return Err(error.into()),
            }
        }
        self.jobs.end(&job.id, JobStatus::Cancelled, reason).await
    }

    /// Deletes a job, its files, and what its device has of it.
    ///
    /// # Errors
    ///
    /// Fails if a device has it and it has not ended, as the time that it takes would be nobody's, if it may still arrive
    /// there, or if the device cannot be reached.
    pub async fn delete(&self, job: &Job, asker: &Asker) -> Result<(), JobError> {
        let _turn = self.take_turn(&job.device, Way::ToDevice).await;
        let _turn_back = self.take_turn(&job.device, Way::Back).await;
        let job = self.jobs.get(&job.id).await?;
        if job.delivery.is_begun() {
            if !job.status.has_ended() {
                return Err(JobError::Conflict(
                    "the job has not ended: cancel it first".to_owned(),
                ));
            }
            let request = Request::new("DELETE", format!("/jobs/{}", job.id));
            let answer = self.links.ask(&job.device, asker, request).await?;
            let may_arrive =
                job.delivery == Delivery::Sent && Utc::now() - job.updated_at < MAX_SILENCE;
            match answer.read_success().await {
                Err(DeviceError::Refused { status: 404, .. }) if may_arrive => {
                    return Err(JobError::Conflict(
                        "the job may be on its way to the device: delete it in ten minutes"
                            .to_owned(),
                    ));
                }
                Ok(_) | Err(DeviceError::Refused { status: 404, .. }) => {}
                Err(error) => return Err(error.into()),
            }
        }
        self.jobs.delete(&job.id).await?;
        self.files.remove(&job.id).await
    }

    /// Deletes a job and its files here, whatever becomes of it at its device. One that is not there is forgotten already.
    ///
    /// # Errors
    ///
    /// Fails if a file cannot be removed, and the job is there then to try again.
    pub async fn forget(&self, job_id: &str) -> Result<(), JobError> {
        let job = match self.jobs.get(job_id).await {
            Err(JobError::NotFound(_)) => return Ok(()),
            job => job?,
        };
        // An errand on its way would write a file of it again, or name its user to the device.
        let _turn = self.take_turn(&job.device, Way::ToDevice).await;
        let _turn_back = self.take_turn(&job.device, Way::Back).await;
        self.files.remove(job_id).await?;
        self.jobs.delete(job_id).await
    }

    /// Sends what waits for a device, asks after what it is silent about, and fetches what it measured.
    async fn do_round(&self, device: &str) -> Result<(), JobError> {
        for job_id in self.jobs.find_waiting(device).await? {
            let turn = self.take_turn(device, Way::ToDevice).await;
            pass_over_refusal(&job_id, self.deliver(&job_id).await)?;
            drop(turn);
        }
        for job_id in self.jobs.find_silent(device, MAX_SILENCE).await? {
            pass_over_refusal(&job_id, self.ask_after(device, &job_id).await)?;
        }
        for job_id in self.jobs.find_remote(device).await? {
            pass_over_refusal(&job_id, self.fetch_data(device, &job_id).await)?;
        }
        Ok(())
    }

    /// Delivers the circuits of a job, in the turn of its device, if it does not have them.
    async fn deliver(&self, job_id: &str) -> Result<(), JobError> {
        let job = self.jobs.get(job_id).await?;
        if job.status.has_ended() {
            return Ok(());
        }
        match job.delivery {
            Delivery::Waiting => {}
            Delivery::Sent => {
                if let Some(update) = self.read_update(&job.device, job_id).await? {
                    return self.jobs.apply(&job.device, &update).await;
                }
            }
            Delivery::Awaited | Delivery::Delivered => return Ok(()),
        }
        if let Err(error) = self.jobs.check_may_run(&job).await {
            return match error {
                JobError::Database(_) => Err(error),
                error => self.fail(job_id, error.to_string().into()).await,
            };
        }
        let content = tokio::fs::read(self.files.circuits_of(job_id)).await?;
        let (asker, token) = self.get_token(&job).await?;
        // From here on the device may have it, whatever becomes of the answer.
        if !self
            .jobs
            .set_delivery(job_id, job.delivery, Delivery::Sent)
            .await?
        {
            return Err(JobError::Conflict("the job has ended".to_owned()));
        }
        let request = write_form(&content).with_header("authorization", token);
        let answer = match self.links.ask(&job.device, &asker, request).await {
            Ok(answer) => answer.read_success().await.map(|_| ()),
            Err(error) => Err(error),
        };
        match answer {
            // It came before, and the answer was lost.
            Ok(()) | Err(DeviceError::Refused { status: 409, .. }) => {
                self.jobs
                    .set_delivery(job_id, Delivery::Sent, Delivery::Delivered)
                    .await?;
                Ok(())
            }
            // What is wrong is the job, and trying again does not help.
            Err(DeviceError::Refused {
                status: 400 | 403 | 413 | 422,
                fault,
            }) => self.fail(job_id, fault).await,
            Err(error) => {
                if is_not_taken(&error) {
                    self.jobs
                        .set_delivery(job_id, Delivery::Sent, job.delivery)
                        .await?;
                }
                Err(error.into())
            }
        }
    }

    /// Ends a job that its device does not have and will never run, and gives why as the error for its program.
    async fn fail(&self, job_id: &str, fault: Fault) -> Result<(), JobError> {
        self.jobs
            .set_delivery(job_id, Delivery::Sent, Delivery::Waiting)
            .await?;
        self.jobs
            .end(job_id, JobStatus::Failed, &fault.message)
            .await?;
        Err(JobError::Rejected(fault))
    }

    /// Asks a device how a job goes that it has said nothing of for long.
    async fn ask_after(&self, device: &str, job_id: &str) -> Result<(), JobError> {
        match self.read_update(device, job_id).await? {
            Some(update) => self.jobs.apply(device, &update).await,
            None => {
                let reason = "the device has lost it";
                self.jobs.end(job_id, JobStatus::Failed, reason).await
            }
        }
    }

    /// Reads how a job goes from its device, if it has the job.
    async fn read_update(&self, device: &str, job_id: &str) -> Result<Option<JobUpdate>, JobError> {
        let asker = Asker {
            is_admin: true,
            ..Asker::default()
        };
        let request = Request::new("GET", format!("/jobs/{job_id}"));
        let answer = self.links.ask(device, &asker, request).await?;
        let answer = answer.with_max_length(MAX_UPDATE);
        match answer.read_json::<JobUpdate>().await {
            Ok(update) => Ok(Some(update)),
            Err(DeviceError::Refused { status: 404, .. }) => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    /// Gets the token of the backend itself for a job, which some of its answers need, and the user that it is for.
    async fn get_token(&self, job: &Job) -> Result<(Asker, String), JobError> {
        let Some(user_id) = &job.user_id else {
            return Err(JobError::NotFound("user"));
        };
        let asker = Asker {
            user_id: user_id.clone(),
            is_admin: false,
        };
        let claims = json!({
            "job_id": job.id,
            "user_id": user_id,
            "is_pulse_allowed": job.is_pulse_allowed,
        });
        let token_request = Request::new("POST", "/token").with_json(&claims);
        let answer = self.links.ask(&job.device, &asker, token_request).await?;
        let answer: TokenAnswer = answer.read_json().await?;
        let key = self.links.key().ok_or(DeviceError::Offline)?;
        let token = key.decrypt(&answer.access_token).ok_or_else(|| {
            DeviceError::Unreadable("its token is not encrypted for this cloud".to_owned())
        })?;
        Ok((asker, format!("Bearer {token}")))
    }

    /// Waits for one's turn with a device, and holds it until what this gives is dropped.
    async fn take_turn(&self, device: &str, way: Way) -> tokio::sync::OwnedMutexGuard<()> {
        let turn = {
            let mut turns = self.turns.lock().expect("no holder of the lock panics");
            turns.entry((device.to_owned(), way)).or_default().clone()
        };
        turn.lock_owned().await
    }
}

/// Whether an error says that a device has not taken what was sent to it. A device with a fault of its own may have.
fn is_not_taken(error: &DeviceError) -> bool {
    match error {
        DeviceError::Offline => true,
        DeviceError::Refused { status, .. } => *status != 500,
        _ => false,
    }
}

/// Goes on with the next job after one that may alone be at fault. An error of the link or the database concerns them all.
fn pass_over_refusal(job_id: &str, done: Result<(), JobError>) -> Result<(), JobError> {
    match done {
        Err(
            error @ (JobError::Rejected(_)
            | JobError::NotFound(_)
            | JobError::Conflict(_)
            | JobError::File(_)
            | JobError::Device(
                DeviceError::Refused { .. } | DeviceError::Unreadable(_) | DeviceError::Silent,
            )),
        ) => {
            tracing::warn!("the job {job_id}: {error}");
            Ok(())
        }
        other => other,
    }
}

/// The request that a program sends a backend itself, with its file in a form.
fn write_form(content: &[u8]) -> Request {
    let boundary = format!("qrace-{}", Uuid::new_v4());
    let head = format!(
        "--{boundary}\r\ncontent-disposition: form-data; name=\"upload_file\"; filename=\"job.json\"\r\n\
         content-type: application/json\r\n\r\n"
    );
    let end = format!("\r\n--{boundary}--\r\n");
    let mut request = Request::new("POST", "/jobs").with_header(
        "content-type",
        format!("multipart/form-data; boundary={boundary}"),
    );
    request.body = [head.as_bytes(), content, end.as_bytes()].concat();
    request
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_job_that_a_device_is_silent_about_holds_up_no_other() {
        let after = |error| pass_over_refusal("a", Err(JobError::Device(error)));

        assert!(after(DeviceError::Silent).is_ok());
        assert!(after(DeviceError::Lost).is_err());
    }
}
